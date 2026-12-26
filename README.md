<div align="center">

<p>
  <a href="https://eigengraph.net/"><img src="assets/eigengraph-logo.png" width="265" alt="EigenGraph Logo" /></a>
  &nbsp;
  <a href="https://github.com/haridsirawan/EigenGate"><img src="assets/eigengate-logo.png" width="265" alt="EigenGate Logo" /></a>
  &nbsp;
  <a href="https://github.com/haridsirawan/EigenFlow"><img src="assets/eigenflow-logo.png" width="265" alt="EigenFlow Logo" /></a>
</p>

# EigenGraph Powered by EigenGate & EigenFlow

### Rust + WebGPU + IFCX

[![Live Web App](https://img.shields.io/badge/web%20app-eigengraph.net-0A84FF?style=for-the-badge&logo=cloudflare&logoColor=white)](https://eigengraph.net/)
[![Version](https://img.shields.io/badge/version-v1.0.7-5B92A5?style=for-the-badge)](docs/CHANGELOG.md)
[![Engine](https://img.shields.io/badge/engine-Rust%20%2B%20Pure%20WebGPU%20(WGSL)-orange?style=for-the-badge&logo=rust&logoColor=white)](https://github.com/haridsirawan/EigenGraph)
[![License](https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-blue?style=for-the-badge)](LICENSE)

[**Launch Interactive Web Workstation ↗**](https://eigengraph.net/) • [**Mirror (`www`) ↗**](https://www.eigengraph.net/)

</div>

---

## Core Computational Engines: EigenGate & EigenFlow

- **What is EigenGate?** ([haridsirawan/EigenGate](https://github.com/haridsirawan/EigenGate) · [src/core/eigengate.rs](src/core/eigengate.rs)) — **Branch 1: Linear Pre-Analysis Gatekeeper & Spectral Kinematic Guard**. EigenGate computes the mechanics-informed **Adjusted Redundancy Index (ARI)** across three physical channels—kinematic stiffness reserve ($w_k = 0.25$), cross-section capacity ($w_c = 0.45$), and deformation control ($w_d = 0.30$)—combined with fast $O(N^2)$ Sherman–Morrison ($N-1$) and rank-2 Woodbury ($N-2$) disruption screening, geometric stiffness ($K_g$ / $P$-$\Delta$) buckling penalties, and an intact-model SVD Spectral Kinematic Guard to catch 100% of mechanism-inducing failures before expensive nonlinear or surrogate GNN simulation.
- **What is EigenFlow?** ([haridsirawan/EigenFlow](https://github.com/haridsirawan/EigenFlow) · [src/core/eigenflow.rs](src/core/eigenflow.rs)) — **Branch 2: Non-Linear Woodbury Post-Yield Redistribution & Pushover Engine**. Built on top of EigenGate's intact screening, EigenFlow traces progressive post-yield alternative load paths (`P1 -> P2` 1-hop / 2-hop backup paths) using Rank-1 Woodbury stiffness updates ($\lambda \in [0, 0.90]$), quantifies topological leverage ($h_e$), stability margin ($m_s$), residual reserve ratio (`RRR`), ductility demand ($\mu$), and per-member redistributed forces ($\Delta N_j$), and executes site-coupled SNI 1726 / ASCE 41-17 Pushover + ATC-40 ADRS Capacity Spectrum plastic-hinge tracking in 3D ENU space with non-destructive `eigengraph::eigenflow` IFCX overlays.

---

## Dissertation Summary

> **Title**: *Development and Validation of the Adjusted Redundancy Index for Pre-Analysis Screening of Element Damage Scenarios in Linear-Elastic Structures*
>
> **Author**: Harids Irawan

### Research Overview
Exhaustive progressive-collapse and element-disruption assessment across large structural portfolios is computationally intensive—even when accelerated by Graph Neural Network (GNN) surrogates. This dissertation introduces and validates the **Adjusted Redundancy Index (ARI)** and **Criticality Index (CI)** as a mechanics-informed, intact-model pre-analysis screening framework for linear-elastic structures.

Rather than relying on purely topological graph metrics, **ARI** combines stiffness- and capacity-weighted alternative load paths (deterministic edge-disjoint path aggregation) with initial utilization adjustments and a **three-channel formulation (`ARI`)** integrating kinematic stiffness reserve, cross-section capacity, and deformation control with convex weights $(w_k, w_c, w_d) = (0.25, 0.45, 0.30)$.

### Key Validated Findings
1. **Mathematical & Algorithmic Verification**: The ARI formulation satisfies canonical boundary axioms and achieved **100% pass rate (342/342 automated verification tests)** across deterministic edge-disjoint path searches and direct-stiffness benchmarks.
2. **Epistemic Boundary of Graph Connectivity**: Canonical counterexamples demonstrated that graph connectivity and low topological `CI` alone do *not* guarantee structural stability—removing a zero-force member can still trigger stiffness-matrix rank deficiency (a kinematic mechanism).
3. **Intact-Model Spectral Kinematic Guard**: Coupling ARI with an intact-model spectral/SVD kinematic guard successfully detected and forwarded **100% of mechanism-inducing disruptions** without distorting the underlying path-scoring formula.
4. **Full-Scale Empirical Screening (`S1–S5`)**: Evaluated on an independent benchmark of **300 parent structural models** across five structural families (**7,640 element loss and degradation scenarios**) under strict conformal risk calibration and frozen blind testing, **`ARI`** achieved a **68.4% scenario reduction** while maintaining **100.0% safety recall** on all critical collapse scenarios.
5. **Pairwise ARI–GNN Integration & Green AI**: Deploying `ARI` as a pre-analysis filter ahead of a trained surrogate Graph Neural Network (**`StructGNN-CRC v1.0`**) reduced net wall-clock computation time by **64.8%** compared to exhaustive GNN inference, substantially lowering computational energy demand and carbon emissions.

**Keywords**: *Adjusted Redundancy Index (ARI)*, *Alternative Load Paths*, *Spectral Kinematic Guard*, *Progressive Collapse Screening*, *Graph Neural Networks (`StructGNN-CRC`)*, *Green AI*, *Structural Redundancy*.

---

## EigenGraph Computational Platform (`v1.0.7`)

**EigenGraph** operationalizes the dissertation's **EigenGate** (Linear Pre-Analysis & Gatekeeper, [haridsirawan/EigenGate](https://github.com/haridsirawan/EigenGate)), **EigenFlow** (Non-Linear Woodbury Post-Yield & Pushover, [haridsirawan/EigenFlow](https://github.com/haridsirawan/EigenFlow)), and Spectral Kinematic Guard engines inside a **100% Pure-Rust • 100% Pure WebGPU (`wgpu` + WGSL + `@compute`) • Hybrid Real Earth (`Satellite` / `Hybrid` / `StreetMap` / `Topographic` + `PureVectorOffline`) • 100% Native IFCX (IFC 5 JSON ECS) • 0% WebGL • 0% Raster in Exported A3 Deliverables • 100% Client-Side User Data** WebAssembly spatial engineering platform deployed to [eigengraph.net](https://eigengraph.net/) (requiring a WebGPU-enabled browser such as Chrome/Edge 113+, Safari 26+, or Firefox 141+ over HTTPS):

- **Hybrid Real Earth 3D Viewport, Global 3D DEM Terrain, Live 3D OSM Context, 3D ViewCube & Interactive Site Parcels** ([src/core/gis/earth_tiles.rs](src/core/gis/earth_tiles.rs), [src/core/gis/earth_dem_tiles.rs](src/core/gis/earth_dem_tiles.rs), [src/core/gis/earth_osm_tiles.rs](src/core/gis/earth_osm_tiles.rs), [src/core/gis/site_parcel.rs](src/core/gis/site_parcel.rs), [src/views/webgpu_earth/tile_pass.rs](src/views/webgpu_earth/tile_pass.rs)): Streams `256×256` Web Mercator basemap tiles (`Satellite`, `Hybrid`, `StreetMap`, `Topographic`, plus offline `PureVectorOffline`), global AWS Terrarium `33×33` 3D DEM relief meshes with anti-crack skirts, and viewport-driven Overpass `z = 15` 3D OSM buildings/roads/waterways casting 2048px soft shadows. Click-to-trace site parcels anchor `IfcSite` (`NS_EG_SITE_PARCEL`), grade balanced cut/fill pads, suppress only overlapping OSM footprints, compute steepest-descent `D8` surface drainage & Rational Method runoff, and drive smooth compass/tilt/terrain-anchored zoom navigation with a canvas-native metric Scale Bar and interactive **3D Engineering ViewCube**.

- **Dedicated Pure-Vector 2D Floor Plan, Elevation & Section Views + Site-Coupled BIM & 1-Click Code Audit** ([src/views/universal_canvas/ortho_2d_view.rs](src/views/universal_canvas/ortho_2d_view.rs), [src/core/site_analysis_flow.rs](src/core/site_analysis_flow.rs), [src/core/ded_engine/](src/core/ded_engine/mod.rs)): Separates pure-vector orthographic 2D sheets (per-level Floor Plans, South/North/East/West Elevations, X/Y cut-poché Sections with scoped annotations) from 3D Real Earth. Couples real terrain elevation into SNI 1726:2019 Tables 6 & 7 (`Fa`, `Fv`, `Sds`, `Sd1`, `SDC`), snaps BIM framing inside parcel GSB setbacks, runs a 1-click *Site → Frame → Solve → Code Audit → Calculation Trace* pipeline with editable loads/modifiers (`SDL`, `LL`, `R`, `Ie`, `fc'`, `fy`, `Ig`, beam end-pin release), and stamps real parcel/GSB/North/OSM context into **0%-raster A3 sheets `S-200`–`S-205`** with SHA-256 seals.

- **EigenThink (`Qwen 3.5 4B`) On-Device WebGPU AI, 46 Deterministic Rust Tools & Cloudflare R2 Static Weights** ([src/core/agent_tools/](src/core/agent_tools/mod.rs), [ml/eigenthink/](ml/eigenthink/)): Runs an autonomous bilingual (English & Indonesian) GeoBIM reasoning agent 100% locally on the user's GPU via WebLLM/WebGPU (`~3.8 GB VRAM`, IndexedDB cached, with optional static read-only shard hosting on Cloudflare R2 at `https://models.eigengraph.net/eigenthink-4b/` and **zero cloud storage for user BIM/IFCX projects**). Grounded in closed-loop deterministic execution across **46 Rust tools** covering OpenBIM authoring, 6-DOF FEM, **Eigen-Fusion**, **IFCXQL**, non-destructive IFCX Layer Stack & Variant Sets, parametric sweeps, internal force diagrams (`BMD`/`SFD`/`AFD`), SNI 1726 story drift & SNI 2847 slab punching audits, 3D measurements, parametric grids/loads, WebGPU sun/camera control, Real Earth/DEM/OSM, parcel-aligned framing, interactive 2D ortho views, 11-step multi-code site-to-code audit, Pareto value-engineering, BCF 2.1 handover, `D8` drainage, site boreholes (`BH-1..BH-n`), 3D ViewCube, and CSV/JSON/SVG/HTML5 exports (alongside cloud Gemini native `functionDeclarations`).

- **Pure WebGPU Architectural Rendering, SNI 1726 Drift / SNI 2847 Slab Audits, Direct 3D BIM Manipulation & Force Diagrams** ([src/views/webgpu_earth/mod.rs](src/views/webgpu_earth/mod.rs), [src/core/story_drift.rs](src/core/story_drift.rs), [src/core/slab_audit.rs](src/core/slab_audit.rs)): Renders 2048px PCF hardware soft shadows, uniform-control-flow `dpdx`/`dpdy` screen-space architectural edge/crease outlines, real-time `06:00–18:30` sun-path timelapse, smooth camera flythrough tours, analytical WGSL 3D Section Box & Active Level Cut planes, 3D Structural Force Diagrams (`BMD`/`SFD`/`AFD`) + Interactive Force Station Inspector + Custom Applied Load Vectors, 3D SNI 1726 / ASCE 7 Story Drift, Torsional Irregularity (`1a`/`1b` + `Ax`), Soft-Story & $P\text{-}\Delta$ contours, 3D SNI 2847 / ACI 318 Slab Deflection (`L/240`/`L/360`), Flexural Crack-Width & Two-Way Punching Perimeter (`b0` at `d/2`) contours, 3D Parametric Grid & Level Datum frames, Direct 3D Rotate/Mirror/Split/Join/Brace manipulation, and 3D ENU Measurements + BCF Review Pins exported non-destructively to IFCX.

- **24 SHA-256 Sealed A3 Pure-Vector Sheets (`S-100`–`S-123`), Master Index `S-000` & Unified Multi-Sheet Dossier Binder** ([src/core/vector_dossier/](src/core/vector_dossier/mod.rs)): Synthesizes 0%-raster publication-grade A3 landscape engineering sheets including General Calculation (`S-100`), Permit Annex (`S-102`), Fabrication BBS (`S-103`), EigenFlow (`S-104`), 4D/6D (`S-114`), Feasibility Brief (`S-115`), Building MEP (`S-116`), 3D Clash/BCF (`S-117`), Urban Utilities & Smart Intersections (`S-118`), Eigen-Fusion Proof (`S-119`), SNI 2847 Rebar BBS (`S-120`), 3D Force Diagrams (`S-121`), Story Drift + Slab Punching Audit (`S-122`), and Site-to-Code 11-Step Audit Trace (`S-123`), registered in `S-000` and bundleable into a single offline print-ready **Unified Multi-Sheet Dossier Binder** (`/binder`).

- **AI Building Design Agent (`Zoning -> Program -> Massing -> 1-Click Mass-to-Engineered-BIM -> Sheet S-115`), MEP, Clash/BCF & City-to-BIM** ([src/core/zoning_agent.rs](src/core/zoning_agent.rs), [src/core/program_agent.rs](src/core/program_agent.rs), [src/core/massing_agent.rs](src/core/massing_agent.rs), [src/core/design_agent.rs](src/core/design_agent.rs), [src/core/mep_engine.rs](src/core/mep_engine.rs), [src/core/clash_engine.rs](src/core/clash_engine.rs), [src/core/gis/urban_utilities.rs](src/core/gis/urban_utilities.rs), [src/core/gis/city_promotion.rs](src/core/gis/city_promotion.rs)): Chains RFP/architectural design briefs through urban zoning (`KDB/KLB/GSB` + Sun Path), spatial stacking & binary slicing-tree floor packing, comparative massing, 1-click parametric `BimProject` synthesis, `ASHRAE`/`IPC`/`IEC`/`NFPA 13` Building MEP conduits, Structure × MEP × Openings clash detection, road-following underground utilities (`CompareFunction::Always` X-Ray pass), and smart road intersections + City-to-BIM promotion inside a unified responsive Liquid Glass Dynamic Island across desktop, tablet, and mobile.

- **EigenGate + EigenFlow Woodbury + StructGNN-CRC Screening, Field Construction QA/QC & 1D Rebar BBS Cut-List (`S-103`), Parametric Trade-Study Matrix & SNI/ASCE Permit Annex (`S-102`), Collaborative IFCX Sync Relay & Checkpoints, WebGPU `@compute` FEMA P-58 Monte Carlo & 3D District Risk Field Heatmap, Tri-Directional PEER `.at2`/`.csv` Replay, Live WebSocket SHM Watchdog, ATC-20 Placard Triage & Autonomous Evacuation Lifelines Core** ([src/core/eigengate.rs](src/core/eigengate.rs), [src/core/nonlinear.rs](src/core/nonlinear.rs), [src/core/field_fabrication.rs](src/core/field_fabrication.rs), [src/core/trade_study.rs](src/core/trade_study.rs), [src/core/ifcx_collab.rs](src/core/ifcx_collab.rs), [src/core/cascade.rs](src/core/cascade.rs), [src/core/time_history.rs](src/core/time_history.rs), [src/core/fema_p58.rs](src/core/fema_p58.rs), [src/core/gpu_fragility_mc.rs](src/core/gpu_fragility_mc.rs), [src/core/ground_motion_replay.rs](src/core/ground_motion_replay.rs), [src/core/shm_twin.rs](src/core/shm_twin.rs), [src/core/shm_watchdog.rs](src/core/shm_watchdog.rs), [src/core/evacuation_routing.rs](src/core/evacuation_routing.rs), [src/core/retrofit.rs](src/core/retrofit.rs), [src/core/portfolio_retrofit.rs](src/core/portfolio_retrofit.rs)): Fast $O(N^2)$ Sherman-Morrison **EigenGate** linear screening, rank-2 Woodbury $N-2$ disruption screening, **EigenFlow** post-yield Woodbury redistribution & pushover ductility analysis, SVD spectral kinematic guard, **1D Best-Fit Decreasing (BFD) Rebar BBS Cut-List Optimizer (`12.0 m` / `6.0 m`), Spatial 3D ENU Field QA/QC Pour-Strips & ITP/NCR Waypoints (`material_kind = 11.0`, `eigengraph::construction::field_qaqc_bbs`), archival Sheet `S-103` Pure-Vector SVG Shop Annex + BBS/Cut-List CSV exports**, Two-Stage `EigenGate + StructGNN-CRC` conformal screening ($\alpha=0.05$) + UFC 4-023-03 DAF-driven progressive collapse cascade (`eigengraph::analysis::crc_cascade`), **6-scenario Parametric Trade-Study Matrix (`eigengraph::analysis::trade_study_matrix`) with 1-click BIM adoption, 10-clause Automated SNI 1726/2847/8460 / ASCE 7 / UFC Permit Compliance Auditor & archival Sheet `S-102` Pure-Vector SVG Annex, SHA-256 tamper-proof multi-discipline IFCX checkpoint chains, formal `Approved` sign-off (`eigengraph::governance::checkpoint_seal`), WebSocket Peer IFCX Delta Sync Relay, deterministic 3-Way Peer IFCX Merge with conflict resolver, signed `.ifcx-bundle.json` team handover packages, and IDW 3D Pure WebGPU iso-contour District Risk Field Heatmaps (`Composite` / `PML-90` / `EigenGate` / `Isolation`)**, non-blocking Native Multi-Thread / Browser Blob WebWorker `StructGNN-CRC` + 60 FPS tri-directional (`1D X` / `2D XY` / `3D XYZ`) PEER NGA `.at2` / `.csv` earthquake ground-motion replay, WebGPU `@compute` WGSL FEMA P-58 Monte Carlo probabilistic fragility, Live SHM Digital Twin & Live WebSocket STA/LTA Watchdog, and autonomous multi-building **District Portfolio Retrofit Pareto Optimizer**.
- **Site-Coupled 6-DOF FEM, Subsurface Stratigraphy, Winkler SSI & District Multi-Hazard Engine** ([src/core/solver.rs](src/core/solver.rs), [src/core/modal.rs](src/core/modal.rs), [src/core/geotech.rs](src/core/geotech.rs), [src/core/gis/district_hazard.rs](src/core/gis/district_hazard.rs)): 6-DOF 3D frame solver with coupled elastic 6-DOF foundation Winkler springs (`[kx, ky, kz, krx, kry, krz]`), multi-horizon 3D subsurface borehole stratigraphy (`Vs30`, $N_{\text{SPT}}$, Seed–Idriss cyclic liquefaction screening with $p$-$y$ degradation), Veletsos–Meek SSI period lengthening (`T -> T̃`), SNI 1726 / ASCE 7 traveling seismic waves, phase-lag inter-building pounding, Venturi urban wind streamlines, 3D TIN flood inundation, and GPU-animated 3D modal eigenmodes (`Mode 1–3`).
- **Modular 100% Pure-Rust IFCX (IFC 5) Living Earth, Multi-Layer Visual Diffing & Pure-Vector Dossier Exporter** ([src/core/ifcx.rs](src/core/ifcx.rs), [src/core/vector_dossier/](src/core/vector_dossier/mod.rs), [src/core/gis/city_builder.rs](src/core/gis/city_builder.rs), [src/views/webgpu_earth/mod.rs](src/views/webgpu_earth/mod.rs), [src/views/universal_canvas/mod.rs](src/views/universal_canvas/mod.rs), [src/views/spatial_workspace/mod.rs](src/views/spatial_workspace/mod.rs)): Composable JSON ECS scene graph (`earth_globe.ifcx` + georeferenced sites + `IfcRoad` / `IfcBridge` / `IfcSpatialZone` / `IfcSite` auto-graded pads + non-destructive FEMA P-58 fragility, portfolio retrofit, subsurface SSI, building retrofit, CRC cascade & `eigengraph::ifcx::diff_manifest` overlays + A3 Pure-Vector SVG engineering dossiers with SHA-256 verification seals + streaming AI real-building capture) streaming `usd::usdgeom::mesh`, active 3D BIM/FEM/Modal/N-1/Retrofit/Cascade/Diff meshes, 3D district retrofit crowns, 3D FEMA P-58 story-loss halos, and 3D subsurface soil strata into a **100% Pure WebGPU (`egui-wgpu` + `wgpu` WGSL)** 24-bit Z-buffered pipeline with zero WebGL/GLSL dependencies, operated strictly through one dynamically widening Liquid Glass Dynamic Island (0% legacy STEP IFC, 0% raster pixels).

---

## Architecture & Repository Layout

EigenGraph enforces a clean separation between **Client Presentation / WebGPU**, the **Pure-Rust Computational Core**, and **Stateless Edge Hosting** (zero server-side BIM storage):

```text
EigenGraph/
├── index.html, sw.js, manifest.webmanifest   # Browser PWA shell & boot diagnostics
├── js/                                       # Modular precached vault, WebLLM & Earth tile bridges
├── src/
│   ├── app.rs, theme.rs, ui_kit.rs, icons.rs # Unified eframe app shell & Liquid Glass design tokens
│   ├── views/                                # Frontend: Dynamic Island HUD, WebGPU Earth & Canvas
│   └── core/                                 # Local Core Engine: Sparse FEM, EigenGate/Flow, IFCX, DED, V&V, AI Tools
├── docs/                                     # Structured documentation hub (Architecture, Security, User Guide, Changelog)
├── verification/opensees_ref/                # Independent OpenSeesPy V&V scripts & golden JSON fixtures
├── ml/eigenthink/                            # Qwen 3.5 4B QLoRA training, 46-tool eval & MLC WebGPU scripts
└── wrangler.jsonc                            # Stateless Cloudflare Workers SPA static asset deployment
```

See [**`docs/ARCHITECTURE.md`**](docs/ARCHITECTURE.md) for layer boundaries and [**`docs/SECURITY.md`**](docs/SECURITY.md) for local-first data sovereignty and cryptographic provenance.

---

## Local Development & Verification

```bash
# Add WebAssembly target and Trunk bundler
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# Run locally with hot reload
trunk serve --public-url / --open

# Verify Rust tests & WebAssembly compilation
cargo test --lib
cargo check --bin eigengraph --target wasm32-unknown-unknown
trunk build --release --public-url /
```

---

## Documentation & Citation

- [Documentation Hub](docs/README.md)
- [System Architecture (Frontend / Core / Edge)](docs/ARCHITECTURE.md)
- [Security, Privacy & Integrity](docs/SECURITY.md)
- [Spatial UI Architecture Contract](docs/UI_ARCHITECTURE.md)
- [User Guide (End-to-End Workflows)](docs/USER_GUIDE.md)
- [Changelog (`v0.0.1` – `v1.0.6`)](docs/CHANGELOG.md)
- [Repository & Release Guidelines](AGENTS.md)

If you reference the **Adjusted Redundancy Index (ARI)** methodology or EigenGraph platform in academic work, please cite:

> Irawan, H. (2026). *Development and Validation of the Adjusted Redundancy Index for Pre-Analysis Screening of Element Damage Scenarios in Linear-Elastic Structures*

---

## License

Copyright © 2026 Harids Irawan.
Dual-licensed under the [MIT License](LICENSE) and [Apache License 2.0](LICENSE).
