# EigenGraph System Architecture

EigenGraph is built as a **local-first, zero-server-BIM** workstation compiled from a single Pure-Rust codebase to both **WebAssembly + WebGPU** (browser PWA) and **Native Desktop (`wgpu`)**. Even though everything runs client-side, the codebase is strictly layered into **Frontend Presentation & GPU Rendering**, **Computational Core ("Local Backend")**, **Browser/OS Integration Bridges**, and **Stateless Edge Infrastructure**.

---

## 1. High-Level Architectural Separation

```mermaid
flowchart TB
    subgraph EDGE["Stateless Edge & Optional External Services (Zero User BIM Storage)"]
        CFW["Cloudflare Workers Static Asset Host\n(wrangler.jsonc -> ./dist, < 25 MiB WASM)"]
        R2["Cloudflare R2 Static Weights (Optional)\nmodels.eigengraph.net/eigenthink-4b/"]
        EXT["User-Initiated Optional Endpoints\nGemini API (user key) · Public DEM/OSM · Custom WS Relay"]
    end

    subgraph FE["Frontend Presentation & GPU Viewport (Client UI / wgpu)"]
        PWA["PWA Shell & Boot Diagnostics\n(index.html · sw.js · manifest.webmanifest)"]
        ISLAND["Unified Dynamic Island & Studio Ribbons\n(src/app.rs · src/theme.rs · src/views/spatial_workspace/)"]
        GPU["100% Pure WebGPU 3D Viewport\n(src/views/webgpu_earth/ · WGSL Render + @compute)"]
        CANVAS["Unified Viewport Interaction & Overlays\n(src/views/universal_canvas/)"]
    end

    subgraph BRIDGE["Platform & Browser Bridges (src/core/web_bridge.rs)"]
        VAULT_B["Local Vault Bridge\n(IndexedDB / File System Access / Native FS)"]
        WORK_B["Worker & Compute Bridges\n(Blob WebWorker / Native Threads / WebLLM)"]
        NET_B["Opt-In Network Bridges\n(WebSocket Relay / SHM Stream / File Blob)"]
    end

    subgraph CORE["Computational Core — Pure-Rust Local Engine (src/core/)"]
        BIM["Topological BIM & Fluid Kernel\n(bim.rs · bim_topology.rs · bim_delta.rs · fluid_*.rs)"]
        IFCX["Native IFCX (IFC 5 JSON ECS) & Collab\n(ifcx.rs · ifcx_collab.rs)"]
        FEM["CSR Sparse FEM, @compute & EigenGate/Flow\n(sparse_fem/ · solver.rs · eigengate.rs · eigenflow.rs)"]
        CODES["Design Codes, Hazards & Digital Twin\n(story_drift.rs · slab_audit.rs · geotech.rs · fema_p58.rs)"]
        OUT["Pure-Vector Deliverables & Open V&V\n(ded_engine/ · vector_dossier/ · vv_suite/)"]
        AGENT["Deterministic AI Tool Registry (42 Tools)\n(agent_tools/)"]
    end

    CFW -->|Serves static WASM/JS/HTML| PWA
    R2 -.->|Optional read-only model shards| WORK_B
    EXT <-.->|Explicit user trigger only| NET_B

    PWA --> ISLAND
    ISLAND --> CANVAS
    CANVAS --> GPU
    ISLAND --> AGENT
    ISLAND --> BRIDGE

    AGENT --> BIM
    AGENT --> FEM
    BIM --> IFCX
    BIM --> FEM
    FEM --> CODES
    CODES --> OUT
    BIM --> GPU
    CODES --> GPU
    IFCX <--> VAULT_B
```

---

## 2. Layer Breakdown

