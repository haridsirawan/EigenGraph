# EigenGraph IFCX Earth — 100% Pure-Rust • 100% Vector • 100% IFCX (IFC 5) Living Earth Structural Simulator

> **Status**: Complete Roadmap Implemented — **`v0.6.4` – `v1.0.3` Delivered**  
> **Core Architectural Mandate**: **100% Pure Rust • 100% Vector • 100% Pure WebGPU (`wgpu` + WGSL) • 100% IFCX (buildingSMART IFC 5 JSON ECS) • 0% Legacy STEP IFC (`IFC2x3`/`IFC4`/`IFC4.3`) • 0% WebGL • 0% External Raster**  
> **Current Platform**: EigenGraph `v1.0.3` (*Cities: Skylines II × IFCX* Living Earth World-Building with **UX Excellence, FTUE Launchpad, Dirty-Region GPU Cache, OPFS/IDB Crash-Safe Vault, WebGPU `DeviceLost` Recovery, Custom Firm Title Block & A3 Previewer (`v1.0.3`)** + **Complete Fluid BIM Trilogy (`v1.0.0`–`v1.0.2`)** + Auto DED 2D [`S-200`–`S-205`] + Open V&V Trust Lab [`S-099`] + High-Scale CSR Sparse FEM & WebGPU `@compute` + `EigenThink 4B` 37-Tool Orchestrator + Master Dossier `S-000` [`S-100`–`S-122`] & CI PWA/WASM Size Gates)  
> **UI Contract Alignment**: Strictly preserves the Single Unified Dynamically Widening Liquid Glass Dynamic Island (zero detached pop-ups) and Edge-to-Edge 3D Earth Viewport defined in [`docs/UI_ARCHITECTURE.md`](UI_ARCHITECTURE.md).

---

## 1. Executive Vision & Core Philosophy

EigenGraph is a **100% self-contained, pure-Rust Vector Earth & OpenBIM IFCX (IFC 5) Structural Simulator** built around one radically simple, modern open standard: **IFCX JSON Entity-Component-System (ECS)**—with **zero legacy STEP `ISO-10303-21` parsers (`IFC2x3`/`IFC4`/`IFC4.3`), zero raster image dependencies, and zero external add-on SDKs**.

Every single entity in the application—from the planetary Earth globe, continents, Indonesian archipelago, mountain ridges, and rivers down to site topography, roads, bridges, multi-story buildings, 6-DOF Finite Element Models, dynamic modal eigenmodes, and Adjusted Redundancy Index (ARI) screening—lives as composable vector nodes in one unified **Living Earth `.ifcx` Scene Graph**.

### Why 100% IFCX (Zero Legacy STEP IFC)?
1. **Radical Architectural Simplicity**:
   - Legacy STEP IFC (`IFC2x3`, `IFC4`, `IFC4.3`) carries 30 years of convoluted `#123=IFCRELCONTAINEDINSPATIALSTRUCTURE(...)` pointer webs, incompatible dialect differences, and thousands of lines of brittle parser boilerplate.
   - IFCX (IFC 5) uses clean, human-readable **JSON ECS documents** (`header`, `imports`, `schemas`, `data`) parsed natively by `serde_json` with **zero extra crates**.
2. **Non-Destructive Multi-Layer Composition ("Continue Drawing on Earth")**:
   - Inspired by OpenUSD's composition arcs, `.ifcx` files stack non-destructively:
     `earth_globe.ifcx` (Base Planet) → `ai_city_capture.ifcx` (Real-World Buildings) → `user_design_delta.ifcx` (User Continuation Edits) → `ari_analysis_overlay.ifcx` (6-DOF FEM & ARI Screening).
   - Opening a project feels like **continuing directly on top of an already-living Earth**—users modify, add, or strengthen structural elements without ever mutating or duplicating base layers.
3. **Future-Ready AI Real-World Building Ingestion**:
   - Because IFCX cleanly separates semantic BIM tags (`bsi::ifc::class`), triangulated vector meshes (`usd::usdgeom::mesh`), world coordinates (`eigengraph::geo::wgs84`), and structural properties (`eigengraph::bim::element`), future multimodal AI vision/3D-reconstruction pipelines can scan real buildings and emit lightweight `.ifcx` layers that drop straight onto EigenGraph's Earth Globe and immediately convert into editable 6-DOF BIM/FEM models.
4. **1:1 Direct Mapping to 100% Pure WebGPU (WGSL) Buffers (Zero WebGL & Zero Raster Pixels)**:
   - Every IFCX node's `usd::usdgeom::mesh` (`points`, `faceVertexCounts`, `faceVertexIndices`, `normals`, `displayColor`) streams directly into `egui-wgpu` / `wgpu` vertex and index buffers rendered via pure WGSL compute/vertex/fragment pipelines (Metal/Vulkan/DX12 Native, Browser WebGPU on `wasm32`) with zero GLSL, zero `glow`, and **0% raster pixels** across the entire Rust/WASM codebase.
5. **Minimal Pure-Rust Stack**:
   - The runtime graphics and persistence core depends cleanly on **`egui` + `eframe` (`wgpu_no_default_features`) + `egui-wgpu` + `wgpu`** and **`serde` + `serde_json`** (plus standard `wasm-bindgen`/`web-sys` on `wasm32`), delivering instant offline load and zero WebGL/GLSL bloat.

---

## 2. Unified Living Earth IFCX Scene Graph

All planetary, urban, architectural, and analytical objects live in a single canonical IFCX path hierarchy:

```text
/earth                                         (IfcProject — Planetary Coordinate Root)
├── /earth/globe                               (IfcSite — Living Vector Earth Base Layer)
│   ├── /earth/globe/ocean                     (IfcGeographicElement + usd::usdgeom::mesh)
│   ├── /earth/globe/landmasses/land_000..     (IfcGeographicElement + usd::usdgeom::mesh)
│   ├── /earth/globe/ridges/ridge_000..        (IfcGeographicElement + usd::usdgeom::mesh)
│   └── /earth/globe/rivers/river_000..        (IfcGeographicElement + usd::usdgeom::mesh)
└── /earth/sites/<site_slug>                   (IfcSite + eigengraph::geo::wgs84 + TIN terrain)
    ├── /earth/sites/<site_slug>/terrain       (IfcGeographicElement + usd::usdgeom::mesh TIN)
    ├── /earth/sites/<site_slug>/roads/...     (IfcRoad + IfcBridge vector corridors)
    └── /earth/sites/<site_slug>/buildings/<id>(IfcBuilding + eigengraph::bim::project)
        ├── .../storeys/L0..Ln                 (IfcBuildingStorey)
        │   ├── .../columns/C1..               (IfcColumn + usd::usdgeom::mesh + bim::element)
        │   ├── .../beams/B1..                 (IfcBeam + usd::usdgeom::mesh + bim::element)
        │   ├── .../walls/W1..                 (IfcWall + usd::usdgeom::mesh + bim::element)
        │   ├── .../slabs/S1..                 (IfcSlab + usd::usdgeom::mesh + bim::element)
        │   └── .../footings/F1..              (IfcFooting + usd::usdgeom::mesh + bim::element)
        └── .../analysis/ari                (eigengraph::ari + eigengraph::fem::6dof)
```

### Standard & EigenGraph IFCX Attribute Namespaces
| Namespace | Purpose | Example Payload |
| :--- | :--- | :--- |
| **`bsi::ifc::class`** | Official buildingSMART IFC 5 semantic class | `{ "code": "IfcColumn", "uri": ".../IfcColumn" }` |
| **`bsi::ifc::prop`** | Standard naming, marks, materials & metadata | `{ "name": "C1", "material": "Concrete fc' 35 MPa" }` |
| **`usd::usdgeom::mesh`** | Pure-vector 3D triangulated geometry (1:1 Pure WebGPU `wgpu` VBO/IBO) | `{ "points": [[x,y,z]], "faceVertexCounts": [3], "faceVertexIndices": [0,1,2], "normals": [...], "displayColor": [r,g,b,a] }` |
| **`usd::xformop::transform`** | Local 3D placement transform | `{ "translation": [x,y,z], "rotationDeg": [0,0,heading] }` |
| **`eigengraph::geo::wgs84`** | Planetary georeferencing & UTM metadata | `{ "lat": -6.9175, "lon": 107.6191, "elevM": 768.0, "headingDeg": 0.0, "address": "Bandung" }` |
| **`eigengraph::earth::globe`** | Planetary vector globe theme & feature classification | `{ "theme": "CoastalBlueprint", "kind": "landmass", "region": "Java" }` |
| **`eigengraph::bim::project`** | Lossless parametric `BimProject` snapshot for instant continuation editing | Full parametric levels, walls, columns, beams, slabs, footings, openings |
| **`eigengraph::ari`** | Non-destructive 6-DOF FEM, Modal, SVD & ARI screening overlay | `{ "ariSystem": 0.87, "maxDcrPct": 64.2, "t1Sec": 0.42, "svdDeficiency": 0 }` |

---

## 3. Codebase Cleanup & Legacy Retirement Ledger

### 3.1 Retired Raster Components (Phase 64 — Complete)
- Deleted `image` crate (`png`, `jpeg` and ~10+ transitive raster crates) from `Cargo.toml`.
- Deleted all external raster basemaps (`EsriWorldImagery`, `OpenStreetMap`, `OpenTopoMap`, `CartoDbDarkMatter`), `WorldTileCache`, AWS Terrarium PNG DEM decoders, and Overpass OSM clients.
- Confirmed **0% raster pixels** across `src/` (`ColorImage`, `load_texture`, `painter.image`, `TextureHandle`, `sampler2D`, `texture2D` = 0 occurrences).

### 3.2 Retired Legacy STEP IFC Components (Phase 66 — Complete)
| Retired Legacy Component | Previous Location | Replacement in 100% IFCX Architecture |
| :--- | :--- | :--- |
| **Legacy STEP Lexer/Parser/Editor (`IFC2x3`/`IFC4`/`IFC4.3`)** | `src/core/ifc.rs` (~5,650 lines deleted!) | `src/core/ifcx.rs` — Pure-Rust IFCX JSON ECS engine (`IfcxDocument`, `IfcxStage`) |
| **Legacy STEP `IfcExporter` / `IfcImporter` / `IfcSamExporter`** | `src/core/interop.rs` | `IfcxDocument::from_structural_model` & `IfcxDocument::to_structural_model` |
| **Legacy STEP `export_ifc4_spatial*`** | `src/core/bim.rs` | `BimProject::export_ifcx_spatial*` delegating to `IfcxDocument::from_bim_project` |
| **Legacy STEP Vault Header Scanner** | `src/core/vault.rs`, `index.html` | O(1) JSON `.ifcx` Vault discovery & `eigengraph::geo::wgs84` extraction |
| **Legacy STEP OpenBIM Studio** | `src/views/industrialized/openbim_studio.rs` | Pure-Rust **OpenBIM IFCX (IFC 5) Studio** (Layer Composer, Node Inspector, Health/Clash/Diff, Undo/Redo) |

