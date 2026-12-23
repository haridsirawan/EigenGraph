# EigenGraph User Guide

A practical workflow guide for **EigenGraph** — the Pure-Rust, WebGPU, and native IFCX (IFC 5) spatial structural & civil engineering workstation at [eigengraph.net](https://eigengraph.net/).

---

## 1. Requirements & Local-First Privacy

- **Supported Browsers**: Any WebGPU-capable browser over HTTPS (Chrome/Edge 113+, Safari 26+, or Firefox 141+).
- **100% Client-Side Project Data**: All BIM models, `.ifcx` layers, Vault archives, structural calculations, and SVG dossiers stay strictly local on your device.
- **Optional Local AI (`EigenThink Qwen 3.5 4B`)**: Runs on your device GPU via WebGPU (`~3.8 GB VRAM`, cached in IndexedDB). Static read-only model shards may be fetched from Cloudflare R2 (`https://models.eigengraph.net/eigenthink-4b/`); no user project data is uploaded.

---

## 2. Navigating the Dynamic Island

EigenGraph renders a single edge-to-edge 3D Living Earth viewport governed by one floating **Dynamic Island** capsule that adapts smoothly across **Desktop (`>= 960px`)**, **Tablet (`640–960px`)**, and **Mobile (`< 640px`)**:

- **Layer 1 (Categorized Ribbon Deck)**: Top-level engineering lifecycle tabs (Modeling, Analysis, Drafting, GIS/City, Deliverables, Export, and Vault).
- **Layer 2–5 (Fixed-Height Studio & Overlay Ribbon Decks)**: Clicking any studio or overlay (`Settings`, `Project Browser`, `Properties`, `View Modes`, `Vault`, or any of the 31 engineering studios) slides horizontally into a compact `106.0px` ribbon tray with a shared Row A breadcrumb header (`[< Back] | <Icon> <Title> ... [× Done] [⚙] [↓]`).
- **Unified `Esc` / `Back` Unwinding**:
  - Pressing `Escape` (or clicking `Back`) unwinds cleanly: `Layer 5 → Layer 4 → Layer 3 → Layer 2 → Layer 1`.
  - When **Slash Commands (`/`)** are active, `/` always takes top focus precedence; pressing `Esc` exits Slash mode back to the Ribbon Deck.
  - Explicitly opened engineering studios stay active even when a 3D element is selected.

---

## 3. End-to-End Structural Workflow

### Step 1 — Site & Living Earth Setup
- Pan/orbit/zoom directly on the 3D WebGPU Earth globe (`VectorEarthTheme::CityDaylight` by default).
- Open **City-to-BIM Hub** (or use **Real-World Earth**) to geocode coordinates, stream DEM terrain contours and OSM buildings/roads, and grade a building pad.
- Alternatively, launch the **AI Building Design Agent** (`Zoning → Program → Massing → Mass-to-BIM`) to synthesize a full parametric `BimProject` from an RFP brief.

### Step 2 — Fluid BIM Authoring & Manipulation
- Use **Fluid Authoring** (`Straight`, `SimpleCurve`, `ComplexBezier`, `ContinuousChain`, `GridBayFill`, `UpgradeReplace`) with magnetic multi-snap (`SE/SM/SC/SG/⊥/∠`, `Alt` bypass), translucent **Ghost Preview**, `PageUp`/`PageDown` elevation stepping, `Tab` wall-justification cycling, and **Smart Bulldoze** load-path safety previews.
- Use **3D Grids & Level Elevations** (`/datum`, `/level`) to add/move X/Y grids and adjust story elevations.
- Select elements in 3D (Shift-click or marquee box-select) to open **Live Properties & Smart Inspector**, drag the **3D XYZ / `RotZ` Gizmo**, or run `/rotate`, `/mirror`, `/split`, and `/brace`.
- Toggle **3D SNI 2847 Rebar Cages** (`/rebar-3d`) and **Concrete X-Ray** (`/xray-concrete`), or use **3D Section Box** cuts to inspect interior framing.

### Step 3 — Structural Analysis, Redundancy & Code Audits
- **CSR Sparse 6-DOF FEM & WebGPU `@compute` (`/solver-bench`)**: Automatically routes large models (`>= 360` free DOFs) through zero-dense `O(nnz)` CSR Block-Jacobi PCG (`FemSolver::solve_sparse`) and optional WebGPU `@compute` mixed-precision solvers; inspect 3D `BMD`/`SFD`/`AFD` force ribbons, **Force Station Inspector** (`/station`), and custom applied loads (`/loads`).
- **EigenGate (Linear Pre-Analysis)**: Evaluates 3-channel `ARI` (kinematic stiffness, cross-section capacity, deformation control) with Sherman–Morrison `N-1`, rank-2 Woodbury `N-2`, and the SVD Spectral Kinematic Guard.
- **EigenFlow (Non-Linear Post-Yield)**: Traces `P1 → P2` alternative load paths, progressive collapse cascades (`N-k` with UFC 4-023-03 DIF), and site-coupled pushover / ATC-40 ADRS capacity curves.
- **SNI 1726 Story Drift & Irregularity (`/drift`)**: Evaluates inter-story drift (`Δa/h` across Risk Categories `I/II`, `III`, `IV`), torsional irregularity (`1a`/`1b` + `Ax`), soft-story stiffness ratios, and `P-Δ` stability `θ`.
- **SNI 2847 Slab Deflection & Punching Audit (`/slab-audit`)**: Evaluates Branson's `Ie` deflection (`L/240` / `L/360`), Gergely–Lutz flexural crack widths (`wk`), and two-way critical punching-shear perimeters (`b0` at `d/2`) across both columns and footings (coupled to factored `1.2*DL + 1.6*LL`).

### Step 4 — Visualization, Review & Deliverables
- **Architectural Polish**: Adjust sun azimuth/altitude (`/sun`), real-time `06:00–18:30` sun-path timelapse (`/timelapse`), PBR glazing reflectivity (`/glaze`), WGSL edge/crease outlines (`/outlines`), saved camera presets (`/cam`), and smooth camera flythrough tours (`/tour`).
- **3D Review Pins (BCF/IFCX)**: Pin review issues in 3D ENU coordinates (`/pin add`, `/pin critical`, `/pin resolve`, `/pin ifcx`) stored non-destructively in `eigengraph::annotation::review_pins_bcf`.
- **Pure-Vector Archival Sheets (`S-100`–`S-122`), DED 2D (`S-200`–`S-205`) & Open V&V (`S-099`)**:
  - Export any SHA-256 sealed A3 landscape SVG sheet (`0` raster pixels), Master Register `S-000`, or the offline print-ready **Unified Multi-Sheet Dossier Binder** (`/binder`).
  - Run `/ded` to generate the 6-sheet ISO 128 construction drawing set (`S-200` Floor Plan, `S-201` Framing Plan, `S-202` `1:20` RC Column Details, `S-203` Foundation Plan & Footing Detail, `S-204` Orthogonal Sections `A-A`/`B-B`, `S-205` Member Schedule & SNI 2847 BBS) with IFCX diff revision clouds.
  - Run `/vv-cert` (or **Settings → V&V Trust Lab**) to execute the canonical verification suite cross-checked against `OpenSeesPy` golden fixtures and export **Sheet `S-099` V&V Certificate**.

---

## 4. `EigenThink (Qwen 3.5 4B)` & Slash Commands

- Type `/` in the Dynamic Island composer to open the horizontal-slide **Slash Command Palette**.
- `EigenThink` executes natural-language bilingual (**English & Indonesian**) requests through **37 deterministic Rust tools** (open/read-only schemas in `src/core/agent_tools/`), including building authoring, 6-DOF FEM, Eigen-Fusion, IFCXQL, drift/slab audits, grids/loads, and camera/sun control.
- Manage model weight sourcing via `/eigenthink weights r2` (or default prebuilt WebGPU weights) inside the `EigenThink Spatial Agent` menu deck.

---

## 5. Multi-Discipline IFCX Collaboration

Open **IFCX Governance & Collab** to:
- Record SHA-256 **tamper-proof checkpoints** across disciplines (`Structural`, `Architecture`, `Geotechnical`, `MEP`, etc.) and approve milestones.
- Export/import verified `.ifcx-bundle.json` team handover packages (`EIGEN-IFCX-COLLAB-1.0` schema-validated and chain-verified).
- Run deterministic **3-Way Peer IFCX Merge** (preserving deduplicated `imports` across branches and honoring `KeepLocal`, `KeepIncoming`, or `KeepBothLayered` conflict resolution — including Delete-vs-Modify conflicts).

---

## 6. Offline PWA & Further Reading

- EigenGraph registers a Progressive Web App service worker (`sw.js`) using network-first caching for deployments with offline cache fallback.
- [Documentation Hub](README.md)
- [System Architecture (Frontend / Core / Edge)](ARCHITECTURE.md)
- [Security, Privacy & Integrity](SECURITY.md)
- [Spatial UI Architecture Contract](UI_ARCHITECTURE.md)
- [Product Requirements Document (PRD)](PRD.md)
- [Master Roadmap (`v0.9.8` – `v1.1.0`)](ROADMAP_V1.md)
- [Fluid BIM Roadmap (`v1.0.0` – `v1.0.2`)](FLUID_BIM_ROADMAP.md)
- [IFCX Earth Architecture](IFCX%20Earth.md)
- [Changelog](CHANGELOG.md)
- [EigenThink 4B ML Training & R2 Hosting Guide](../ml/eigenthink/README.md)