### 2.1 Frontend Layer (`index.html`, `sw.js`, `src/app.rs`, `src/views/`)
Responsible solely for presentation, responsive viewport layout, user input, and GPU rendering:
- **PWA Boot & Offline Runtime**: `index.html`, `manifest.webmanifest`, and `sw.js` handle `.wasm` streaming boot progress, WebGPU capability checks, network-first PWA caching, and browser JS glue (`EigenGraphVaultBridge`, `EigenGraphWorkerBridge`, WebLLM, WebSocket relays).
- **Design System & Responsive Chrome**: `src/theme.rs`, `src/ui_kit.rs`, and `src/icons.rs` implement Cloudflare Dark & Engineering Daylight tokens, vector icon painting, and viewport clamping (`< 640px` Mobile, `640–960px` Tablet, `>= 960px` Desktop).
- **Unified Dynamic Island (`src/views/spatial_workspace/`)**: Single morphing Liquid Glass HUD (`Layer 1`–`Layer 5`), `106.0px` horizontal-slide ribbon decks across 31 engineering studios, `/` Slash Command palette (`drawers.rs`), and inline focus unwinding (`Esc`/`Back`).
- **3D Pure WebGPU Viewport (`src/views/webgpu_earth/`, `src/views/universal_canvas/`)**:
  - Zero WebGL/GLSL (`wgpu` + WGSL only).
  - Two-pass Z-buffered rendering: planetary Earth globe (`[0.50, 1.00]` depth) + floating-origin `f64 → f32` RTC engineering site (`[0.00, 0.499]` depth), 2048px PCF hardware shadows, `dpdx`/`dpdy` architectural outlines, and `@compute` hazard particle shaders (`compute_pass.rs`).
  - Direct-manipulation Ghost Preview, Floating Cursor HUD Pill, Smart Bulldoze banners, Live Info View heatmaps, spring camera, and `WASD` walkthrough overlays (`interaction.rs`).
- **Legacy Pillar Views (`src/views/{planning,results,prediction,...}.rs`)**: Earlier standalone pillar views still instantiated in `src/app.rs`, scheduled for Cargo feature-gating in `v1.0.7`.

### 2.2 Computational Core ("Local Backend", `src/core/`)
100% deterministic, platform-agnostic Pure Rust (`wasm32` + Native safe) containing zero UI dependencies:
- **Fluid BIM & Topological Geometry**: `bim.rs`, `bim_topology.rs` (`AlignmentCurve`, `BimTopologyGraph`, L-mitre, T-split), `bim_delta.rs` (`BimDeltaHistory` O(touched) undo/redo), `fluid_authoring.rs`, `fluid_info_views.rs`, `geom.rs`, `csg.rs`.
- **Native OpenBIM IFCX (IFC 5)**: `ifcx.rs` (composable JSON ECS scene graph, `IfcxStage`, `IFCXQL`), `ifcx_collab.rs` (SHA-256 checkpoint chain, `.ifcx-bundle.json`, 3-way peer merge), `vault.rs`.
- **Structural Solvers & WebGPU `@compute` Math**:
  - `sparse_fem/` (`csr.rs`, `pcg_cpu.rs`, `pcg_wgsl.rs`, `backend.rs`, `eigengate_gpu.rs`, WGSL shaders `spmv.wgsl`, `dot_axpy.wgsl`, `eigengate_sm.wgsl`), `solver.rs`, `linalg.rs`, `modal.rs`.
  - **EigenGate**: `eigengate.rs` (3-channel ARI, $N-1$ Sherman–Morrison, $N-2$ Woodbury, SVD Spectral Kinematic Guard).
  - **EigenFlow**: `eigenflow.rs`, `nonlinear.rs`, `pushover.rs`, `cascade.rs`, `dynamics.rs`.