### 3.3 Retired Legacy WebGL2 / GLSL Pipeline (Phase 75 — Complete)
- Removed `egui_glow`, `glow`, and all GLSL ES shaders in favor of 100% Pure WebGPU (`wgpu` + WGSL + `@compute`) across both native desktop (`Metal` / `Vulkan` / `DX12`) and `wasm32` (`Browser WebGPU`).

---

## 4. Target End-to-End System Architecture

```mermaid
flowchart TD
    A["earth_globe.ifcx (Pure-Rust Procedural Living Earth Base Layer)"] --> D["IfcxStage Non-Destructive Multi-Layer Composer"]
    B["User Vault & AI Real-Building Captures (.ifcx Layers)"] --> D
    C["Interactive Authoring & Continuation Deltas (BimProject <-> .ifcx)"] --> D

    D --> E["1:1 usd::usdgeom::mesh -> GPU VBO/IBO Uploader (f64 -> f32 RTC)"]
    D --> F["Site-Coupled 6-DOF FEM, Modal, SVD & ARI Engine"]
    F -->|"ari_analysis_overlay.ifcx"| D

    E --> G["Pure WebGPU (egui-wgpu / wgpu WGSL) 3D Viewport (24-Bit Z-Buffer, Procedural Sun/AO/Ocean/Facades, Unified BIM/FEM/Modal/N-1/SHM/Lifelines)"]
    G --> H["egui Overlay Pass (Single Unified Dynamically Widening Liquid Glass Dynamic Island — Zero Detached Pop-Ups)"]
```

---

## 5. Multi-Scale Vector Earth & Four Instant Vector Themes

Because 100% of Earth and buildings live in analytical vector `.ifcx` nodes, crispness stays infinite from orbit (`z0`) to 1 mm structural rebar detailing (`z19`), with four zero-network themes (`VectorEarthTheme`):
1. **`Coastal Blueprint` *(Default)*** — Signature Coastal Marine Teal palette (`#0B1427`, `#2B4963`, `#5B92A5`, `#D0EBE1`).
2. **`City Daylight`** — Crisp daylight city-builder tones with soft directional solar shading and turquoise waters.
3. **`Night Cyber-Twin`** — Deep twilight world with procedural warm lit window bands and luminous structural overlays.
4. **`Topographic Engineering`** — Clean architectural site-plan palette highlighting 6-DOF forces, contours, and `N-1` failure paths.

---

## 6. Phased Implementation Ledger (`v0.6.4 – v1.0.3`)

Strictly aligned with EigenGraph's sequential semantic versioning rule (`AGENTS.md` — advancing one patch digit per phase):

### Phase 64 (`v0.6.4`) — 100% Pure-Rust Vector Earth & 0% Raster Pixels *(Implemented)*
- Deleted `image` crate, external raster basemaps, AWS Terrarium PNG DEMs, and Overpass API.
- Introduced `VectorEarthTheme`, embedded Natural Earth + detailed Indonesian archipelago vector cartography, and minimalist `EigenGraph` splash screen.

### Phase 65 (`v0.6.5`) — Native WebGL2 (`egui_glow`) 3D Vector Earth Renderer *(Implemented)*
- Added `src/views/webgl_earth.rs` with 24-bit hardware Z-buffer, exact `< 0.05 px` `f64 → f32` Floating-Origin RTC projection, procedural ocean shimmer, building-base AO, procedural glass/night-window facade shaders, and Day/Dusk/Night sun presets.

### Phase 66 (`v0.6.6`) — 100% Pure-Rust IFCX (IFC 5) Engine & Living `earth_globe.ifcx` *(Implemented)*
- **Pure-Rust IFCX JSON ECS Core (`src/core/ifcx.rs`)**:
  - Official buildingSMART IFC 5 / IFCX document model (`header`, `imports`, `schemas`, `data` with `bsi::ifc::class`, `usd::usdgeom::mesh`, `usd::xformop::transform`, `eigengraph::geo::wgs84`, `eigengraph::bim`, `eigengraph::ari`).
  - Non-destructive multi-layer composer (`IfcxStage::compose`) allowing seamless stacking of `earth_globe.ifcx` + AI-captured real buildings + user continuation edits + ARI structural analysis overlays.
- **100% IFCX-Driven 3D Earth Globe**:
  - `IfcxStage::build_earth_globe_layer(theme)` constructs the entire 3D Vector Earth (ocean sphere, continents & Indonesian archipelago, mountain ridges, rivers) as genuine IFCX nodes with `usd::usdgeom::mesh`.
  - `src/views/webgl_earth.rs` renders the planetary globe directly from `earth_globe.ifcx` into GPU VBO/IBO buffers.
- **Complete Legacy STEP IFC Retirement**:
  - Deleted `src/core/ifc.rs` (~5,650 lines of legacy `IFC2x3`/`IFC4`/`IFC4.3` STEP code) and retired all `ISO-10303-21` STEP exporters/importers across `bim.rs`, `interop.rs`, `vault.rs`, `app.rs`, `index.html`, `spatial_workspace.rs`, and `industrialized/`.
  - Upgraded Vault discovery, Dynamic Island `Export .ifcx` / `/ifcx`, and OpenBIM IFCX Studio to 100% `.ifcx`.

### Phase 67 (`v0.6.7`) — IFCX City-Builder Authoring, Unified GPU BIM/FEM Fusion & 100% Unified Dynamic Island *(Implemented)*
- **Unified WebGL2 GPU BIM/FEM/Modal/N-1 Pass (`src/views/webgl_earth.rs`, `src/views/universal_canvas.rs`)**:
  - Active 3D BIM structures (`IfcColumn`, `IfcBeam`, `IfcWall`, `IfcSlab`, and subsurface 3D `IfcFooting` pile caps + deep pile shafts), DCR%/ARI/Moment heatmaps, 60 FPS GPU-animated Deformed Shape & Modal Eigenmodes (`Mode 1–3`), and crimson translucent `N-1` disruption ghost render directly inside the shared 24-bit hardware Z-buffered WebGL2 RTC pass.
- **IFCX City-Builder Authoring (`src/core/gis/city_builder.rs`, `src/core/ifcx.rs`)**:
  - Interactive 2-click vector **Road (`IfcRoad`)** and elevated **Bridge (`IfcBridge`)** authoring with sidewalks, lane markings, and structural piers; 1-click **Parcel Zoning (`IfcSpatialZone`)** with optional context towers and deterministic instanced pure-vector 3D greenery; automatic **Road/Parcel Setback Snapping** for BIM placement; and **Auto Cut/Fill Pad Grading (`IfcSite` TIN)** with 5 m batter slopes and earthwork volume calculation—persisted in `.eigen.json` and losslessly composed into `.ifcx` via `IfcxStage::compose_earth_with_site_and_city`.
- **100% Unified Dynamically Widening Dynamic Island (`src/views/spatial_workspace.rs`, `src/app.rs`, `src/views/settings.rs`)**:
  - Moved **every** Spatial Mode pop-up—Settings & About, Smart Element Inspector, Vault Startup Setup, Unified Workspace Import, CAD Shortcuts/Quick-Jump, and all 15 Engineering Module Sheets—natively inside the single morphing Liquid Glass Dynamic Island (`SpatialIslandHost`), smoothly expanding up to `1040 px` on desktop with zero detached `egui::Window` or `egui::Area` pop-ups and exact centered positioning across Desktop, Tablet, and Mobile.
  - Cleaned Settings → About EigenGraph to display concise semantic versioning (`v0.6.7`) without internal phase labels.

### Phase 68 (`v0.6.8`) — District-Scale Multi-Hazard & AI Real-Building-to-IFCX Streaming *(Implemented)*
- **Pure-Rust District Multi-Hazard Engine (`src/core/gis/district_hazard.rs`, `src/views/webgl_earth.rs`)**:
  - Evaluates animated SNI 1726 / ASCE 7 traveling seismic surface wavefields, phase-lag amplified inter-building pounding corridors, urban Venturi wind channeling streamlines with dynamic pressure (`Pa`), and interactive 3D flood / sea-level inundation planes against `IfcSite` TIN triangles, active ground-floor freeboard, neighbor buildings, and IFCX City-Builder roads/zones—emitting non-destructive `eigengraph::hazard::district` IFCX overlay nodes and GPU depth-masked WebGL2 overlays.
- **Streaming AI Real-Building-to-IFCX Frame Inference & Instant 6-DOF ARI Triage (`src/core/ifcx.rs`, `src/views/spatial_workspace.rs`, `src/app.rs`)**:
  - `IfcxDocument::ingest_ai_real_building_with_frame_inference` consumes exterior AI massing `.ifcx` scans (e.g. `sample_ai_massing_tower_capture_ifcx`) or partial frames, synthesizes multi-storey 3D RC columns, beams, slabs, and footings (`infer_structural_frame_for_bim`), executes instant `FemSolver::solve` + `AriEngine::evaluate_redundancy_fast` screening, and outputs composed `.ifcx` models embedded with `eigengraph::ari` telemetry—accessible directly via the Dynamic Island `Multi-Hazard:` bar and `/seismic`, `/wind`, `/flood`, `/hazard`, `/ai-capture` slash commands.

### Phase 69 (`v0.6.9`) — Automated Structural Retrofit & Non-Destructive `.ifcx` Strengthening Engine *(Implemented)*
- **Pure-Rust Multi-Strategy Retrofit Synthesis (`src/core/retrofit.rs`, `src/core/ifcx.rs`)**:
  - Synthesizes code-informed strengthening options (`AutoBalanced`, `BrbBracingOnly`, `RcJacketingOnly`, `ShearWallCore`) targeting low-ARI / high-DCR bottlenecks via RC column/beam jacketing, pad footing enlargement, 3D Buckling-Restrained Brace (`BRB`) bay injection, and RC Structural Shear Wall infill—verified by site-coupled 6-DOF FEM + `ARI` re-analysis with 5D cost (`USD`) & 6D embodied carbon (`kgCO2e`) Pareto scoring.
  - Emits non-destructive `eigengraph::bim::retrofit_delta` `.ifcx` delta layers composable via `IfcxStage::compose_with_retrofit_delta`, with 3D WebGL2 inclined BRB strut rendering (`push_inclined_3d_strut_enu`), interactive Before vs. After comparison, and Dynamic Island `/retrofit`, `/brb`, `/jacket`, `/retrofit-ifcx`, and `/before-after` workflows.

