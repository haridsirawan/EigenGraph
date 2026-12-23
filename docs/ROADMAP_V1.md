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

## 3. `v1.0.0` – `v1.0.2` — Fluid BIM Trilogy *(Complete)*
- **`v1.0.0` (Stage 1)**: Unified `AlignmentCurve` (`Line`, `Arc3Pt`, `QuadBezier`, `PolylineChain`), `BimTopologyGraph` L-mitre / T-split / justification, curved `BimSlab` & DED `S-200`–`S-201`, curved FEM chord discretization, and `BimDeltaHistory` O(touched) undo/redo (`docs/FLUID_BIM_ROADMAP.md`).
- **`v1.0.1` (Stage 2)**: 6 unified Fluid BIM draw modes, magnetic multi-snap + `Alt` bypass, translucent Ghost Preview ribbon, Floating Cursor HUD Pill, `PageUp`/`PageDown` elevation stepping, `Tab` justify cycle, Upgrade Brush, and Smart Bulldoze warnings.
- **`v1.0.2` (Stage 3)**: `DirtyRegionTracker`, 6 live O(N) reactive Info Views, Polygon → Auto-Frame parametric generator, Blondel adaptive stairs, spring-damped camera, and `WASD` eye-level walkthrough.

---

## 4. `v1.0.3` – `v1.0.6` — Production Readiness, Nonlinear Mechanics & Multiplayer *(Next)*
- **`v1.0.3` (UX, FTUE, Vault & GPU Resilience)**: Complete Stage 1–3 UI/GPU wiring (`BimDeltaHistory`, incremental `DirtyRegionTracker` GPU sub-mesh updates, numeric mid-stroke entry, `Auto-Frame` / `InfoView` / `Walkthrough` UI), 60-second Launchpad + 5 curated templates, Workspace Profiles (`Core Structural` default), OPFS/IndexedDB crash-safe Vault + direct disk save, WebGPU Readiness Diagnostic + `DeviceLost` auto-recovery + GPU quality tiers, Custom Engineering Title-Block Profile, and interactive A3 Sheet Previewer + clean CSV BBS/BOQ exports.
- **`v1.0.4` (Architecture Slimming & Auditable Engineering Core)**: Retire duplicated legacy non-spatial views, enable `wasm-opt` (`<= 20 MiB` raw WASM gate), split top 5 monolith files (`app.rs`, `commands.rs`, `mesh_builders.rs`, `bim.rs`, `universal_canvas/mod.rs`), externalize `index.html` JS bridges, editable structural modeling controls (loads/diaphragms/releases/cracked modifiers), and Step-by-Step Calculation Trace Inspector.
- **`v1.0.5` (High-Order Mechanics & 30-Case Open V&V)**: 2D Shell/Plate FEM coupled into CSR Sparse + WGSL `@compute`, 3D Fiber-Section (`P–M–M`) nonlinear + Newmark-β + 11-pair ground-motion suite + Closed-Loop Auto-Redesign, expanded 30-case Open V&V Trust Lab (`< 0.5%` analytical / `< 2.0%` OpenSeesPy CI gates) + `docs/VV_REPORT.md`.
- **`v1.0.6` (Trustworthy AI, P2P Multiplayer & Public Contract Freeze)**: 3-tier resilient AI + Plan-Diff-Confirm guardrail + Adversarial Peer-Reviewer Mode, Component-Level CRDT over IFCX ECS + E2E-encrypted WebRTC P2P Live Rooms, Visual 3-Way IFCX Merge Inspector, and frozen public contracts (`IFCX` namespaces, `EIGEN-IFCX-COLLAB-1.0`, Tool Registry, sheets `S-000`–`S-205`).

---

## 5. `v1.1.0` — Visual Scripting, Plugin SDK, Multi-Material & Field WebXR AR
- **`1–3/10`**: **`EigenGraph Flow`** deterministic DAG parametric node-graph + structural generator nodes (`diagrid`, `space truss`, `shell roof`) exposed as `EigenThink` tools.
- **`4–5/10`**: Sandboxed **WASM Plugin SDK** enabling user-authored local code checks, formulas & custom sheets without recompiling EigenGraph.
- **`6–7/10`**: New structural domains: **Mass Timber / CLT & Glulam**, **Confined Masonry (SNI)**, and parametric **PC-I / Box Girder Bridges** coupled to `IfcBridge`.
- **`8–9/10`**: Mobile **Field WebXR AR Overlay** aligning 3D rebar cages & MEP conduits onto formwork with direct link to `field_fabrication.rs` ITP/NCR capture.
- **`10/10`**: Milestone release **`v1.1.0`**, deploy & cleanup.

---

## Execution Strategy
- Execute strictly **one sequential update at a time** (`1/10`, `2/10`, `3/10`, …, `10/10`), each with full targeted verification and its own local commit (push/deploy at `10/10` per `AGENTS.md`).
- Target success criteria: **>10×–100×** stiffness memory reduction via CSR, **5×–50×** WebGPU compute speedup, **6** zero-raster DED sheets (`S-200`–`S-205`), and **100%** pass rate on the SHA-256 signed V&V Certificate (`S-099`).
