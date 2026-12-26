# EigenGraph Spatial UI Architecture Contract (North Star Specification)

To maintain consistent product direction across all releases (`v0.9.6+`), EigenGraph enforces four strict UI/UX boundaries in **Spatial Mode**.

---

## 1. Unified Pure-Vector WebGPU (`wgpu` + WGSL) & Native IFCX (IFC 5) Living Earth 3D Viewport

- **Hybrid Real Earth Pure WebGPU Pipeline**: 100% Pure-Rust, 100% Pure WebGPU (`egui-wgpu` + `wgpu` WGSL + `@compute`), **0% WebGL**, streaming live **Satellite / Hybrid / Street / Topographic** Web Mercator tiles via a bounded `256×256×96` `Texture2DArray` atlas decoded natively in the browser (`EigenGraphTileBridge`) with an instant **Pure-Vector Offline** fallback (`PureVectorOffline`), **0% raster pixels in all exported A3 SVG deliverables**, and **100% native IFCX (buildingSMART IFC 5 JSON ECS)** (no STEP `IFC2x3`/`IFC4`/`IFC4.3` or DXF export/import in active Spatial workflows).
- **Single Unified Edge-to-Edge Viewport (`SpatialCanvasMode::EarthGlobe`)**: Earth terrain, Gerstner coastal ocean, living city infrastructure (`IfcRoad`, `IfcBridge`, `IfcSpatialZone`, buried X-Ray utilities), subsurface soil stratigraphy & Winkler SSI springs, Architectural LOD 400 buildings (true wall/slab openings, Fresnel glazing, roofs, stairs, balconies), 3D SNI 2847 rebar cages & Concrete X-Ray, 2048×2048 orthographic `Depth32Float` PCF soft shadows, uniform-control-flow `dpdx`/`dpdy` screen-space architectural edge/crease outlines, analytical WGSL 3D Section Box / Active Level Cut planes, 3D force diagrams (`BMD`/`SFD`/`AFD`), SNI 1726 story drift / irregularity bands, SNI 2847 slab deflection & `b0` punching-shear contours, 3D parametric datum grids/levels, direct 3D move/rotate (`RotZ`) gizmos, 3D ENU measurements, 3D BCF review pins, and all hazard/digital-twin/resilience overlays render inside one Z-buffered GPU pipeline (`f64 → f32` RTC floating origin).
- **No Permanent Sidebars or Viewport Clutter**: Permanent docked sidebars (`Panel::left` / `Panel::right`), multi-row fixed toolbars, external watermarks, and detached pop-up windows are prohibited over the 3D viewport.

---

## 2. Single Morphing Dynamic Island & 100% Multi-Layer Ribbon Deck Architecture

As of **`v0.9.6` (`Phase 96`)** and cleaned up in **`v0.9.7`**, legacy vertical scrollable drawer forms and detached inspector fallbacks have been fully retired (`drawers.rs` retains only the `/` Slash Command palette; `smart_popup.rs` retains only shared selection helpers and the active lens colorbar strip).

- **Unified Liquid Glass Capsule (`SpatialIslandHost`)**: Styled with the **Cloudflare Dark (`#121214`, `#404041`, `#F48120`, `#FAAD3F`) & Engineering Daylight** design tokens in `src/theme.rs`. All controls grow inside one continuous glass frame (`hud_rects.len() == 1`).
- **Fixed-Height Horizontal-Slide Ribbon Decks (`Layer 1` → `Layer 5`) & 4-Domain Layered Hub (`v1.0.6+`)**:
  - **4-Domain Layered Navigation Hub**: Partitions all `11` `RibbonCategoryTab` modules cleanly into `Site & Earth`, `Design & 2D`, `Analyze`, and `Deliver & Ops` inside the single morphing capsule, with middle-toolbox `Controls` (`Vault`, `Undo`, `Redo`, `Save`, `History`, `Settings`, `Hide`) and top-docked `Info` + toggleable `Parametric Edit & Section Box` strips directly above the main toolbox.
  - **Shared Row A Breadcrumb Header** (`render_ribbon_deck_row_a_header`): `[< Back] | <Icon> <Breadcrumb> ... [× Done] [⚙] [↓]`.
  - **Shared Row B Ribbon Tray (`106.0px` max height)**: Uses `render_ribbon_tray_frame`, `ribbon_group`, and `ribbon_tool_tile` with horizontal scrolling (`<= 235px` total desktop deck height).
  - **100% Coverage**:
    - **Core Overlays**: Settings (`Layer 2 → 5`), Project Browser (`Layer 2 → 5`, 18 layers across Levels/Views, BIM Categories, City & CAD, Dossier Sheets, Visibility/Graphics, IFCX Stack/Variants/Sweep/IFCXQL, and Vault), Live Properties & Smart Element Inspector (`Layer 2 → 4`), View Modes, Engineering Vault (`Layer 2 → 4`), `@Context` Picker, Conversation History, Gemini API Key, Vault Setup, Import Workspace, and Shortcuts & Quick-Jump.
    - **All 31 Engineering Studio Ribbon Decks**:
      - *Core Structural (5)*: Story Drift & Irregularity, Slab Deflection & Punching Audit, 3D Grids & Level Elevations, RC Shear Wall & SBE, Deep Foundation & Winkler.
      - *Specialized Structural (6)*: Steel Connection & Panel-Zone, PT & Prestressed Tendon, Composite Deck & AISC DG11 Vibration, Reliability FORM/SORM, Seismic Base Isolation & Damper, Wind Aeroelasticity & ISO 10137 Comfort.
      - *Hazard, Digital Twin & Nonlinear (7)*: Multi-Layer IFCX Visual Diff, District Portfolio Pareto Optimizer, Earthquake Replay & FEMA P-58 / GPU Monte Carlo, SHM Digital Twin & ATC-20 Watchdog, Evacuation & Emergency Lifelines, EigenFlow Non-Linear & 4-Pillar Fusion, Extreme Events (Blast & Fire).
      - *Architecture, Massing & Environmental (6)*: Site Zoning & 3D Buildable Envelope, Spatial Program & 3D Stack/Pack, Multi-Option Massing Explorer & Mass-to-BIM, AI Building Design Agent (6-Stage Concept-to-BIM), Solar Irradiation & SNI 6389 OTTV, Interior Daylight Autonomy & Finishes.
      - *MEP, Urban Infrastructure, Construction & Governance (7)*: Building MEP Systems, 3D Clash & BCF 2.1 Guardrail, Subsurface Urban Utilities & Underground X-Ray, City-to-BIM Hub & Smart Road Intersections, 4D/5D/6D Construction Sequence & Carbon LCA, Field QA/QC & Rebar BBS, IFCX Governance / District Risk Field / Permit Compliance.