### Phase 70 (`v0.7.0`) — Two-Stage `ARI + StructGNN-CRC` Conformal Screening & Progressive Collapse Cascade *(Implemented)*
- **Dissertation Conformal Screening & Domino Cascade (`src/core/cascade.rs`, `src/core/ifcx.rs`)**:
  - Deploys Stage 1 analytical three-channel `ARI` ($w_k=0.25, w_c=0.45, w_d=0.30$) with SVD spectral kinematic guarding ahead of Stage 2 `StructGNN-CRC` ($\alpha=0.05$) conformal risk bounds and Green AI $\text{CO}_2\text{e}$ compute savings telemetry, coupled to UFC 4-023-03 DAF-driven Alternate Path progressive collapse simulation (`PVI`, `Rsys`, residual ARI).
  - Emits non-destructive `eigengraph::analysis::crc_cascade` `.ifcx` overlays composable via `IfcxStage::compose_with_crc_cascade_overlay`, drives WebGL2 step-by-step crimson-orange domino ghosting with gravity sag (`build_rtc_active_bim_fem_mesh`), and integrates interactive `◀ Step` / `Step ▶` chronology controls and `/cascade`, `/crc`, and `/cascade-ifcx` commands directly inside the Single Unified Dynamic Island.

### Phase 71 (`v0.7.1`) — 3D Subsurface Geotechnical Stratigraphy, Coupled 6-DOF Winkler SSI & Modular View Architecture *(Implemented)*
- **Coupled 6-DOF Winkler SSI & Seed–Idriss Liquefaction Kernel (`src/core/model.rs`, `src/core/solver.rs`, `src/core/modal.rs`, `src/core/geotech.rs`, `src/core/bim.rs`)**:
  - Extends `Node3D` & `FemSolver::solve` with coupled 6-DOF foundation Winkler springs (`[kx, ky, kz, krx, kry, krz]`), Veletsos–Meek SSI period lengthening (`T -> T̃`) inside `ModalEngine`, 4 borehole archetypes (`AlluvialSoftClay`, `CoastalLiquefiableSand`, `StiffVolcanicAlluvium`, `DenseGravelBedrock`), harmonic-mean $V_{s30}$ SNI 1726 / ASCE 7 site classification, and Seed–Idriss cyclic liquefaction screening with $p$-$y$ spring degradation.
- **WebGL2 3D Subsurface X-Ray Cutaway & Non-Destructive `.ifcx` Overlay (`src/core/ifcx.rs`, `src/views/webgl_earth/`, `src/views/universal_canvas/`)**:
  - Dynamically extends `BimFooting` foundation pile shafts (`subsurface_pile_depth_m`) into the governing bearing stratum, renders translucent multi-horizon soil strata + borehole BH-01 casing + procedural GLSL sedimentary bedding (`kind >= 3.5`) + animated phreatic groundwater ripples (`kind >= 4.5`) in hardware-Z WebGL2 (with CPU fallback), composes `eigengraph::geotech::stratigraphy` + `eigengraph::geotech::ssi_springs` non-destructively via `IfcxStage::compose_with_subsurface_ssi_overlay`, and refactors view modules into `src/views/{webgl_earth,universal_canvas,spatial_workspace}/`.

### Phase 72 (`v0.7.2`) — Multi-Layer IFCX Visual Diffing & Pure-Vector Engineering Dossier Exporter *(Implemented)*
- **Multi-Layer IFCX Diff Manifest & 3D Ghost Highlighting (`src/core/ifcx.rs`, `src/views/webgl_earth/`, `src/views/universal_canvas/`)**:
  - Evaluates path-by-path, attribute-level semantic diffs across stacked `.ifcx` stages (`BIM Core`, `Subsurface SSI`, `Retrofit Delta`, `CRC Cascade`, `District Hazard`, `City-Builder`), emits non-destructive `eigengraph::ifcx::diff_manifest` nodes (`IfcxStage::compose_with_diff_manifest`), and renders Added (emerald), Modified (amber), and Deleted node AABB ghost volumes (translucent crimson) directly in WebGL2 Pass 2 and CPU fallback.
- **A3 Pure-Vector Engineering Dossier SVG Exporter (`src/core/vector_dossier.rs`, `src/views/spatial_workspace/`, `src/app.rs`)**:
  - Synthesizes 6-panel A3 landscape (`1600 × 1131`, 0% raster pixels) engineering calculation dossiers uniting structural framing plan, storey elevation + subsurface stratigraphy cut, ARI / LRFD DCR% governing chart, multi-physics scorecard, IFCX diff manifest, and SHA-256 integrity seal, driven via `/snapshot`, `/diff`, `/diff-ifcx`, `/dossier` and the widened Dynamic Island Diff Inspector.

### Phase 73 (`v0.7.3`) — Autonomous Portfolio-Scale `ARI` Retrofit Optimization Across Multi-Building Districts *(Implemented)*
- **District Portfolio Optimizer & `eigengraph::portfolio::retrofit_plan` Overlay (`src/core/portfolio_retrofit.rs`, `src/core/ifcx.rs`)**:
  - Evaluates coupled structural retrofit strategies across multi-building `.ifcx` district inventories (`WorldSpatialIndex`), solving a constrained Cost (`USD`) vs. Embodied Carbon (`kgCO2e`) vs. District `ARI` multi-objective Pareto frontier (`optimize_district_portfolio_retrofit`) and emitting non-destructive `eigengraph::portfolio::retrofit_plan` stages (`IfcxStage::compose_with_portfolio_retrofit_overlay`).
- **3D District Retrofit Crowns & Dynamic Island Pareto Frontier Drawer (`src/views/webgl_earth/`, `src/views/universal_canvas/`, `src/views/spatial_workspace/`, `src/core/vector_dossier.rs`)**:
  - Projects per-building district retrofit status directly in 3D via WebGL2 Pass 2 (`build_rtc_portfolio_retrofit_mesh`) and CPU fallback (glowing emerald/cyan/amber retrofit crowns and deferred crimson alerts), renders a pure-vector Pareto scatter chart (`egui::Painter`) with selectable `F1..Fk` frontier solutions and ranked building cards with `Fly` camera targets inside the widening Dynamic Island `District Portfolio:` drawer, exposes `/portfolio`, `/pareto`, `/budget`, and `/portfolio-ifcx`, and embeds active portfolio KPIs inside exported A3 Pure-Vector Engineering Dossiers.

### Phase 74 (`v0.7.4`) — Real-Time WebWorker / Async Multi-Thread `StructGNN-CRC` & Live Earthquake Ground-Motion Replay *(Implemented)*
- **BIM + SSI-Coupled NL-THA & Cross-Platform Async Background Worker (`src/core/ground_motion_replay.rs`, `src/core/web_bridge.rs`, `index.html`, `src/core/ifcx.rs`)**:
  - Couples active `BimProject`, 6-DOF FEM, `ModalEngine`, and `SubsurfaceSsiAnalysisReport` ($\tilde{T}_1$ period lengthening) to HHT-$\alpha$ nonlinear dynamic time-history integration (`Northridge 1994`, `Kobe 1995`, `El Centro 1940`, `Chi-Chi 1999`, `Sumatra 2004`; Bouc-Wen, Takeda Pinching, Bilinear), dynamic ASCE 41-17 plastic hinge state evaluation, and Two-Stage `ARI + StructGNN-CRC` conformal screening—offloaded cleanly via `AsyncReplayJobManager` (`std::thread::spawn` on Native; inline Blob WebWorker `EigenGraphWorkerBridge` + cooperative time-sliced Rust fallback on `wasm32`) and emitted as non-destructive `eigengraph::analysis::time_history_replay` overlays.
- **60 FPS WebGL2 Story Sway, Pulsing 3D Plastic Hinge Beacons & Dynamic Island Vector Charts (`src/views/webgl_earth/`, `src/views/universal_canvas/`, `src/views/spatial_workspace/`, `src/core/vector_dossier.rs`, `src/app.rs`)**:
  - Drives interpolated 60 FPS structural sway (`EarthBimLens::TimeHistoryReplay`), pulsing octahedral 3D plastic hinge beacons (`hinge_vao/vbo/ibo`, GLSL `kind >= 5.5` with CPU projection fallback), interactive accelerogram/drift/hysteresis pure-vector charts inside the widening Dynamic Island drawer, `/replay`, `/record`, `/hinges`, `/replay-ifcx` commands, and pure-vector A3 dossier telemetry.

### Phase 75 (`v0.7.5`) — 100% Pure WebGPU (WGSL) Renderer, PEER `.at2`/`.csv` Tri-Directional Coupling & Real-Time FEMA P-58 Fragility *(Implemented)*
- **100% Pure WebGPU (`wgpu` + WGSL) Pipeline (`Cargo.toml`, `src/main.rs`, `src/views/webgpu_earth/`, `src/views/universal_canvas/`)**:
  - Removed all WebGL, GLSL ES, `egui_glow`, and `glow` backends; rebuilt 3D Vector Earth rendering in native `wgpu` + WGSL (`WebGpuEarthResources`) with two-pass viewport depth-band splitting (`[0.50, 1.00]` Planet Globe, `[0.00, 0.499]` Floating-Origin RTC Site) across Native Metal/Vulkan/DX12 and Browser WebGPU (`Backends::BROWSER_WEBGPU`), backed by offline CPU vector fallbacks for CI.
- **Custom PEER `.at2`/`.csv` Ingestion, Tri-Directional Coupling & Real-Time FEMA P-58 Fragility (`src/core/{time_history.rs, fema_p58.rs, ifcx.rs, ground_motion_replay.rs, vector_dossier.rs}`, `index.html`, `src/views/spatial_workspace/`)**:
  - Added PEER NGA `.at2` and `.csv` accelerogram parsing, 5%-damped elastic response spectrum with SNI 1726 `Match Sa(T1)` auto-scaling, Tri-Directional `1D X` / `2D XY` / `3D XYZ` ground-motion excitation with vertical $a_z$ axial hinge modulation and 3D WebGPU story sway, real-time BIM+NL-THA FEMA P-58 fragility & per-story repair loss synthesis (`eigengraph::analysis::fema_p58_fragility`, 3D translucent story-loss halos at `material_kind = 7.0`), the `Spectrum & Fragility` Dynamic Island sub-tab with pure-vector charts, and `/at2`, `/tridir`, `/match-sa`, `/fragility`, `/fragility-ifcx` commands.

