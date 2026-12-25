# EigenGraph — Product Requirements Document (PRD)

| Metadata | Value |
| :--- | :--- |
| **Product Name** | **EigenGraph** (Powered by **EigenGate** & **EigenFlow**) |
| **Document Status** | Canonical Product Master Specification (`v1.0` — Active) |
| **Baseline Platform** | `v1.0.4` — Pure Rust · `34` Engineering Milestones · `31` Engineering Studios · `31` Pure-Vector Sheets (`S-000`, `S-099`, `S-100`–`S-122`, `S-200`–`S-205`) · `37` AI Tools |
| **Target Evolution** | `v1.0.4` → `v1.1.0+` (From Powerhouse Engineering Workstation to World-Class Daily Production Application) |
| **Owner / Author** | Harids Irawan (`haridsirawan/EigenGraph`) |
| **Deployment Target** | [eigengraph.net](https://eigengraph.net/) (Cloudflare Workers PWA · WebAssembly + WebGPU) & Native Desktop (`wgpu`) |
| **Related Specs** | [`docs/ARCHITECTURE.md`](ARCHITECTURE.md) · [`docs/SECURITY.md`](SECURITY.md) · [`docs/UI_ARCHITECTURE.md`](UI_ARCHITECTURE.md) · [`docs/USER_GUIDE.md`](USER_GUIDE.md) |

---

## 1. Executive Summary

**EigenGraph** is a **100% Pure-Rust, 100% Pure WebGPU (`wgpu` + WGSL + `@compute`), 100% Native IFCX (buildingSMART IFC 5 JSON ECS), 100% Local-First** spatial civil and structural engineering workstation running directly in modern browsers via WebAssembly and natively on desktop GPUs.

Grounded in peer-validated doctoral research—**EigenGate** (3-channel Adjusted Redundancy Index + SVD Spectral Kinematic Guard, achieving **68.4% scenario reduction at 100.0% safety recall**) and **EigenFlow** (Rank-1 Woodbury post-yield redistribution & site-coupled pushover ADRS)—EigenGraph has already achieved extraordinary engineering breadth across 102 development phases (`v0.0.1` → `v1.0.2`).

### The Core Product Mandate of This PRD

Engineering breadth alone does not make a great application. **A great engineering application combines effortless daily usability, rock-solid numerical trustworthiness, silky real-time performance, and office-ready deliverables.**

This PRD defines the exact product, UX, engineering, architectural, and quality requirements needed to elevate EigenGraph from a **deep research-and-engineering powerhouse** into a **focused, intuitive, verifiable, production-grade application** that structural engineers, architects, researchers, BIM coordinators, and students love using every day.

### Architectural Non-Negotiables (Invariants)

All product evolution defined in this PRD must strictly preserve EigenGraph's six architectural invariants:

1. **100% Pure Rust + Pure WebGPU (`wgpu` / WGSL / `@compute`)**: Zero WebGL and zero GLSL; live Hybrid Real Earth tiles (`Satellite`, `Hybrid`, `StreetMap`, `Topographic`) stream into a bounded `Texture2DArray` via browser-native decoding (zero WASM image-codec bloat) alongside an offline `PureVectorOffline` fallback.
2. **100% Native IFCX (buildingSMART IFC 5 JSON ECS)**: Zero legacy STEP `ISO-10303-21` (`IFC2x3`/`IFC4`/`IFC4.3`) or DXF bloat in active Spatial workflows.
3. **100% Local-First Client-Side Sovereignty**: Zero cloud storage of user BIM/IFCX project models; optional static read-only AI model shards only.
4. **0% Raster Engineering Deliverables**: All construction drawings and calculation sheets are pure-vector, true-scale A3 SVG/HTML5 documents sealed with SHA-256 provenance hashes.
5. **Zero Permanent Sidebars / Unified Responsive Dynamic Island**: Full-viewport Living Earth 3D canvas governed by one morphing, zero-overflow Liquid Glass capsule across Mobile (`< 640px`), Tablet (`640–960px`), and Desktop (`>= 960px`).
6. **Strict Sequential Release Cadence**: 10 completed updates per patch release (`v1.0.2`, `v1.0.3`, …, `v1.1.0`), with automated verification and Cloudflare Workers asset-size gates.

---

## 2. Diagnostic Assessment: Current State (`v1.0.2`) vs. Production Greatness

An audit of the `v1.0.2` codebase reveals both remarkable strengths and **eight critical gaps** currently separating EigenGraph from best-in-class daily-driver software:

| # | Dimension | Current Reality (`v1.0.2`) | Critical Gap Blocking Daily Adoption | Target State (This PRD) |
| :--- | :--- | :--- | :--- | :--- |
| **1** | **First-Time UX & Cognitive Load** | 31 ribbon studios, 10 icon-only AEC tabs, 15 legacy pillars, 5 Dynamic Island layers. | New users land directly on a dense 3D globe with no guided path, no starter templates, and unclear distinction between core daily tools and specialist modules. | **60-second Time-to-First-Insight**: Welcome launchpad, 5 curated templates, Workspace Profiles (*Core Structural* vs *Full Suite*), and a crystal-clear 5-step Golden Path. |
| **2** | **Dual-Architecture & WASM Weight** | `src/app.rs` (`8,497` LOC) instantiates 15 legacy standalone views alongside Spatial Mode; `data-wasm-opt="0"`. | Monolithic WASM risks breaching Cloudflare Workers' hard `25 MiB` static asset ceiling and slows cold-start TTI; top monolith files exceed `7,400–9,000+` LOC. | Slimmed unified spatial runtime, `wasm-opt -Oz` enabled, raw WASM `< 20 MiB` (`< 6 MiB` gzip), modular `< 2,000` LOC target files, externalized JS modules. |
| **3** | **Real-Time Authoring Feel** | Fluid BIM Stages 1–3 core modules shipped (`AlignmentCurve`, `BimTopologyGraph`, `BimDelta`, Ghost Preview, Cursor HUD, `fluid_info_views.rs`). | `BimDeltaHistory` undo wiring, incremental `DirtyRegionTracker` GPU sub-mesh updates in `mesh_builders.rs`, numeric mid-stroke entry, and `Auto-Frame` / `InfoView` / `Walkthrough` UI triggers need full end-to-end connection. | **Completed Fluid BIM UX (`v1.0.3`)**: `< 8 ms` dirty-region GPU updates, dual-speed live Info Views, interactive Polygon → Auto-Frame, numeric entry, spring-damped camera + `WASD` walkthrough. |
| **4** | **Practice-Grade Structural Depth & Auditability** | CSR Sparse 6-DOF frame FEM, SNI 1726 drift, SNI 2847 slab/punching, EigenGate, EigenFlow, 10-case Open V&V (`VV-01..VV-10`). | Practicing engineers need editable loads/releases/diaphragms/cracked modifiers, 2D shell/plate FEM for walls & slabs, 3D Fiber nonlinear `P–M–M`, and transparent step-by-step calculation traces. | Full editable structural properties, 2D shell/plate elements, 3D Fiber-Section nonlinear dynamics + auto-redesign, **Calculation Trace Inspector**, and **30-case Open V&V Suite**. |
| **5** | **Persistence & Crash Recovery** | Autosave relies on `localStorage` + IndexedDB shims inside `index.html`. | Browser `localStorage` size caps threaten large multi-story projects; no explicit crash-recovery dialog or direct disk file watch. | **OPFS + IndexedDB Structured Vault**, versioned recovery snapshots, quota telemetry, and File System Access API direct `.ifcx`/`.eigen.json` save on supported browsers. |
| **6** | **Hardware Readiness & Recovery** | Pure WebGPU (`0% WebGL`) with minimal boot pill. | Users on older browsers, headless GPUs, or encountering WebGPU `DeviceLost` lack actionable diagnostics or seamless GPU state recovery. | **Hardware Readiness Diagnostic**, automatic `DeviceLost` buffer rebuild without losing edits, and 3 adaptive GPU quality tiers (`Ultra` / `Balanced` / `Mobile`). |
| **7** | **Office Submission Readiness** | 29 pure-vector A3 sheets (`S-000`, `S-099`, `S-100`–`S-122`, `S-200`–`S-205`) + Unified Binder. | No customizable firm title block (logo SVG, PE/SKA/IPTB license, revision history), no pre-export sheet preview, limited tabular QTO/BBS formatting. | **Vault Title-Block Profile**, live A3 sheet previewer, print-ready A3 PDF binder, clean `.csv`/`.json` BBS & 5D RAB exports, and automated revision-cloud tracking. |
| **8** | **AI Trust & Collaboration** | `EigenThink 4B` (37 tools, `~3.8 GB` VRAM) + manual `.ifcx-bundle.json` / relay merge. | AI edits lack a visual Plan→Diff→Confirm guardrail; no automated error-hunting peer reviewer; multiplayer lacks real-time live rooms. | **3-Tier Resilient AI**, Preview-Before-Apply diff confirmation, **Adversarial Peer-Reviewer Mode**, and **CRDT + E2E WebRTC P2P Live Rooms**. |

---

## 3. Product Vision, Positioning & Strategic Differentiators

### Vision Statement
> **Make research-grade structural engineering, fluid 3D BIM authoring, and verifiable code-compliant deliverables accessible instantly in any WebGPU browser—with complete client-side data sovereignty and zero software bloat.**

### Strategic Positioning Matrix

| Capability | Legacy Desktop BIM/FEA (Revit / ETABS / Tekla) | Cloud SaaS BIM Viewers | **EigenGraph (Target State)** |
| :--- | :--- | :--- | :--- |
| **Install & Access** | Multi-GB Windows installers, hardware dongles, expensive annual seats | Browser-based, requires account & cloud upload | **Zero-install PWA** (`eigengraph.net`), offline-capable, works on macOS/Windows/Linux/Tablet |
| **Data Privacy** | Local proprietary binaries | Vendor cloud lock-in | **100% Local-First Open IFCX JSON ECS** (0% cloud project upload) |
| **Modeling Ergonomics** | Steep ribbon/dialog friction; slow curved edits | Read-only or basic markup | **Fluid BIM** (*Cities: Skylines II*-grade snap, ghost preview, elastic drag, live physics) |
| **Collapse & Redundancy Screening** | Exhaustive manual `N-1` runs (hours) | None | **EigenGate + EigenFlow** (68.4% faster screening @ 100% safety recall + Woodbury redistribution) |
| **Verification Transparency** | Closed-source black-box manuals | N/A | **Live In-App Open V&V Trust Lab** (`S-099` SHA-256 certificate + OpenSeesPy parity + equation trace) |
| **AI Assistance** | Cloud-only chatbots detached from solver | Cloud prompts | **On-Device WebGPU `EigenThink 4B`** grounded in 37 deterministic Rust tools + Adversarial Peer-Reviewer |

---

## 4. Target Users, Personas & Jobs-to-be-Done (JTBD)

### Persona 1: Practicing Structural Consultant (PE / SKA / IPTB)
- **Profile**: Civil/structural engineer designing 2–30 story RC, composite, or steel buildings in Indonesia (SNI 1726/2847/1727/8460) and international markets (ASCE 7 / ACI 318 / AISC 360 / Eurocode).
- **Core Job**: *"Help me model a realistic building quickly, verify drift, punching shear, member DCR, and progressive collapse redundancy transparently, and issue clean A3 structural drawings + calculation dossiers I can confidently stamp for building permits (PBG/IMB)."*
- **Pain Points**: Fragmented workflow (model in Revit → rebuild in ETABS → check slabs in SAFE → detail in AutoCAD → compile Word/Excel calc report), slow revision cycles, opaque black-box solver warnings.
- **Success Signal**: Completes a 6-story RC frame from footprint to verified `S-100` + `S-200`–`S-205` A3 binder in under 30 minutes with full equation traceability.

### Persona 2: Structural Researcher & Resilience Specialist
- **Profile**: Graduate researcher, university lab, or seismic resilience consultant assessing progressive collapse (`N-1`/`N-2`), FEMA P-58 losses, SSI/liquefaction, and district retrofit portfolios.
- **Core Job**: *"Give me a fast, scriptable, reproducible platform to run EigenGate/EigenFlow screenings, nonlinear dynamic analyses, and probabilistic fragility sweeps backed by peer-reviewed benchmarks."*
- **Pain Points**: Brittle Python/Tcl glue scripts, slow dense matrix inversions, lack of 3D visualization integrated with OpenSees-verifiable outputs.
- **Success Signal**: Runs 30-story sparse FEM + WGSL `@compute` Monte Carlo / `N-1` sweep with deterministic SHA-256 manifest export and `< 2%` variance against OpenSeesPy.

### Persona 3: Concept Architect & Urban Planner
- **Profile**: Architectural designer or feasibility planner evaluating site zoning (`KDB/KLB/GSB`), massing options, solar OTTV / daylighting, and structural feasibility during schematic design.
- **Core Job**: *"Let me sketch fluid curved or rectilinear massing on real terrain, inspect solar/daylight/carbon impacts immediately, and hand a structurally valid IFCX building straight to the structural engineer."*
- **Pain Points**: Early architectural concepts require costly structural rework later because feasibility models lack real physics and code checks.
- **Success Signal**: Generates 3 comparable massing options with OTTV/sDA/carbon scores and converts the winner into a preliminary code-checked `BimProject` in one click.

### Persona 4: BIM Coordinator & Field Construction Engineer
- **Profile**: Multi-discipline BIM manager or site QA/QC engineer coordinating Structure × MEP clashes, revision clouds, rebar cutting schedules (BBS), and field inspections (ITP/NCR) on desktop or tablet.
- **Core Job**: *"Let me merge discipline IFCX layers cleanly, resolve hard Structure × MEP clashes with 3D BCF pins, optimize 12m rebar cutting waste, and inspect pour zones directly on site."*
- **Pain Points**: Heavy desktop-only clash tools, manual rebar waste calculation, broken revision tracking between drawing issues.
- **Success Signal**: Merges Architecture + MEP + Structural `.ifcx` layers, resolves clashes, exports 1D BFD Rebar Cut-List CSV, and logs 3D BCF/QAQC pins on a tablet in the field.

### Persona 5: Civil & Structural Engineering Student / Educator
- **Profile**: Undergraduate/postgraduate engineering student or lecturer teaching structural analysis, reinforced concrete design, seismic dynamics, and BIM.
- **Core Job**: *"Let me explore how changing a beam depth, bracing bay, or soil stiffness immediately changes BMD/SFD/AFD, modal shapes, story drift, and redundancy—on any laptop browser without pirated software."*
- **Pain Points**: Prohibitive commercial licenses, Windows-only lab machines, static textbook diagrams disconnected from 3D behavior.
- **Success Signal**: Opens `eigengraph.net`, runs the 60-second guided interactive model, toggles live Load Path Flow & Modal Animation, and inspects closed-form V&V proofs.

---

## 5. Product Principles & Experience Architecture

### 5.1 The "Simple by Default, Deep on Demand" Principle
EigenGraph must solve the **"31 Studios Paradox"** without deleting a single engineering capability:

1. **Workspace Profiles (Switchable in 1 Click inside Dynamic Island)**:
   - **`Core Structural` (Default for New Users)**: Surfaces only the 5 daily-driver ribbon groups (*Model · Loads & FEM · Code Audits · Detail & DED · Export & V&V*). Reduces initial visual choices by **~70%** while keeping every specialist studio 1 keystroke away via `/` Slash Search or switching profile.
   - **`Architect & Urban`**: Surfaces *Site/Earth · Zoning · Program · Massing · Fluid Authoring · Solar/Daylight · Render/Tour*.
   - **`Resilience & Research`**: Surfaces *EigenGate · EigenFlow · Nonlinear/Time-History · FEMA P-58 GPU MC · SSI/Geotech · District Retrofit · Open V&V*.
   - **`Full AEC Suite (31 Studios)`**: Unlocks the complete 10-category lifecycle ribbon for power users and BIM managers.
2. **Unified 5-Step Golden Path**:

```mermaid
flowchart LR
    A["1. Launch & Site\n(Template, Brief, or Earth Coords)"] --> B["2. Fluid Authoring\n(Snap, Ghost Preview, Auto-Frame)"]
    B --> C["3. Live Physics & Audit\n(Sparse FEM, EigenGate, SNI/ACI)"]
    C --> D["4. Verify & Coordinate\n(Equation Trace, V&V S-099, Clash/BCF)"]
    D --> E["5. Issue & Collaborate\n(DED S-200..S-205, Binder, P2P IFCX)"]
```

### 5.2 First-Time User Experience (FTUE) — 60-Second Time-to-First-Insight
- **Non-Blocking Launchpad Card** (anchored inside the Dynamic Island on first visit only; dismissible permanently via *"Don't show again"*):
  1. **Interactive 60s Quickstart**: Loads a pre-configured 3-story RC corner-lot frame on Living Earth with a 3-step micro-checklist (*① Drag a column/beam with live DCR update → ② Run SNI 1726 Drift & EigenGate Audit → ③ Preview A3 Sheet `S-201` Framing Plan*).
  2. **Start from Curated Template**: 5 one-click parametric engineering templates (2-Story Residential RC, 6-Story Mid-Rise Office, 15-Story Shear-Wall Tower, Steel Portal Warehouse, Curved Podium Mixed-Use).
  3. **Generate from Design Brief**: Launches the 6-stage AI Building Design Agent (`Zoning → Program → Massing → BIM`).
  4. **Open Local `.ifcx` / `.eigen.json` or Blank Site**: Direct file picker or geocode coordinates on Living Earth.
- **Zero Empty-State Dead Ends**: Every engineering studio deck must display clear status context (*"Model ready: 24 beams, 16 columns — Run Audit"*) or a 1-click prerequisite action (*"No MEP ducts routed yet — Auto-Route MEP"*) instead of blank tables or cryptic zeros.

### 5.3 Responsive Cross-Device Contract & Touch Ergonomics
Strictly honoring [`docs/UI_ARCHITECTURE.md`](UI_ARCHITECTURE.md) across all viewports:
- **Desktop (`>= 960px`, e.g., `1280×800`)**: Full keyboard+mouse precision (`Shift`, `Alt` snap bypass, `Tab` wall justify, `PageUp`/`PageDown` elevation step, `F` focus, `WASD` walkthrough, `/` command bar).
- **Tablet (`640–960px`, e.g., `768×900`)**: Touch-optimized tile hit targets (`>= 44×44 px` logical touch zones inside horizontal ribbon trays), pinch-to-zoom, two-finger orbit/pan, touch-friendly floating precision keypad for entering exact lengths/angles.
- **Mobile (`< 640px`, e.g., `390×844`)**: Inspection, field QA/QC, BCF pinning, AI chat, and sheet-review first layout; Dynamic Island auto-collapses to a compact bottom capsule (`<= 56 px` resting height) with zero horizontal overflow verified by automated layout tests.

---

## 6. Detailed Functional Requirements (MoSCoW Prioritized)

> **Priority Key**: **P0 (Must-Have for Great Production App)** · **P1 (High-Impact Differentiation)** · **P2 (Ecosystem & Horizon Expansion)**

### FR-1: Onboarding, Project Vault & Crash-Safe Local Persistence
| ID | Requirement | Priority | Acceptance Criteria |
| :--- | :--- | :---: | :--- |
| **FR-1.1** | **60-Second Guided Launchpad & 5 Curated Templates** | **P0** | New users without a saved workspace see the compact Launchpad inside the Dynamic Island; choosing any template loads a structurally valid, FEM-solvable `BimProject` in `< 500 ms`. |
| **FR-1.2** | **Workspace Profile Switcher** | **P0** | 1-click profile toggle (`Core Structural`, `Architect & Urban`, `Resilience & Research`, `Full 31-Studio Suite`) persisted locally; `/` Slash Commands remain universally accessible across all profiles. |
| **FR-1.3** | **OPFS + IndexedDB Structured Vault & Crash Recovery** | **P0** | Replace `localStorage`-bound autosave with OPFS/IndexedDB binary/JSON chunks supporting `>= 100 MB` projects; keep rolling 10-version recovery checkpoints; show explicit *"Restore Unsaved Session"* banner after unexpected tab close. |
| **FR-1.4** | **Direct Disk Sync (File System Access API / Native FS)** | **P1** | On Chromium desktop & native builds, users can bind a local folder or `.ifcx`/`.eigen.json` file for `Ctrl/Cmd+S` in-place saves without repeated browser downloads; Safari/Firefox gracefully fall back to Blob export. |
| **FR-1.5** | **Storage Quota & Integrity Telemetry** | **P1** | Vault deck displays live browser storage usage (`MB used / quota`), SHA-256 checksum status per project, and 1-click `.eigen.json` backup export. |

### FR-2: Fluid BIM Authoring & Real-Time Interactive Viewport (Fluid BIM Stage 3)
| ID | Requirement | Priority | Acceptance Criteria |
| :--- | :--- | :---: | :--- |
| **FR-2.1** | **Dirty-Region Incremental WebGPU Mesh Rebuilds** | **P0** | Editing or dragging a node/wall/beam rebuilds only touched elements and incident junctions in `mesh_builders.rs`, achieving `< 8 ms` mesh-update latency on a 15-story building. |
| **FR-2.2** | **Dual-Speed Live Reactive Info Views** | **P0** | Real-time colorized 3D lenses (`DCR Heatmap`, `Load Path Flow`, `EigenGate Stability`, `SNI Compliance`, `Live Cost/Carbon Delta`, `Clash X-Ray`) update at interactive frame rate via fast local estimation during drag, followed by debounced (`<= 250 ms`) full CSR Sparse PCG exact reconciliation on release. |
| **FR-2.3** | **Polygon → Auto-Frame Structural Generator** | **P0** | Users trace any polygonal/curved footprint on site terrain; live preview displays suggested column grids, beams, slabs, footings, and preliminary max DCR/kgCO₂e before committing as atomic `BimDelta` elements. |
| **FR-2.4** | **Direct Numeric Keyboard Entry Mid-Stroke** | **P0** | While drawing a wall, beam, curve, or dragging a gizmo, typing numbers (`6.5`, `@45`, `R12`) directly updates the Cursor HUD Pill and locks exact engineering dimensions on `Enter`. |
| **FR-2.5** | **Spring-Damped Camera, Quick-Focus (`F`) & Walkthrough (`WASD`)** | **P1** | Smooth critically-damped camera transitions between presets/views, `F` frames selected elements or building extents, orthographic Top/Front/Side view cube locks, and 1.65 m eye-level `WASD` + mouse-look walkthrough mode. |
| **FR-2.6** | **Full `BimDeltaHistory` Integration Across All Authoring Tools** | **P0** | All Fluid BIM tools (draw, curve, elastic node drag, upgrade brush, smart bulldoze, bay fill, AI mutations) commit coalesced `BimDelta` entries so `Ctrl/Cmd+Z` / `Ctrl/Cmd+Y` is instant and memory-bounded (`< 16 MB` for 200+ ops). |

### FR-3: Auditable Core Structural Analysis & Nonlinear Mechanics
| ID | Requirement | Priority | Acceptance Criteria |
| :--- | :--- | :---: | :--- |
| **FR-3.1** | **Full Editable Structural Modeling Controls** | **P0** | Live Properties Inspector exposes editable Load Patterns (`DL`, `SDL`, `LL`, `E`, `W`), custom Load Combinations, Area/Line/Point loads, Rigid/Semi-Rigid Diaphragm toggles, Member End Releases (`Mx/My/Mz` pinned/fixed), Rigid End Offsets, and SNI 2847 / ACI 318 Cracked Section Modifiers (`0.35 Ig` beams, `0.70 Ig` columns/walls) persisted in native IFCX. |
| **FR-3.2** | **Step-by-Step Member Calculation Trace Inspector** | **P0** | Clicking any DCR badge, story drift check, or slab punching check opens a deterministic Calculation Trace displaying governing load combination, code clause citation (e.g., *SNI 2847:2019 §22.6.5.2*), symbolic formula, substituted numerical values, and safety ratio—exportable directly into Sheet `S-100`. |
| **FR-3.3** | **2D Shell / Plate Finite Elements (MITC4 / DKT)** | **P1** | Mesh slabs, shear walls, and mat foundations into 2D shell/plate elements coupled directly into `sparse_fem` CSR assembly and WGSL `@compute` PCG, validating Kirchhoff/Mindlin plate bending and in-plane membrane shear benchmarks. |
| **FR-3.4** | **3D Nonlinear Fiber-Section (`P–M–M`) & Dynamic Integration** | **P1** | Implement discretized concrete (Mander confined/unconfined) + rebar (Menegotto–Pinto) fiber sections, geometric `P-Δ` corotational stiffness, Newmark-β nonlinear time-history integration, and ASCE 7 / SNI 1726 11-pair ground-motion suite scaling. |
| **FR-3.5** | **Closed-Loop Multi-Objective Auto-Redesign** | **P1** | Automated sizing loop adjusting RC sections/rebar or steel profiles to satisfy `DCR <= 1.0`, Strong-Column Weak-Beam (`SCWB >= 1.2`), SNI 1726 story drift, and punching shear while minimizing embodied carbon (`kgCO₂e`) and cost—presented as a diffable proposal with 1-click apply or revert. |

### FR-4: Open Verification & Validation (V&V) Trust Lab
| ID | Requirement | Priority | Acceptance Criteria |
| :--- | :--- | :---: | :--- |
| **FR-4.1** | **Expand V&V Benchmark Suite to 30 Canonical Cases (`VV-01`..`VV-30`)** | **P0** | Cover: (a) Closed-form statics & Timoshenko/Euler beams, (b) 2D shell/plate bending, (c) Modal & Rayleigh/CQC response spectrum, (d) CSR Sparse CPU vs WGSL `@compute` vs Dense parity, (e) SNI 1726/2847, ACI 318, AISC 360, Eurocode 2/8 clause checks, (f) EigenGate ARI & SVD mechanism traps, (g) EigenFlow Woodbury & Fiber nonlinear OpenSeesPy golden references. |
| **FR-4.2** | **Strict CI Accuracy Gates** | **P0** | CI fails any PR if analytical relative error exceeds `0.5%` or OpenSeesPy reference relative error exceeds `2.0%`. |
| **FR-4.3** | **Live V&V Report & Certified Sheet `S-099`** | **P0** | Users can run all 30 checks locally in `< 2 s` via `Settings -> V&V Trust Lab` or `/vv-cert`, inspect per-case expected vs. measured metrics, and export SHA-256 signed Sheet `S-099` plus `docs/VV_REPORT.md`. |

### FR-5: Office-Ready Pure-Vector Deliverables (`S-000`–`S-205`) & Custom Branding
| ID | Requirement | Priority | Acceptance Criteria |
| :--- | :--- | :---: | :--- |
| **FR-5.1** | **Customizable Engineering Title-Block Profile** | **P0** | Store firm name, pure-vector SVG firm logo, project number, engineer of record, license number (PE / SKA / IPTB), checker name, and revision log in Vault; auto-stamp across all sheets `S-000`–`S-205`. |
| **FR-5.2** | **Interactive In-App Vector Sheet Preview & Print-to-PDF Binder** | **P0** | Before downloading, users pan/zoom any generated A3 sheet (`S-000`..`S-205`) cleanly inside the workspace and trigger 1-click A3 landscape print-to-PDF from `/binder` with exact ISO 128 line weights and `0` overlapping text labels. |
| **FR-5.3** | **Structured Tabular & Construction Schedule Exports** | **P1** | Clean RFC-4180 `.csv` and typed `.json` exports for: (a) Member Design Summary, (b) SNI 2847 Rebar BBS + 1D BFD Cut-List (`12.0 m` / `6.0 m` stock bars with waste %), (c) 5D BOQ/RAB Quantity Take-Off, and (d) 3D Clash / BCF Issue Register. |
| **FR-5.4** | **Automated IFCX Revision Clouds & Issue Sets** | **P1** | Comparing any two IFCX checkpoints automatically places ISO scalloped revision clouds + `Δ` tags on modified beams, columns, slabs, and footings in Sheets `S-200`–`S-205` and records the revision row in the title block. |

### FR-6: Local-First Multi-Discipline IFCX Collaboration
| ID | Requirement | Priority | Acceptance Criteria |
| :--- | :--- | :---: | :--- |
| **FR-6.1** | **Component-Level CRDT over IFCX ECS** | **P1** | Concurrent edits to distinct IFCX attributes (e.g., Architect moving an opening while Structural Engineer resizes a column rebar cage) merge deterministically with zero data loss and full causal history. |
| **FR-6.2** | **E2E-Encrypted WebRTC P2P Live Rooms** | **P1** | Teams join a room via ephemeral signaling token with E2E encryption; live 3D peer cursors, soft element reservation badges, and inline 3D BCF review threads sync peer-to-peer with `0%` server-side BIM persistence. |
| **FR-6.3** | **Visual 3-Way IFCX Merge & Governance Seal** | **P0** | Side-by-side 3D color-coded visual diff (Added / Modified / Deleted / Conflict) with per-element resolution (`KeepLocal` / `KeepIncoming` / `KeepBothLayered`) and SHA-256 checkpoint approval seals. |

### FR-7: Trustworthy On-Device AI (`EigenThink 4B`) & Adversarial Peer-Reviewer
| ID | Requirement | Priority | Acceptance Criteria |
| :--- | :--- | :---: | :--- |
| **FR-7.1** | **3-Tier Resilient AI Execution Hierarchy** | **P0** | Tier 1: Instant deterministic local command/NL router (`0 MB`, `< 5 ms`); Tier 2: On-device WebGPU `EigenThink (Qwen 3.5 4B)` with pre-flight VRAM check (`>= 4 GB`) and R2-cached opt-in download; Tier 3: Optional user-supplied Gemini API key. |
| **FR-7.2** | **Plan → Diff Preview → Confirm Guardrail** | **P0** | Every AI action that mutates geometry, sections, or loads renders a structured summary + 3D ghost highlight before execution (unless user enables Fast Mode), and commits as one atomic `BimDelta` undo step. |
| **FR-7.3** | **Adversarial Peer-Reviewer Mode** | **P1** | 1-click solver-backed audit that deliberately hunts hidden engineering flaws—kinematic mechanism traps, disconnected nodes, missing diaphragms, weak-column/strong-beam ratios, soft stories, excessive torsion (`1a`/`1b`), slab punching failures, and hard MEP clashes—dropping severity-ranked clickable 3D BCF pins. |
| **FR-7.4** | **Deterministic Citation Grounding Contract** | **P0** | AI engineering explanations must bind every numeric claim (`DCR`, `ARI`, drift ratio, `T1`, punching ratio) directly to the live Rust tool JSON output and design-code clause; ungrounded numeric guesses are blocked at the prompt/formatter layer. |

### FR-8: Extensibility, Visual Scripting & Specialized Domains (`v1.1.0+`)
| ID | Requirement | Priority | Acceptance Criteria |
| :--- | :--- | :---: | :--- |
| **FR-8.1** | **`EigenGraph Flow` Visual Parametric Scripting** | **P2** | Deterministic DAG node editor generating parametric diagrids, space trusses, shell roofs, and curved framing directly into IFCX, with graph nodes exposed as callable `EigenThink` tools. |
| **FR-8.2** | **Sandboxed WASM Plugin SDK** | **P2** | Signed local WASM plugin interface enabling firms and universities to add custom national codes, proprietary section catalogs, or custom A3 pure-vector sheets without recompiling EigenGraph. |
| **FR-8.3** | **Multi-Material & Infrastructure Expansion** | **P2** | Native code checks & detailing for Mass Timber (CLT/Glulam), Confined Masonry (SNI), and parametric PC-I / Box Girder Bridges (`IfcBridge` with moving-load influence envelopes). |
| **FR-8.4** | **Mobile Field WebXR AR Overlay** | **P2** | Align 3D rebar cages, MEP sleeves, and BCF QA/QC waypoints onto physical site formwork via browser WebXR linked directly to `field_fabrication.rs` ITP/NCR logs. |

---

## 7. System Architecture & Technical Non-Functional Requirements (NFRs)

### 7.1 Target Runtime & Data-Flow Architecture

```mermaid
flowchart TD
    UI["Unified Responsive Dynamic Island\n(Workspace Profiles · FTUE · Layers 1..5 · Slash /)"]
    VP["Pure WebGPU 3D Viewport (wgpu + WGSL)\n(Dirty-Region Mesher · Live Info Views · Ghost Preview · Camera)"]
    AI["3-Tier AI Orchestrator\n(Local Router · EigenThink 4B WebGPU · Optional Gemini)\n+ Plan/Diff Guardrail + 37 Deterministic Rust Tools"]
    BIM["Topological BIM & Undo Kernel\n(AlignmentCurve · BimTopologyGraph · BimDeltaHistory)"]
    SOLVER["Physics & Code Engine\n(CSR Sparse FEM · Shell/Plate · WGSL @compute · EigenGate · EigenFlow · Fiber NL)"]
    VV["Open V&V Trust Lab & Calculation Trace\n(30 Canonical Checks · OpenSeesPy Parity · Sheet S-099)"]
    OUT["Pure-Vector Deliverables Engine\n(ISO 128 DED S-200..S-205 · S-000..S-122 · Custom Title Block · CSV/Binder)"]
    STORE["Local-First Persistence & P2P\n(Native IFCX ECS · OPFS/IndexedDB Vault · CRDT + WebRTC P2P)"]

    UI --> VP
    UI --> AI
    AI --> BIM
    AI --> SOLVER
    UI --> BIM
    BIM --> VP
    BIM --> SOLVER
    SOLVER --> VP
    SOLVER --> VV
    BIM --> OUT
    SOLVER --> OUT
    VV --> OUT
    BIM <--> STORE
    OUT --> STORE
```

### 7.2 WASM Bundle Size & Cold-Start Budget (Critical NFR)
Cloudflare Workers enforces a hard **`25 MiB`** static asset limit (already guarded in `.github/workflows/deploy.yml`). To preserve generous headroom for future releases and fast mobile loading:
- **Raw `.wasm` Budget**: **`<= 20.0 MiB`** hard target (alert warning at `18.0 MiB`, CI failure at `22.0 MiB` — well below the `25 MiB` platform ceiling).
- **Gzipped `.wasm` Budget**: **`<= 6.0 MiB`**.
- **Concrete Execution Levers**:
  1. **Retire Duplicated Legacy Non-Spatial Views**: Consolidate the 15 standalone legacy view structs in `src/app.rs` (`8,497` LOC) and obsolete Phase 32–35 gates in `src/features.rs` (`1,178` LOC) into the unified Spatial Workspace Ribbon/Overlay architecture while preserving all 15 `NavigationPillar` capabilities in navigation and slash commands.
  2. **Enable `wasm-opt` Release Optimization**: Replace `data-wasm-opt="0"` in `index.html` with CI-verified `wasm-opt -Oz` (or `-Os` benchmarked for speed vs. size) and run `twiggy` size audits at every milestone.
  3. **Modularize `index.html`**: Extract the `3,636`-line inline JavaScript bridges (Vault/OPFS, WebLLM, WebSocket, WebRTC) into versioned ES modules (`assets/js/`) with clean TypeScript/JSDoc contracts.

### 7.3 Codebase Modularity & Maintainability Budget
No active production source file should become an unmaintainable bottleneck. Refactor the largest current monoliths incrementally during `v1.0.3`–`v1.0.4` toward a **`<= 2,000` LOC per file** guideline:
- `src/views/spatial_workspace/commands.rs` (`9,429` LOC) → split by command domain (`authoring_cmds`, `analysis_cmds`, `deliverable_cmds`, `viewport_cmds`, `collab_cmds`).
- `src/views/webgpu_earth/mesh_builders.rs` (`9,061` LOC) → split into `dirty_cache.rs`, `bim_meshes.rs`, `analysis_overlays.rs`, `terrain_city_meshes.rs`.
- `src/app.rs` (`8,497` LOC) → separate `lifecycle.rs`, `autosave_vault.rs`, `spatial_dispatch.rs`, `export_handlers.rs`.
- `src/core/bim.rs` (`8,459` LOC) → split element primitives, geometry/CSG, and serialization/migration.
- `src/views/universal_canvas/mod.rs` (`7,666` LOC) → decouple 3D viewport state from legacy 2D sketch state.

### 7.4 Runtime Performance SLOs
| Metric | Desktop Target (Integrated GPU) | Tablet / Mobile Target |
| :--- | :--- | :--- |
| **Boot Splash First Paint** | `< 400 ms` | `< 600 ms` |
| **Time-to-Interactive (Cached PWA)** | `< 2.5 s` | `< 4.0 s` |
| **Time-to-Interactive (Cold 50 Mbps)** | `< 6.0 s` | `< 8.5 s` |
| **Interactive Frame Rate (15-Story Building)** | `60 FPS` sustained | `>= 30 FPS` sustained |
| **Dirty-Region Drag Mesh Rebuild** | `< 8 ms` | `< 16 ms` |
| **CSR Sparse PCG Solve (6-Story, ~600 DOFs)** | `< 150 ms` | `< 350 ms` |
| **CSR Sparse PCG Solve (30-Story, ~3,000+ DOFs)** | `< 800 ms` (CPU) / `< 150 ms` (WGSL `@compute`) | `< 1,500 ms` |
| **Full 6-Sheet DED Export (`S-200`–`S-205`)** | `< 500 ms` | `< 1,200 ms` |
| **Undo Stack RAM Cap (`200` `BimDelta` Ops)** | `< 16 MB` | `< 16 MB` |

### 7.5 WebGPU Compatibility, Hardware Diagnostics & Graceful Recovery
- **Pre-Boot WebGPU Readiness Screen**: If `navigator.gpu` or adapter creation fails, display a clear, non-technical diagnostic card showing detected browser/OS, exact minimum supported versions (Chrome/Edge 113+, Safari 26+, Firefox 141+), hardware-acceleration fix instructions, and a 1-click **"Copy Diagnostic Report"** button.
- **Automatic `DeviceLost` Recovery**: Catch `wgpu` device-lost events, preserve the live in-memory `BimProject` + `BimDeltaHistory` + Vault state, auto-save an emergency snapshot to OPFS/IndexedDB, re-request the adapter/device, and rebuild GPU pipelines cleanly with a subtle toast notification.
- **Adaptive GPU Quality Presets**: Auto-select `Ultra` (2048px PCF shadows + outlines), `Balanced` (1024px shadows), or `Mobile / Low-VRAM` (shadows off, simplified AA) based on `wgpu::AdapterInfo` & frame-time telemetry, overridable in `Settings`.

### 7.6 Security, Privacy & Accessibility
- **Zero-Trust Local Privacy**: Strict Content-Security-Policy (CSP), zero third-party analytics trackers, zero automatic external network calls except explicit user-triggered features (R2 `EigenThink` weights, optional Gemini API, optional WebRTC signaling/SHM WebSocket).
- **Cryptographic Integrity**: Every checkpoint, `.ifcx-bundle.json`, V&V manifest (`S-099`), and engineering binder carries a deterministic SHA-256 provenance digest.
- **Accessibility & Ergonomics**: WCAG AA contrast across Cloudflare Dark and Engineering Daylight themes, full keyboard navigation (`Tab`, `Esc`, `/`, `F`, `Ctrl/Cmd+Z/Y`), colorblind-safe viridis/okabe-ito palettes available for DCR/drift heatmaps, and clear non-color status badges (`PASS` / `WARN` / `FAIL`) alongside color ramps.
- **Language Policy**: 100% professional Civil & Structural Engineering English across codebase, UI, docs, and engineering deliverables (per `AGENTS.md`), paired with bilingual **English & Indonesian** conversational support inside `EigenThink` AI chat and native Indonesian design codes (`SNI 1726`, `SNI 2847`, `SNI 1727`, `SNI 8460`, `SNI 6389`).

---

## 8. Phased Release Roadmap (`v1.0.2` → `v1.1.0`)

Aligned strictly with the **10-update sequential patch cadence** (`AGENTS.md`):

| Release | Theme | Core Deliverables & Exit Gate |
| :--- | :--- | :--- |
| **`v1.0.2`** | **Fluid BIM Stage 3: Tactile Feel & Live Physics** | Dirty-region GPU mesh rebuilds (`< 8 ms`), dual-speed reactive Info Views (`DCR`, `Load Path`, `EigenGate`, `SNI`, `Cost/Carbon`, `Clash X-Ray`), Polygon → Auto-Frame generator, numeric mid-stroke entry, spring-damped camera + `WASD` walkthrough, full `BimDelta` coverage, zero-overflow audit. |
| **`v1.0.3`** | **Effortless UX, FTUE, Vault & GPU Resilience** | 60-second Launchpad + 5 curated starter templates, Workspace Profiles (*Core Structural* default vs *Arch* / *Resilience* / *Full 31-Studio*), OPFS + IndexedDB crash-safe Vault + direct disk save, WebGPU Readiness Diagnostic + `DeviceLost` auto-recovery + adaptive GPU quality tiers, Custom Engineering Title-Block Profile & interactive A3 Sheet Preview. |
| **`v1.0.4`** | **Architecture Slimming & Auditable Engineering Core** | Retire duplicated legacy non-spatial view weight, enable `wasm-opt` (`<= 20 MiB` raw WASM gate), split top 5 monolith files (`app.rs`, `commands.rs`, `mesh_builders.rs`, `bim.rs`, `universal_canvas/mod.rs`), externalize `index.html` JS modules, editable structural properties (loads/diaphragms/releases/cracked modifiers), and Step-by-Step Member Calculation Trace Inspector. |
| **`v1.0.5`** | **High-Order Mechanics & 30-Case Open V&V** | 2D Shell/Plate FEM coupled into CSR Sparse + WGSL `@compute`, 3D Fiber-Section (`P–M–M`) nonlinear + Newmark-β + 11-pair ground-motion suite + Closed-Loop Auto-Redesign, expanded 30-case Open V&V Trust Lab (`< 0.5%` analytical / `< 2.0%` OpenSeesPy CI gates) + published `docs/VV_REPORT.md`, CSV BBS/BOQ exports. |
| **`v1.0.6`** | **Trustworthy AI, P2P Multiplayer & Public Contract Freeze** | 3-tier resilient AI + Plan-Diff-Confirm guardrail + Adversarial Peer-Reviewer Mode, Component-Level CRDT over IFCX ECS + E2E-encrypted WebRTC P2P Live Rooms, Visual 3-Way IFCX Merge Inspector, and frozen public contracts (`IFCX` namespaces, `EIGEN-IFCX-COLLAB-1.0`, Tool Registry, Sheets `S-000`–`S-205`). |
| **`v1.1.0`** | **Ecosystem, Visual Scripting & Field Expansion** | `EigenGraph Flow` DAG visual scripting, Sandboxed WASM Plugin SDK, Mass Timber (CLT/Glulam) + Confined Masonry (SNI) + Parametric Bridges (`IfcBridge`), and Mobile Field WebXR AR Rebar/MEP Overlay. |

---

## 9. Success Metrics & Release Quality Gates

### 9.1 Product & User Experience KPIs
- **Time-to-First-Solved-Model (TTFSM)**: `<= 60 seconds` for a first-time user from landing on `eigengraph.net` to running a live FEM/Drift/EigenGate check.
- **Onboarding Completion Rate**: `>= 75%` of first-time users who start the 60s Quickstart complete all 3 micro-steps.
- **First-Session Deliverable Export Rate**: `>= 35%` of active engineering sessions preview or export at least one pure-vector sheet (`S-100`, `S-200`–`S-205`, `S-099`, or `/binder`).
- **Core Navigation Efficiency**: `<= 3` clicks (or `1` `/` command) to reach any daily structural task in `Core Structural` workspace profile.

### 9.2 Engineering Trust & Accuracy KPIs
- **Open V&V Suite Pass Rate**: **`100%`** (`30/30` cases passing on every release build).
- **Numerical Parity**: `< 0.5%` max relative error on closed-form analytical benchmarks; `< 2.0%` max relative error vs. independent OpenSeesPy reference models.
- **Mechanism Safety Recall**: **`100.0%`** detection of kinematic mechanism traps via EigenGate SVD Spectral Kinematic Guard.
- **Zero-Raster & Zero-Overflow Compliance**: `0` raster `<image>` tags in all 29+ pure-vector sheets; `0` horizontal overflow failures across `390×844`, `768×900`, and `1280×800` responsive test harnesses.

### 9.3 Platform Engineering KPIs
- **WASM Artifact Size**: Raw `.wasm <= 20 MiB`, gzipped `<= 6 MiB` (enforced in GitHub Actions).
- **CI Green Velocity**: Full `cargo test --lib` + `wasm32` release build + PWA parity + V&V tolerance gates green before every `10/10` deployment to Cloudflare Workers.
- **Crash-Free Session Recovery**: `>= 99.9%` zero-data-loss recovery via OPFS/IndexedDB checkpoints.

---

## 10. Risk Register & Mitigation Strategy

| Risk | Likelihood | Impact | Mitigation Strategy |
| :--- | :---: | :---: | :--- |
| **Breaching Cloudflare Workers `25 MiB` WASM Ceiling** | High | Critical | Retire legacy non-spatial view duplication in `v1.0.4`, enable `wasm-opt -Oz`, enforce `22 MiB` CI ceiling + `twiggy` size diffs on every release. |
| **Feature Fatigue / "31 Studios" Overwhelm** | High | High | Default to `Core Structural` Workspace Profile (`~70%` reduced initial surface), launch 60s FTUE + templates, keep specialist studios discoverable via `/` and Profile switcher. |
| **WebGPU Browser/Driver Fragmentation (Safari/Linux/Mobile)** | Medium | High | Implement pre-boot Hardware Readiness screen, `DeviceLost` auto-recovery, and adaptive GPU quality presets; keep pure-Rust CPU Block-Jacobi PCG fallback for all `@compute` workloads. |
| **Resistance to 100% IFCX-Only Workflow in Legacy DWG/STEP Offices** | Medium | High | Double down on **submission-ready pure-vector A3 PDF/SVG DED (`S-200`–`S-205`)**, customizable firm title blocks, clean **CSV BBS & 5D RAB** exports, and self-contained `.ifcx-bundle.json` viewers—delivering immediate practical office value without compromising the IFCX-first architecture. |
| **`EigenThink 4B` VRAM Exhaustion (`~3.8 GB`) on Thin Laptops / Mobile** | Medium | Medium | Gate local LLM download behind pre-flight GPU memory heuristics, default seamlessly to Tier-1 zero-download deterministic command router, and offer opt-in Gemini API fallback. |
| **Unverified Code Checks Undermining PE/SKA Trust** | Low | Critical | Ship Step-by-Step Calculation Trace Inspector (`FR-3.2`) + 30-case Open V&V Trust Lab (`FR-4.1`) + Adversarial Peer-Reviewer (`FR-7.3`) so every number is auditable back to code equations. |

---

## 11. Explicit Non-Goals (Scope Boundaries)

To keep EigenGraph fast, focused, and architecturally coherent, the following are explicitly **out of scope**:

1. **No Mandatory Cloud Accounts or Server-Side BIM Hosting**: User structural models and `.ifcx` files will never require uploading to EigenGraph-owned cloud databases.
2. **No Legacy STEP IFC (`IFC2x3`/`IFC4`/`IFC4.3`) or DXF Engines**: Active Spatial workflows remain 100% native IFCX (IFC 5) + Pure-Vector SVG/HTML5 + structured CSV/JSON.
3. **No WebGL / GLSL Fallback Renderer**: Graphics engineering stays 100% Pure WebGPU (`wgpu` + WGSL) to avoid dual-shader maintenance debt.
4. **No External Raster Basemaps or Tile Servers**: Terrain, cities, water, and engineering drawings remain 100% procedural/vector.
5. **No Game Economy or Artificial Friction**: Despite adopting fluid direct-manipulation ergonomics, EigenGraph will never include fictitious currencies, XP trees, or non-engineering gamification.

---

## 12. Immediate Next Actions (Execution Handoff)

1. **Kick off `v1.0.3` (`1/10` → `10/10` sequentially)**: Complete Fluid BIM Stage 1–3 wiring (`BimDeltaHistory` undo, incremental `DirtyRegionTracker` GPU sub-mesh updates, numeric mid-stroke entry, and `Auto-Frame` / `InfoView` / `Walkthrough` UI), then deliver the 60-second Launchpad + Workspace Profiles (`FR-1.1`, `FR-1.2`), OPFS/IndexedDB crash-safe Vault (`FR-1.3`), WebGPU diagnostics + `DeviceLost` recovery (`Section 7.5`), Custom Title-Block Profile (`FR-5.1`), and interactive A3 Sheet Previewer + CSV BBS/BOQ exports (`FR-5.2`, `FR-5.3`).
2. **Prepare `v1.0.4` Architecture Slimming Early**: Run a `twiggy` + WASM byte baseline audit early in `v1.0.3` so the `20 MiB` budget is locked before splitting monoliths and adding 2D Shell FEM and 3D Fiber Nonlinear mechanics in `v1.0.5`.