- **Focus Precedence & Unified `Esc` Unwinding**:
  - `active_focus_layer_info` ensures `slash_mode` (`/`) always takes highest precedence over any active studio or selection.
  - Explicitly opened engineering studio decks take precedence over an active 3D `selected_target` inspector.
  - Pressing `Key::Escape` or clicking `Back` deterministically unwinds the active stack (`Layer 5 → Layer 4 → Layer 3 → Layer 2 → Layer 1` Ribbon Deck), including Slash Commands, AI Chat, and embedded panels.
- **Responsive Zero-Overflow Contract**:
  - Every deck, modal, and overlay clamps strictly to `ctx.content_rect()` across **Mobile (`< 640px`, e.g., `390×844`)**, **Tablet (`640px–960px`, e.g., `768×900`)**, and **Desktop (`>= 960px`, e.g., `1280×800`)** with zero horizontal overflow.

---

## 3. On-Device `EigenThink (Qwen 3.5 4B)` AI Agent & Deterministic Tool Execution

- **Local-First WebGPU Reasoning**: Defaults to **`EigenThink` (`Qwen/Qwen3.5-4B`, `q4f16_1` / `q4f32_1` fallback, `~3.8 GB VRAM`, IndexedDB cached)** via WebLLM/WebGPU, with optional read-only static shard hosting on **Cloudflare R2** (`https://models.eigengraph.net/eigenthink-4b/`). **100% of user BIM/IFCX project data stays strictly local on-device.**
- **42 Deterministic Rust Tools (`src/core/agent_tools/`)**: All AI mutations and engineering queries execute through typed, validated Rust tools covering OpenBIM authoring, parametric grids/loads, 6-DOF FEM, EigenGate, EigenFlow, Eigen-Fusion, force diagrams (`BMD`/`SFD`/`AFD`), SNI 1726 story drift & SNI 2847 slab punching audits, Real Earth controls, site parcels/framing, interactive 2D ortho views, 9-step site-to-code audits, deliverables exports, IFCXQL, IFCX Layer Stack/Variants, sweeps, 3D measurements/BCF review pins, and WebGPU sun/camera controls.
- **Clean Main Surface**: Download/initialization progress cards live inside the `EigenThink Spatial Agent` menu deck rather than cluttering the resting Layer 0/1 Dynamic Island bar.
- **ML Training Workspace (`ml/eigenthink/`)**: Dataset generation (`generate_dataset.py`), 4-bit QLoRA training (`train_eigenthink_4b_qlora.py`), tool-call evaluation (`eval_eigenthink.py`), Colab notebook (`EigenThink_4B_Colab_QLoRA_MLC.ipynb`), and MLC WebGPU + R2 build script (`build_mlc_webgpu_4b.sh`) all align on `Qwen/Qwen3.5-4B` and all 42 tools.

---

## 4. Pure-Vector Deliverables (`S-100`–`S-123`), `S-000` & Unified Dossier Binder

- **24 Annex Sheets / 32 Total SHA-256 Sealed A3 Landscape SVG Sheets (`0` raster pixels)**: Covers General Calculation (`S-100`) through Permit Annex (`S-102`), Fabrication BBS (`S-103`), EigenFlow (`S-104`), 4D/6D (`S-114`), Feasibility Brief (`S-115`), MEP (`S-116`), 3D Clash/BCF (`S-117`), Urban Utilities & Smart Intersections (`S-118`), Eigen-Fusion Proof (`S-119`), SNI 2847 Rebar BBS (`S-120`), 3D Force Diagrams (`S-121`), Story Drift + Slab Punching Audit (`S-122`), and Site-to-Code 9-Step Structural Audit & Earthwork Trace (`S-123`), indexed in Master Index `S-000` (alongside `S-099` Open V&V Certificate and `S-200`–`S-205` DED drawings).
- **Unified Multi-Sheet Dossier Binder (`/binder`)**: Bundles `S-000` + `S-100` + active specialized sheets into a single offline print-ready A3 landscape HTML5/SVG engineering binder sealed with a master SHA-256 digest.
- **15 Core Navigation Pillars**: `Vault`, `Agent`, `Planning`, `Drafting`, `Geometry`, `Analysis`, `Scheduling`, `Budgeting`, `Sustainability`, `Facility`, `Safety`, `Construction`, `Automation`, `Prediction`, and `Report` remain accessible through responsive navigation and slash commands.