### Phase 76 (`v0.7.6`) — Live SHM Digital Twin, Modal Fingerprint Identification & Automated Post-Earthquake ATC-20 Placard Triage *(Implemented)*
- **Coupled SHM Telemetry & 6-DOF/MDOF Modal Shift Engine (`src/core/shm_twin.rs`, `src/core/ifcx.rs`, `src/core/vector_dossier.rs`)**:
  - Parses CSV and JSON triaxial MEMS accelerometer, inclinometer, and fiber-Bragg strain streams, couples them to active 3D BIM 6-DOF FEM stiffness & mass matrices (plus condensed MDOF inverse-iteration modes for tall/large IFC frames), evaluates frequency shifts ($f_1..f_3$), Modal Assurance Criterion ($\text{MAC}_1..\text{MAC}_3$), 64-bin Welch PSD curves, 6-rule ATC-20 Green/Yellow/Red placard triage, district portfolio posting counts, and composable `eigengraph::analysis::shm_digital_twin` + `eigengraph::analysis::atc20_placard` IFCX overlays with `IfcSensor` nodes.
- **3D Pure WebGPU SHM Beacons, Stiffness Heatmap & Rooftop ATC-20 Placard Shields (`src/views/webgpu_earth/`, `src/views/universal_canvas/`, `src/views/spatial_workspace/`)**:
  - Adds `EarthBimLens::ShmDigitalTwin`, WGSL `kind >= 7.5` pulsing Fresnel emissive SHM sensor octahedra & ATC-20 rooftop placard shields (`shm_triage` GPU slot in hardware 24-bit `Depth24PlusStencil8` offscreen pass), Dynamic Island 2-tab SHM/ATC-20 drawer with pure-vector Welch PSD & story-retention charts, `/shm`, `/sensors`, `/placard`, `/shm-fault`, `/shm-ifcx` commands, and Gemini `[[OPEN_SHM_TWIN]]`, `[[INJECT_SHM_FAULT:...]]`, `[[RUN_ATC20_TRIAGE]]` directives.

### Phase 77 (`v0.7.7`) — Autonomous Multi-Hazard Evacuation Routing, Emergency Lifelines & Post-Disaster Road Network Connectivity *(Implemented)*
- **Multi-Hazard Lifeline Graph & A\* Routing Kernel (`src/core/evacuation_routing.rs`, `src/core/ifcx.rs`, `src/core/vector_dossier.rs`)**:
  - Couples Phase 76 ATC-20 Green/Yellow/Red building cordons, Phase 68 3D flood inundation & seismic PGA, and Phase 71 Seed–Idriss soil liquefaction onto the Phase 67 IFCX City-Builder (`IfcRoad`/`IfcBridge`/`IfcSpatialZone`) road graph (with synthetic district grid fallback), evaluating deterministic A\* safe pedestrian egress routes, emergency responder access routes, bridge fragility compromises, isolated building counts, network connectivity percentage, and non-destructive `eigengraph::analysis::evacuation_lifelines` IFCX overlays + A3 Pure-Vector SVG dossier telemetry.
- **Pure WebGPU Animated Flow Corridors, Dynamic Island Drawer & About Release Notes (`src/views/webgpu_earth/`, `src/views/spatial_workspace/`, `src/views/settings.rs`)**:
  - Adds WGSL `kind >= 8.5` animated directional flow chevrons & Fresnel beacons (`evacuation` GPU slot in hardware 24-bit `Depth24PlusStencil8` offscreen pass, backed by CPU vector fallback), Dynamic Island `Evacuation & Lifelines` drawer with pure-vector lifeline mini-map, `/evac`, `/lifelines`, `/safezone`, `/evac-ifcx` commands, `[[RUN_EVACUATION_ROUTING]]` / `[[OPEN_EVAC_DRAWER]]` Gemini directives, and in-app **What's New & Release Highlights** inside Settings → About EigenGraph.

### Phase 78 (`v0.7.8`) — Live WebSocket SHM Telemetry Streaming, Rolling-Window Watchdog & Width-First Dynamic Island *(Implemented)*
- **Live WebSocket & Rolling STA/LTA Anomaly Watchdog (`src/core/web_bridge.rs`, `src/core/shm_watchdog.rs`, `src/core/ifcx.rs`, `src/core/vector_dossier.rs`)**:
  - Upgraded `ShmTelemetryPacket` with triaxial `accel_x_g`/`accel_y_g`/`accel_z_g`, `story_number`, and `drift_ratio` support plus dual fan-out queuing (`shm_watchdog_poll_packets`) alongside `FacilityView`.
  - Added deterministic sliding ring buffer (`ShmWatchdogState`), STA/LTA seismic onset trigger, rolling $f_1(t)$ frequency-shift tracker, anomaly Z-score with hysteresis, built-in `Ambient` / `Aftershock` / `Soft-Story` simulator, closed-loop escalation (`Watchdog -> ATC-20 Placard -> A* Evacuation Rerouting`), non-destructive `eigengraph::analysis::shm_watchdog` IFCX overlay, and A3 Pure-Vector SVG dossier telemetry.
- **Width-First Responsive Dynamic Island & Live Stream Tab (`src/views/spatial_workspace/`, `src/views/settings.rs`, `src/app.rs`)**:
  - Updated Dynamic Island expansion to prioritize horizontal width on wide displays (`vp.x - 28 px` up to `1520/1680 px`, laying out Studio Deck tabs, utility bar, sub-pill groups, and drawer columns side-by-side) and wrap upward only when horizontal bounds fill or on narrow/mobile screens (`hud_rects.len() == 1` across `1600px`/`1280px`/`768px`/`390px`), added the `Live Stream & Watchdog` drawer sub-tab with pure-vector rolling waveform & frequency trend charts, `/watchdog`, `/ws`, `/ws-stop`, `/ws-sim`, `/watchdog-ifcx` commands, Gemini directives, and updated `Settings -> About EigenGraph`.

### Phase 79 (`v0.7.9`) — WebGPU Compute Shaders (`@compute` WGSL) for 60 FPS Multi-Hazard Particles & FEMA P-58 Monte Carlo Fragility Acceleration *(Implemented)*
- **60 FPS Pure WebGPU `@compute` Multi-Hazard Particle & Wavefield Pipeline (`src/views/webgpu_earth/compute_pass.rs`, `src/views/webgpu_earth/mod.rs`)**:
  - Dispatches `HAZARD_COMPUTE_WGSL` (`@compute @workgroup_size(64)`) ahead of Pass 2 (`eigengraph_earth_site_pass`) to advect 512–4,096 traveling seismic surface-wave and Venturi wind particles around `WorldSpatialIndex` building obstacles directly inside a shared `STORAGE | VERTEX` buffer with zero per-frame readback stalls, backed by `step_hazard_particles_cpu` vector fallback.
- **High-Throughput FEMA P-58 Monte Carlo Accelerator & Non-Destructive IFCX Overlay (`src/core/gpu_fragility_mc.rs`, `src/core/ifcx.rs`, `src/core/vector_dossier.rs`, `src/views/spatial_workspace/`)**:
  - Executes `FRAGILITY_MC_WGSL` (`@compute @workgroup_size(64)` PCG32 + Box–Muller lognormal EDP simulation across 256–16,384 realizations) with exact CPU parity (`run_fema_p58_monte_carlo_cpu`), quantifying Mean/P10/P50/PML-90/CVaR-95 repair cost, P50/P90 downtime, Arup REDi™ tier probabilities, collapse/red-tag risk, non-destructive `eigengraph::analysis::gpu_monte_carlo_loss` IFCX overlays, pure-vector dossier scorecard metrics, width-first Dynamic Island `GPU Compute & MC` charts, and `/gpu-compute`, `/mc`, `/particles`, `/mc-ifcx` commands.

### Phase 80 (`v0.8.0`) — Collaborative Multi-Layer IFCX Governance, Signed Engineering Checkpoints & 3D WebGPU District Risk Field Heatmap *(Implemented)*
- **Signed Multi-Discipline Checkpoints & Deterministic 3-Way IFCX Merge (`src/core/ifcx_collab.rs`, `src/core/ifcx.rs`, `src/core/vector_dossier.rs`)**:
  - Establishes a tamper-evident SHA-256 checkpoint chain (`IfcxCheckpointRecord`) across `Structural`, `Geotechnical`, `Architecture`, `EmergencyOps`, and `PeerReview` disciplines with frozen ARI/DCR/ATC-20/PML-90 KPIs, formal `Draft`/`InReview`/`Approved`/`Superseded` sign-off, portable `.ifcx-bundle.json` team handover packages, non-destructive `eigengraph::governance::checkpoint_seal` IFCX overlays (`IfcxStage::compose_with_governance_seal_overlay`), A3 Pure-Vector SVG title-block seal integration, and deterministic 3-Way Node/Attribute Merge (`three_way_merge_ifcx`) with interactive per-conflict `KeepLocal` / `KeepIncoming` / `KeepBothLayered` resolution.
- **Pure WebGPU (`wgpu` + WGSL) 3D District Risk Field Heatmap & Width-First Dynamic Island Governance Drawer (`src/views/webgpu_earth/`, `src/views/spatial_workspace/`, `src/views/settings.rs`)**:
  - Synthesizes an Inverse-Distance-Weighted (IDW) spatial District Risk Field draped over `IfcSite` TIN terrain across `CompositeRisk`, `McPml90Loss`, `StructuralAri`, and `EvacuationIsolation` metrics, rendered with analytical WGSL iso-contour lines (`material_kind = 10.0`, `risk_heatmap` GPU slot, 0% raster pixels) + CPU vector fallback, operated inside the 2-tab width-first Dynamic Island drawer (`Checkpoints & Merge` / `District Risk Field`), `/checkpoint`, `/approve`, `/merge-ifcx`, `/risk-map`, `/collab-ifcx` commands, and Gemini directives.

