# Fluid BIM Engineering Roadmap (`v1.0.0` – `v1.0.2`)

> **Status**: Approved Active Roadmap (Option A — Fluid BIM First prior to Public Contract Freeze)  
> **Baseline**: `v0.9.9` (`5bc070c`) — Sparse FEM & WebGPU `@compute`, Auto DED 2D (`S-200`–`S-205`), and Open V&V Trust Lab (`S-099`) complete.  
> **Architectural DNA**: 100% Pure-Rust • 100% Pure WebGPU (`wgpu` + WGSL) • 100% Native IFCX (IFC 5 JSON ECS) • 0% Raster • Zero Permanent Sidebars.

---

## Vision: Fluid Authoring Ergonomics, Structural Engineering Truth

EigenGraph combines the **fluid, direct-manipulation authoring feel** pioneered by modern spatial simulation tools (such as *Cities: Skylines 2*) with **rigorous, code-compliant structural and civil BIM engineering**.

- **Adopted Ergonomics**: Unified curved/spline/chain/bay authoring, magnetic multi-snap with compact cursor HUD readouts, live translucent ghost previews, elastic corner/node dragging, elevation stepping (`PageUp`/`PageDown`), one-click upgrade/replace brushes, dependency-aware bulldoze safety previews, real-time reactive engineering *Info Views*, and spring-damped navigation with eye-level walkthrough.
- **Rejected Game Shortcuts**: No fictitious currencies, happiness scores, unlock trees, or raster shortcuts. Every fluid stroke compiles deterministically into valid **IFCX (IFC 5 JSON ECS)**, transactional **`BimCommand` / `BimDelta`** history, CSR sparse **6-DOF FEM**, **SNI 1726 / SNI 2847** code checks, **DED `S-200`–`S-205`** vector sheets, and the **Open V&V Trust Lab (`S-099`)**.

---

## Sequenced 30-Update Delivery Plan (10 Updates per Patch Release)

### Stage 1 — `v1.0.0`: Curve & Topological BIM Kernel + Delta Undo
| Update | Scope | Status |
|---|---|---|
| `1/10` | Publish `docs/FLUID_BIM_ROADMAP.md`, align `docs/ROADMAP_V1.md`, and add `src/core/bim_topology.rs` (`AlignmentCurve`, `BimTopologyGraph`, junction welding, L/T classification, elastic drag preview/commit, Smart Bulldoze dependency lookup, IFCX curve attr round-trip). | **Done (`01fdf1c`)** |
| `2/10` | Optional `alignment: Option<AlignmentCurve>` support on `BimWall` and `BimRun` with backward-compatible `.eigen.json` / IFCX serialization and adaptive chord tessellation for 3D meshing. | **Done (`3b57ade`)** |
| `3/10` | Curved edge support on `BimSlab` footprints and shaft openings (`boundary_curves`) with ear-clipping safe tessellation and net area parity. | **Done (`v1.0.0`)** |
| `4/10` | Auto L-corner mitring, T-junction wall/beam auto-splitting, and wall location-line justification (`Center`, `ExteriorFace`, `InteriorFace`) inside `bim_topology.rs`. | **Done (`v1.0.0`)** |
| `5/10` | Analytical FEM chord discretization pipeline coupling curved `BimWall`/`BimRun` elements directly into `FemSolver::solve_sparse` with equilibrium verification. | **Done (`v1.0.0`)** |
| `6/10` | Lightweight `BimDelta` patch-based undo/redo history replacing unconditional full `BimProject::clone()` snapshots on continuous drags and brush strokes. | **Done (`10bbf39`)** |
| `7/10` | Pure-vector DED 2D projection (`ded_engine/`) compatibility for curved walls, curved beams, and arc/Bézier dimensioning. | **Done (`v1.0.0`)** |
| `8/10` | `EigenThink` / `agent_tools` schema hooks for authoring curved walls/beams and querying topology junctions / load-path dependencies. | **Done (`v1.0.0`)** |
| `9/10` | End-to-end migration, IFCX 3-way merge compatibility, and 15–30 story topology rebuild performance benchmarks. | **Done (`v1.0.0`)** |
| `10/10` | Bump **`v1.0.0`**, full native + `wasm32` verification, Cloudflare Workers deploy & cleanup. | **Done (`v1.0.0`)** |

### Stage 2 — `v1.0.1`: Direct-Manipulation Toolset, Ghost Preview & Smart Tools *(Complete — `v1.0.1`)*
- **`1–2/10`**: Unified 6 authoring modes (`Straight`, `SimpleCurve`, `ComplexBezier`, `ContinuousChain`, `GridBayFill`, `UpgradeReplace`) inside `src/core/fluid_authoring.rs` — **Done**.
- **`3–4/10`**: Translucent convex quad-strip **Ghost Preview** overlay with valid/warning/clash/bulldoze tints & live IDR/kgCO₂e delta — **Done**.
- **`5–6/10`**: **Floating Cursor HUD Pill** (`L`, `θ`, `R`, `Z`, snap glyphs `SE/SM/SC/SG/⊥/∠` + `Alt` bypass) + `PageUp`/`PageDown` elevation stepping & `Tab` wall-justify cycle — **Done**.
- **`7–8/10`**: `generate_grid_bay_fill` rectangular auto-bay generator & `ElevationStepper` auto-pier hinting — **Done**.
- **`9/10`**: `apply_upgrade_brush_to_element` (stiffness/cost/carbon deltas) & **Smart Bulldoze** load-path safety banner — **Done**.
- **`10/10`**: Bump **`v1.0.1`**, full verification, deploy & cleanup — **Done**.

### Stage 3 — `v1.0.2`: Live Reactive Info Views, Auto-Frame & Camera Feel *(Complete — `v1.0.2`)*
- **`1–2/10`**: `DirtyRegionTracker` incremental rebuild tracking during continuous drag — **Done**.
- **`3–4/10`**: 6 live O(N) reactive **Info Views** (`DCR Heatmap`, `Load Path`, `Stability h_e`, `SNI Status`, `Cost/Carbon`, `Clash X-Ray`) painted inside the viewport with telemetry badge — **Done**.
- **`5–6/10`**: **Polygon → Auto-Frame Generator** (RC Moment Frame, Shear Wall Core, Steel Portal, Mass Timber CLT) + Blondel **adaptive stairs** (`compute_adaptive_stair`) — **Done**.
- **`7–8/10`**: **Spring-damped Camera** (`SpringCameraState`) & **Eye-Level Walkthrough Mode (`WASD`)** — **Done**.
- **`9/10`**: Full unit test coverage + `wasm32` compatibility verification — **Done**.
- **`10/10`**: Bump **`v1.0.2`**, full verification, deploy & cleanup — **Done**.

---

## Downstream Alignment
Following `v1.0.2`, EigenGraph proceeds sequentially into **`v1.0.3`** (UX Excellence, FTUE, Crash-Safe OPFS/IDB Vault & WebGPU Resilience) and **`v1.0.4`–`v1.1.0`** (Architecture Slimming, Calculation Trace, 2D Shell & 3D Fiber-Section Nonlinear Dynamics, 30-Case Open V&V, CRDT + WebRTC P2P Multiplayer, Adversarial Peer-Reviewer, `EigenGraph Flow` visual scripting, WASM Plugin SDK, CLT/Masonry/Bridges, and Field WebXR AR) with a locked, curve-capable **IFCX (IFC 5)** contract.