- **Building Codes, Geotech, Hazards & MEP**: `story_drift.rs` (SNI 1726), `slab_audit.rs` (SNI 2847), `concrete.rs`, `shear_wall.rs`, `composite.rs`, `connection.rs`, `prestressed_concrete.rs`, `isolation.rs`, `geotech.rs`, `wind.rs`, `time_history.rs`, `fema_p58.rs`, `gpu_fragility_mc.rs`, `ground_motion_replay.rs`, `shm_twin.rs`, `shm_watchdog.rs`, `evacuation_routing.rs`, `blast.rs`, `fire.rs`, `mep_engine.rs`, `clash_engine.rs`, `gis/`.
- **AI Design Agents & 42 Deterministic Tools**: `zoning_agent.rs`, `program_agent.rs`, `massing_agent.rs`, `design_agent.rs`, `agent_tools/` (42 typed tools callable by on-device `EigenThink 4B` or optional Gemini).
- **Pure-Vector Deliverables & Open V&V**:
  - `ded_engine/` (ISO 128 true-scale A3 construction drawings `S-200`–`S-205`, `1:20` rebar detailing, IFCX diff revision clouds).
  - `vector_dossier/` (A3 calculation sheets `S-100`–`S-123`, Master Index `S-000`, Unified Binder — 32 total sheets including `S-099` and `S-200`–`S-205`).
  - `vv_suite/` (10 canonical checks cross-validated with `verification/opensees_ref/` + Sheet `S-099` V&V Certificate).

### 2.3 Platform Bridge (`src/core/web_bridge.rs`)
Abstracts host capabilities behind `#[cfg(target_arch = "wasm32")]` / `#[cfg(not(target_arch = "wasm32"))]` boundaries so `src/core/` never invokes blocking OS APIs inside WASM:
- Cross-platform timestamps (`unix_timestamp_label`)
- Persistent Web Vault I/O & File downloads
- Background replay / compute job queues (`std::thread::spawn` native vs. WebWorker / time-sliced `wasm32`)
- Optional `EigenThink 4B` WebLLM bridge & WebSocket SHM / Collab relay queues

### 2.4 Stateless Edge Hosting & CI/CD
- **Cloudflare Workers (`wrangler.jsonc`)**: Serves static `./dist` SPA artifacts built by `trunk build --release`. **No backend database or user-model API exists on `eigengraph.net`.**
- **Cloudflare R2 (`models.eigengraph.net/eigenthink-4b/`)**: Optional read-only static shard CDN for `EigenThink` (`Qwen 3.5 4B`) WebGPU weights.
- **GitHub Actions (`.github/workflows/deploy.yml`)**: Enforces PWA/version parity, full `cargo test --lib`, `wasm32-unknown-unknown` compilation, `trunk build --release`, and the `< 25 MiB` Cloudflare Workers static asset budget gate before deploying to `main`.

---

## 3. Repository Layout

```text
EigenGraph/
├── .github/workflows/      # CI/CD verification & Cloudflare Workers deploy pipeline
├── assets/                 # Static brand logos, favicons, and PWA icons
├── docs/                   # Architecture, Security, User Guide & Changelog
├── ml/eigenthink/          # Out-of-app QLoRA training, 42-tool eval & MLC WebGPU scripts
├── src/
│   ├── app.rs              # Top-level eframe::App orchestration & viewport/export wiring
│   ├── core/               # Pure-Rust computational core ("local backend") & web_bridge.rs
│   ├── views/              # Dynamic Island HUD, WebGPU Earth renderer, Canvas & Settings
│   ├── features.rs         # Feature flags & legacy view gates
│   ├── icons.rs            # Pure-vector UI icon renderer
│   ├── models.rs           # Shared structural domain models & NavigationPillar
│   ├── theme.rs            # Cloudflare Dark & Engineering Daylight design tokens
│   └── ui_kit.rs           # Shared responsive egui widgets & modal clamps
├── verification/
│   └── opensees_ref/       # Independent OpenSeesPy scripts & golden_cases.json
├── AGENTS.md               # Engineering, English-only & release cadence rules
├── Cargo.toml / Cargo.lock # Pure-Rust dependency manifest
├── Trunk.toml              # Trunk WASM bundler configuration
├── index.html / sw.js      # Browser PWA entry, boot diagnostics & JS bridges
├── manifest.webmanifest    # PWA manifest
└── wrangler.jsonc          # Cloudflare Workers static SPA deployment config
```