### Phase 81 (`v0.8.1`) — Parametric Multi-Scenario Trade-Study Matrix, Automated SNI/ASCE Permit Compliance Annex & Live Peer IFCX Delta Sync Relay *(Implemented)*
- **6-Scenario Parametric Trade-Study Matrix & Permit Compliance (`src/core/trade_study.rs`, `src/core/vector_dossier.rs`)**:
  - Compares `BaselineIntact`, `DuctileColumnsPlus100`, `LateralBracedCore`, `HighStrengthConcrete`, `LowCarbonHybrid`, and `SeismicBaseIsolated` across `Balanced`, `MaxSafetyAri`, `MinCost`, and `MinCarbon` decision objectives with 1-click BIM adoption + `eigengraph::analysis::trade_study_matrix` IFCX overlay (`IfcxStage::compose_with_trade_study_overlay`).
  - Evaluates 10 deterministic code compliance clauses (`SNI 1726` drift & pounding, `SNI 2847/AISC 360` DCR%, `ARI`, `Spectral SVD Guard`, `SNI 8460` liquefaction, `ATC-20`, `NFPA/Lifelines`, `FEMA P-58 PML-90`, `IFC 5 SHA-256 Governance`) and exports archival Sheet `S-102` Pure-Vector SVG Annex (`build_permit_compliance_annex_svg`, 0% raster).
- **Live Peer IFCX Delta Sync Relay (`src/core/web_bridge.rs`, `src/core/ifcx_collab.rs`, `src/views/spatial_workspace/`)**:
  - Adds non-blocking WebSocket (`ws://`/`wss://`) & loopback peer delta sync (`collab_relay_connect`, `collab_relay_publish_json`, `collab_relay_poll_events`), `.ifcx-bundle.json` import verification, Dynamic Island **`Trade-Study & Permit`** tab (`hud_rects.len() == 1` across `1600px`–`390px`), `/trade-study`, `/permit-check`, `/permit-svg`, `/relay`, `/sync-peer` slash commands, and Gemini directives.

### Phase 82 (`v0.8.2`) — Field Construction QA/QC Spatial Waypoints, 1D Rebar BBS Cut-List Optimization & Sheet `S-103` Fabrication Annex *(Implemented)*
- **Field Construction QA/QC, Pour-Strip Tracker & 1D Rebar BBS Optimization (`src/core/field_fabrication.rs`, `src/core/ifcx.rs`)**:
  - Couples `BimProject`, `CuttingStockOptimizer` (Best-Fit Decreasing `12.0 m` / `6.0 m` master stock cutting optimization & SNI 2847 / BS 8666 Bar Bending Schedules), and `FieldQualityControlLedger` (28-day concrete $f'_c$ batches, ITP hold points, NCR items) into ENU spatial `FieldWaypoint`s and `PourStripZone`s with non-destructive `eigengraph::construction::field_qaqc_bbs` IFCX composition (`IfcxStage::compose_with_field_qaqc_overlay`) and archival Sheet `S-103` Pure-Vector Shop Annex SVG (`build_fabrication_bbs_shop_svg`, 0% raster).
- **3D Pure WebGPU (`wgpu` + WGSL) Field QA/QC Beacons & EigenGate / EigenFlow Architecture (`src/core/eigengate.rs`, `src/core/nonlinear.rs`, `src/views/webgpu_earth/`, `src/views/spatial_workspace/`)**:
  - Adds `build_rtc_field_qaqc_mesh` (`material_kind = 11.0`, analytical WGSL `kind >= 10.5` beacon pulse, `field_qaqc` GPU slot) + CPU fallback + Dynamic Island **`Field QA/QC & Rebar BBS`** drawer (`/bbs`, `/cutlist`, `/qaqc-3d`, `/waypoint`, `/shop-svg`, `/eigengate`, `/eigenflow`) alongside full migration from `ARI` to **EigenGate** (Linear Gatekeeper) and **EigenFlow** (Non-Linear Woodbury).

### Phase 83 (`v0.8.3`) — EigenFlow Non-Linear Studio, 3D WebGPU Woodbury Load-Path (`P1 -> P2`), Pushover ADRS & Sheet `S-104` *(Implemented)*
- **Topologically Coupled Woodbury Rank-1 & Site Pushover ADRS (`src/core/eigenflow.rs`, `src/core/nonlinear.rs`, `src/core/ifcx.rs`)**:
  - Evaluates node-adjacent 1-hop/2-hop backup paths `P1 -> P2`, stiffness-weighted leverage $h_e$, kinematic stability margin $m_s$, residual reserve ratio (`RRR`), ductility demand $\mu$, and ATC-40/ASCE 41-17 Pushover ADRS Capacity Spectrum intersection coupled to live BIM geometry, exporting non-destructive `eigengraph::eigenflow` IFCX layers (`IfcxStage::compose_with_eigenflow_overlay`) and archival Sheet `S-104` Pure-Vector Annex SVGs (`build_eigenflow_nonlinear_annex_svg`, 0 `<image>` tags).
- **3D Pure WebGPU (`wgpu` + WGSL) Animated Flow Conduits & Width-First Studio (`src/views/webgpu_earth/`, `src/views/spatial_workspace/`)**:
  - Adds `build_rtc_eigenflow_mesh` (`material_kind = 12.0`, WGSL `kind >= 11.5` animated directional flow waves & hinge beacons, `eigenflow` GPU slot) + CPU fallback + 2-tab width-first **`EigenFlow Non-Linear Studio`** drawer (`/eigenflow-studio`, `/pushover`, `/adrs`, `/eigenflow-3d`, `/eigenflow-ifcx`, `/eigenflow-svg`).

### Phase 84 (`v0.8.4`) — Extreme Events Studio: Blast (`UFC 3-340-02`) & Structural Fire (`ISO 834 / Eurocode`) + Sheet `S-105` *(Implemented)*
- **Coupled Blast/Fire → EigenFlow Assessment & Archival Exports (`src/core/extreme_events.rs`, `src/core/ifcx.rs`, `src/core/vector_dossier.rs`)**:
  - Evaluates 3D ENU standoff Kingery–Bulmash blast pressures ($P_{so}$, $P_r$, $i_r$, `UfcDamageLevel`) and ISO 834 / ASTM E119 / Eurocode HC compartment heating (`0–180 min`, $T_g(t)$, $T_m(t)$, $k_E(T)$, $k_y(T)$) coupled directly into Branch 2 **EigenFlow** Woodbury (`P1 -> P2`) stability checks, exporting non-destructive `eigengraph::hazard::extreme_events` IFCX overlays (`IfcxStage::compose_with_extreme_events_overlay`) and archival Sheet `S-105` Pure-Vector Annex SVGs (`build_extreme_events_annex_svg`, 0 `<image>` tags).
- **3D Pure WebGPU (`wgpu` + WGSL) Shockwave Rings, Fire Compartments & Dynamic Island (`src/views/webgpu_earth/`, `src/views/spatial_workspace/`)**:
  - Adds `build_rtc_extreme_events_mesh` (`material_kind = 13.0`, WGSL `kind >= 12.5` shockwave pulse & thermal glow, `extreme_events` GPU slot) + CPU fallback + 2-tab width-first **`Extreme Events (Blast & Fire)`** drawer (`/extreme`, `/blast`, `/fire`, `/fire-story`, `/extreme-3d`, `/extreme-ifcx`, `/extreme-svg`).

### Phase 85 (`v0.8.5`) — 9-Studio Specialized Engineering Suite (`S-106`–`S-114`) & Master Dossier Index (`S-000`) *(Implemented)*
- **Nine BIM-Coupled Pure WebGPU (`material_kind = 14.0`–`22.0`) & IFCX Studio Overlays (`src/core/*_studio.rs`, `src/core/ifcx.rs`, `src/core/vector_dossier.rs`)**:
  - **S-106 (`v0.8.4.1`)**: Seismic Base Isolation (LRB/FPS) & FVD Damper Studio (`eigengraph::analysis::seismic_isolation`)
  - **S-107 (`v0.8.4.2`)**: Wind Aeroelasticity, Facade Cladding Pressure & ISO 10137 Comfort Studio (`eigengraph::analysis::wind_aeroelasticity`)
  - **S-108 (`v0.8.4.3`)**: Special RC Shear Wall, Boundary Element (SBE) & Diagonal X-Cage Coupling Beam (`eigengraph::analysis::shear_wall_sbe`)
  - **S-109 (`v0.8.4.4`)**: Steel Seismic Connection (`4E` End-Plate / Shear Tab), Bolts & Panel Zone (`eigengraph::analysis::steel_connection`)
  - **S-110 (`v0.8.4.5`)**: Post-Tensioned Tendon Drape, Prestress Losses & Camber (`eigengraph::analysis::prestress_tendon`)
  - **S-111 (`v0.8.4.6`)**: Composite Steel-Concrete Deck, Headed Shear Studs & AISC DG11 Vibration (`eigengraph::analysis::composite_deck`)
  - **S-112 (`v0.8.4.7`)**: Structural Reliability `FORM/SORM` $\beta$-Index, Sensitivity & FEMA P-58 Fragility (`eigengraph::analysis::reliability_form`)
  - **S-113 (`v0.8.4.8`)**: Deep Foundation Pile Group, 6-DOF Winkler Springs & Two-Way Punching Shear (`eigengraph::analysis::deep_foundation`)
  - **S-114 (`v0.8.4.9`)**: 4D CPM Construction Sequence, 5D AHSP Cost S-Curve & 6D EN 15978 Carbon LCA (`eigengraph::analysis::construction_4d5d6d`)
  - **S-000 (`v0.8.5`)**: Master Engineering Dossier Drawing Index (`evaluate_master_dossier_entries`, `build_master_dossier_index_svg`, `eigengraph::governance::master_dossier_index`, `/master-dossier`).

### Phase 86 (`v0.8.6`) — AI Building Design Agent (`Concept -> BIM`), Minimalist Icon-Only Dynamic Island & Sheet `S-115` *(Implemented)*
- **Concept-to-Engineered-BIM Pipeline (`src/core/zoning_agent.rs`, `program_agent.rs`, `massing_agent.rs`, `design_agent.rs`, `ifcx.rs`)**:
  - **Site Zoning (`v0.8.5.6`, `material_kind = 23.0`)**: Urban KDB/KLB/GSB setbacks, height caps & analytical Sun Path (`eigengraph::design::zoning_envelope`).
  - **Spatial Program (`v0.8.5.7`, `material_kind = 24.0`)**: 5 building typologies, vertical stacking, deterministic binary slicing-tree 2D floor-plate packing & AEC adjacency matrix (`eigengraph::design::spatial_program`).
  - **Massing Explorer & 1-Click Mass-to-BIM (`v0.8.5.8`, `material_kind = 25.0`)**: 4 massing archetypes (`PodiumTower`, `CourtyardBlock`, `LinearSlabBar`, `SteppedTerrace`) with EigenGate ARI, DCR%, 5D Cost, 6D Carbon & instant parametric `BimProject` synthesis (`eigengraph::design::massing_study`).
  - **Chained 6-Stage AI Design Agent & Sheet `S-115` (`v0.8.5.9`–`v0.8.6`)**: Natural-language RFP brief -> 6-stage pipeline + live EigenGate 6-DOF audit (`eigengraph::design::concept_pipeline`), archival A3 Sheet `S-115` integrated into Master Index `S-000` (`S-100`–`S-115`), and Minimalist 100% Icon-Only Liquid Glass Dynamic Island chrome.

### Phase 87 (`v0.8.7`) — *Cities: Skylines II × IFCX* Living Earth World-Building, Solar/Daylight Studios & Smart Layered Ribbon *(Implemented)*
- **Building Physics Studios & Smart Layered Ribbon (`v0.8.6.1`–`v0.8.6.4`)**:
  - **Solar OTTV & Cast Shadows (`material_kind = 26.0`, `eigengraph::design::solar_ottv`)** and **Interior Daylight Autonomy `sDA/ASE/DGP` & LEED v4.1 Finishes (`material_kind = 27.0`, `eigengraph::design::daylight_interior`)**.
  - **Smart Layered 10-Category AEC Lifecycle Ribbon Dynamic Island** (`ribbon_ui.rs`) and full **Feature & Mathematical Logic Reference Catalog** inside `Settings -> About EigenGraph` (`ENGINEERING_MATH_CATALOG`).
- ***Cities: Skylines II × IFCX* Procedural Earth & Living City Suite (`v0.8.6.5`–`v0.8.7`)**:
  - **Realistic Biome Mountains & Coastal Ocean WGSL (`material_kind = 28.0 / 29.0`)**: Multi-octave Gerstner waves, Beer-Lambert optical depth absorption, animated shoreline surf foam, stratified rock cliffs, snow peaks, `ArchipelagoBayAndVolcano`, `FjordRiverValley`, and `CoastalIslandMetropolis`.
  - **Live 3D `IfcSite` Terrain & Water Sculpting (`eigengraph::gis::site_terraform`)**: Interactive `Raise`, `Lower`, `Flatten`, `Smooth`, and `CarveWater` brushes with real-time prismoidal cut/fill telemetry and undo history.
  - **Curved Bézier `IfcRoad` & Cable-Stayed Auto-Bridge Splines + Road-Snapped `IfcSpatialZone` -> `IfcBuilding` Spawner (`NS_EG_CITY_BUILDING`) + Living City Ambience (`material_kind = 30.0`)**: Procedural hillside forests, sun-azimuth cast shadows, bidirectional animated traffic with dusk/night headlights, and unified SHA-256 sealed Living City IFCX bundle export (`/export-city`).

### Phase 88 (`v0.8.8`) — WebGPU Section Box & Underground X-Ray, Native 15-Tool Gemini Agent, MEP, 3D Clash/BCF, Urban Utilities, City-to-BIM & Master Index `S-000` (`S-100`–`S-118`) *(Implemented)*
- **Hardware WebGPU 3D Section Box & Native Gemini Function Calling (`v0.8.7.1`–`v0.8.7.4`)**:
  - Strict Dynamic Island width/height clamping across Desktop/Tablet/Mobile + Revit-style Categorized Ribbon polish with dedicated Row C scrollbar track.
  - Analytical WGSL 3D Section Box clipping (`EarthPassUniforms::{clip_min_and_mode, clip_max_and_band}` with `site_unclipped_bind_group` and Active Level Cut Plane) + closed-loop native Gemini `functionDeclarations` / `functionResponse` verification (`src/core/agent_tools.rs`, up to 5 autonomous physics steps).
- **Building MEP (`S-116`) & Unified 3D Clash / BCF 2.1 Coordination (`S-117`) (`v0.8.7.5`–`v0.8.7.6`)**:
  - `mep_engine` (`eigengraph::mep::systems`, `material_kind = 31.0`): ASHRAE HVAC cooling/ducts coupled with Solar OTTV, IPC plumbing risers, IEC 3-phase feeders, and NFPA 13 fire sprinklers.
  - `clash_engine` (`eigengraph::coordination::clash_bcf`, `material_kind = 32.0`): 3D ENU Structure × MEP × Openings AABB clash audit, 1-click ceiling plenum drop resolution, and BCF 2.1 JSON topic export.
- **Subsurface Urban Utilities (`wgpu::CompareFunction::Always` X-Ray), City-to-BIM & Smart Road Intersections (`S-118`) + Master Index `S-000` (`v0.8.7.7`–`v0.8.8`)**:
  - `urban_utilities` (`eigengraph::gis::urban_utilities`, `material_kind = 33.0`): Road-following buried water, sewer/storm, and 20 kV power networks rendered through terrain via dedicated `xray_pipeline`.
  - `city_promotion` (`eigengraph::gis::city_intersections`): `TJunction` / `FourWayCross` / `Roundabout` detection with HCM 6th Ed. LOS grading, 3D WebGPU crosswalks & roundabouts, live City-to-BIM promotion into editable 6-DOF `BimProject`, 15 registered Gemini engineering tools, and Master Dossier Index `S-000` spanning all 19 archival sheets `S-100`–`S-118`.

### Phase 89 (`v0.8.9`) — Unified Project Browser & Live Properties, AutoCAD CAD Layers & VG, Uniform Dynamic Island, EigenFlow Cascade (`N-1 -> N-k` + UFC DIF), EigenGate Sensitivity & 19-Tool Gemini Agent *(Implemented)*
- **Unified Split `Project Browser`, `Live Properties` & CAD/VG Layer Ecosystem (`v0.8.8.1`–`v0.8.8.7`)**:
  - Added Row A `Project Browser` & `Properties` quick pills, Split `Project Browser` (`Model Tree` | `Layers / VG` | `Vault`), lock-enforced BIM category & AutoCAD-compatible CAD drafting layers (`0-Sketch`, `S-Grid`, `A-Anno`, `C-Survey`, `+ AIA`, `+ ISO 13567`), `ByLayer` stroke color parity across 2D/3D canvas + SVG + DXF AC1015 (`62 = 256`), VG-filtered `.ifcx` export (`EG_VISIBILITY_GRAPHICS`), 3D selected/locked callout badge, clean resting Dynamic Island without external floating badges, and uniform symmetric `Margin::same(...)` Dynamic Island padding across all 4 edges.
- **EigenFlow Sequential Progressive Collapse Cascade, EigenGate Sensitivity Advisor & 19-Tool Gemini Agent (`v0.8.8.8`–`v0.8.9`)**:
  - `eigenflow` & `eigengate` (`v0.8.8.8`–`v0.8.9`): Iterative `N-1 -> N-2 -> ... -> N-k` Woodbury collapse cascade with UFC 4-023-03 Dynamic Increase Factor ($\Omega_{LD}$), spectral sensitivity & optimal retrofit ranking ($\Delta\text{ARI}/\text{Ton}$), interactive `Cascade & Retrofit` Dynamic Island studio tab (`Wave Prev`/`Wave Next`, `Test P1`), 1-click `"Simulate Failure (EigenFlow)"` in `Live Properties`, WebGPU & CPU `Wave 1+` 3D overlays, `EigenFlowIfcxOverlay` & Sheet `S-104` cascade parity, and Native Gemini Tools #16 (`set_visibility_graphics`), #17 (`manage_cad_layers`), #18 (`run_eigengate_n2_sensitivity`), and #19 (`run_eigenflow_cascade`).

### Phase 90 (`v0.9.0`) — 100% IFCX-First Research Workbench, Low-Profile Horizontal-Slide Dynamic Island, Unified Export Hub, Local WebGPU WebLLM (Qwen 3.5) & 23-Tool Agent *(Implemented)*
- **Unified IFCX Research Stack (`v0.8.9.1`–`v0.8.9.7`)**:
  - Upgraded Row A navigation (`Project Browser`, `Properties`, 11 icon-only Ribbon category tabs including consolidated `Export` beside `Industrialization`, with `6 px` breathing room), retired active Spatial DXF in favor of lossless IFCX-native 2D drafting overlays (`ns::EG_DRAFTING_SKETCH_2D`), added USD-style multi-layer `IFCX Stack` composition (`mute`/`solo`/`lock`/reorder/sparse delta/flatten), `Variant Sets` with 1-click 3D design switching and `.ifcx`/`.csv`/`.tex` exports, 1-click EigenGate -> EigenFlow Retrofit Delta validation, and `Parametric Experiment Sweep` runner with live sensitivity curves and pure-vector SHA-256 `.svg` plots.
- **Local WebGPU WebLLM Qwen 3.5 GeoBIM Bridge, Consolidated AI `Settings`, Low-Profile Horizontal-Slide Dynamic Island, `IFCXQL` & 23-Tool Agent (`v0.8.9.8`–`v0.9.0`)**:
  - Added monorepo ML guardrails (`ml/qwen35_geobim/`, `.gitignore` weight exclusions, CI `paths-ignore: ["ml/**"]`), `@mlc-ai/web-llm@0.2.87` WebGPU Worker bridge supporting Qwen 3.5 (`0.8B`/`2B`/`4B`) + custom fine-tuned HuggingFace URLs, and consolidated AI Reasoning Engine, `Planning`/`Fast` Execution Policy, Gemini API Key, Custom Model ID, and WebLLM controls into `Settings`.
  - Converted Dynamic Island menus (Slash Palette `/`, Context Picker `@`, Agent History, Variant Sets, narrow pairs, and `IFCXQL` hits) into low-profile horizontal-slide trays (`Tall`/`Compact` toggle), implemented deterministic `IFCXQL` graph queries with SHA-256 provenance, and registered Tools #20–#23 (`query_ifcx_graph`, `manage_ifcx_stack`, `manage_ifcx_variants`, `run_parametric_sweep`) for both Gemini Cloud and WebLLM Qwen 3.5.

### Phase 91 (`v0.9.1`) — Zero-Config `EigenThink` (`Qwen3.5-9B` WebGPU), Real-World Earth DEM/OSM Streamer, Reference Photo-to-BIM, LOD 350+ Detailed Building Synthesizer & Unified `Eigen-Fusion` 4-Pillar Cockpit *(Implemented)*
- **Zero-Config `EigenThink` (`Qwen3.5-9B` WebGPU), Streaming Worker & Live WASM Splash (`v0.9.0.1`–`v0.9.0.4`)**:
  - Consolidated local AI to prebuilt `@mlc-ai/web-llm@0.2.89` `Qwen3.5-9B-q4f16_1-MLC` with automatic `q4f32_1` fallback, throttled token streaming with `<think>` stripping, hardened Google Colab/Kaggle QLoRA notebook (`ml/qwen35_geobim/EigenThink_9B_Colab_QLoRA_MLC.ipynb`), and live `.wasm` fetch telemetry splash screen (`#loading_overlay`).
- **Real-World Earth Streamer (`core/gis/real_world_stream.rs`, `v0.9.0.5`)**:
  - Added live Nominatim geocoding, Open-Meteo DEM contour TIN meshing (`TinSurfaceMesh`), Overpass OSM building/road/waterway hydration (`IfcSpatialZone`, `IfcRoadSegment`), City Hub `Real-World Earth` tab, and cut/fill pad grading shortcuts.
- **LOD 350+ AI Building Authoring, Reference Photo-to-BIM & 4-Pillar `Eigen-Fusion` Cockpit (`v0.9.0.6`–`v0.9.1`)**:
  - Expanded the deterministic solver tool registry (`23 -> 29` tools) with `create_building`, `draw_bim_element`, `modify_bim_element`, `transform_building`, `run_eigen_fusion_loop`, and `design_detailed_building` (`BuildingPlanShape::Rectangular | LShape | UShape | PodiumSetback` with stairwells, shear cores, interior partitions, doors, multi-bay windows, cantilevered canopies/balconies, exterior dimensions, and SNI 2847 3D rebar).
  - Added Dynamic Island reference photo upload (`EigenGraphImageRefBridge`, pure-Rust JPEG `SOF0..SOF2` & PNG `IHDR` parsers, 3x3 facade vision heuristics, geo-anchored `target_lat`/`target_lon` synthesis) and unified **Eigen-Fusion** 4-Pillar Cockpit (`EigenGraph -> EigenGate -> EigenFlow -> EigenThink`) with 1-click `Run Fusion`, `Auto-Converge & Delta`, and `.tex` / `.csv` / `.ifcx` dissertation exporters.

### Phase 92 (`v0.9.2`) — Always-On Pure WebGPU, Architectural LOD 400 + 3D SNI 2847 Rebar Cages, Concrete X-Ray, Real-World Earth v2, `Eigen-Fusion` 3D Lens, 30-Tool Autopilot, Multi-Mode View Switcher & Dossier `S-119`–`S-120` *(Implemented)*
- **Always-On WebGPU, Architectural LOD 400 & Daylight Earth (`v0.9.1.1`–`v0.9.1.5`)**:
  - Enabled auto-downloading & auto-enabling `EigenThink` (`Qwen3.5-9B`) + permanent Pure WebGPU (`ALWAYS_ON_PURE_WEBGPU = true`), upgraded buildings to Architectural LOD 400 (`material_kind = 34.0 / 35.0`: Fresnel reflective glazing, pitched roofs, awnings, overhangs, balconies), set vivid daylight Earth startup theme (`VectorEarthTheme::CityDaylight`), restored white circular browser favicon (`?v=5`), and hydrated Real-World Earth v2 (`OsmBuildingSemantics`, auto-hazard coupling, 1-click `Replace OSM -> LOD 400 + Grade`).
- **3D `Eigen-Fusion`, Tool #30 Autopilot, 3D XYZ Gizmo, SNI 2847 Rebar Cages + Concrete X-Ray & Galloping Horse Splash (`v0.9.1.5`–`v0.9.2`)**:
  - Added 3D `Eigen-Fusion` lens (`kind = 36.0`), Archival Sheet `S-119`, 30-Tool `/autopilot` pipeline, interactive 3D Selection/Hover halo & XYZ Translation Gizmo (`kind = 37.0`) with click-on-bottleneck retrofit, 3D SNI 2847 Rebar Cages (`kind = 38.0`) & Concrete X-Ray Mode (`/rebar-3d`, `/xray-concrete`), SNI 2847 BBS audit & Archival Sheet `S-120` (`S-000` Register `S-100`–`S-120`), galloping wireframe graph-horse splash with parallax feature billboards in `index.html`, pixel-aligned Dynamic Island Toolbox/Minimize/Execute Command bar, and Multi-Mode View Switcher beside Redo.

### Phase 93 (`v0.9.3`) — Pure-WGSL Cook-Torrance GGX PBR & Soft Shadows, Unified Layer-2 Dynamic Island HUD, Icon-Digitized Boot Splash & 32-Tool `EigenThink 9B` Agentic Orchestrator *(Implemented)*
- **Pure-WGSL Visual Realism (`v0.9.2.8`–`v0.9.3`)**:
  - Added analytical Cook-Torrance GGX PBR lighting, sky/ground IBL, ACES filmic rolloff, height-aware Mie aerial perspective (`EARTH_WGSL`), and real-time soft sun-projected umbra/penumbra ground contact shadows (`material_kind = 39.0`) via `build_rtc_bim_ground_shadows_mesh` and `bim_shadows` GPU slot.
- **Unified Layer-2 Dynamic Island Chrome & Icon-Digitized Boot Splash (`v0.9.2.3`–`v0.9.2.9`)**:
  - Consolidated `View Modes`, `Project Browser`, `Properties`, `Smart Inspector`, `Earth Site Inspector`, and Contextual Active Tool Decks (`Line`, `Rectangle`, `Circle`, `Column`, `Beam`, `Wall`, `Footing`, `Slab`, `Door`, `Window`, `Road`, `Bridge`, `Zone`, `Measure`, `Terraform`) into shared `layer2_frosted_tray_frame` + `render_ribbon_tray_frame` chrome with flush right-aligned Minimize button.
  - Upgraded the WebGPU boot splash (`index.html`) with 4-stage telemetry stepper, responsive `100dvh`/`box-sizing: border-box` footer layout, live `EigenThink` download progress + auto-run (no `EigenAI Copilot` fallback), and `82`-vertex / `307`-edge icon-digitized galloping EigenGraph horse.
- **Goal-Driven 32-Tool `EigenThink 9B` Orchestrator & Fine-Tuned Weights (`v0.9.2.1`–`v0.9.3`)**:
  - Expanded registered deterministic tools (`30 -> 32`) with atomic `batch_bim_commands` and sandbox `run_what_if_branch`, multi-step self-repair & KV compaction (`ml/eigenthink/`), and fine-tuned HuggingFace MLC weight resolution (`/eigenthink weights finetuned`, `?eigenthink_model_url=...`, prebuilt fallback).

### Phase 94 (`v0.9.4`) — 3D Force Diagrams, 2048px Hardware Depth Shadows, Multi-Select, 3D Section/Measure, Sheet `S-121`, 34-Tool `EigenThink 9B` & PBR Glazing/Sun Controls *(Implemented)*
- **3D Structural Force Diagrams & 2048px PCF Hardware Depth Shadows (`v0.9.3.1`–`v0.9.3.2`)**:
  - Added 3D WebGPU structural force diagrams (`BMD`, `SFD`, `AFD` & nodal support reactions across SNI 1727 / ASCE 7 load combinations, `material_kind = 40.0`) alongside a 2048×2048 orthographic `Depth32Float` shadow map pass and 9-tap hardware PCF soft self-shadows (`SHADOW_DEPTH_WGSL` + `EARTH_WGSL`).
- **Multi-Element Selection, Interactive 3D Section Box, 3D Measurements & Sheet `S-121` (`v0.9.3.3`–`v0.9.3.7`)**:
  - Added multi-element 3D Shift-click & marquee box-select with atomic batch move/copy/delete/array, interactive 3D Section-Box face handles (`material_kind = 41.0`) with unclipped wireframe cage & diagonal cut-section hatch fill, interactive 3D measurement/annotation overlays (`material_kind = 42.0`) with `/measure` and native IFCX (`eigengraph::annotation::measurements_3d`), unified Layer-2 frosted Studio Drawers with live `EigenThink` Tool Timeline card, and Pure-Vector Archival Sheet `S-121` (`S-000` Register `S-100`–`S-121`).
- **34-Tool `EigenThink 9B` Parity, PBR Fresnel Glazing, Sun-Angle Controls & Saved Camera Presets (`v0.9.3.8`–`v0.9.4`)**:
  - Expanded `EigenThink 9B` headless tool registry and `ml/eigenthink/` dataset/eval/Colab pipeline to `34` tools (`query_force_diagrams`, `manage_3d_measurements`), upgraded WGSL PBR Fresnel glazing reflections & sky dome gradient backdrop, and synchronized real-time sun azimuth/altitude sliders (`/sun`, `/glaze`) with persistent `SavedCameraPreset` bookmarks (`/cam`).

### Phase 95 (`v0.9.5`) — SNI 1726 Story Drift & SNI 2847 Slab Punching Audits, 3D Datum/Manip, Architectural Outlines, Sheet `S-122` + Unified Binder & 37-Tool `EigenThink 4B` *(Implemented)*
- **Force Station Inspector, SNI 1726 Drift & SNI 2847 Slab Audits (`v0.9.4.1`–`v0.9.4.5`)**:
  - Added Interactive 3D Force Station Inspector (`/station`), Custom Applied Load Vectors (`material_kind = 43.0`, `/loads`), SNI 1726 / ASCE 7 3D Story Drift, Torsional Irregularity (`1a`/`1b` + `Ax`), Soft-Story & P-Delta auditor (`src/core/story_drift.rs`, `material_kind = 44.0`, `/drift`), Parametric Grid & Level Datum editing (`material_kind = 45.0`, `/datum`, `/level`), advanced 3D `RotateElementsBatch` (`RotZ` ring gizmo), `MirrorElementsBatch`, `SplitBeamRun`, `JoinBeamRuns`, `AddDiagonalBrace` (`/rotate`, `/mirror`, `/split`, `/brace`), SNI 2847 / ACI 318 Slab Deflection, Crack-Width & Two-Way Punching `b0` auditor (`src/core/slab_audit.rs`, `material_kind = 46.0`, `/slab-audit`), unified Liquid Glass `SettingsView`, and Cloudflare-palette boot splash.
- **Architectural Edge Outlines, Sun Timelapse, Camera Tour, Sheet `S-122`, Unified Binder & 37-Tool `EigenThink 4B` (`v0.9.4.6`–`v0.9.5`)**:
  - Added uniform-control-flow `dpdx`/`dpdy` WGSL architectural edge/crease outlines (`/outlines`), `06:00–18:30` sun-path timelapse (`/timelapse`), smooth Camera Flythrough Tour (`/tour`), Archival Sheet `S-122` (`S-000` Register `S-100`–`S-122`, `/s122`), 3D BCF Review Pins (`eigengraph::annotation::review_pins_bcf`, `/pin`), Unified Multi-Sheet Dossier Binder (`/binder`), and migrated `EigenThink` to **`Qwen 3.5 4B`** (`~3.8 GB VRAM`, `37` deterministic tools, optional read-only Cloudflare R2 static model shards at `models.eigengraph.net/eigenthink-4b/`, 100% local client-side user data).

### Phase 96 (`v0.9.6`) — 100% Multi-Layer Dynamic Island Ribbon Deck Parity Across Settings, Core Overlays & All 25 Engineering Studios *(Implemented)*
- **Unified Fixed-Height Multi-Layer Dynamic Island Ribbon Architecture (`v0.9.5.1`–`v0.9.6`)**:
  - Replaced legacy vertical drawer forms with pixel-identical `106.0px` fixed-height horizontal-slide Ribbon Decks (`Layer 2 -> Layer 5`, `<= 235px` desktop height, zero overflow across `1280px`/`768px`/`390px`) across **Settings**, **Project Browser**, **Live Properties & Smart Inspector**, **View Modes**, **Vault**, **Core Overlays** (`@Context`, `History`, `Gemini API Key`, `Shortcuts`), and **all 25 Engineering Studios** (5 Core Structural, 6 Remaining Structural, 7 Hazard/Digital Twin/Nonlinear, 6 Architecture/Massing/Environmental, and 7 MEP/Urban Infrastructure/Construction/Governance — including 21 domain studios plus Settings/Browser/Properties/ViewModes/Overlays).
  - Pruned ~2,710 lines of unreachable legacy vertical fallback blocks and 6 dead private drawers in `island_ui.rs`, aligned `active_focus_layer_info` precedence so `slash_mode` and explicitly opened studios never yield to `selected_target`, and unified multi-level `Back` / `Key::Escape` keyboard unwinding across Studio Ribbon Decks, Slash Commands, and AI Chat.

### Phase 97 (`v0.9.7`) — Dead-Code Retirement, Modular Core Splits, Verification Benchmarks, Hardened IFCX Collab & CI Gates *(Implemented)*
- **Consolidation, Code Quality & Production Hardening (`v0.9.6.1`–`v0.9.7`)**:
  - Retired ~16,100 lines of dead legacy vertical drawers & smart-inspector wrappers (`drawers.rs`, `smart_popup.rs`, `island_ui.rs`), migrated 4 responsive tests to live Ribbon Decks, modularized `src/core/vector_dossier/` (7 submodules) and `src/core/agent_tools/` (5 submodules), and synced `docs/UI_ARCHITECTURE.md`, `docs/USER_GUIDE.md`, `README.md`, and `ml/eigenthink/` (`4B` naming).
  - Added canonical `#[cfg(test)]` SNI 1726 / SNI 2847 / EigenGate / `S-122` verification benchmarks (`src/core/verification_benchmarks.rs`), coupled footing punching `Vu` to factored `1.2*DL + 1.6*LL` (`src/core/slab_audit.rs`), hardened `src/core/ifcx_collab.rs` (`COLLAB_BUNDLE_FORMAT_VERSION` guard, `imports` union, Delete-vs-Modify `KeepLocal` default), and added PWA/version parity & 25 MiB Cloudflare Workers WASM size gates in `.github/workflows/deploy.yml`.

### Phase 98 (`v0.9.8`) — High-Scale CSR Sparse FEM, Nodal 6×6 Block-Jacobi PCG & WebGPU `@compute` Kernels *(Implemented)*
- **Pillar 1 of Condensed `v1.1.0` Roadmap (`v0.9.7.1`–`v0.9.8`)**:
  - Replaced dense `O(N²)` stiffness allocation with direct `O(nnz)` CSR assembly (`src/core/sparse_fem/csr.rs`), nodal `6×6` Block-Jacobi PCG (`pcg_cpu.rs`), transparent `FemSolver::solve` auto-routing (`SPARSE_AUTO_DOF_THRESHOLD = 360`), and zero-dense `FemSolver::solve_sparse` (`src/core/solver.rs`).
  - Added pure WGSL `@compute` kernels (`spmv.wgsl`, `dot_axpy.wgsl`, `eigengate_sm.wgsl`), mixed-precision `f32` + `f64` iterative refinement driver (`pcg_wgsl.rs`), dual-backend `WebGpuCompute` / CPU fallback dispatcher (`backend.rs`), batched `EigenGate` `N-1` Sherman–Morrison runner (`eigengate_gpu.rs`), `/solver-bench` telemetry badge, and closed-form + 6/15/30-story high-rise stress/equilibrium benchmarks (`>20×` CSR compression at `1,080` free DOFs).

### Phase 99 (`v0.9.9`) — Auto DED 2D Parametric Vector Engine (`S-200`–`S-205`) & Open V&V Trust Lab (`S-099`) *(Implemented)*
- **Pillars 2 & 3 of Condensed `v1.1.0` Roadmap (`v0.9.8.1`–`v0.9.9`)**:
  - Built pure-vector A3 landscape (`420mm × 297mm`) ISO 128 construction drawing engine (`src/core/ded_engine/{mod,projection,layout_2d,rebar_detail,sheets_ded_plans,sheets_ded_details,diff_cloud}.rs`) exporting **Sheets `S-200`–`S-205`**, true `1:20` RC detailing with 135° seismic hoops, grid bubbles, chained dimensions, anti-collision tags, and IFCX diff revision clouds via `/ded` and integrated into `/binder`.
  - Built **Open V&V Trust Lab** (`src/core/vv_suite/{mod,sheet_s099_cert}.rs`) + independent OpenSeesPy scripts/golden fixtures (`verification/opensees_ref/`), running 10 live verification checks and exporting SHA-256 sealed pure-vector **Sheet `S-099` Trust Certificate** via `/vv-cert`.

### Phase 100 (`v1.0.0`) — Fluid BIM Stage 1: Unified Curves, Topological Graph & Delta Undo *(Implemented)*
- **Stage 1 of Fluid BIM Roadmap (`v0.9.9.1`–`v1.0.0`)**:
  - Unified analytical `AlignmentCurve` (`Line`, `Arc3Pt`, `QuadBezier`, `PolylineChain`) across `BimWall`, `BimRun`, and `BimSlab` with backward-compatible native IFCX (IFC 5 JSON ECS) round-trip serialization, adaptive chord 3D meshing, and curved pure-vector DED 2D polylines (`S-200`, `S-201`).
  - Added `BimTopologyGraph` (`src/core/bim_topology.rs`) with coincident endpoint welding, L/T/hub classification, elastic drag previews/commits, L-corner mitring, T-junction auto-splitting, `WallJustify`, Smart Bulldoze load-path dependency warnings, curved beam FEM chord discretization into `FemSolver::solve_sparse`, `inspect_model` Fluid BIM telemetry, high-rise 15/30-story merge benchmarks, and `BimDeltaHistory` (`src/core/bim_delta.rs`) O(touched) coalesced undo/redo.

### Phase 101 (`v1.0.1`) — Fluid BIM Stage 2: Direct-Manipulation Tools, Ghost Preview & Smart Bulldoze *(Implemented)*
- **Stage 2 of Fluid BIM Roadmap (`v1.0.0.1`–`v1.0.1`)**:
  - Built [`src/core/fluid_authoring.rs`](../src/core/fluid_authoring.rs) covering 6 unified draw modes (`Straight`, `SimpleCurve`, `ComplexBezier`, `ContinuousChain`, `GridBayFill`, `UpgradeReplace`), magnetic multi-snap (`SE/SM/SC/SG/⊥/∠` + `Alt` bypass), `ElevationStepper` (`0.25m`/`0.50m`/`1 Story` + auto-pier hint), `FluidGhostPreview` (live span/radius/clash tint + IDR & kgCO₂e delta), compact 1-line `CursorHudPill`, `generate_grid_bay_fill`, `apply_upgrade_brush_to_element`, and `SmartBulldoze` load-path warnings.
  - Integrated `UniversalCanvasState::fluid_authoring` with live `PageUp`/`PageDown`/`Tab`/`Alt` hotkeys and `render_fluid_authoring_overlay` (`src/views/universal_canvas/{mod,interaction}.rs`) drawing non-folding quad-strip translucent Ghost Previews, Smart Bulldoze banners, and Floating Cursor HUD Pills inside the unified viewport.

### Phase 102 (`v1.0.2`) — Fluid BIM Stage 3: Live Reactive Info Views, Auto-Frame Generator & Walkthrough Camera *(Implemented)*
- **Stage 3 of Fluid BIM Roadmap (`v1.0.1.1`–`v1.0.2`)**:
  - Built [`src/core/fluid_info_views.rs`](../src/core/fluid_info_views.rs) adding `DirtyRegionTracker`, 6 live O(N) reactive `FluidInfoViewMode` heatmaps (`DcrHeatmap`, `LoadPathFlow`, `StabilityEigenGate`, `SniCompliance`, `CostCarbonDelta`, `ClashXray`), `preview_auto_frame_from_polygon` / `commit_auto_frame_to_project` (RC Moment Frame, Shear Wall Core, Steel Portal, Mass Timber CLT), Blondel `compute_adaptive_stair`, `SpringCameraState`, and `WalkthroughState` (`WASD` eye-level navigation).
  - Wired live Info View heatmaps, telemetry pill, spring camera step, and `WASD` walkthrough into `FluidAuthoringState` and `render_fluid_authoring_overlay` (`src/views/universal_canvas/interaction.rs`), completing the 30-update Fluid BIM roadmap (`v1.0.0`–`v1.0.2`).

### Phase 103 (`v1.0.3`) — UX Excellence, FTUE Launchpad, Dirty-Region GPU Cache, OPFS Vault, GPU Resilience, Custom Title Block & A3 Previewer *(Implemented)*
- **10 Sequential Updates (`v1.0.2` -> `v1.0.3`)**:
  - Delivered persistent `WorkspaceProfile` selector with Row B studio filtering, `BimDeltaHistory` interleaved LIFO undo/redo & mid-stroke numeric entry (`6.5`, `@45`, `R12`), Fluid BIM Stage 3 ribbon UI & Quick-Focus (`F`), per-element `BimDirtyMeshCache` (`> 99%` hit ratio on 15-story tower drag) + `PhysicsReconcileScheduler`, 60-second FTUE Launchpad with 5 FEM-solvable starter templates, OPFS/IndexedDB crash-safe Vault (10 rolling SHA-256 checkpoints + `Ctrl/Cmd+S` direct disk sync), pre-boot WebGPU diagnostics + `DeviceLost` auto-recovery + adaptive quality tiers, sanitized pure-vector custom `TitleBlockProfile` across `S-000`–`S-205`, interactive pan/zoom A3 sheet previewer, Print-to-PDF binder toolbar, and RFC-4180 BOQ/RAB, Member Design & BCF CSV/JSON exports.
