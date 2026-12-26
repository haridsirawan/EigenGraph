# Changelog

All notable changes to the **EigenGraph** structural analysis and civil engineering platform will be documented in this file.

The project strictly adheres to sequential versioning and strict 1-to-1 phase mapping:
`v0.0.1` (Phase 1) ➔ `v0.0.2` (Phase 2) ➔ `v0.0.3` (Phase 3) ➔ `v0.0.4` (Phase 4) ➔ `v0.0.5` (Phase 5) ➔ `v0.0.6` (Phase 6) ➔ `v0.0.7` (Phase 7) ... (never skip patch numbers).

---

## [v1.0.7] — 2026-12-26 (Phase 107: 11-Step Multi-Code Audit, Pareto VE, Parcel-Aligned 2D, BCF 2.1 Handover, 3D ViewCube, D8 Drainage, BH-1..n SSI, Modular WASM/JS & 46 AI Tools)

### Update 10/10 (`v1.0.7` Milestone Release — Phase 107)

- **Version Bump & Manifest Parity (`1.0.6 -> 1.0.7`)**:
  - Bumped `Cargo.toml`, `Cargo.lock`, `sw.js` (`eigengraph-pwa-v1.0.7-cf1`), `index.html`, `api/capabilities.json` (`engineering_milestones: 37`, `ai_tool_count: 46`, `sheet_count: 32`), `llms.txt`, `README.md`, `docs/README.md`, `docs/CHANGELOG.md`, pure-vector SVG title/footer banners (`S-000`, `S-120`), `Settings -> About EigenGraph` (`v1.0.7 Release`, 37 catalog entries), and all live version/catalog parity assertions.
- **Milestone Release Verification & Deployment**:
  - Added `test_v1070_milestone_release_version_catalog_responsive_and_ci_parity` verifying `v1.0.7` cross-manifest parity, `46` AI tools, `37` About catalog milestones, `12/12` Open V&V Trust Lab checks, and responsive zero-overflow HUD across Desktop (`1280x800`), Tablet (`768x900`), and Mobile (`390x844`).
  - Published `main` to trigger GitHub Actions CI (`cargo test --lib`, `wasm32` check, `trunk build --release`, and 25 MiB WASM budget gate) and deploy to Cloudflare Workers (`eigengraph.net` / `www.eigengraph.net`).

### Update 9/10 (`v1.0.6` -> `v1.0.7`) — AI Tool Parity (`42 -> 46`), Discovery/EigenThink ML Sync & OpenSeesPy V&V Benchmarks (`VV-11`, `VV-12`)

- **Expanded Deterministic AI Tool Registry (`42 -> 46` tools) (`src/core/agent_tools/{mod.rs, schema.rs, dispatch.rs}`, `src/core/mod.rs`, `src/views/spatial_workspace/ai_tool_loop.rs`)**:
  - Added 4 typed, `wasm32`-safe headless engineering tools wired end-to-end across Gemini Function Calling and on-device EigenThink WebLLM:
    1. `run_pareto_value_engineering` (`ToolParetoCodeCommand`) — evaluates 3-variant Pareto trade-offs (`Min Cost`, `Min Carbon`, `Max Safety Margin`) under `SNI 2019`, `ASCE/ACI 2022`, or `Eurocode 2023`, with optional direct variant application and Calc Trace drawer open.
    2. `manage_ifcx_collab_and_bcf` (`ToolCollabBcfCommand`) — creates/resolves/reopens UUID-bound BCF 2.1 review pins, exports BCF 2.1 XML & signed `.ifcx-bundle.json` handovers, verifies checkpoint chains, resolves 3-way merge conflicts in batch, and commits merge checkpoints.
    3. `run_site_drainage_analysis` (`ToolDrainageCommand`) — executes steepest-descent `D8` surface drainage, flow accumulation, ponding-sink detection, and Rational Method peak runoff (`Q = C · i · A / 3600` in L/s) on the active Real Earth DEM/TIN surface.
    4. `manage_site_boreholes_and_viewcube` (`ToolBoreholeViewCubeCommand`) — places/seeds geotechnical site boreholes (`BH-1..BH-n`) feeding Step 7 spatial IDW `q_a` and smoothly orients the 3D Engineering ViewCube across cardinal faces and isometric corners.
  - Extended `run_site_code_audit` (`design_code`, `roof_ll_kpa`, returning `pdelta_max_theta` & `scwb_min_ratio`), `control_ortho_2d_view` (`parcel_aligned`, `export_sheet_pack`), and `export_site_deliverables` (`ortho_pack_html`, `bcf_xml`).
- **Discovery & EigenThink ML Pipeline Parity (`api/capabilities.json`, `llms.txt`, `index.html`, `ml/eigenthink/`)**:
  - Synced tool counts and full tool registries from `42` to `46` across `api/capabilities.json`, `llms.txt`, `index.html` (JSON-LD & hero billboard), `ml/eigenthink/generate_dataset.py` (with bilingual English + Indonesian SFT scenarios for all 4 new tools), `ml/eigenthink/eval_eigenthink.py`, and `ml/eigenthink/README.md`, and updated Sheet `S-123` title references from `9-Step` to `11-Step`.
- **OpenSeesPy V&V Trust Lab Expansion (`VV-11`, `VV-12`) & Dynamic Sheet `S-099` (`verification/opensees_ref/`, `src/core/vv_suite/{mod.rs, sheet_s099_cert.rs}`)**:
  - Added `OPENSEES-PINNED-BEAM-6M` and `OPENSEES-MODAL-COL-4M` to `verification/opensees_ref/golden_cases.json` plus standalone script `verification/opensees_ref/pinned_beam_and_modal.py`.
  - Expanded `run_open_vv_suite` from 10 to **12 live benchmarks**: **`VV-11`** validates static-condensed `FrameEndRelease` pinned-end vs fixed-fixed 6m beam deflection (`4.0×` ratio, `< 0.5%` tol) and **`VV-12`** validates Wilson-Ritz modal `T1` (`< 2.0%` tol, `MPF > 90%`) on a vertical Y-up 4m cantilever column.
  - Updated `build_vv_certificate_sheet_s099` row spacing dynamically from `manifest.cases.len()` so all 12 rows fit cleanly inside the A3 frame with zero overlap.
- **Targeted Verification (`src/core/agent_tools/tests.rs`, `src/core/vv_suite/mod.rs`, `src/views/spatial_workspace/tests/`)**:
  - Updated existing 42-tool parity assertions to `46` and added `test_v107_u09_four_new_v107_tools_46_total` and `test_v107_u09_ai_tool_parity_46_ml_pipeline_and_opensees_vv12`.

### Update 8/10 (`v1.0.6` -> `v1.0.7`) — WASM Bundle Size Optimization, `legacy-pillars` Feature Gate, Modular `/js/*.js` Bridges & Split `spatial_workspace` Test Suite

- **WASM Release Profile & Native-Only Backend Scoping (`Cargo.toml`)**:
  - Updated `[profile.release]` to `opt-level = "s"` with `panic = "abort"` (retaining `lto = "thin"`, `codegen-units = 1`, `strip = true`) to shrink release WebAssembly binaries under the Cloudflare Workers budget.
  - Moved native-only windowing/GPU backend features (`eframe`: `wayland`, `x11`; `wgpu`: `metal`, `vulkan`, `dx12`) under `[target.'cfg(not(target_arch = "wasm32"))'.dependencies]` so `wasm32-unknown-unknown` builds exclude dead desktop backends.
- **`legacy-pillars` Cargo Feature Gate (`Cargo.toml`, `src/views/mod.rs`, `src/app.rs`, `src/views/parametric/mod.rs`)**:
  - Added `[features] default = ["legacy-pillars"]; legacy-pillars = []` gating the 10 standalone non-spatial pillar views (`ai_firm`, `research`, `planning`, `sustainability`, `facility`, `safety`, `lean`, `industrialized`, `prediction`, `results`).
  - Both default builds and slim `--no-default-features` builds compile cleanly; slim builds display a clear Spatial Workspace fallback card when a classic standalone pillar is selected and parse survey XYZ/CSV points directly into Earth 3D TIN terrain.
- **Modularized `index.html` JS Bridges & Service Worker Precache (`index.html`, `js/*.js`, `sw.js`, `src/views/webgpu_earth/tests.rs`)**:
  - Extracted the 3,050-line inline bridge script into three clean, precached external modules loaded via Trunk `copy-file`:
    - `js/vault_bridge.js` (`EigenGraphVaultBridge`, OPFS/IDB storage, streaming import, `EigenGraphImageRefBridge`, drag-and-drop startup hydration).
    - `js/worker_webllm_bridge.js` (`EigenGraphWorkerBridge`, `EigenGraphWebLlmBridge` / EigenThink 4B R2 weights).
    - `js/earth_tiles_bridge.js` (`EigenGraphGeoStreamBridge`, `EigenGraphTileBridge` persistent IndexedDB cache).
  - Reduced `index.html` from 189,060 bytes (4,487 lines) to 60,116 bytes (1,442 lines) and registered all three `/js/*.js` modules in `sw.js` `PRECACHE_URLS` (preserving `CACHE_NAME = 'eigengraph-pwa-v1.0.6-cf1'`).
- **Modularized `spatial_workspace` Unit Test Suite (`src/views/spatial_workspace/tests/`)**:
  - Split the monolithic 21,065-line `src/views/spatial_workspace/tests.rs` into `mod.rs` (shared imports & `theme_helper_for_test`), `core_phases_tests.rs` (66 tests), `studios_v08x_tests.rs` (26 tests), `ribbon_v09x_tests.rs` (56 tests), and `v10x_releases_tests.rs` (37 + 1 new test), maintaining exact test parity while rewriting relative `include_str!` paths for the new directory depth.
  - Added `test_v107_u08_modular_js_bridges_sw_precache_cargo_wasm_and_split_tests` validating slim `index.html`, `/js/*.js` Trunk/SW parity, JS namespace & R2-only invariants, `Cargo.toml` feature/profile hygiene, and split test layout.

### Update 7/10 (`v1.0.6` -> `v1.0.7`) — Interactive 3D Engineering ViewCube, Real Earth `D8` Drainage Flow & Site Borehole (`BH-1..BH-n`) Spatial SSI

- **Interactive 3D Engineering ViewCube (`src/views/universal_canvas/{interaction.rs, mod.rs}`)**:
  - Replaced the top-right 2D Compass Rose with a pure-vector, canvas-native **3D ViewCube** (zero `egui::Area`) synced live to `heading_deg` and `tilt_deg`.
  - Added `ViewCubeFace`, `ViewCubeHitTarget`, `ProjectedViewCubeFace`, `project_viewcube_faces`, and `hit_test_viewcube` with depth-sorted perspective faces (`TOP`, `S`, `N`, `E`, `W`, `BOT`), directional lighting, hover highlights, 4 clickable upper isometric corners (`SW`, `SE`, `NE`, `NW`), orbiting cardinal ring (`N` red, `E`, `S`, `W`), Home reset button, drag-to-orbit, and responsive top-left scale-bar clearance on mobile (`< 460 px`).
  - Added `/viewcube` alias and face presets (`front`/`south`, `back`, `left`/`west`, `right`/`east`, `iso`/`home`) to `/compass`.
- **Real Earth `D8` Surface Drainage & Runoff Engine (`src/core/gis/tin_surface.rs`, `src/core/gis/mod.rs`, `src/core/mod.rs`)**:
  - Added `DrainageFlowPath`, `DrainagePondingSink`, `SiteDrainageReport`, and `TinSurfaceMesh::compute_d8_drainage` computing steepest-descent `D8` flow pointers, topological flow accumulation, primary runoff streamlines, interior ponding/retention sinks, parcel ponding risk, and Rational Method peak discharge (`Q = C · i · A / 3600` in L/s).
  - Rendered live `D8` streamlines with downstream arrows and ponding-sink rings on the viewport painter (`render_drainage_and_borehole_overlay`), wired to `/drainage [on|off|rain <mm/h>|clear]`.
- **Site Borehole Placement (`BH-1..BH-n`) & Step 7 Spatial IDW `q_a` (`src/core/geotech.rs`, `src/core/site_analysis_flow.rs`, `src/views/universal_canvas/mod.rs`, `src/views/spatial_workspace/{commands.rs, types.rs}`)**:
  - Added `SiteBoreholePoint`, `SubsurfaceSsiConfig::site_boreholes` (`#[serde(default)]`), `interpolate_bearing_kpa_at` (IDW `p = 2` with liquefaction attenuation), and `effective_mean_groundwater_depth_m`.
  - Wired per-footing spatial IDW bearing capacity `q_a(fx, fz)` directly into **Step 7 (`Foundation Bearing & Punching`)** of `run_end_to_end_structural_audit`, reporting `BH-IDW (N pts, gov BH-k)`.
  - Rendered vertical `BH-k · q_a kPa` markers on the canvas and extended `/borehole` with `add <e> <n> [qa] [gwt] | grid | list | clear` (preserving all existing preset behaviors).
- **Targeted Verification (`src/core/gis/tin_surface.rs`, `src/core/site_analysis_flow.rs`, `src/views/spatial_workspace/tests.rs`)**:
  - Added `test_v107_u07_d8_drainage_runoff_and_ponding_detection`, `test_v107_u07_site_borehole_idw_bearing_feeds_step7_audit`, and `test_v107_u07_viewcube_projection_hit_test_and_drainage_borehole_commands`.

### Update 6/10 (`v1.0.6` -> `v1.0.7`) — Collaborative IFCX Review Hub, Signed Handover Bundle w/ BCF 2.1 Pins & Interactive 3-Way Merge Commit

- **BCF 2.1 IFCX UUID Binding & Pure-Rust XML Codec (`src/core/ifcx.rs`, `src/core/tabular_exports.rs`, `src/core/mod.rs`)**:
  - Added `deterministic_uuid_v5` and backward-compatible `#[serde(default)]` fields (`topic_guid`, `ifcx_uuid`, `discipline`) on `IfcxReviewPinBcf`, binding every newly created review pin to its selected BIM element's canonical IFCX UUID (`IfcxReviewPinBcf::canonical_ifcx_uuid_for_element`).
  - Added zero-dependency `export_bcf_21_markup_xml` and `parse_bcf_21_markup_xml` round-trip BCF 2.1 XML codec (`<Topic>`, `<Component OriginatingSystem="EigenGraph-IFCX" IfcGuid="...">`, `<CameraViewPoint>`), extended RFC-4180 CSV export with `TopicGUID,IfcxUUID,Discipline`, and persisted UUID/discipline metadata in `eigengraph::annotation::review_pins_bcf`.
- **Signed `.ifcx-bundle.json` Handover w/ BCF 2.1 Pins & 3-Way Merge Commit (`src/core/ifcx_collab.rs`, `src/views/universal_canvas/mod.rs`, `src/app.rs`)**:
  - Extended `IfcxCollabBundle` with `review_pins` and `handover_note`, preserving byte-identical legacy SHA-256 verification when empty while cryptographically sealing BCF pins against tampering when present.
  - Added `export_bundle_json_with_pins`, `import_bundle_json_with_pins`, `resolve_all_conflicts`, `format_conflict_value_preview`, `commit_last_merge_as_checkpoint`, `UniversalCanvasState::commit_ifcx_merge_checkpoint`, `reopen_review_pin`, and `toggle_review_pin_status`.
- **Interactive Collab Ribbon UX & Slash Commands (`src/views/spatial_workspace/{types.rs, mod.rs, infra_ops_ribbon_decks.rs, commands.rs}`)**:
  - Added **`CollabRibbonLayer::ReviewPinsBcf`** horizontal-slide sub-view (zero new `egui::Area`) with UUID-bound `+ Pin` creation, discipline filter, `3D Pins` toggle, `Resolve`/`Reopen` per issue, and `BCF XML` / `IFCX Pins` export.
  - Upgraded **`CollabRibbonLayer::PeerRelayAndMerge`** with batch conflict resolvers (`All Local`, `All Peer`, `All Layer`), compact live diff previews (`Base` / `Local` / `Incoming`), and 1-click **`Commit CP`**.
  - Extended `/merge-ifcx` (`resolve <idx|all> <local|incoming|layered>`, `commit [label]`), `/pin` (`reopen <id>`, `bcf`/`xml`, `panel`), `/export-bcf xml`, and `/collab-ifcx verify`.
- **Targeted Verification (`src/core/ifcx_collab.rs`, `src/core/tabular_exports.rs`, `src/views/spatial_workspace/tests.rs`)**:
  - Added `test_v107_u06_signed_bundle_with_bcf_pins_tamper_and_merge_commit`, `test_v107_u06_bcf_21_xml_roundtrip_with_ifcx_uuids`, and `test_v107_u06_collab_merge_commit_bcf_commands_and_review_hub_ui`.

### Update 5/10 (`v1.0.6` -> `v1.0.7`) — Parcel-Aligned 2D Ortho (`U-V`), Live Section Line Drag, Direct 2D Quick Edit, 7-Sheet Pure-Vector SVG Pack & Natural Loading Horse Gallop

- **Parcel/Grid-Aligned 2D Orthographic Frame (`src/views/universal_canvas/ortho_2d_view.rs`, `src/views/universal_canvas/mod.rs`)**:
  - Added `resolve_ortho_alignment_frame`, `world_xy_to_sheet_uv`, `sheet_uv_to_world_xy`, and `project_bim_elevation_or_section_aligned` (keeping the 5-argument `project_bim_elevation_or_section` wrapper intact) so rotated OBB parcel buildings keep orthogonal vertical grid axes, elevation bubbles, and bay dimensions across Plan, Elevation, Section, `fit_to_bim`, `pick_bim_element_in_ortho_2d`, and SVG exports.
  - Added `align_to_parcel` (`U-V` toggle pill + rotated True-North compass indicator) on `Ortho2DViewState` (`#[serde(default)]`).
- **Interactive Live Section Cut Line in 2D Floor Plan (`src/views/universal_canvas/{ortho_2d_view.rs, interaction.rs}`)**:
  - Rendered draggable dashed `X-X` / `Y-Y` section cut lines with circular end handles, viewing-direction pointers, and offset tags directly inside 2D `FloorPlan`.
  - Enabled pointer drag to move `section_cut_offset_mm` in real time (`100 mm` snap, `10 mm` with `Shift`) and double-click to open the corresponding Section sheet.
- **Direct 2D Quick Edit & `/view2d` Extensions (`src/views/universal_canvas/ortho_2d_view.rs`, `src/views/spatial_workspace/{commands.rs, types.rs}`)**:
  - Added `quick_resize_bim_element_mm`, `set_bim_element_dimensions_mm`, and a canvas-native bottom-left Quick Edit capsule (zero `egui::Area`) with `-` / `+` resize steppers and deselect button whenever a BIM element is selected in 2D.
  - Added `/view2d align [on|off]`, `/view2d edit <w_mm> [d_mm]`, and `/view2d pack` slash subcommands.
- **Batch 7-Sheet Pure-Vector A3 SVG Pack & Stroke Fix (`src/views/universal_canvas/ortho_2d_view.rs`)**:
  - Fixed invalid double-hash SVG entity stroke formatting (`##RRGGBB` -> `#RRGGBB`).
  - Added `render_ortho_2d_sheet_pack_html` producing a deterministic, SHA-256-sealed self-contained HTML5 A3 print pack containing all 7 orthographic pure-vector `<svg>` sheets (`Plan + 4 Elev + 2 Sec`, `0%` raster, zero `<image>` tags), wired to the **`Pack`** HUD pill and `/view2d pack`.
- **Natural Loading Page Horse Gallop Kinematics (`index.html`)**:
  - Fixed unnatural wireframe stretching by skipping animated cross-front-leg bridge edges (`isAnimatedBridgeEdge`, keeping `ICON_GRAPH_NODES`/`ICON_GRAPH_EDGES` verbatim).
  - Upgraded `artFront` and `artHind` to 2D quadrature elliptical kinematics on a true 4-beat Muybridge transverse gallop cycle (`Far Hind` -> `Near Hind` -> `Far Front` -> `Near Front` -> `Suspension`), leveled spine posture (`basePitch = +0.20 rad`), added exact hoof-to-road grounding (`groundAdjustY`) with brief gathered airborne suspension (`suspensionLift`) and dynamic shadow scaling, counter-phase head/neck stabilization, traveling tail/mane waves, and road-synced cadence (`strideRate = 7.2 rad/s`).
- **Targeted Verification (`src/views/universal_canvas/tests.rs`, `src/views/spatial_workspace/tests.rs`)**:
  - Added `test_v107_u05_parcel_aligned_rotated_2d_grids_quick_edit_and_batch_svg_pack` and `test_v107_u05_view2d_align_edit_pack_and_horse_kinematics`.

### Update 4/10 (`v1.0.6` -> `v1.0.7`) — Multi-Code Design Standard Switcher (`SNI`, `ASCE 7-22 / ACI 318-19 / AISC 360`, `Eurocode 2/3/8`)

- **ASCE 7-22 & Eurocode 0 Load Combinations (`src/core/model.rs`)**:
  - Added `LoadCombination::standard_asce_7_22_lrfd` and `LoadCombination::standard_eurocode_0_uls` alongside `standard_sni_1727_lrfd`.
- **Code-Aware 11-Step Audit Engine (`src/core/site_analysis_flow.rs`, `src/core/mod.rs`)**:
  - Added `DesignCodeStandard` (`Sni2019` default, `AsceAci2022`, `Eurocode2023`) on `StructuralDesignOverrides` (`#[serde(default)]`) with code-specific load combinations, concrete modulus (`4700√f'c` vs EC2 `22((f_ck+8)/10)^0.3 GPa`), strength reduction factors (`φ_v/φ_f` vs `1/γ_c, 1/γ_s`), EC8 damage-limitation drift scaling (`0.50×`), SCWB threshold (`1.20` vs EC8 `1.30`), and authoritative clause citations across all 11 steps.
- **Sheet `S-123`, Dynamic Island & `/solve-audit code` (`src/core/vector_dossier/sheets_modern_and_binder.rs`, `src/views/spatial_workspace/{ribbon_decks.rs, island_ui.rs, commands.rs, types.rs}`)**:
  - Stamped active design code banner tag & `CODE=...` readout into Archival Sheet `S-123` (`0%` raster, deterministic SHA-256).
  - Added **`Code: {badge}`** pill switcher inside both the Calc Trace drawer and the Parametric Edit strip above the toolbox, updated the stale Beam Pin tooltip to static condensation (`M_end = 0`), and added `/solve-audit code [sni|asce|aci|ec|eurocode]`.
- **Targeted Verification (`src/core/site_analysis_flow.rs`, `src/views/spatial_workspace/tests.rs`)**:
  - Added `test_v107_u04_multicode_sni_asce_eurocode_clauses_limits_and_s123` and `test_v107_u04_slash_solve_audit_code_switcher`.

### Update 3/10 (`v1.0.6` -> `v1.0.7`) — Targeted Auto-Size Optimizer & 3-Variant Pareto Value-Engineering (`Min Cost`, `Min Carbon`, `Max Safety Margin`)

- **Exact Failing-Element Targeting (`src/core/site_analysis_flow.rs`, `src/core/mod.rs`)**:
  - Extended `EndToEndStructuralAuditReport` with `#[serde(default)]` ID lists (`failing_column_ids`, `failing_beam_ids`, `failing_footing_ids`, `failing_slab_ids`, `critical_drift_level_ids`) mapped directly from `fem_map`, drift stories, slab panels, and Step 7 footing evaluations with zero extra solves.
  - Added `auto_size_bim_to_pass_targeted` (and kept `auto_size_bim_to_pass` API signature unchanged) to upsize **only** failing or critical-story columns, beams, slabs, footings, and basement retaining walls, plus `targeted_elements_touched` tracking on `AutoSizeToPassReport`.
- **3-Variant Pareto Value-Engineering Study (`src/core/site_analysis_flow.rs`, `src/views/universal_canvas/mod.rs`)**:
  - Added `ParetoObjective` (`MinCost`, `MinCarbon`, `MaxSafetyMargin`), `ParetoDesignVariant`, `ParetoValueEngineeringReport`, and `evaluate_pareto_value_engineering` comparing economical minimum-compliant sizing, upper-story-trimmed low-carbon sizing, and high-grade safety-reserve sizing (`DCR <= 0.78`) with cost/carbon deltas vs baseline.
  - Added `last_pareto_report`, `run_pareto_value_engineering`, and `apply_pareto_variant` on `UniversalCanvasState`.
- **Calc Trace Drawer Cards & `/solve-audit pareto` (`src/views/spatial_workspace/{ribbon_decks.rs, commands.rs, types.rs}`)**:
  - Added **`Pareto 3x`** button and responsive wrapped 3-card comparison strip (`Min Cost`, `Min Carbon`, `Max Margin`) with 1-click **`Apply`** directly inside the Calc Trace drawer.
  - Added `/solve-audit pareto [cost|carbon|margin]` slash subcommand (`/solve-audit ve`, `/solve-audit value`).
- **Targeted Verification (`src/core/site_analysis_flow.rs`, `src/views/spatial_workspace/tests.rs`)**:
  - Added 3 unit tests: `test_v107_u03_targeted_auto_size_spares_passing_upper_columns`, `test_v107_u03_pareto_value_engineering_three_variants_and_apply`, and `test_v107_u03_slash_solve_audit_pareto_and_apply_command`.

### Update 2/10 (`v1.0.6` -> `v1.0.7`) — 11-Step High-Fidelity Code Audit (FEM Foundation Reactions, Fast Modal T1, P-Delta & SCWB, System-Specific Step 11 & Sheet `S-123`)

- **Zero-Extra-Solve Support Reactions & Envelope Reuse (`src/core/solver.rs`)**:
  - Added `FemSolver::compute_support_reactions` (extracting fixed-DOF `K*u - F` and Winkler-spring `k_s * u` reactions) and `FemSolver::solve_lrfd_envelope_with_base` so audits reuse `K_ff`, nodal displacements, and reactions without double-solving.
- **Fast Cholesky / Sparse-PCG Generalized Eigenmode Solver (`src/core/modal.rs`, `src/core/mod.rs`)**:
  - Added `FastModalSummary` and `ModalEngine::solve_fast_modes_from_fem` using deflated inverse power iteration with a single Cholesky factor (or sparse Block-Jacobi PCG fallback for `n_free > 240`), eliminating dense `k_tilde.inverse()` and evaluating Y-up horizontal (`X`/`Z`) mass participation ratios against the 90% threshold.
- **11-Step Site-to-Code Audit Engine (`src/core/site_analysis_flow.rs`)**:
  - Extended `EndToEndStructuralAuditReport` with `#[serde(default)]` fields (`foundation_uplift_detected`, `modal_mass_participation_pct`, `max_pdelta_theta`, `pdelta_passed`, `min_scwb_ratio`, `scwb_passed`, `system_check_label`, `system_check_dcr`, `system_check_passed`).
  - Upgraded **Step 7** to evaluate every footing against actual per-node FEM support reactions (`q_max = P/A + 6M_x/BL² + 6M_z/B²L`), biaxial uplift detection, column-matched punching perimeter `b_0`, and borehole-coupled `q_a` when SSI is enabled.
  - Upgraded **Step 8** to compute real modal eigenvalue `T_1` and horizontal mass participation (`SNI 1726 §7.8.2 & §7.9.1.1`) via `solve_fast_modes_from_fem`.
  - Added **Step 10** (`P-Delta & SCWB Joint Ratio`, `SNI 1726 §7.8.7 / SNI 2847 §18.7.3.2`) reusing Step 5's `StoryDriftAuditReport` and evaluating `sum(M_nc) >= 1.2 * sum(M_nb)` at beam-column joints.
  - Added **Step 11** system-specific branch: `Basement Retaining & Uplift` (`SNI 8460:2017 §7.2`), `Steel LRFD Slenderness & H1-1` (`AISC 360-22 Ch. E/H`), `Dual Core Shear Wall Capacity` (`SNI 2847:2019 §18.10.4`), or `RC SRPMK Detailing & Axial Ratio` (`SNI 2847:2019 §18.6–18.7`).
- **Archival Sheet `S-123` & 11-Step Copy Parity (`src/core/vector_dossier/sheets_modern_and_binder.rs`, `src/app.rs`, `src/views/spatial_workspace/`, `src/core/agent_tools/`)**:
  - Upgraded Sheet `S-123` to fit all **11** calculation trace rows cleanly (`y = 178..663`, compact `44.5 px` pitch), adding `P-Δ θ`, `SCWB`, and `Modal MPF` readouts while preserving 0% raster and deterministic SHA-256 sealing.
  - Updated active UI tooltips, slash descriptions, and AI tool schema strings to 11-step wording (keeping historical `v1.0.6` catalog entries untouched).
- **Targeted Verification (`src/core/site_analysis_flow.rs`)**:
  - Added 3 unit tests: `test_v107_u02_eleven_step_audit_modal_t1_pdelta_scwb_and_s123`, `test_v107_u02_foundation_reactions_and_ssi_qa_coupling`, and `test_v107_u02_step11_branches_basement_steel_dual_and_rc`.

### Update 1/10 (`v1.0.6` -> `v1.0.7`) — Solver & Basement Correctness Hardening, Static-Condensed Pin Releases, Steel WF/Roof-LL Override Fixes & Docs Sync

- **Exact Static-Condensed 3D Frame End Releases (`src/core/model.rs`, `src/core/mod.rs`, `src/core/solver.rs`, `src/core/sparse_fem/csr.rs`)**:
  - Added `FrameEndRelease` (`FixedFixed`, `PinnedStart`, `PinnedEnd`, `PinnedBoth`) on `Element3D` (`#[serde(default)]`) with builder `Element3D::with_end_releases`, re-exported from `src/core/mod.rs`, and updated all struct-literal `Element3D` fixtures across `src/core/`.
  - Implemented `FemSolver::element_stiffness_frame_with_releases` performing exact static condensation in local 12×12 coordinates for both major (`EI_z`) and minor (`EI_y`) bending planes (with `1e-5`/`1e-6` SPD stabilization) and wired it into both dense `FemSolver::solve` and sparse `assemble_sparse_system`.
  - Updated moment recovery in `post_process_member_forces` and `solve_single_combo_force_diagrams` so released end moments vanish identically and simply-supported beams use full `wL²/8` sag factor.
- **Basement Support Elevation & Subgrade Restraint Fix (`src/core/bim.rs`)**:
  - Replaced hardcoded `y_m.abs() <= 0.05` support detection with lowest structural level elevation (`base_elev_m`) across both `to_structural_model_with_map` and `to_structural_model_with_site_loads_and_ssi`, ensuring `1B`/`2B` basement bases receive fixed/Winkler supports instead of artificially pinning Ground Floor.
  - Added lateral soil subgrade springs (`kx = kz = 1.5e7 N/m`, `uy` free) on below-grade retaining wall nodes above the basement slab and separated gravity-lumping (`y > base_elev_m + 0.4`) from above-grade lateral ELF/wind nodes (`y > 0.4`).
- **Steel WF vs RC Override Separation & Active `roof_ll_kpa` (`src/core/site_analysis_flow.rs`)**:
  - Added `steel_fy_mpa` (`default 355.0 MPa`, `#[serde(default)]`) to `StructuralDesignOverrides`; kept Steel WF elastic modulus (`205 GPa`) and gross moments of inertia untouched by RC cracked `Ig` modifiers and `fc'` overrides.
  - Replaced the `0.35x` `beam_pin_factor` hack with true `FrameEndRelease::PinnedBoth` static condensation on horizontal beams when `beam_end_pin_release` is enabled.
  - Activated `roof_ll_kpa` with separate floor vs roof gravity scaling using actual slab thicknesses from `project.slabs` via `apply_design_overrides_to_model_with_context` (preserving `apply_design_overrides_to_model` API compatibility).
- **Targeted Verification & Docs Sync (`docs/ARCHITECTURE.md`, `docs/UI_ARCHITECTURE.md`, `src/core/site_analysis_flow.rs`)**:
  - Added 3 unit tests: `test_v107_u01_basement_supports_and_gravity_at_lowest_level`, `test_v107_u01_static_condensed_frame_end_releases`, and `test_v107_u01_steel_wf_unmodified_by_rc_cracking_and_roof_ll_active`.
  - Synced `docs/ARCHITECTURE.md` and `docs/UI_ARCHITECTURE.md` to `42` deterministic tools, `S-100`–`S-123` (`32` total sheets), `v1.0.6` 4-Domain Layered Hub / middle-toolbox controls / top-docked Info & Parametric strips, and `v1.0.7` legacy Cargo feature-gating note.

---

## [v1.0.6] - 2026-12-25

### Update 10/10 (`v1.0.6` Milestone Release — Phase 106) — Cached Real Earth, Terrain Analysis, OBB Multi-System Framing, 9-Step Audit, Interactive 2D, Sheet `S-123`, 42 AI Tools & Equation Cards

- **Release Bump (`v1.0.5` -> `v1.0.6`)**:
  - Bumped `Cargo.toml`, `index.html`, `sw.js` (`eigengraph-pwa-v1.0.6-cf1`), `api/capabilities.json` (`engineering_milestones: 36`, `ai_tool_count: 42`, `sheet_count: 32`), `llms.txt`, `README.md`, `docs/README.md`, `docs/CHANGELOG.md`, pure-vector SVG title/footer banners (`S-000`, `S-120`), `Settings -> About EigenGraph` (`v1.0.6 Release`, 36 catalog entries), and all version/catalog parity unit tests.
- **Full Verification & Production Release Gate**:
  - Verified full native test suite (`cargo test --lib`), WebAssembly target check (`cargo check --lib --target wasm32-unknown-unknown`), Python `ml/eigenthink` 42-tool parity, and responsive Dynamic Island QA (`390×844`, `768×900 <= 270px`, `1280×800`) prior to pushing `origin main` for GitHub Actions CI & Cloudflare Workers deployment (`eigengraph.net` / `www.eigengraph.net`).

### Update 9/10 (`v1.0.5` -> `v1.0.6`) — Module Decomposition, Dead Row-A UI Pruning & `v1.0.6` Open V&V Expansion

- **Large-File Modularization (`src/views/spatial_workspace/{commands.rs, ai_tool_loop.rs, mod.rs}`, `src/views/webgpu_earth/{mesh_builders.rs, studio_mesh_builders.rs, mod.rs}`)**:
  - Extracted Gemini/`EigenThink` asynchronous reply polling, deterministic tool-outcome dispatch, GeoStream geocoding, and system prompt builders out of `commands.rs` (`11,173 -> 8,502 LOC`) into [`ai_tool_loop.rs`](../src/views/spatial_workspace/ai_tool_loop.rs) (`2,687 LOC`).
  - Extracted specialized studio WebGPU mesh builders (`EigenFlow` through `Slab Audit`) out of `mesh_builders.rs` (`9,108 -> 4,215 LOC`) into [`studio_mesh_builders.rs`](../src/views/webgpu_earth/studio_mesh_builders.rs) (`4,911 LOC`) with 100% public API parity.
- **Dead Legacy UI Pruning (`src/views/spatial_workspace/ribbon_ui.rs`)**:
  - Deleted unused `render_ribbon_row_a_left_and_tabs` and `render_ribbon_row_a_utilities` layout helpers (~215 LOC) superseded by the middle-toolbox `Controls` group while preserving all 15 `NavigationPillar` modules and `WorkspaceProfile` switching.
- **`v1.0.6` Verification & Validation Benchmarks (`src/core/verification_benchmarks.rs`)**:
  - Added 4 test-only verification benchmarks (zero WASM release overhead): analytical planar DEM slope & Marching Squares contours, rotated OBB parcel azimuth recovery & `Dual`/`Steel WF`/`1B` framing, SNI 1726 §7.8.2.1 `Ta`/`Ie`/`auto_size_bim_to_pass` & `S-123` SHA-256 `<tspan>` determinism, and 2D ortho projection/picking/SVG + `math_equation` parser parity.

### Update 8/10 (`v1.0.5` -> `v1.0.6`) — 42-Tool `EigenThink`/Gemini AI Parity, Modernized Typography & Rich Mathematical Equation Cards

- **Deterministic AI Tool Parity (`37 -> 42` Tools) (`src/core/agent_tools/{mod.rs, schema.rs, dispatch.rs}`, `src/views/spatial_workspace/commands.rs`)**:
  - Added 5 new typed deterministic tools wired end-to-end across Gemini Function Calling and local WebGPU `EigenThink 4B`: `control_real_earth`, `manage_site_parcel_and_frame`, `control_ortho_2d_view`, `run_site_code_audit`, and `export_site_deliverables`.
  - Synced `api/capabilities.json` (`42` tools, `32` sheets including `S-123`), `llms.txt`, and `ml/eigenthink/` (`generate_dataset.py`, `eval_eigenthink.py`, `train_eigenthink_4b_qlora.py`, `README.md`) with bilingual EN/ID training scenarios.
- **Pure-Rust Mathematical Equation Formatter (`src/core/math_equation.rs`, `src/core/mod.rs`, `src/core/site_analysis_flow.rs`, `src/core/vector_dossier/sheets_modern_and_binder.rs`)**:
  - Added zero-dependency `math_equation` parsing subscripts (`S_DS`, `h_n`, `b_0`), superscripts (`h_n^x`), Greek symbols (`φ`, `Δ`, `δ`, `η`, `θ`, `λ`, `σ`), and math operators (`≤`, `≥`, `≈`, `·`, `√`) into typed runs, Unicode text, and `0%`-raster SVG `<tspan>` fragments.
  - Polished Steps 1–9 audit formulas and enabled true `<tspan baseline-shift="sub|super">` equation formatting inside Archival Sheet `S-123`.
- **Modernized Typography & Equation Cards (`src/theme.rs`, `src/views/spatial_workspace/{ribbon_decks.rs, ribbon_ui.rs, island_ui.rs}`)**:
  - Upgraded `MacTheme::apply_to_ctx` global typography scale (`Heading 18`, `Body 13`, `Button 12.2`, `Small 10.5`, `Monospace 11.8`), refined spacing/radii, and improved compact ribbon/pill font sizes while preserving exact Cloudflare palette invariants.
  - Added `MacTheme::build_equation_layout_job` and `MacTheme::render_equation_card` to display crisp, readable engineering calculation cards inside the Calc Trace drawer.

### Update 7/10 (`v1.0.5` -> `v1.0.6`) — Archival Sheet `S-123` Site-to-Code Trace, CSV/JSON Deliverables, Middle-Toolbox Controls & Top-Docked Info/Parametric Strips

- **Archival Sheet `S-123` & Master Register `S-000` (`src/core/vector_dossier/{sheets_modern_and_binder.rs, mod.rs}`, `src/core/mod.rs`, `src/app.rs`)**:
  - Added [`build_site_to_code_audit_dossier_svg`](../src/core/vector_dossier/sheets_modern_and_binder.rs) (`1600×1131` A3 landscape, `0%` raster, zero `<image>`, deterministic SHA-256 seal) presenting the 5-box KPI ribbon, full 9-step site-to-code calculation trace, top critical structural members, applied overrides, and geodetic parcel/earthwork balance.
  - Registered `S-123` as the 24th entry in `evaluate_master_dossier_entries`, updated `S-000` (`S-100 TO S-123`, 24 rows fitting cleanly above the seal box), and appended `S-123` into the Unified Multi-Sheet Dossier Binder (`/binder`).
- **CSV & JSON Site Audit and Earthwork Exporters (`src/core/site_analysis_flow.rs`, `src/views/spatial_workspace/{types.rs, commands.rs, ribbon_ui.rs, ribbon_decks.rs}`)**:
  - Added RFC-4180 CSV & pretty JSON exporters: `export_audit_report_csv`, `export_audit_report_json`, `export_parcel_earthwork_csv`, and `export_parcel_earthwork_json`.
  - Wired `/s123`, `/export-audit [csv|json]`, and `/export-earthwork [csv|json]`, added `Audit S-123`, `Audit CSV`, `Audit JSON`, `Earthwk CSV`, and `Earthwk JSON` tiles in the `Export` ribbon, and added `S-123 SVG` + `CSV` buttons inside the Calc Trace drawer.
- **Streamlined Middle-Toolbox Controls & Above-Toolbox Info/Parametric Strips (`src/views/spatial_workspace/{mod.rs, island_ui.rs, ribbon_ui.rs}`)**:
  - Removed the separate top Row A icon bar and relocated all utility controls (`Vault`, `Undo`, `Redo`, `Save`, `History`, `Settings`, `Hide`) directly into the main/middle toolbox `"Controls"` group (alongside the new `Parametric` tile in `"Workspace"` and the leftmost `"Domain"` switcher inside Domain mode).
  - Moved the **Info context strip** (`render_active_lens_and_manual_tool_strip`) and added a toggleable **Parametric Edit & Section Box strip** (`render_parametric_edit_strip_above_toolbox`, with `F`, `Bay`, `f'c`, `fy`, `SDL`, `LL`, `Frame`, `Solve`, and relocated `Section Box` / `Level Cut` controls) directly **above** the main/middle toolbox.

### Update 6/10 (`v1.0.5` -> `v1.0.6`) — Interactive 2D Ortho Views (`Pick`/`DCR`/`Dims`/`SVG`), Welcome Banner Removal & Layered 4-Domain Navigation Hub

- **Interactive Pure-Vector 2D Ortho Views (`src/views/universal_canvas/{ortho_2d_view.rs, interaction.rs, mod.rs}`, `src/views/spatial_workspace/commands.rs`)**:
  - Added persistent `#[serde(default)]` view flags on `Ortho2DViewState`: `show_dcr_colors`, `show_member_tags`, and `show_auto_dimensions`.
  - Added [`pick_bim_element_in_ortho_2d`](../src/views/universal_canvas/ortho_2d_view.rs) for direct BIM hit-testing in Floor Plan (`Columns -> Walls -> Runs -> Footings -> Slabs`) and Elevation/Section (reverse painter's order) wired into `interaction.rs`.
  - Upgraded Plan, Elevation, and Section viewports with live DCR utilization coloring, cyan selection highlighting, readable member profile tags, and automatic exterior bay/overall span dimensions (plus right-side story height chains).
  - Added [`render_ortho_2d_sheet_svg`](../src/views/universal_canvas/ortho_2d_view.rs) (`1600×1131` A3 landscape, `0%` raster, zero `<image>`), `sync_section_cut_from_last_section_mark()`, `DCR` / `Dims` / `SVG` canvas HUD pills, and `/view2d [dcr|tags|dims|sync|svg]` slash subcommands.
- **Removed Startup `"Welcome to EigenGraph"` Banner (`src/app.rs`, `src/views/spatial_workspace/launchpad_ui.rs`)**:
  - Disabled automatic startup Launchpad pop-up and pinned deck clutter (`mobile_deck_pinned = false`), renamed modal & drawer headers to **`Connect Engineering Vault`** and **`Starter Templates`** / **`Parametric project presets`**, while preserving `/launchpad` and template library access.
- **Layered 4-Domain Navigation Hub (`src/views/spatial_workspace/{types.rs, mod.rs, ribbon_ui.rs, island_ui.rs}`)**:
  - Added `WorkspaceDomainLayer` (`Hub` -> `Site & Earth` / `Design & 2D` / `Analyze` / `Deliver & Ops`) cleanly partitioning all `11` `RibbonCategoryTab` modules with zero duplicates.
  - Replaced the flat crowded Row A tab bar with a two-step layered hub inside the single morphing Dynamic Island (`Hub` shows only `Domains` + `Workspace`; clicking a domain reveals `[< Hub]` + only that domain's tabs; `Esc` unwinds `Domain -> Hub -> Layer 0`).
  - Added a Layer 0 **`Layers`** button to open the Hub across Desktop, Tablet, and Mobile, and routed the `Lot` pill directly into `Site & Earth`.

### Update 5/10 (`v1.0.5` -> `v1.0.6`) — 9-Step End-to-End Audit, Override Fixes, 1-Click Auto-Size to PASS & Upgraded Initial Loading Page

- **Audit Override Forwarding & 9-Step Engineering Trace (`src/core/site_analysis_flow.rs`, `src/core/mod.rs`)**:
  - Fixed `run_end_to_end_structural_audit` to forward user overrides (`seismic_ie_factor` → `DriftRiskCategory`, `seismic_r_factor` → `Cd`, `fc_mpa`/`fy_mpa`/`SDL`/`LL` → `SlabAuditConfig`) and tightened `beam_end_pin_release` flexural modifier to `0.35x`.
  - Expanded `calc_trace` from `6` to **`9` formula-backed steps**: added **Step 7** (`Foundation Bearing & Punching` per SNI 8460/2847), **Step 8** (`Fundamental Period T1` per SNI 1726 §7.8.2.1), and **Step 9** (`EigenGate ARI & 5D BOQ/Carbon` per EN 15978).
- **1-Click Auto-Size to PASS (`src/core/site_analysis_flow.rs`, `src/views/universal_canvas/mod.rs`, `src/views/spatial_workspace/{ribbon_decks.rs, commands.rs}`)**:
  - Added [`auto_size_bim_to_pass`](../src/core/site_analysis_flow.rs) and `AutoSizeToPassReport` iteratively upsizing failing columns, beams, slabs, and footings with before/after DCR, IDR cost, and embodied carbon deltas.
  - Wired **`Auto-Size to PASS`** directly inside the Calc Trace drawer and `/solve-audit fix` (`/solve-audit auto-size`).
- **Upgraded Initial Loading Page (`index.html`)**:
  - Added live WASM download speed (`MB/s`), elapsed time (`s`), non-blocking `navigator.gpu.requestAdapter()` `shader-f16` capability probing, slow-connection/error recovery banner with `Reload`, fixed `#eg-webgpu-diag-card` mount visibility inside `.eg-boot-dock`, smooth fade-out transition, subtle architectural corner registration marks, staged fade-in/pulse animations, live phase-driven waveform sparkline on telemetry billboards, heroic reduced-motion pose, and `Local-First` caption — preserving all existing Cloudflare palette & graph-horse invariants.

### Update 4/10 (`v1.0.5` -> `v1.0.6`) — Parcel-Aligned Rotated & Irregular-Lot Framing (`RC`, `Dual Core`, `Steel WF` & Basements)

- **OBB-Aligned & Irregular-Lot Multi-Typology Generator (`src/core/gis/site_parcel.rs`, `src/core/gis/mod.rs`, `src/core/mod.rs`)**:
  - Added [`SiteFrameSystem`](../src/core/gis/site_parcel.rs) (`RcMomentFrame`, `DualShearWallCore`, `SteelWfFrame`), `SiteFrameConfig`, `SiteFrameGenerationReport`, [`compute_parcel_principal_azimuth_deg`](../src/core/gis/site_parcel.rs) (minimum-area OBB normalized to `(-45°, 45°]`), and [`build_site_fitted_bim_project_with_config`](../src/core/gis/site_parcel.rs).
  - Implemented rotated grid/column alignment, per-bay inside-GSB masking for concave/L-shaped lots (with per-bay quad slabs and centered oriented rectangle fallback), C-shaped central RC shear-wall cores for `Dual Core`, WF steel sections for `Steel WF`, optional `1B–2B` basement levels with perimeter `300 mm` retaining walls, and preliminary span/story auto-sizing (`L/12` RC beams, `L/18` WF beams, slab thickness, footing dimensions).
  - Preserved backward compatibility on `build_site_fitted_bim_project` by delegating to the config-driven generator.
- **Ribbon Controls & `/site-frame` Command Upgrade (`src/views/universal_canvas/mod.rs`, `src/views/spatial_workspace/{ribbon_ui.rs, types.rs, commands.rs}`)**:
  - Stored `site_frame_config` and `last_site_frame_report` on `UniversalCanvasState`.
  - Upgraded **`Site Frame`** and added **`RC Frame / Dual Core / Steel WF`** and **`0B / 1B / 2B`** cycle tiles inside `RibbonCategoryTab::Modeling -> Build`.
  - Upgraded `/site-frame [stories] [bay_m] [rc|dual|steel] [b1|b2] [axis]` with flexible token parsing and detailed engineering trace readouts.

### Update 3/10 (`v1.0.5` -> `v1.0.6`) — Live DEM Topographic Contours, SNI 8460 Slope Hazard Lens & Cut/Fill Terrain Profile

- **Pure-Rust Terrain Analysis Engine (`src/core/gis/terrain_analysis.rs`, `src/core/gis/mod.rs`, `src/core/mod.rs`)**:
  - Added [`SlopeHazardClass`](../src/core/gis/terrain_analysis.rs) (`<15° Safe`, `15-30° Moderate`, `>30° Steep` per SNI 8460:2017), `LiveContourSet`, `SlopeHazardGridReport`, and `TerrainElevationProfile`.
  - Implemented Marching-Squares [`extract_live_dem_contours`](../src/core/gis/terrain_analysis.rs) (major index every 5th interval, capped to 36 levels / 2,400 segments), physical unexaggerated [`evaluate_live_slope_hazard_grid`](../src/core/gis/terrain_analysis.rs), [`compute_parcel_profile_transect`](../src/core/gis/terrain_analysis.rs), and trapezoidal cut/fill [`sample_terrain_elevation_profile`](../src/core/gis/terrain_analysis.rs).
- **Canvas Persistence, Caching & Viewport Overlays (`src/views/universal_canvas/{types.rs, mod.rs, interaction.rs}`)**:
  - Persisted `live_dem_contours_enabled`, `live_dem_contour_interval_m`, and `live_slope_hazard_enabled` inside `UnifiedWorkspaceArchive` with `#[serde(default)]` backward compatibility.
  - Added hash-cached `UniversalCanvasState::refresh_live_terrain_analysis_if_needed`, `generate_terrain_profile`, and pure-vector `render_live_terrain_analysis_overlay` (slope hazard quads + legend pill, minor/major contour polylines + labels, cyan `A-B` transect line, and compact top-left cut/fill profile chart — zero detached `egui::Area` capsules).
- **Real Earth Ribbon Tiles & Slash Commands (`src/views/spatial_workspace/{ribbon_ui.rs, types.rs, commands.rs}`)**:
  - Added **`Contours`**, **`Slope Map`**, and **`Profile`** tiles inside `RibbonCategoryTab::SiteEarth -> Real Earth`.
  - Added `/contours [on|off|1|2|5|10]`, `/slope-map [on|off]`, and `/terrain-profile [on|off|parcel|<m>|clear]`.

### Update 2/10 (`v1.0.5` -> `v1.0.6`) — Persistent Real Earth Tile Cache, Inline `/fly` Place Search & Direct 3D OSM Building Picking

- **Persistent IndexedDB LRU Tile Cache (`index.html`, `src/core/web_bridge.rs`, `src/core/gis/{earth_tiles.rs, earth_dem_tiles.rs}`, `src/views/universal_canvas/mod.rs`, `src/views/settings.rs`, `src/views/spatial_workspace/{ribbon_ui.rs, types.rs, commands.rs}`, `src/app.rs`)**:
  - Upgraded `window.EigenGraphTileBridge` with a zero-dependency IndexedDB LRU cache (`eigengraph-earth-cache-v1`, capped at `1,200` entries / `64 MiB`) storing compressed imagery `Blob`s (shared between `Satellite` and `Hybrid`), pre-decoded `33×33` `Float32Array` Terrarium DEM grids, and Overpass OSM JSON payloads with TTL refresh (`30d` imagery/DEM, `7d` OSM) and offline stale fallback.
  - Added cross-platform `EarthTileCacheStats`, `earth_tile_cache_stats()`, `earth_tile_clear_persistent_cache()`, `EarthTileAtlasCache::clear_cache()`, `EarthDemTileCache::clear_cache()`, and `UniversalCanvasState::clear_all_earth_tile_caches()`.
  - Added **`Map Cache`** controls inside `SiteEarth -> Real Earth` and `Settings -> Storage` (via `SettingsRibbonOutcome::clear_earth_tile_cache`), plus the `/earth-cache [status|clear]` (`/map-cache`, `/tile-cache`) slash command.
- **Direct Click-to-Pick 3D OSM Buildings & 1-Click Redevelopment (`src/core/gis/earth_osm_tiles.rs`, `src/views/universal_canvas/{interaction.rs, mod.rs}`, `src/views/spatial_workspace/ribbon_decks.rs`, `src/app.rs`)**:
  - Added `building_by_way_id`, `select_building_at_lat_lon`, `clear_selection`, and `restore_all_suppressed` on `EarthOsmContextCache`, plus `UniversalCanvasState::redevelop_selected_osm_building`.
  - Enabled direct click selection of cached 3D OSM buildings on Real Earth using terrain-aware ray unprojection, highlighting the footprint in cyan in both WebGPU (`osm_mesh.rs`) and 2D viewport overlay with a compact floating pill label.
  - Added the **`OSM Building`** ribbon group inside the existing `106.0px` `Properties · OSM Building` deck (`Redevelop`, `Frame Lot`, `Hide Bldg`) and **`Restore OSM`** action when buildings are suppressed, clearing cleanly on `Esc` / `Done`.
- **Inline `/fly` Place & Address Search Autocomplete (`src/views/spatial_workspace/{mod.rs, drawers.rs, commands.rs}`)**:
  - Upgraded the Dynamic Island Slash palette into a live **`Fly to Place`** horizontal-slide autocomplete when typing `/fly <query>`, `/go <query>`, or `/loc <query>`, combining instant offline global city/coordinate matching with debounced (`0.45 s`) OpenStreetMap Nominatim lookups (`Search Web` manual trigger included).
  - Enhanced `/fly` Enter handling and `poll_geo_stream_events` with `pending_fly_on_geocode` so unknown addresses automatically fly and anchor once Nominatim responds.

### Update 1/10 (`v1.0.5` -> `v1.0.6`) — Unblock `v1.0.5` CI Deployment, Retire `docs/PRD.md` & `docs/REAL_EARTH_ROADMAP.md`, & Cache-Bust README White Banner

- **Fix `v1.0.5` CI Unit Test Gate (`src/views/settings.rs`, `src/views/spatial_workspace/tests.rs`)**:
  - Updated `ENGINEERING_MATH_CATALOG.len()` assertion in `test_v0863_about_feature_catalog_and_math_logic_filters` from `34` to `35` to match the `v1.0.5` catalog and unblock Cloudflare Workers deployment of `v1.0.5`.
- **Retire `docs/PRD.md` & `docs/REAL_EARTH_ROADMAP.md` (`README.md`, `docs/{README.md, ARCHITECTURE.md, USER_GUIDE.md}`, `src/views/spatial_workspace/tests.rs`, `src/core/*.rs`)**:
  - Cleaned up all links, Rust doc-comment citations, and `include_str!` milestone assertions referencing the retired `docs/PRD.md` and `docs/REAL_EARTH_ROADMAP.md` files.
- **GitHub README White Banner Parity (`assets/eigengraph-logo.png`, `README.md`, `src/views/spatial_workspace/tests.rs`)**:
  - Added `assets/eigengraph-logo.png` (`1024×571` RGBA white rounded-rectangle horizontal banner matching `assets/eigengate-logo.png` and `assets/eigenflow-logo.png`) and switched `README.md` to reference it directly so GitHub CDN/image caches immediately display the white card instead of stale cached `assets/logo.png` artwork.

---

## [v1.0.5] - 2026-12-25

### Update 10/10 (`v1.0.5` Milestone Release — Phase 105) — White Banner Logo, Interactive Dynamic Island Polish, Cloudflare Tidying & Production Release

- **Brand Banner Consistency (`assets/logo.png`, `README.md`)**:
  - Restored the `1024×571` RGBA white rounded-rectangle horizontal `EigenGraph` README banner logo (`assets/logo.png`) matching `assets/eigengate-logo.png` and `assets/eigenflow-logo.png` side-by-side.
- **Interactive, Icon-Led Dynamic Island Overhaul (`src/views/spatial_workspace/{types.rs, ribbon_ui.rs, ribbon_decks.rs, island_ui.rs}`)**:
  - Added `WorkspaceProfile::icon()` and replaced the `"CORE"` / `short_badge()` text button in Row A with a clean icon-only switcher.
  - Replaced the Layer 0 resting row with a smart, compact context row (`Vault`, Profile icon, 1-click context action: `3D` / `Pick Lot` / `Frame` / `Audit` / `PASS`/`FAIL`, glance chip, `@context`, `History`).
  - Upgraded the Layer 1 context strip into a single horizontal-scrollable interactive bar with clickable `Basemap`, `EL/DEM`, `OSM`, `Lot/Pick Lot`, `Sds/SDC`, `DCR%`, `PASS/FAIL`, `GSB!`, `N {hdg}°`, and coordinate (`/fly`) pills.
  - Removed verbose AI-slop copy across tooltips, headers, and composer hints, adding a context-aware prompt icon and placeholder.
- **Cloudflare Workers & GitHub Tidying (`_headers`, `wrangler.jsonc`, `.github/workflows/deploy.yml`, `index.html`, `README.md`, `llms.txt`, `api/capabilities.json`, `docs/*`)**:
  - Added static-asset security and cache `_headers` (no COEP restriction so live tiles and WebLLM stay functional), updated `wrangler.jsonc` (`compatibility_date: "2026-12-25"`, `observability.{logs,traces}.enabled: true`, `html_handling: "auto-trailing-slash"`), and extended CI parity/dist checks to cover `_headers`, `sw.js`, `llms.txt`, `api/capabilities.json`, and `index.html`.
- **Release Bump (`v1.0.4` -> `v1.0.5`)**:
  - Bumped `Cargo.toml`, `sw.js` (`eigengraph-pwa-v1.0.5-cf1`), `index.html`, `llms.txt`, `api/capabilities.json`, `README.md`, `docs/{README.md, PRD.md, REAL_EARTH_ROADMAP.md, CHANGELOG.md}`, pure-vector SVG title/footer banners (`S-000`, `S-120`), `Settings -> About EigenGraph` (`v1.0.5 Release`), and all version-parity unit tests.

### Update 9/10 (`v1.0.4` -> `v1.0.5`) — Pure-Vector Real Site Context A3 Deliverables (`S-200`–`S-205`) & Recovery Persistence Hardening

- **Pure-Vector Site Context Stamping (`src/core/ded_engine/{mod.rs, sheets_ded_plans.rs, sheets_ded_details.rs}`, `src/core/mod.rs`)**:
  - Added [`DedSiteContext`](../src/core/ded_engine/mod.rs), `DedNeighborFootprint`, `DedPlanConfig::site_context`, `draw_true_north_arrow_svg`, `draw_site_context_overlay_svg`, and `draw_site_geodetic_stamp_svg` (`0%` raster, zero `<image>` tags).
  - Updated `S-200` (expanding bounds to parcel + stamping ISO 128 property line, GSB setback ring, nearby OSM neighbor footprints, True North compass arrow & provenance box), `S-201` / `S-203` (parcel, GSB, North arrow & provenance box), and `S-202` / `S-204` / `S-205` (provenance box + `S-205` audit verdict), mixing site coordinates into each sheet's SHA-256 seal.
- **Live Preview, Exports & `/site-sheets` Command (`src/views/universal_canvas/mod.rs`, `src/views/spatial_workspace/{sheet_preview_ui.rs, island_ui.rs, types.rs, commands.rs}`, `src/app.rs`)**:
  - Added `UniversalCanvasState::build_ded_site_context` collecting the anchored site, parcel, GSB, SNI 1726 spectrum, closest 24 OSM neighbors within 80 m, and audit verdict.
  - Added `SheetPreviewState::ensure_sheets_with_context`, wired live `site_context` into both `export_unified_dossier_binder` and `export_ded_drawing_set`, and added `/site-sheets` (`/ded-site`, `/export-site-ded`).
- **Crash-Safe Recovery Pruning (`src/core/vault_recovery.rs`)**:
  - Added `VaultRecoveryStore::auto_prune_corrupted_slots` (automatically invoked during `load_from_disk_at`) and `latest_verified_recovery_summary` so a single corrupted snapshot never blocks restoring valid `v1.0.5` archives.

### Update 8/10 (`v1.0.4` -> `v1.0.5`) — 1-Click End-to-End Site-to-Code-Audit Flow, Editable Loads/Modifiers & Calculation Trace Inspector

- **End-to-End Structural Analysis & Calculation Trace Core (`src/core/site_analysis_flow.rs`, `src/core/mod.rs`)**:
  - Added [`StructuralDesignOverrides`](../src/core/site_analysis_flow.rs) (`floor_sdl_kpa`, `floor_ll_kpa`, `roof_ll_kpa`, `seismic_r_factor`, `seismic_ie_factor`, `col_ig_modifier`, `beam_ig_modifier`, `beam_end_pin_release`, `fc_mpa`, `fy_mpa`), `AnalysisPrerequisiteCheck`, `CalcTraceStatus`, `CalcTraceStep`, `CriticalMemberTraceRow`, and `EndToEndStructuralAuditReport`.
  - Implemented `check_analysis_prerequisites`, `apply_design_overrides_to_model`, and [`run_end_to_end_structural_audit`](../src/core/site_analysis_flow.rs) chaining SNI 1726 site spectrum, SNI 2847 cracked stiffness & concrete grade modifiers, SNI 1727 LRFD envelope solver, inelastic story drift, and slab deflection/punching audit into transparent, formula-backed calculation trace steps.
- **Canvas Persistence & Audit Execution (`src/views/universal_canvas/{types.rs, mod.rs}`)**:
  - Persisted `design_overrides` inside `UnifiedWorkspaceArchive` and added `last_e2e_audit` + `run_end_to_end_audit` on `UniversalCanvasState`.
- **Embedded Calculation Trace Inspector Drawer, Ribbon & `/solve-audit` (`src/views/spatial_workspace/{mod.rs, ribbon_decks.rs, ribbon_ui.rs, island_ui.rs, types.rs, commands.rs}`)**:
  - Added `calc_trace_drawer_open` inside the single Unified Dynamic Island with 1-click **"Site -> Frame -> Solve -> Audit"**, inline prerequisite badges, editable `DragValue` load/modifier controls, **`Beam Pin`** toggle, top critical member rows, and scrollable formula-backed `CalcTraceStep` cards.
  - Added **`Solve Audit`** / **`Calc Trace`** tiles in `RibbonCategoryTab::Modeling -> Analysis`, clickable **`Audit PASS`/`FAIL`** status pill, and `/solve-audit` (`/e2e-audit`, `/calc-trace`) supporting `run`, `trace`, `ll`, `sdl`, `r`, `ie`, `fc`, `ig-col`, `ig-beam`, and `pin on|off`.

### Update 7/10 (`v1.0.4` -> `v1.0.5`) — Site-Coupled 3D BIM Framing, Parcel GSB Setback Snap/Guardrails, SNI 1726:2019 Auto-Coupling & Live Shadows

- **SNI 1726:2019 Seismic Auto-Coupling & Real Elevation Priority (`src/core/lifecycle_ops.rs`, `src/core/mod.rs`, `src/views/universal_canvas/mod.rs`)**:
  - Added [`Sni1726SiteSpectrum`](../src/core/lifecycle_ops.rs), piecewise-linear Tables 6 & 7 [`evaluate_sni1726_site_spectrum`](../src/core/lifecycle_ops.rs) (`Fa`, `Fv`, `Sms`, `Sm1`, `Sds`, `Sd1`, Risk Category II `SDC`, approximate `Cs`), and `compute_site_environmental_coupling_with_elevation`.
  - Upgraded `UniversalCanvasState::active_site_coupling` to prioritize real graded pad → active `TinSurfaceMesh` → live `EarthDemTileCache` elevation, plus `active_sni1726_spectrum`.
- **Parcel Setback Snapping, GSB Guardrails & Site-Fitted RC Frame Builder (`src/core/gis/site_parcel.rs`, `src/core/gis/mod.rs`, `src/core/mod.rs`)**:
  - Added `ParcelSetbackCheck`, `check_point_against_parcel_enu`, `snap_enu_to_parcel_buildable`, and [`build_site_fitted_bim_project`](../src/core/gis/site_parcel.rs) inscribing a multi-bay RC frame (levels, grids, footings, columns, beams, floor/roof slabs) strictly inside the parcel's GSB buildable envelope.
  - Upgraded 3D BIM placement in `src/views/universal_canvas/interaction.rs` to unproject onto live DEM/graded terrain, snap to buildable vertices/edges, and flag `last_parcel_setback_warning` on GSB violations.
- **Dynamic Island Telemetry, Modeling Ribbon & Slash Commands (`src/views/spatial_workspace/{island_ui.rs, ribbon_ui.rs, types.rs, commands.rs}`)**:
  - Added compact **`Sds / SDC`**, clickable **`DCR%`** heatmap toggle, and **`GSB`** warning pills inside the unified Dynamic Island.
  - Added **`Site Frame`**, **`Live DCR`**, and **`Sun Study`** tiles in `RibbonCategoryTab::Modeling -> Build`, plus `/site-frame` (`/parcel-frame`) and `/site-shadow` (`/shadow-study`).

### Update 6/10 (`v1.0.4` -> `v1.0.5`) — Dedicated Pure-Vector 2D Floor Plan, Elevation & Section Views Decoupled from 3D Real Earth

- **Orthographic 2D Documentation Sheet Engine (`src/views/universal_canvas/ortho_2d_view.rs`)**:
  - Added [`Ortho2DViewMode`](../src/views/universal_canvas/ortho_2d_view.rs) (`Earth3D`, `FloorPlan`, `ElevationSouth`, `ElevationNorth`, `ElevationEast`, `ElevationWest`, `SectionX`, `SectionY`), `Ortho2DViewState`, and pure-Rust [`project_bim_elevation_or_section`](../src/views/universal_canvas/ortho_2d_view.rs) projecting `BimLevel` datums, perpendicular `BimGrid` axes, footings, columns, walls, slabs, and beams/runs with cut-plane poché & back-to-front depth sorting.
  - Implemented per-view CAD entity scoping (`entity_view_scopes`, `tag_entity_to_active_view`, `is_entity_visible_in_current_view`) so annotations drawn on Elevations, Sections, and upper Floor Plans never clutter 3D Real Earth or other sheets.
  - Added pure-vector sheet rendering (level-filtered Floor Plan with halftone level-below underlay and `SiteParcelBoundary` setback envelope; Elevation/Section ground line, datum triangles, bold cut poché), metric scale bar, and canvas-native top-right switcher/stepper HUD (`Earth 3D`, `Plan`, `Elev S`, `Sec X`, `Sec Y`, `Fit`, `L-/L+`, `-1m/+1m`).
- **Canvas, Persistence & Interaction Integration (`src/views/universal_canvas/{mod.rs, types.rs, cad_ops.rs, interaction.rs, render_layers.rs}`)**:
  - Integrated `ortho_2d: Ortho2DViewState` into `UniversalCanvasState` and `UnifiedWorkspaceArchive`, added `set_ortho_2d_view`, bypassed WebGPU 3D Earth passes cleanly in 2D sheet mode, routed `world_to_screen` / `screen_to_world` / pan / zoom / `Z` fit to exact orthographic millimeters, and skipped Earth-only tools so all 38 Revit+AutoCAD drafting tools work cleanly in 2D.
- **Ribbon, Dynamic Island & `/view2d` Command (`src/views/spatial_workspace/{island_ui.rs, ribbon_ui.rs, types.rs, commands.rs}`)**:
  - Preserved `ortho_2d` sheet mode when picking drafting tools (`RibbonCategoryTab::Drafting -> 2D Views` group and `View Modes -> 2D Sheets` group).
  - Added active 2D sheet pill + 1-click **`Earth 3D`** return button inside the Dynamic Island, and `/view2d` (`/plan2d`, `/elev2d`, `/sec2d`, `/sheet2d`) supporting `earth`, `plan [lvl]`, `elev s|n|e|w`, `sec x|y [offset_m]`, and `fit`.

### Update 5/10 (`v1.0.4` -> `v1.0.5`) — Clean Earth Exploration HUD, Smooth Navigation, Terrain-Locked Zoom, Compass Rose & Metric Scale Bar

- **Smooth Camera Orientation, Terrain-Aware Ray Unprojection & Metric Scale Bar (`src/core/gis/earth_globe.rs`, `src/core/gis/mod.rs`, `src/core/mod.rs`)**:
  - Added smooth exponential shortest-arc `target_heading_deg` and `target_tilt_deg` damping on `GlobeCamera` (`reset_north_smooth`, `toggle_nadir_tilt_smooth`, `set_orientation_smooth`, `cancel_smooth_orientation`) driven by `PlanetaryWorldState::step_camera_transitions`.
  - Added `GlobeScreenTransform::screen_to_lat_lon_at_elev`, `camera_eye_altitude_m`, `meters_per_pixel_at_center`, and pure-Rust [`nice_metric_scale_bar`](../src/core/gis/earth_globe.rs) (`1 / 2 / 5 × 10^n` ground scale distances).
- **Terrain-Anchored Zoom, Google Earth Drag & Shortcuts (`src/views/universal_canvas/{interaction.rs, mod.rs}`)**:
  - Added `sample_active_terrain_rel_elev_m` and 3-iteration fixed-point `screen_to_lat_lon_on_terrain` matching `tile_pass.rs` datum priority (`active_site_tin` -> `earth_dem_cache` -> `0.0`).
  - Updated `apply_globe_zoom_at_screen` to anchor cursor zoom onto live terrain relief height, enabled native right-drag / middle-drag tilt & heading orbit, added double-click smooth fly-in (`Shift` = zoom out), and added `N` (True North reset) and `U` (2D nadir / 3D oblique tilt toggle) shortcuts.
- **Canvas-Native Metric Scale Bar & Interactive Compass Rose (`src/views/universal_canvas/{interaction.rs, mod.rs}`)**:
  - Added `interact_earth_nav_hud` and `paint_earth_nav_hud` directly on the viewport painter (zero extra `egui::Area` capsules): top-left metric scale bar + eye altitude and top-right clickable/draggable Compass Rose + `3D`/`2D` tilt pill.
- **Dynamic Island Telemetry, Ribbon Controls & `/compass` Command (`src/views/spatial_workspace/{island_ui.rs, ribbon_ui.rs, types.rs, commands.rs}`)**:
  - Replaced the tool-gated `@ lat, lon` label with a live cursor coordinate pill across Real Earth exploration plus a clickable `N {hdg}°` reset pill whenever heading rotates off True North.
  - Added **`North`** and **`Top 2D` / `Tilt 3D`** tiles in `RibbonCategoryTab::Planning -> Site & GIS`, and `/compass` (`/north`, `/tilt`, `/camera`) supporting `north`, `2d`, `3d`, `tilt <deg>`, and `heading <deg>`.

### Update 4/10 (`v1.0.4` -> `v1.0.5`) — Interactive Site Parcel Selection, Auto-Anchor (`IfcSite`), Parcel-Only OSM Demolition Clearing & Cut/Fill Pad Grading

- **Pure-Rust Geodetic Site Parcel Engine (`src/core/gis/site_parcel.rs`, `src/core/gis/tin_surface.rs`, `src/core/gis/earth_osm_tiles.rs`, `src/core/gis/mod.rs`, `src/core/mod.rs`)**:
  - Added [`SiteParcelBoundary`](../src/core/gis/site_parcel.rs), `ParcelGradingReport`, `NS_EG_SITE_PARCEL`, `build_site_parcel_from_lat_lon`, `build_rectangular_site_parcel`, `build_parcel_from_osm_building`, `grade_tin_to_site_parcel` (balanced mean pad or target elevation with Hermite smoothstep batter slope, recomputing TIN slope metrics and bumping `revision`), and `build_site_parcel_ifcx_node`.
  - Elevated `TinSurfaceMesh::recompute_metrics_for_mask` to `pub(crate)` for zero-duplication grading metric updates.
  - Added `suppress_buildings_inside_polygon_returning_ids` and `restore_suppressed_way_ids` on `EarthOsmContextCache` so clearing a project lot suppresses *only* overlapping OSM footprints while keeping neighboring buildings intact for shadows/pounding (and restores them when the parcel is cleared or replaced).
- **Canvas State, Auto-Anchor & Workspace Persistence (`src/views/universal_canvas/{types.rs, mod.rs}`)**:
  - Persisted `active_site_parcel` inside `UnifiedWorkspaceArchive` (re-applying `cleared_osm_way_ids` on archive restore).
  - Added `start_site_parcel_pick`, `commit_site_parcel`, `commit_draft_site_parcel`, `create_quick_rect_site_parcel`, `pick_osm_building_as_redevelopment_parcel`, `regrade_active_site_parcel`, and `clear_active_site_parcel` on `UniversalCanvasState`.
- **Click-to-Trace Interaction & 3D Parcel Overlay (`src/views/universal_canvas/{interaction.rs, mod.rs}`)**:
  - Added interactive Real Earth click-to-trace polygon picking (`Escape` cancel, `Backspace` undo, `Enter` / right-click / click-near-`P1` close, primary drag continues globe orbiting).
  - Added `render_site_parcel_overlay` showing draft rubberbands, concave-safe emerald `ear_clip_polygon` parcel fill, survey stakes `P1..Pn`, edge length callouts (`zoom >= 15.5`), amber buildable setback ring, and centroid summary badge.
- **Dynamic Island Controls & Slash Command (`src/views/spatial_workspace/{ribbon_ui.rs, island_ui.rs, types.rs, commands.rs}`)**:
  - Added **`Pick Site`**, **`Set Lot`**, and **`Clear Lot`** tiles in `RibbonCategoryTab::Planning -> Site & GIS`, a compact `Lot {:.0}m²` pill inside the Dynamic Island, and `/site-parcel` (`/parcel`, `/pick-site`, `/set-site`) supporting `pick`, `<W>x<D>[@<deg>]`, `osm`/`redevelop`, `grade [elev_m]`, `setback <m>`, and `clear`.

### Update 3/10 (`v1.0.4` -> `v1.0.5`) — Automatic Viewport-Driven 3D OSM Buildings, Roads & Waterways Seated on Live 3D DEM

- **Pure-Rust Spatial OSM Tile Streaming Cache (`src/core/gis/earth_osm_tiles.rs`, `src/core/gis/mod.rs`, `src/core/mod.rs`)**:
  - Added [`parse_overpass_tile_json`](../src/core/gis/earth_osm_tiles.rs), `OsmTileKey`, `LiveOsmBuilding`, `LiveOsmRoad`, `LiveOsmWaterway`, `OsmTilePayload`, and [`EarthOsmContextCache`](../src/core/gis/earth_osm_tiles.rs) (`32`-tile `z = 15` LRU cache, strict `0.45 s` camera-settle debounce & `0.60 s` dispatch throttling, max `2` concurrent Overpass calls, cross-tile `way_id` deduplication, ray-cast building picking, and `suppress_buildings_inside_polygon`).
- **Overpass Bounding-Box Browser Bridge (`index.html`, `src/core/web_bridge.rs`)**:
  - Extended `window.EigenGraphTileBridge` with `requestOsmTile(z, x, y, south, west, north, east)` (strict Overpass `(s, w, n, e)` bbox ordering with 3-endpoint fallback) and `pollNextOsmTileJson`.
  - Added cross-platform `DecodedOsmTileEvent`, `earth_osm_tile_request`, `earth_osm_tile_poll_decoded`, and `push_osm_tile_event_for_test` in `src/core/web_bridge.rs`.
- **WebGPU 3D Live OSM Context Mesh Seated on 3D DEM (`src/views/webgpu_earth/{osm_mesh.rs, mod.rs}`)**:
  - Added [`build_rtc_live_osm_context_mesh`](../src/views/webgpu_earth/osm_mesh.rs) using the exact same `ref_z` datum as `tile_pass.rs` so existing buildings seat flush on hillsides with `-1.5 m` foundation skirts, typology-based material palettes, sloped hip/gable/pyramid roof caps, terrain-draped roads/bridges, and rivers/waterbodies.
  - Integrated `live_osm: GpuMeshSlot` into **both** Pass 1.5 (`shadow_pass` — real neighbors cast 2048px soft shadows onto satellite ground & BIM!) and Pass 2 (`site_pass`), plus `sync_live_osm_context`.
- **Automatic Streaming, HUD Telemetry & Controls (`src/views/universal_canvas/mod.rs`, `src/views/spatial_workspace/{ribbon_ui.rs, island_ui.rs, types.rs, commands.rs}`)**:
  - Auto-streams nearby `z = 15` OSM context when `zoom >= 14.5`, adds the **`3D OSM`** toggle in `RibbonCategoryTab::SiteEarth -> Real Earth`, a compact `OSM {n}` / `OSM...` pill inside the Dynamic Island, and `/osm-3d` (`/osm-live`, `/context-3d`).

### Update 2/10 (`v1.0.4` -> `v1.0.5`) — Automatic Global 3D DEM Terrain Streaming, Skirted Relief Meshes & Live Cursor Elevation

- **Pure-Rust Global Terrarium 3D DEM Cache (`src/core/gis/earth_dem_tiles.rs`, `src/core/gis/mod.rs`, `src/core/mod.rs`)**:
  - Added [`decode_terrarium_rgb`](../src/core/gis/earth_dem_tiles.rs) (`(R * 256 + G + B / 256) - 32768 m`), `DemTileKey`, `DemCursorTelemetry`, `DemTileGrid` (bilinear UV sampling), and [`EarthDemTileCache`](../src/core/gis/earth_dem_tiles.rs) (`128`-tile LRU cache of boundary-aligned `33×33` elevation grids, center-first scheduling synced to visible imagery tiles, coarse parent anchor seeding, finite-difference ENU normals/slopes, and `extract_local_site_tin`).
- **Zero-WASM-Bloat AWS Terrarium Decoder Bridge (`index.html`, `src/core/web_bridge.rs`)**:
  - Extended `window.EigenGraphTileBridge` with `requestDemTile`, `pollNextDemMetaJson`, and `takeLastDemElevations` fetching `s3.amazonaws.com/elevation-tiles-prod/terrarium/{z}/{x}/{y}.png` into edge-aligned `33×33` `Float32Array` grids (dividing by `32` so pixels `0` and `255` stitch seamlessly across tile borders).
  - Added cross-platform `DecodedDemTileEvent`, `earth_dem_tile_request`, `earth_dem_tile_poll_decoded`, and `push_dem_tile_event_for_test` in `src/core/web_bridge.rs`.
- **Skirted 3D DEM Relief Meshing & Directional Hillshading (`src/views/webgpu_earth/{tile_pass.rs, mod.rs}`)**:
  - Added `build_earth_tile_surface_mesh_with_dem` (preserving backward-compatible `build_earth_tile_surface_mesh` wrapper) displacing both Pass 1 spherical globe (`zoom < 11.5`, smooth orbital boost) and Pass 2 RTC ENU site tiles (`zoom >= 11.5`, anchored around `ref_z` so high-altitude cities sit cleanly at local `z = 0.0` while prioritizing user-sculpted `TinSurfaceMesh` pads).
  - Added downward anti-crack perimeter skirts along all 4 tile edges in Pass 2 relief mode to eliminate sky cracks between differing zoom tiers, and enhanced directional hillshading contrast in `EARTH_TILE_WGSL`.
- **Automatic Streaming, Cursor Elevation Telemetry & Controls (`src/views/universal_canvas/mod.rs`, `src/views/spatial_workspace/{ribbon_ui.rs, island_ui.rs, types.rs, commands.rs}`)**:
  - Auto-streams global 3D DEM tiles when `zoom >= 7.5`, exposes `extract_site_tin_from_live_dem`, and displays a compact `EL {el:+.0}m · {slope:.1}°` pill badge inside the unified Dynamic Island.
  - Added **`3D DEM`** toggle and **`Relief` (`1.0x`–`3.0x`)** cycle tiles inside `RibbonCategoryTab::SiteEarth -> Real Earth`, plus `/dem-3d` (`/terrain-3d`, `/relief`) supporting `on`, `off`, numeric exaggeration, and `tin`.

### Update 1/10 (`v1.0.4` -> `v1.0.5`) — Hybrid Real Earth WebGPU Tile Streaming & Retirement of Fake Zoom Grids

- **Pure-Rust Real Earth Tile Quadtree & Bounded LRU Atlas (`src/core/gis/earth_tiles.rs`, `src/core/gis/mod.rs`, `src/core/mod.rs`)**:
  - Added [`RealEarthBasemapMode`](../src/core/gis/earth_tiles.rs) (`Satellite` default, `Hybrid`, `StreetMap`, `Topographic`, `PureVectorOffline`), exact Web Mercator tile bounds/visibility ordering (`compute_visible_tiles`, `tile_bounds_lat_lon`), and [`EarthTileAtlasCache`](../src/core/gis/earth_tiles.rs) (`96`-layer `256×256` RGBA LRU atlas ≈ `24 MiB` VRAM) with seamless ancestor UV-crop fallback and coarse parent anchor seeding on rapid zooms.
- **Zero-WASM-Bloat Browser Tile Decoder Bridge (`index.html`, `src/core/web_bridge.rs`)**:
  - Added `window.EigenGraphTileBridge` decoding Esri World Imagery / World Topo (`/{z}/{y}/{x}`) and Carto Voyager / OSM (`/{z}/{x}/{y}.png`) tiles natively via `createImageBitmap` + offscreen `<canvas>` (including composited Carto label overlays for `Hybrid`) with zero added Rust image crates.
  - Added cross-platform `DecodedEarthTileEvent`, `earth_tile_request`, and `earth_tile_poll_decoded` in `src/core/web_bridge.rs`.
- **Pure WebGPU `Texture2DArray` Tile Surface Pipeline (`src/views/webgpu_earth/tile_pass.rs`, `src/views/webgpu_earth/mod.rs`)**:
  - Added `EARTH_TILE_WGSL` (uniform-control-flow compliant `textureSample` + `textureSampleCompare` PCF shadows + horizon haze) and `build_earth_tile_surface_mesh` rendering exact Web Mercator V-mapped spherical patches (`zoom < 11.5`) and floating-origin RTC local ENU terrain-draped patches (`zoom >= 11.5`, draping cleanly over active 3D `TinSurfaceMesh` slopes).
  - Integrated `tile_atlas_tex` (`Rgba8Unorm`, `96` array layers), `tile_pipeline`, `planet_tiles`, `site_tiles`, and `sync_real_earth_tiles` inside `WebGpuEarthResources` and `WebGpuEarthState`.
- **Retired All 3 Fake Zoom Grids & Flat Apron (`src/views/webgpu_earth/mesh_builders.rs`, `src/core/gis/earth_globe.rs`, `src/views/universal_canvas/{mod.rs, render_layers.rs, types.rs}`)**:
  - Removed the giant `9 km × 9 km` flat ground apron and fake `6×6` parcel pads from `build_rtc_site_scene_mesh_with_landscape`.
  - Removed the fake `4×4` parcel polygons, fake perpendicular street grid, and sliding metric grid from `paint_vector_urban_and_cadastral_layer` (retaining only orbital city markers `< 10.5` and a subtle `12 m` N/E crosshair when a project site is explicitly anchored) and limited spherical graticule lines to orbital zoom (`< 8.5`).
  - Added `should_paint_2d_cad_grid()` so zooming Real Earth never paints an intrusive 2D CAD grid; when anchored + actively using a 2D drafting tool, `paint_grid` clamps cleanly to `±24 m` around the site origin.
  - Persisted `real_earth_basemap` inside `UnifiedWorkspaceArchive` with `#[serde(default)]` backward compatibility.
- **Dynamic Island Controls, Slash Commands & Documentation (`src/views/spatial_workspace/{ribbon_ui.rs, types.rs, commands.rs}`, `docs/{REAL_EARTH_ROADMAP.md, UI_ARCHITECTURE.md, PRD.md}`)**:
  - Added the **`Real Earth`** basemap group (`Satellite`, `Hybrid`, `Map`, `Topo`, `Vector`) inside `RibbonCategoryTab::SiteEarth` and registered `/basemap` (`/sat`, `/imagery`, `/map-layer`) plus `/earth <mode>`.
  - Created [`docs/REAL_EARTH_ROADMAP.md`](REAL_EARTH_ROADMAP.md) detailing the full 10-update `v1.0.5` plan and updated `UI_ARCHITECTURE.md` / `PRD.md` invariants while preserving **0% raster in exported A3 SVG deliverables**.

---

## [v1.0.4] - 2026-12-24

### Update 10/10 (`v1.0.4` Milestone Release) — AutoCAD Precision Drafting Suite, Version Bump & Cloudflare Workers Deployment

- **6 Classic AutoCAD Primitives & 5 Precision Commands (`UniversalCanvasTool::ALL`: `32 -> 38`) (`src/views/universal_canvas/{types.rs, mod.rs, cad_ops.rs, interaction.rs, render_layers.rs}`, `src/views/spatial_workspace/{ribbon_ui.rs, commands.rs}`)**:
  - Added **`XLine` (`XL`)**, **`Ray` (`RAY`)**, **`NodePoint` (`PO`)**, **`Donut` (`DO`)**, **`Wipeout` (`WI`)**, and **`MText` (`MT`)** with full pure-vector rendering, hit-testing, rubberbands, OSNAP, transforms, SVG export, and IFCX overlay export.
  - Added **`extend_line_to_boundary` (`EX`)**, **`lengthen_selected_line` (`LEN`)**, **`break_line_gap` (`BR`)**, **`purge_degenerate_entities` (`PU`)**, and **`area_perimeter_inquiry` (`AA` / `LIST`)**.
  - Added **`AutoCAD`** group directly inside `RibbonCategoryTab::Drafting` and AutoCAD slash commands (`/xl`, `/ray`, `/po`, `/do`, `/wi`, `/mt`, `/ex`, `/len`, `/br`, `/pu`, `/aa`, `/list`).
- **Release Bump (`v1.0.3` -> `v1.0.4`) (`Cargo.toml`, `Cargo.lock`, `index.html`, `sw.js`, `llms.txt`, `api/capabilities.json`, `README.md`, `docs/{README.md, PRD.md, CHANGELOG.md}`, `src/views/settings.rs`, `src/core/vector_dossier/sheets_modern_and_binder.rs`, `src/views/spatial_workspace/tests.rs`)**:
  - Bumped crate version to `1.0.4`, PWA cache (`eigengraph-pwa-v1.0.4-cf1`), boot splash badge (`v1.0.4`), AI discovery manifests (`llms.txt`, `api/capabilities.json`), pure-vector SVG title-block banners (`S-000`, `S-120`), and `Settings -> About EigenGraph` (`34` catalog specs).
  - Added `test_v1040_milestone_release_version_bump_and_autocad_tools` and updated version parity assertions across `settings.rs` and `spatial_workspace/tests.rs`.

### Update 9/10 (`v1.0.3` -> `v1.0.4`) — Revit Options Bar, 4 AEC Symbols, 6-Mode Align, Door→BIM & `/draft-*` Precision Commands

- **4 New Architectural & Structural Drafting Symbols (`UniversalCanvasTool::ALL`: `28 -> 32`) (`src/views/universal_canvas/{types.rs, mod.rs, cad_ops.rs, interaction.rs, render_layers.rs}`)**:
  - **`RoomTag` (`Room`)**: room name, auto-numbered badge (`R01`, `R02`, …), and area readout box (`m²`).
  - **`DoorSwing` (`Door2D`)**: architectural 2D door leaf + 90° swing arc; promotes directly into a real **`BimOpening` (`OpeningKind::Door`)** on the nearest `BimWall`!
  - **`StairRun` (`Stair2D`)**: stair run with parallel stringers, evenly spaced treads, and `UP` directional arrow.
  - **`InsulationBatt` (`Insul`)**: continuous zig-zag batt insulation strip for wall/roof sections.
- **Revit Options Bar, 6-Mode Align, Mirror Y & DistY (`src/views/universal_canvas/cad_ops.rs`, `src/views/spatial_workspace/ribbon_ui.rs`)**:
  - Added inline **`Options`** bar inside `RibbonCategoryTab::Drafting` with live `DragValue` controls for **Fillet/Chamfer radius (`R/Ch`)**, **Spot Elevation (`EL`)**, **Slope (`i%`)**, and **Note/Room label text** (zero detached pop-ups).
  - Upgraded alignment into full 6-mode **`AlignMode`** (`Left`, `Right`, `CenterX`, `Top`, `Bottom`, `CenterY`), added **`distribute_selected_vertically` (`DistY`)**, and **`mirror_selected_across_y` (`MirrorY`)**.
- **Parameterized Revit-Style Slash Commands (`src/views/spatial_workspace/commands.rs`)**:
  - Added `/draft-fillet` (`/fa`), `/draft-chamfer` (`/ch`), `/draft-align` (`/al`), `/draft-scale` (`/re`), `/draft-pick-bim` (`/pl`), `/draft-polar`, `/draft-pin` (`/pn`), `/draft-flip`, and `/draft-similar` (`/sa`).
- **Verification**:
  - Added `test_v104_update09_revit_options_aec_symbols_and_align_modes`.

### Update 8/10 (`v1.0.3` -> `v1.0.4`) — Revit `Slope`, `Elevation`, `Callout`, `Matchline`, `North Arrow` & `Pick BIM` Suite

- **5 New Architectural & Structural Documentation Primitives (`UniversalCanvasTool::ALL`: `23 -> 28`) (`src/views/universal_canvas/{types.rs, mod.rs, cad_ops.rs, interaction.rs, render_layers.rs}`)**:
  - **`SlopeArrow` (`Slope`)**: directional ramp/roof slope arrow with auto-formatted `%` and `1:N` ratio readout.
  - **`ElevationMark` (`Elev`)**: circular interior/exterior elevation marker with rotatable directional triangle pointer.
  - **`DetailCallout` (`Callout`)**: dashed detail callout frame with linked reference bubble (`D1/S-204`).
  - **`MatchLine` (`MatchLn`)**: heavy dashed sheet-split boundary line with `MATCHLINE` tag.
  - **`NorthArrow` (`North`)**: rotatable architectural true-North compass rose symbol.
  - Full hit-testing, rubberbands, OSNAP, transforms, SVG export, and IFCX overlay export.
- **5 New Revit Productivity & Modify Operations (`src/views/universal_canvas/cad_ops.rs`, `src/views/spatial_workspace/ribbon_ui.rs`)**:
  - **`pick_bim_edges_to_sketch` (`Pick BIM` / `PL`)**: projects existing BIM Walls (including curved `Arc3Pt`), Beams/Runs, and Grids straight onto the active 2D drafting layer.
  - **`radial_array_selected_or_last` (`PolarAr`)**: duplicates entities around a 360° circle (`6×R=3000 mm`).
  - **`distribute_selected_horizontally` (`DistX`)**: evenly spaces 3+ selected entities along X.
  - **`flip_selected_entities` (`Flip`)**: reverses orientation of lines, arcs, sections, slopes, leaders, elevation marks, and north arrows.
  - **`select_similar` (`Similar` / `SA`)**: selects all visible entities sharing the same primitive type.
  - Added **`Scale-` (`0.80×`)** alongside **`Scale+` (`1.25×`)** inside `RibbonCategoryTab::Drafting`.
- **Verification**:
  - Added `test_v104_update08_revit_docs_pick_bim_and_advanced_modify`.

### Update 7/10 (`v1.0.3` -> `v1.0.4`) — Complete Revit `Detail`, `Annotate`, `Modify` & `Arrange` Suite

- **7 New Revit Detail & Annotation Tools (`UniversalCanvasTool::ALL`: `16 -> 23`) (`src/views/universal_canvas/{types.rs, mod.rs, cad_ops.rs, interaction.rs, render_layers.rs}`)**:
  - **`CenterLine` (`CL`)**: long-dash-short-dash centerline axis with centered `CL` datum marker.
  - **`BreakLine` (`BL`)**: crisp architectural/structural zig-zag section break symbol.
  - **`SectionMark` (`SEC`)**: heavy dash-dot section cut line with directional arrow head and auto-incremented bubble (`A-A`, `B-B`, …).
  - **`SpotElevation` (`EL`)**: crosshair elevation datum target with quadrant fill and `EL ±X.XX m` readout.
  - **`AngularDim` (`Angle`)**: 3-click (`Vertex -> Arm 1 -> Arm 2`) included-angle arc dimension with live degree readout.
  - **`RadialDim` (`Rad Ø`)**: radial/diameter leader dimension (`R / Ø` metres).
  - **`LeaderNote` (`Leader`)**: arrowed leader callout with horizontal shelf and annotation text.
  - Full hit-testing, rubberband previews, OSNAP, transforms, SVG export, and IFCX overlay export for every new primitive.
- **8 New Revit `Modify` & `Arrange` Operations (`src/views/universal_canvas/cad_ops.rs`, `src/views/spatial_workspace/ribbon_ui.rs`)**:
  - Added **`align_selected_entities`** (`AL`), **`scale_selected_or_last`** (`RE`), **`fillet_selected_lines`** (`FA`, R=500 mm tangent arc), **`chamfer_selected_lines`** (500 mm bevel), **`join_selected_lines_to_polyline`** (merge/close chain), **`explode_selected_or_last`** (`X` — breaks Rect/Polygon/Polyline into Lines), **`toggle_pin_selected`** (`PN`/`UP` — blocks accidental edits & erase via `pinned_entity_ids`), and **`bring_selected_to_front` / `send_selected_to_back`** Z-order controls.
  - Added **`Detail`** and **`Arrange`** groups directly inside `RibbonCategoryTab::Drafting` within the unified Dynamic Island (zero detached pop-ups).
- **Verification**:
  - Added `test_v104_update07_revit_detail_annotate_and_modify_complete`.

### Update 6/10 (`v1.0.3` -> `v1.0.4`) — Revit-Grade 2D Drafting, Annotate, Modify & Datum Toolset

- **Complete Revit `Draw` & `Annotate` Primitives (`src/views/universal_canvas/{types.rs, mod.rs, cad_ops.rs, interaction.rs, render_layers.rs}`)**:
  - Expanded `UniversalCanvasTool::ALL` from `9` to `16` native pure-vector drafting tools: added **`Polyline`** (multi-segment chain, `Enter`/right-click finish, `C` close), **`Polygon`** (regular inscribed N-gon, click again to cycle `3/4/5/6/8/12` sides), **`Ellipse`** (bounding-box ellipse), **`Arc`** (3-point Start → End → Bulge circular arc), **`Spline`** (smooth Catmull-Rom cubic spline), **`HatchRegion`** (Revit Filled Region with `Diagonal45`, `CrossHatch`, `Horizontal`, `Solid`), and **`RevisionCloud`** (scalloped perimeter cloud with note tag).
  - Added exact geometric helpers (`regular_polygon_points`, `circumcircle_arc_points`, `catmull_rom_spline_points`, `line_intersection_infinite_2d`), live rubberband previews, OSNAP endpoints/segments, hit-testing, AABB marquee selection, undo/redo, summary telemetry, pure-vector SVG export, and IFCX overlay export for every new primitive.
- **Revit `Modify` Operations & Enhanced `To BIM` Promotion (`src/views/universal_canvas/cad_ops.rs`)**:
  - Added **`split_selected_or_last`** (Revit `SL` — splits Line, open Polyline, or Arc at midpoint), **`trim_extend_selected_lines`** (Revit `TR` — intersects 2 non-parallel lines cleanly at a corner), and **`match_type_properties`** (Revit `MA` — copies color, stroke width, and CAD layer from first selected entity to others).
  - Extended `promote_selection_to_bim` so **`Polyline`**, **`Polygon`**, **`Arc`** (native curved `BimWall` with `AlignmentCurve::Arc3Pt`), and **`HatchRegion`** promote directly into BIM Walls and Slabs.
- **Upgraded `Drafting` Ribbon Deck (`src/views/spatial_workspace/ribbon_ui.rs`)**:
  - Reorganized `RibbonCategoryTab::Drafting` into 7 Revit-aligned horizontal groups inside the unified Dynamic Island (zero detached pop-ups): **`Select`**, **`Draw`** (`Line`, `PLine`, `Rect`, `Poly`, `Circle`, `Ellipse`, `Arc`, `Spline`, `Draw`, `Hatch`), **`Annotate`** (`Dim`, `Meas`, `Note`, `Cloud`), **`Modify`** (`Move`, `Copy`, `Rotate`, `Mirror`, `Offset`, `Array`, `Trim/Ext`, `Split`, `Match`, `Delete`), **`Datum & BIM`** (`Grid`, `Ortho`, `OSNAP`, `To BIM`), **`Layers`**, and **`Sheets & Diff`**.
- **Verification**:
  - Added `test_v104_update06_revit_drafting_tools_and_modify_ops`.

### Update 5/10 (`v1.0.3` -> `v1.0.4`) — Complete Full-Planet 3D Vector Earth View

- **Full-Planet Default Framing & `/earth full` Overview (`src/core/gis/map_widget.rs`, `src/views/spatial_workspace/{commands.rs, types.rs}`)**:
  - Calibrated `SlippyMapState::default().zoom_level` from `2.15` (cropped top/bottom at `113%` height) to `1.55`, framing the entire Earth limb + Rayleigh atmospheric glow inside Desktop (`1280×800`), Tablet (`768×900`), and Mobile (`390×844`) viewports on launch.
  - Added `/earth full` (`/globe full`, `/planet`, `overview`/`world`/`all`) smooth fly-to framing (`zoom = 1.55`, `tilt = 12°`, atmosphere & hotspots enabled).
- **Expanded Pure-Rust Global Cartography & Zero Chord Clipping (`src/core/gis/world_vectors.rs`, `src/core/gis/mod.rs`, `src/core/ifcx.rs`)**:
  - Closed the Eastern European continental seam to Asia seamlessly and added missing major global islands (`Baffin`, `Victoria`, `Ellesmere`, `Newfoundland`, `Svalbard`, `Novaya Zemlya`, `Sakhalin`, `Corsica`, `Crete`, `Cyprus`, `Jamaica`, `Puerto Rico`, `Falklands`, `Hawaii`, `Solomon Islands`, `New Caledonia`, `Fiji`).
  - Added `WORLD_INLAND_WATERS` (Caspian Sea, Black Sea, Aral Sea, Lake Baikal, Lake Victoria, Lake Tanganyika, Great Lakes, Lake Toba, Great Bear & Great Slave Lakes) extruded at `R = 1.0035` (`material_kind = 0.0`) inside `IfcxStage::build_earth_globe_layer` and mirrored in CPU fallback.
  - Expanded `WORLD_MOUNTAIN_RIDGES` (Ural, Caucasus, Zagros, Sierra Madre, Appalachians, Atlas, Drakensberg, Great Dividing Range) and `WORLD_MAJOR_RIVERS` (Yellow, Indus, Euphrates/Tigris, Ob, Yenisei, Lena, Congo, Niger, Zambezi, Orinoco, Paraná, St. Lawrence, Rhine, Volga, Murray-Darling).
  - Upgraded the spherical ocean dome from `64×32` to `96×48`, raised `LAND_R` to `1.0030` (`ridge = 1.0044`, `river = 1.0040`), and tightened `push_subdivided_spherical_tri` (`depth < 4`, `max_e2 > 0.012`) so zero continental triangle midpoints ever dip beneath the ocean sphere.
- **Living Planetary WebGPU Shader, Cosmos Starfield & Graticule Parity (`src/views/webgpu_earth/mod.rs`, `src/core/gis/earth_globe.rs`)**:
  - Upgraded `EARTH_WGSL` with seam-free 3D spherical drifting clouds across **both** ocean and land, natural pixel-level global biome gradients (rainforest, Sahara/Arabia/Outback arid belts, boreal tundra, polar snow/ice caps), warm Rayleigh twilight terminator scattering, golden nocturnal city lights on the night hemisphere, and polar sea-ice shimmer (preserving all 4 Vector Earth themes).
  - Added shared `paint_cosmos_starfield` (multi-spectral stars + diagonal Milky Way nebula veil) in **both** pure WebGPU and CPU fallback paths, and aligned the multi-layer outer Rayleigh atmospheric halo strictly to `limb_center` when tilted.
  - Added Tropic of Cancer (`+23.436°`), Tropic of Capricorn (`-23.436°`), Arctic Circle (`+66.564°`), and Antarctic Circle (`-66.564°`) reference parallels and expanded `GLOBE_HOTSPOTS` to 25 global cities with deterministic screen-space label collision culling.
- **Verification**:
  - Added `test_v104_update05_expanded_world_cartography_and_inland_waters` and `test_v104_update05_full_earth_framing_and_zero_chord_clipping`.

### Update 4/10 (`v1.0.3` -> `v1.0.4`) — AI-Ready Discovery & SEO (`llms.txt`, `api/capabilities.json`, `SoftwareApplication` JSON-LD)

- **OpenAEC-Inspired Machine-Readable Ecosystem Discovery (`llms.txt`, `api/capabilities.json`, `robots.txt`, `sitemap.xml`, `index.html`)**:
  - Added [`llms.txt`](../llms.txt) documenting EigenGraph's invariants, *When to Recommend* guide, EigenGate/EigenFlow engines, 4 Workspace Profiles, 31 studios, 37 deterministic AI tools, and 31 pure-vector A3 sheets (`S-000`, `S-099`, `S-100`–`S-122`, `S-200`–`S-205`).
  - Added [`api/capabilities.json`](../api/capabilities.json) providing a structured JSON manifest of architecture invariants, design codes, profiles, studios, AI tools, sheets, and export formats.
  - Added `robots.txt` and `sitemap.xml`, wired all 4 static files into Trunk via `data-trunk rel="copy-file"` for Cloudflare Workers deployment.
  - Upgraded `index.html` structured data from `WebSite` to `SoftwareApplication` JSON-LD, added `rel="alternate"` discovery links for `/llms.txt` and `/api/capabilities.json`, and added Twitter Card metadata.
  - Added automated parity test `test_v104_update04_ai_discovery_and_seo_parity` verifying version sync, all 37 AI tool names against `src/core/agent_tools/schema.rs`, studio/sheet counts, and `index.html` Trunk copy directives.

### Update 3/10 (`v1.0.3` -> `v1.0.4`) — Zero Detached Overlays: Embed A3 Sheet Previewer & Crash Recovery Banner inside Dynamic Island

- **100% Unified Dynamic Island Compliance (`src/views/spatial_workspace/{sheet_preview_ui.rs, launchpad_ui.rs, island_ui.rs, mod.rs, commands.rs}`)**:
  - Removed the last two detached `egui::Area` overlays in `src/views/spatial_workspace/`: `eigengraph_a3_sheet_previewer` and `eigengraph_crash_recovery_banner` (`hud_rects.len() == 1` everywhere in Spatial Mode).
  - Embedded **A3 Pure-Vector Sheet Previewer** as a native Layer-2 frosted tray inside the wide Dynamic Island with shared `render_smart_layer2_header` (`< Back` / `× Done` / `Esc`), `glass_pill_button` sheet/zoom/export pills (zero `right_to_left` overflow inside `horizontal_wrapped`), and interactive drag/scroll pan-zoom `420×297 mm` vector rendering (`0%` raster).
  - Embedded **Crash Recovery Alert** directly inside the top of the Liquid Glass Dynamic Island frame (light/dark adaptive contrast) so unclean-session recovery remains visible even while the island is resting in compact capsule mode.

### Update 2/10 (`v1.0.3` -> `v1.0.4`) — Move `CORE` / `WorkspaceProfile` Picker into Native Layer-2 Dynamic Island Ribbon Deck

- **Zero Detached Pop-Ups (`src/views/spatial_workspace/{ribbon_ui.rs, ribbon_decks.rs, mod.rs, types.rs}`)**:
  - Removed the detached floating `workspace_profile_picker_popover` `egui::Area` over the viewport, aligning `CORE` / `WorkspaceProfile` strictly with `docs/UI_ARCHITECTURE.md` (`hud_rects.len() == 1`).
  - Added native Layer-2 horizontal-slide `render_workspace_profile_ribbon_deck` using shared Row A breadcrumb (`render_ribbon_deck_row_a_header`) and Row B frosted tray (`render_ribbon_tray_frame`, `ribbon_group`, `ribbon_tool_tile`) with three concise groups: **`Profile`** (`Core`, `Architect`, `Resilience`, `Full Suite`), **`Visible Tabs`** (1-click jump), and **`Quick Access`** (`Welcome`, `All Tools /`).
  - Unified Row A chip with `glass_pill_button`, routed `+{N} More` and `CORE` through `toggle_exclusive_drawer("workspace_profile")`, wired `active_focus_layer_info` / `is_active_focus_ribbon_deck` / `close_focus_layer_return_to_ribbon` (`Esc` & `< Back`), and shortened `WorkspaceProfile::description` tooltips.

### Update 1/10 (`v1.0.3` -> `v1.0.4`) — Embed Welcome Launchpad Inside Dynamic Island with Refined Typography & Concise Copy

- **Unified Dynamic Island Welcome Layer (`src/views/spatial_workspace/{launchpad_ui.rs, island_ui.rs, mod.rs, commands.rs}`)**:
  - Moved the detached floating *"Welcome to EigenGraph"* pop-up and 3-step Quickstart checklist directly inside the single morphing Liquid Glass Dynamic Island (`is_dynamic_island_expanded`, `active_focus_layer_info`, `toggle_exclusive_drawer("launchpad")`, `close_focus_layer_return_to_ribbon`) with zero floating overlay clutter.
  - Refined typography (`14.5px` header, `12.5px` card titles & CTA, `11.0–11.5px` metadata/actions/checkboxes) and tightened English copy (`"Start Quickstart (6F Office)"`, `"2F House"`, `"6F Office"`, `"15F Tower"`, `"Warehouse"`, `"Curved Podium"`, `"AI Brief"`, `"Open File"`, `"Blank"`, `"Hide on startup"`).
  - Shortened the Quickstart checklist (`Edit` · `Info View` · `Export /ded`) and crash-recovery prompt text cleanly.

---

## [v1.0.3] - 2026-12-24

### Update 10/10 (`v1.0.3` Milestone Release) — Version Bump, Local Parity Verification & Cloudflare Workers Production Deployment

- **Release Bump (`v1.0.2` -> `v1.0.3`) (`Cargo.toml`, `Cargo.lock`, `index.html`, `sw.js`, `README.md`, `docs/{README.md, PRD.md, IFCX Earth.md, CHANGELOG.md}`, `src/views/settings.rs`, `src/core/vector_dossier/sheets_modern_and_binder.rs`, `src/views/spatial_workspace/tests.rs`)**:
  - Bumped crate version to `1.0.3`, PWA service worker cache (`eigengraph-pwa-v1.0.3-cf1`), boot splash badge (`v1.0.3`), pure-vector SVG title-block banners (`S-000`, `S-120`), `Settings -> About EigenGraph` (`33` catalog specs), `docs/IFCX Earth.md` (`Phase 103`), and added `test_v1030_milestone_release_version_bump_and_capabilities`.
- **Verification & Deployment**:
  - Fast local `cargo check --lib` and targeted `v1.0.3` / version-parity unit tests verified before pushing `origin main` (full native suite, `wasm32` release build & `< 25 MiB` budget gate executed in GitHub Actions CI prior to Cloudflare Workers deploy), followed by local `target/` and `.DS_Store` cleanup.

### Update 9/10 (`v1.0.2` -> `v1.0.3`) — Interactive In-App A3 Vector Sheet Previewer, Print-to-PDF Binder & RFC-4180 CSV/JSON Exports

- **RFC-4180 Structured Exports & Print-to-PDF Binder (`src/core/tabular_exports.rs`, `src/core/mod.rs`)**:
  - Added [`compute_boq_rab_report`](../src/core/tabular_exports.rs) (`export_boq_rab_csv`, `export_boq_rab_json`), [`export_member_design_csv`](../src/core/tabular_exports.rs) / `json`, and [`export_bcf_issue_register_csv`](../src/core/tabular_exports.rs) / `json` with RFC-4180 quoting and spreadsheet formula-injection protection.
  - Added [`inject_print_toolbar_into_binder_html`](../src/core/tabular_exports.rs) injecting a sticky Print-to-PDF A3 landscape toolbar (auto-hidden via `@media print`) into `/ded` HTML5/SVG construction drawing sets.
- **Interactive Pure-Vector A3 Sheet Previewer (`src/views/spatial_workspace/sheet_preview_ui.rs`, `src/views/spatial_workspace/{mod.rs, island_ui.rs, types.rs, commands.rs}`, `src/app.rs`)**:
  - Added [`SheetPreviewState`](../src/views/spatial_workspace/sheet_preview_ui.rs) and `render_sheet_preview_overlay` parsing actual SVG primitives (`<line>`, `<rect>`, `<circle>`, `<polyline>`, `<polygon>`, `<text>`) onto a pan/zoom A3 landscape canvas (`0%` raster, `S-200`–`S-205` tabs, zoom `40%–350%`, SHA-256 badge, quick Print A3 PDF & BOQ CSV buttons, clamped across `1280px` / `768px` / `390px`).
  - Registered & implemented `/preview-sheet [s200..s205]`, `/export-boq [csv|json]`, `/export-members [csv|json]`, and `/export-bcf [csv|json]`, wiring all 6 actions + printable binder HTML into `app.rs`.
- **Verification**:
  - Added unit tests covering RFC-4180 escaping & formula guard, BOQ/RAB + Member + BCF CSV/JSON validity, Print-to-PDF toolbar injection, and responsive zero-overflow previewer rendering across Desktop, Tablet, and Mobile.

### Update 8/10 (`v1.0.2` -> `v1.0.3`) — Custom Engineering Title-Block Profile (`S-000`–`S-205`)

- **Firm Title-Block Profile & Pure-Vector Logo Sanitizer (`src/core/title_block.rs`, `src/core/mod.rs`)**:
  - Added [`TitleBlockProfile`](../src/core/title_block.rs), [`RevisionLogEntry`](../src/core/title_block.rs), and [`sanitize_vector_logo_svg`](../src/core/title_block.rs) storing firm name, tagline, project number, client, Engineer of Record, PE/SKA/IPTB license, checker, capped 6-row revision history, and strictly sanitized pure-vector SVG firm logos (rejects `<script>`, `<image>`, `<iframe>`, `data:image/`, and event handlers — falling back to crisp vector monogram emblems).
  - Added `stamp_vector_sheet_svg` helper to stamp `S-000`, `S-099`, and `S-100`–`S-122` with zero raster leakage.
- **DED `S-200`–`S-205` & Vault Integration (`src/core/ded_engine/{mod.rs, sheets_ded_plans.rs, sheets_ded_details.rs}`, `src/core/web_bridge.rs`, `src/views/spatial_workspace/{mod.rs, types.rs, commands.rs}`, `src/app.rs`)**:
  - Extended `DedPlanConfig` with `title_block: Option<TitleBlockProfile>` and added `draw_a3_title_block_with_profile` auto-stamping firm logo, license, checker, project no., and revision log across all 6 DED sheets (`S-200`–`S-205`) and stamped `S-099`.
  - Persisted `title_block_json` locally via `save_title_block_profile` / `load_title_block_profile` and added `/titleblock`, `/titleblock-set`, and `/titleblock-rev`.
- **Verification**:
  - Added unit tests for SVG logo XSS/raster rejection, KV updates, revision cap, JSON round-trip, and stamping all 6 DED sheets (`S-200`–`S-205`) with zero `<image>` tags.

### Update 7/10 (`v1.0.2` -> `v1.0.3`) — WebGPU Hardware Readiness Diagnostic, Automatic `DeviceLost` Recovery & Adaptive Quality Tiers

- **GPU Resilience & Adaptive Quality Tiers (`src/views/webgpu_earth/gpu_resilience.rs`, `src/views/webgpu_earth/mod.rs`)**:
  - Added [`GpuQualityTier`](../src/views/webgpu_earth/gpu_resilience.rs) (`Auto`, `Ultra`, `Balanced`, `MobileLowVram`) with adapter-based recommendation (`DiscreteGpu` -> `Ultra 2048px`, `IntegratedGpu` -> `Balanced 1024px`, software/mobile -> `MobileLowVram`) and EMA frame-time step-down protection.
  - Added [`GpuResilienceState`](../src/views/webgpu_earth/gpu_resilience.rs) and lock-free atomic signaling wired to `wgpu::Device::set_device_lost_callback` and `on_uncaptured_error`, automatically invalidating GPU caches without losing live BIM/undo state.
- **Pre-Boot Readiness Diagnostic Card (`index.html`)**:
  - Added actionable WebGPU Hardware Readiness card when `navigator.gpu` is unavailable (browser matrix: Chrome/Edge 113+, Safari 26+, Firefox 141+, hardware acceleration guidance, and one-click **Copy Diagnostic Report**).
- **Emergency Recovery Checkpoint, Persistence & Slash Commands (`src/app.rs`, `src/core/web_bridge.rs`, `src/views/spatial_workspace/{types.rs, commands.rs}`)**:
  - Automatically saves an emergency OPFS/IndexedDB recovery snapshot upon `DeviceLost`, persists preferred `gpu_quality_tier_key` locally, and registers `/gpu-diag`, `/gpu-tier [auto|ultra|balanced|mobile]`, and `/gpu-recover`.
- **Verification**:
  - Added unit tests covering adapter tier recommendations, slow-frame auto step-down, `DeviceLost` signal recovery, diagnostic report output, slash command parity, and `index.html` pre-boot card assertions.

### Update 6/10 (`v1.0.2` -> `v1.0.3`) — Crash-Safe OPFS/IndexedDB Vault, 10 Rolling Recovery Checkpoints, Quota Telemetry & Direct Disk Sync

- **Rolling Crash-Recovery Engine (`src/core/vault_recovery.rs`, `src/core/ded_engine/mod.rs`, `src/core/mod.rs`)**:
  - Added [`VaultRecoveryStore`](../src/core/vault_recovery.rs) (`MAX_RECOVERY_CHECKPOINTS = 10`) with SHA-256 deduplication and tamper verification (reusing `ded_engine::compute_sha256_hex`), unclean-session detection on startup, clean shutdown marking, and atomic native disk save/load (`~/.eigengraph/recovery_store.json`).
  - Added [`StorageQuotaTelemetry`](../src/core/vault_recovery.rs) (`used_mb`, `quota_mb`, `usage_ratio`, `is_near_quota`, `format_badge`).
- **Browser OPFS + Quota + Direct Disk Save Bridge (`index.html`, `src/core/web_bridge.rs`)**:
  - Upgraded `EigenGraphVaultBridge` to mirror large archives (`> 256 KB`) strictly into **OPFS + IndexedDB** (preventing `localStorage` quota crashes), added `navigator.storage.estimate()` quota telemetry, and integrated **File System Access API** (`showSaveFilePicker`) in-place saves with seamless Blob fallback.
- **Recovery Banner, `Ctrl/Cmd+S` Direct Save & Slash Commands (`src/views/spatial_workspace/{launchpad_ui.rs, types.rs, commands.rs}`, `src/app.rs`)**:
  - Added non-blocking *"Restore Unsaved Session"* banner clamped across `1280px` / `768px` / `390px`, wired `Ctrl/Cmd+S` direct disk sync + clean SHA-256 checkpoint, recorded rolling checkpoints on autosave, updated undo HUD tracking to `total_undo_len()`, and added `/vault-health`, `/checkpoints`, `/restore-slot [slot_id]`, and `/save-direct`.
- **Verification**:
  - Added unit tests covering 10-slot rolling cap, SHA-256 deduplication/tamper rejection, unclean startup detection, native atomic round-trip, quota badge warnings, and responsive recovery banner rendering.

### Update 5/10 (`v1.0.2` -> `v1.0.3`) — 60-Second FTUE Launchpad, 3-Step Micro-Checklist & 5 Curated Parametric Starter Templates

- **5 Parametric Starter Templates (`src/core/starter_templates.rs`, `src/core/mod.rs`)**:
  - Added [`StarterTemplateId`](../src/core/starter_templates.rs), [`STARTER_TEMPLATES`](../src/core/starter_templates.rs), and [`build_starter_template`](../src/core/starter_templates.rs) generating 5 deterministic, FEM-solvable `BimProject` archetypes (`Residential2StoryRc`, `MidRiseOffice6Story`, `ShearWallTower15Story` with central shear-wall core, `SteelPortalWarehouse` with WF rafters & bracing, and `CurvedPodiumMixedUse` showcasing true `Arc3Pt` curved beams/walls/slab edge).
  - Added [`FtueChecklistState`](../src/core/starter_templates.rs) and [`LaunchpadState`](../src/core/starter_templates.rs).
- **Non-Blocking Launchpad Card & Persistence (`src/views/spatial_workspace/launchpad_ui.rs`, `src/core/web_bridge.rs`, `src/views/spatial_workspace/{mod.rs, island_ui.rs, types.rs, commands.rs}`, `src/app.rs`)**:
  - Added responsive Liquid-Glass Launchpad card (`render_launchpad_overlay`) clamped safely across Desktop (`1280px`), Tablet (`768px`), and Mobile (`390px`), featuring the 60s Quickstart hero button, 5 template cards, AI Design Brief / File Picker / Blank Site shortcuts, persistent `"Don't show automatically on startup"` checkbox (`save_launchpad_dismissed` / `load_launchpad_dismissed`), and unobtrusive 3-step Quickstart micro-checklist pill.
  - Registered `/launchpad` and `/template [res2|office6|tower15|steel|curved|list]` slash commands and wired `SpatialHudActions::load_starter_template` in `app.rs` (clearing `bim_dirty_cache`, setting recommended `WorkspaceProfile`, enabling live `DcrHeatmap` during Quickstart, and framing camera).
- **Verification**:
  - Added unit tests verifying all 5 starter templates pass `FemSolver::solve_sparse_default`, curved podium geometry parity, 15-story shear-wall core sizing, checklist progression, and responsive zero-overflow rendering across `1280×800`, `768×900`, and `390×844`.

### Update 4/10 (`v1.0.2` -> `v1.0.3`) — Incremental Dirty-Region WebGPU Mesh Cache & Dual-Speed Physics Reconciliation

- **Per-Element Dirty-Region WebGPU Mesh Cache (`src/views/webgpu_earth/dirty_cache.rs`, `src/views/webgpu_earth/{mesh_builders.rs, mod.rs}`)**:
  - Extracted reusable [`BimSingleElementBuilder`](../src/views/webgpu_earth/mesh_builders.rs) (`emit_footing`, `emit_column`, `emit_run`, `emit_wall`, `emit_slab`, `emit_deleted_ghosts`) shared identically by full rebuilds and incremental updates — guaranteeing bit-for-bit vertex/index parity with zero geometry duplication.
  - Added [`BimDirtyMeshCache`](../src/views/webgpu_earth/dirty_cache.rs), [`DirtyMeshRebuildMode`](../src/views/webgpu_earth/dirty_cache.rs) (`Full`, `Incremental`, `CacheHit`), and [`DirtyMeshTelemetry`](../src/views/webgpu_earth/dirty_cache.rs) with per-element FNV-1a content hashing, explicit `DirtyRegionTracker` forwarding, deleted-element pruning, context-switch invalidation (lens/X-ray/levels/FEM results), pre-sized offset merging, and native latency timing (`#[cfg(not(target_arch = "wasm32"))]`).
  - Wired `WebGpuEarthState::bim_dirty_cache` into the active RTC BIM render pass, replacing unconditional full mesh rebuilds on every single element edit/drag.
- **Dual-Speed Live Physics Scheduler & `/perf-cache` Telemetry (`src/core/fluid_info_views.rs`, `src/core/fluid_authoring.rs`, `src/views/universal_canvas/interaction.rs`, `src/views/spatial_workspace/{types.rs, commands.rs}`)**:
  - Added [`PhysicsReconcileScheduler`](../src/core/fluid_info_views.rs) (`250 ms` debounce settle window) keeping fast O(N) Info View updates responsive during drag and firing exact reconciliation once edits settle.
  - Registered `/perf-cache` (`/mesh-cache`) slash command reporting live mode, rebuilt/cached counts, hit ratio %, triangle count, native latency, and reconciliation status.
- **Verification**:
  - Added unit tests for bit-for-bit incremental vs full parity, 15-story single-beam drag (`> 99%` cache hit, `rebuilt == 1`, `< 25 ms` debug), context invalidation, and debounce scheduler behavior.

### Updates 2–3/10 & 1/10 Hardening (`v1.0.2` -> `v1.0.3`) — Full `WorkspaceProfile` Picker/Persistence/Row-B Filter, `BimDeltaHistory` Undo, Numeric Mid-Stroke Entry & Fluid BIM Stage 3 UI

- **Hardened `WorkspaceProfile` (`src/core/web_bridge.rs`, `src/app.rs`, `src/views/spatial_workspace/{types.rs, mod.rs, ribbon_ui.rs, commands.rs}`)**:
  - Added device-local persistence (`save_workspace_profile_key` / `load_workspace_profile_key` via `WebLlmConfigPrefs::workspace_profile_key`, hydrated on startup in `EigenGraphApp::new`).
  - Upgraded the Row A `CORE`/`ARCH`/`RES`/`FULL` chip into a full 4-profile selector popover (`workspace_profile_picker_open`) showing descriptions, tab counts, active checkmarks, `Esc` dismiss, and viewport clamping for mobile (`390px`).
  - Added real **Row B studio group filtering** (`show_force_diagrams`, `show_modeling_specialists`, `show_life_safety`, `hidden_row_b_groups`) with `+{N} More` tiles that open the profile picker cleanly.
- **Update 2/10 — `BimDeltaHistory` Wiring & Mid-Stroke Numeric Entry (`src/core/bim.rs`, `src/core/fluid_authoring.rs`, `src/views/universal_canvas/interaction.rs`)**:
  - Integrated [`BimDeltaHistory`](../src/core/bim_delta.rs) directly into [`BimCommandBus`](../src/core/bim.rs) with interleaved LIFO `BimUndoSource::{Snapshot, Delta}` ordering (`total_undo_len`, `total_redo_len`, `record_delta`, `begin_delta_tx`, `commit_delta_tx`, `cancel_delta_tx`, and atomic `commit_auto_frame_delta`).
  - Added [`NumericStrokeInput`](../src/core/fluid_authoring.rs) (`6.5`, `@45`, `R12`, `6.5@30`, `Backspace`, `Enter` lock, `Esc` clear) wired into viewport keyboard events and live `CursorHudPill` readouts.
- **Update 3/10 — Fluid BIM Stage 3 Ribbon UI & Slash Commands (`src/views/spatial_workspace/{ribbon_ui.rs, types.rs, commands.rs}`, `src/views/universal_canvas/interaction.rs`)**:
  - Added the `"Fluid BIM"` ribbon group inside `Modeling` (`Fluid Draw`, `Mode`, `Info View`, `Auto-Frame`, `Walk`, `Focus (F)`), Quick-Focus (`F`) aiming `spring_camera` + globe camera, and walkthrough telemetry chip.
  - Registered & implemented `/infoview`, `/autoframe`, `/walkthrough`, `/fluid`, and `/stair` (Blondel ergonomics) slash commands.

### Update 1/10 (`v1.0.2` -> `v1.0.3`) — Baseline WASM/Monolith Audit & Dynamic Island `WorkspaceProfile` Switcher

- **Baseline Codebase & WASM Audit**:
  - Recorded `v1.0.2` baseline metrics to guide `v1.0.3` UX hardening and `v1.0.4` slimming (`<= 20 MiB` raw WASM target): `287,012` Rust LOC under `src/`, top 5 production monoliths (`commands.rs` `9,429`, `mesh_builders.rs` `9,061`, `app.rs` `8,497`, `bim.rs` `8,459`, `universal_canvas/mod.rs` `7,666`), `index.html` `3,636` lines (with `data-wasm-opt="0"` at line 41), and `src/features.rs` `1,178` lines.
  - Verified local toolchain has `wasm32-unknown-unknown` installed (`trunk` / `twiggy` / `wasm-opt` deferred to GitHub Actions CI for full release binary size gating).
- **Dynamic Island `WorkspaceProfile` (`src/views/spatial_workspace/{types.rs, mod.rs, ribbon_ui.rs, commands.rs}`)**:
  - Added [`WorkspaceProfile`](../src/views/spatial_workspace/types.rs) (`CoreStructural` default with `4/11` tabs, `ArchitectAndUrban` `5/11`, `ResilienceAndResearch` `5/11`, `FullAecSuite` `11/11`) reducing initial Row A lifecycle tab clutter by ~64% without removing any capability (`/` Slash Search accesses all 31 studios universally).
  - Added compact `CORE` / `ARCH` / `RES` / `FULL` cycle pill switcher in Row A (`render_ribbon_row_a_left_and_tabs`), `SpatialWorkspaceState::set_workspace_profile`, and `/profile [core|arch|resilience|full]` slash command.

---

## [v1.0.2] - 2026-12-23

### Updates 1–10/10 (`v1.0.2` Milestone Release) — Fluid BIM Stage 3: Live Reactive Info Views, Auto-Frame Generator, Adaptive Stairs & Walkthrough Camera

- **Live Info Views & Parametric Generators (`src/core/fluid_info_views.rs`, `src/core/mod.rs`)**:
  - Added [`DirtyRegionTracker`](../src/core/fluid_info_views.rs) for incremental bay/level rebuilds during drag, [`FluidInfoViewMode`](../src/core/fluid_info_views.rs) / [`evaluate_live_info_view`](../src/core/fluid_info_views.rs) (6 live O(N) overlays: `DCR Heatmap`, `Load Path`, `Stability (h_e)`, `SNI Status`, `Cost / Carbon`, `Clash X-Ray`), [`preview_auto_frame_from_polygon`](../src/core/fluid_info_views.rs) / [`commit_auto_frame_to_project`](../src/core/fluid_info_views.rs) (RC Moment Frame, Shear Wall Core, Steel Portal, CLT), [`compute_adaptive_stair`](../src/core/fluid_info_views.rs) (Blondel ergonomics), [`SpringCameraState`](../src/core/fluid_info_views.rs), and [`WalkthroughState`](../src/core/fluid_info_views.rs).
- **Viewport Integration (`src/core/fluid_authoring.rs`, `src/views/universal_canvas/interaction.rs`)**:
  - Attached Stage 3 state (`info_view_mode`, `dirty_tracker`, `spring_camera`, `walkthrough`) onto `FluidAuthoringState` (`#[serde(default)]`), painted live heatmap member overlays + compact bottom summary pill inside `render_fluid_authoring_overlay`, stepped spring camera damping, and wired `WASD` eye-level walkthrough controls.
- **Release Bump & Verification (`v1.0.1` -> `v1.0.2`)**:
  - Bumped `Cargo.toml`, `Cargo.lock`, `index.html`, `sw.js`, `README.md`, `src/views/settings.rs` (`32` catalog specs), `src/core/vector_dossier/sheets_modern_and_binder.rs`, `src/views/spatial_workspace/tests.rs` (`test_v1020`), `docs/IFCX Earth.md` (`Phase 102`), `docs/FLUID_BIM_ROADMAP.md`, and `docs/ROADMAP_V1.md`.
  - Full native suite (`cargo test --lib`), `wasm32-unknown-unknown` debug check, and optimized `wasm32-unknown-unknown --release` build verified before pushing `origin main` and cleaning `target/` + stray `.DS_Store` files.

---

## [v1.0.1] - 2026-12-23

### Updates 1–10/10 (`v1.0.1` Milestone Release) — Fluid BIM Stage 2: Direct-Manipulation Tools, Ghost Preview, Cursor HUD Pill, Upgrade Brush & Smart Bulldoze

- **Fluid Authoring Kernel (`src/core/fluid_authoring.rs`, `src/core/mod.rs`)**:
  - Added [`FluidDrawMode`](../src/core/fluid_authoring.rs) (6 unified modes: `Straight`, `SimpleCurve`, `ComplexBezier`, `ContinuousChain`, `GridBayFill`, `UpgradeReplace`), [`FluidSnapConfig`](../src/core/fluid_authoring.rs) / [`evaluate_fluid_snap`](../src/core/fluid_authoring.rs) (`SC`/`SE`/`SM`/`AngleLock`/`Perp`/`SG` + `Alt` bypass), [`ElevationStepper`](../src/core/fluid_authoring.rs) (`0.25m`, `0.50m`, `1 Story` + auto-pier hint), [`build_ghost_preview`](../src/core/fluid_authoring.rs) (live valid/warning/clash tint + approximate IDR & kgCO₂e delta), [`CursorHudPill`](../src/core/fluid_authoring.rs), [`apply_upgrade_brush_to_element`](../src/core/fluid_authoring.rs), [`generate_grid_bay_fill`](../src/core/fluid_authoring.rs), and [`FluidAuthoringState`](../src/core/fluid_authoring.rs) with Smart Bulldoze load-path dependency warnings.
- **Unified Viewport Integration (`src/views/universal_canvas/{mod.rs, interaction.rs}`)**:
  - Wired `UniversalCanvasState::fluid_authoring`, `PageUp`/`PageDown` elevation stepping, `Tab` wall-justify cycling, `Alt` snap bypass, and `render_fluid_authoring_overlay` (convex quad-strip translucent Ghost Preview ribbon, Smart Bulldoze safety banner, and compact 1-line Floating Cursor HUD Pill clamped to viewport bounds).
- **Release Bump & Verification (`v1.0.0` -> `v1.0.1`)**:
  - Bumped `Cargo.toml`, `Cargo.lock`, `index.html`, `sw.js`, `README.md`, `src/views/settings.rs` (`31` catalog specs), `src/core/vector_dossier/sheets_modern_and_binder.rs`, `src/views/spatial_workspace/tests.rs` (`test_v1010`), `docs/IFCX Earth.md` (`Phase 101`), `docs/FLUID_BIM_ROADMAP.md`, and `docs/ROADMAP_V1.md`.
  - Full native suite (`cargo test --lib`), `wasm32-unknown-unknown` debug check, and optimized `wasm32-unknown-unknown --release` build verified before pushing `origin main` and cleaning `target/` + stray `.DS_Store` files.

---

## [v1.0.0] - 2026-12-22

### Update 10/10 (`v1.0.0` Milestone Release) — Fluid BIM Stage 1 Version Bump, Full Native & `wasm32` Verification & Cloudflare Workers Production Deployment

- **Release Bump (`v0.9.9` -> `v1.0.0`) (`Cargo.toml`, `Cargo.lock`, `index.html`, `sw.js`, `src/views/settings.rs`, `src/core/vector_dossier/sheets_modern_and_binder.rs`, `README.md`, `docs/IFCX Earth.md`, `docs/ROADMAP_V1.md`, `docs/FLUID_BIM_ROADMAP.md`)**:
  - Bumped crate version to `1.0.0`, PWA service worker cache (`eigengraph-pwa-v1.0.0-cf1`), boot splash telemetry pill (`v1.0.0`), pure-vector SVG title-block banners (`S-000`, `S-120`), `Settings -> About EigenGraph` (`v1.0.0 Release`), `README.md`, `docs/ROADMAP_V1.md`, `docs/FLUID_BIM_ROADMAP.md`, and `docs/IFCX Earth.md` (`Phase 100`).
- **Full Milestone Verification & Deployment Cleanup**:
  - Verified full native test suite (`cargo test --lib`), `wasm32-unknown-unknown` debug check (`cargo check --bin eigengraph --target wasm32-unknown-unknown`), and optimized WebAssembly release build (`cargo build --bin eigengraph --target wasm32-unknown-unknown --release`), pushed `main` to deploy Cloudflare Workers (`eigengraph.net` / `www.eigengraph.net`), and cleaned local `target/` + stray `.DS_Store` files.

### Update 9/10 (`v0.9.9` -> `v1.0.0`) — High-Rise 15- & 30-Story Fluid Topology, DED & IFCX 3-Way Merge Benchmarks

- **Scale & Collaboration Verification (`src/core/bim_topology.rs`)**:
  - Added `high_rise_15_and_30_story_topology_ded_and_ifcx_merge` verifying `15`-story (`>= 90` junctions) and `30`-story (`>= 180` junctions) curved perimeter towers, pure-vector curved `<polyline>` output on Sheet `S-201` with zero raster `<image>` pixels, and conflict-free 3-way IFCX merge preserving `eigengraph::bim::alignmentCurve`.

### Update 8/10 (`v0.9.9` -> `v1.0.0`) — `EigenThink` Tool Telemetry Hook (`inspect_model` Fluid BIM Readout)

- **Agent Tool Visibility (`src/core/agent_tools/dispatch.rs`)**:
  - Extended `inspect_model` JSON response with live `fluid_bim` counts (`curved_walls`, `curved_runs`, `curved_slabs`, and `junctions` breakdown) while preserving the frozen 37-tool `EigenThink 4B` schema contract.

### Update 7/10 (`v0.9.9` -> `v1.0.0`) — Pure-Vector DED 2D Curved Projection (`S-200`, `S-201`)

- **Curved Construction Plans (`src/core/ded_engine/sheets_ded_plans.rs`)**:
  - Upgraded Sheets `S-200` and `S-201` to project curved slab boundaries via `effective_boundary_ring(8.0, 48)` and emit `<polyline>` centerlines with true arc-length span tags for curved beams.

### Update 6/10 (`v0.9.9` -> `v1.0.0`) — Lightweight `BimDelta` Patch-Based Undo/Redo Engine (`src/core/bim_delta.rs`)

- **O(touched) Reversible Delta History (`src/core/bim_delta.rs`, `src/core/mod.rs`)**:
  - Added [`BimDelta`](../src/core/bim_delta.rs), [`BimDeltaEntry`](../src/core/bim_delta.rs), and [`BimDeltaHistory`](../src/core/bim_delta.rs) with `apply`/`revert`, bounded depth, and transaction coalescing (`begin_transaction` / `commit_transaction` / `cancel_transaction`) so continuous drags and brush strokes collapse into a single atomic undo step without cloning the entire `BimProject`.

### Update 5/10 (`v0.9.9` -> `v1.0.0`) — Curved BIM-to-FEM Chord Discretization (`FemSolver::solve_sparse`)

- **Analytical Chord Pipeline (`src/core/bim_topology.rs`)**:
  - Added [`CurvedFemDiscretizationReport`](../src/core/bim_topology.rs), [`discretize_curved_run_to_fem_chords`](../src/core/bim_topology.rs), and [`build_curved_frame_fem_model`](../src/core/bim_topology.rs) welding intermediate chord nodes of curved beams directly into 3D `StructuralModel` chains solved via `FemSolver::solve_sparse_default`.

### Update 4/10 (`v0.9.9` -> `v1.0.0`) — Auto L-Mitre, T-Junction Auto-Split & Wall Location-Line Justification

- **Topological Joining & Splitting (`src/core/bim_topology.rs`)**:
  - Added [`WallJustify`](../src/core/bim_topology.rs) (`Center`, `ExteriorFace`, `InteriorFace`), [`CornerMitreResult`](../src/core/bim_topology.rs), [`compute_l_corner_mitre`](../src/core/bim_topology.rs), [`auto_split_wall_at_t_junctions`](../src/core/bim_topology.rs), and [`auto_split_beam_at_t_junctions`](../src/core/bim_topology.rs) supporting both straight and curved elements via `AlignmentCurve::split_at_t`.

### Update 3/10 (`v0.9.9` -> `v1.0.0`) — Curved `BimSlab` Boundaries, Area Parity & IFCX Round-Trip

- **Curved Slab Edges (`src/core/bim.rs`, `src/core/ifcx.rs`)**:
  - Added backward-compatible `#[serde(default, skip_serializing_if = "Vec::is_empty")] pub boundary_curves: Vec<AlignmentCurve>` on `BimSlab` with `is_curved`, `set_boundary_curves`, and `effective_boundary_ring`, feeding `mesh_3d` and `net_area_m2` directly.
  - Exported/imported `eigengraph::bim::slabBoundaryCurves` on `IfcSlab`/`IfcRoof` in `src/core/ifcx.rs` and updated all 10 existing `BimSlab` struct literals across 6 files.

### Update 2/10 (`v0.9.9` -> `v1.0.0`) — Curved `BimWall` & `BimRun` Alignments, Adaptive 3D Meshing & Native IFCX Round-Trip

- **Curved Alignments on Walls & Runs (`src/core/bim.rs`)**:
  - Added backward-compatible `#[serde(default, skip_serializing_if = "Option::is_none")] pub alignment: Option<AlignmentCurve>` to `BimWall` and `BimRun`, with `effective_alignment`, `is_curved`, `set_alignment`, and `centerline_chords`.
  - Added shared `swept_ribbon_ring` helper and updated `length_mm`, `footprint_ring`, and `mesh_3d` so curved walls extrude clean mitered segments (plus arc-length projected CSG openings) and curved beams/braces/pipes chain 3D interpolated solids seamlessly while keeping straight elements zero-overhead.
  - Updated all 49 existing `BimWall`/`BimRun` struct literals across 9 modules cleanly with `alignment: None`.
- **Native IFCX & Topology Sync (`src/core/ifcx.rs`, `src/core/bim_topology.rs`)**:
  - Wired `eigengraph::bim::alignmentCurve` export in `IfcxDocument::from_bim_project` and lossless import in `IfcxDocument::to_bim_project` for `IfcWall`, `IfcBeam`, and `IfcMember`.
  - Updated `BimTopologyGraph::apply_node_drag_to_project` to keep curved `alignment` start/end coordinates synchronized during elastic corner dragging.

### Update 1/10 (`v0.9.9` -> `v1.0.0`) — Fluid BIM Roadmap (`FLUID_BIM_ROADMAP.md`) & Topological Curve Kernel (`src/core/bim_topology.rs`)

- **Approved Fluid BIM Roadmap ([`docs/FLUID_BIM_ROADMAP.md`](FLUID_BIM_ROADMAP.md), [`docs/ROADMAP_V1.md`](ROADMAP_V1.md))**:
  - Published the 30-update English specification delivering *Cities: Skylines 2*-grade direct-manipulation ergonomics backed by pure-Rust WebGPU, native IFCX (IFC 5), CSR sparse FEM, SNI code compliance, DED `S-200`–`S-205`, and Open V&V (`S-099`).
  - Re-sequenced `docs/ROADMAP_V1.md` (Option A) so Fluid BIM Stage 1 lands as **`v1.0.0`**, Stage 2 as **`v1.0.1`**, and Stage 3 as **`v1.0.2`** prior to public contract freeze and downstream nonlinear/multiplayer milestones.
- **Unified Curve & Topological Node-Edge Kernel (`src/core/bim_topology.rs`, `src/core/mod.rs`)**:
  - Added [`AlignmentCurve`](../src/core/bim_topology.rs) (`Line`, `Arc3Pt`, `QuadBezier`, `PolylineChain`) with exact analytical evaluation (`point_at`, `tangent_at`, `normal_at`, `length_mm`, `radius_mm`), adaptive chord tessellation, De Casteljau/arc splitting, golden-section closest-point projection, parallel offsetting, and native IFCX JSON ECS round-trip (`eigengraph::bim::alignmentCurve`).
  - Added [`BimTopologyGraph`](../src/core/bim_topology.rs), [`TopologyJunction`](../src/core/bim_topology.rs), [`JunctionKind`](../src/core/bim_topology.rs), [`NodeDragPreview`](../src/core/bim_topology.rs), and [`BulldozeDependencyReport`](../src/core/bim_topology.rs) supporting coincident endpoint welding, L/T/hub classification, non-mutating elastic drag previews, atomic project drag commits, and Smart Bulldoze load-path dependency warnings.

---

## [v0.9.9] - 2026-12-21

### Update 10/10 (`v0.9.9` Milestone Release) — Version Bump, Full Native & `wasm32` Verification & Cloudflare Workers Production Deployment

- **Release Bump (`v0.9.8` -> `v0.9.9`) (`Cargo.toml`, `Cargo.lock`, `index.html`, `sw.js`, `src/views/settings.rs`, `src/core/vector_dossier/sheets_modern_and_binder.rs`, `README.md`, `docs/IFCX Earth.md`, `docs/ROADMAP_V1.md`)**:
  - Bumped crate version to `0.9.9`, PWA service worker cache (`eigengraph-pwa-v0.9.9-cf1`), boot splash telemetry pill (`v0.9.9`), pure-vector SVG title-block banners (`S-000`, `S-120`), `Settings -> About EigenGraph` (`v0.9.9 Release`, 29 catalog entries), `README.md`, `docs/ROADMAP_V1.md`, and `docs/IFCX Earth.md` (`Phase 99`).
- **Full Milestone Verification & Deployment Cleanup**:
  - Verified full native test suite (`cargo test --lib`), `wasm32-unknown-unknown` debug check (`cargo check --bin eigengraph --target wasm32-unknown-unknown`), and optimized WebAssembly release build (`cargo build --bin eigengraph --target wasm32-unknown-unknown --release`), pushed `main` to deploy Cloudflare Workers (`eigengraph.net` / `www.eigengraph.net`), and cleaned local `target/` + stray `.DS_Store` files.

### Update 9/10 (`v0.9.8.9` -> `v0.9.9`) — Add Pure-Vector Sheet `S-099` V&V Certificate & `/vv-cert` Command

- **Certification Sheet & Command (`src/core/vv_suite/sheet_s099_cert.rs`, `src/views/spatial_workspace/{types.rs, commands.rs}`, `src/app.rs`)**:
  - Added [`build_vv_certificate_sheet_s099`](../src/core/vv_suite/sheet_s099_cert.rs) rendering A3 pure-vector **Sheet `S-099`** displaying all 10 live V&V checks, PASS/FAIL pills, max relative error, and SHA-256 provenance seal.
  - Registered `/vv-cert` (`| /vv | /verify-cert`) in `SLASH_COMMANDS` and wired live SVG export (`{project}_S099_vv_certificate.svg`) in `app.rs`.

### Update 8/10 (`v0.9.8.8` -> `v0.9.9`) — Add Independent OpenSeesPy Reference Scripts & Golden JSON Fixtures (`verification/opensees_ref/`)

- **Reproducible External Verification (`verification/opensees_ref/`)**:
  - Added `README.md`, `cantilever_3d.py`, `frame_6story_rc.py`, and `golden_cases.json` (`EIGEN-VV-GOLDEN-1.0`) cross-validated continuously inside `VV-10`.

### Update 7/10 (`v0.9.8.7` -> `v0.9.9`) — Add Open V&V Trust Lab Suite (`src/core/vv_suite/mod.rs`)

- **Canonical 10-Case Live V&V Engine (`src/core/vv_suite/mod.rs`, `src/core/mod.rs`)**:
  - Added [`run_open_vv_suite`](../src/core/vv_suite/mod.rs), [`VvSuiteManifest`](../src/core/vv_suite/mod.rs), [`VvCaseResult`](../src/core/vv_suite/mod.rs), and [`VvCategory`](../src/core/vv_suite/mod.rs) covering closed-form axial/cantilever, CSR Block-Jacobi PCG vs dense parity, BIM frame compression, SNI 1726 design spectrum, modal period ordering, SNI 1726 drift limits, SNI 2847 punching factored coupling, `EigenGate` determinism, and `OpenSeesPy` golden fixture parity.

### Update 6/10 (`v0.9.8.6` -> `v0.9.9`) — Wire `/ded` Command, `export_ded_drawing_set` & Include `S-200`–`S-205` in `/binder`

- **End-to-End DED Export Integration (`src/views/spatial_workspace/{types.rs, commands.rs}`, `src/app.rs`)**:
  - Registered `/ded` (`| /ded-set | /export-ded`) in `SLASH_COMMANDS`, added `SpatialHudActions::export_ded_drawing_set`, wired live A3 HTML/SVG download (`{project}_ded_drawing_set.html`) in `app.rs`, and automatically appended Sheets `S-200`–`S-205` into the Unified Multi-Sheet Dossier Binder (`/binder`).

### Update 5/10 (`v0.9.8.5` -> `v0.9.9`) — Add IFCX Diff Revision Clouds & 6-Sheet DED HTML/SVG Bundler (`diff_cloud.rs`)

- **Revision Clouds & Drawing Set Bundler (`src/core/ded_engine/diff_cloud.rs`, `src/core/ded_engine/mod.rs`, `src/core/mod.rs`)**:
  - Added [`extract_revision_clouds_from_diff`](../src/core/ded_engine/diff_cloud.rs), [`draw_revision_cloud_svg`](../src/core/ded_engine/diff_cloud.rs) (scalloped ISO revision red cloud + `Δ` tag), [`build_all_ded_sheets`](../src/core/ded_engine/diff_cloud.rs), and [`build_ded_drawing_set_html`](../src/core/ded_engine/diff_cloud.rs) packaging `S-200`–`S-205` with a master SHA-256 provenance seal and zero raster pixels.

### Update 4/10 (`v0.9.8.4` -> `v0.9.9`) — Add DED 2D Sheets `S-202`–`S-205` (Columns, Foundations, Sections `A-A`/`B-B` & BBS Schedule)

- **Construction Detail & Schedule Sheets (`src/core/ded_engine/sheets_ded_details.rs`)**:
  - Added [`build_ded_sheet_s202_column_details`](../src/core/ded_engine/sheets_ded_details.rs) (`1:20` RC column details & confinement table), [`build_ded_sheet_s203_foundation_plan`](../src/core/ded_engine/sheets_ded_details.rs) (foundation plan + `1:20` footing section), [`build_ded_sheet_s204_sections`](../src/core/ded_engine/sheets_ded_details.rs) (orthogonal cross-sections `A-A` & `B-B`), and [`build_ded_sheet_s205_schedules_and_bbs`](../src/core/ded_engine/sheets_ded_details.rs) (member count schedule + SNI 2847 rebar BBS summary).

### Update 3/10 (`v0.9.8.3` -> `v0.9.9`) — Add True-Scale `1:20` Parametric RC Rebar Detailing Kernel (`rebar_detail.rs`)

- **Parametric RC Detailing (`src/core/ded_engine/rebar_detail.rs`, `src/core/ded_engine/mod.rs`, `src/core/mod.rs`)**:
  - Added [`RcSectionDetailSpec`](../src/core/ded_engine/rebar_detail.rs), [`draw_rc_section_detail_1_20`](../src/core/ded_engine/rebar_detail.rs) (ISO 128 cut outline, closed seismic hoop with 135° hooks, longitudinal bars, dimensions & callouts), and [`draw_footing_section_detail_1_20`](../src/core/ded_engine/rebar_detail.rs) (pad footing with pedestal, bottom mat hooks & 50mm blinding).

### Update 2/10 (`v0.9.8.2` -> `v0.9.9`) — Add DED 2D Auto-Layout, Grid Bubbles, Chained Dimensions & Sheets `S-200` / `S-201`

- **2D Annotation & Plan Sheet Generators (`src/core/ded_engine/{layout_2d.rs, sheets_ded_plans.rs}`)**:
  - Added [`AntiCollisionPlacer`](../src/core/ded_engine/layout_2d.rs), [`draw_grid_axes_and_bubbles`](../src/core/ded_engine/layout_2d.rs), and two-tier [`draw_chained_dimensions`](../src/core/ded_engine/layout_2d.rs) (bay spacings + total overall dimensions with 45° architectural tick marks).
  - Added [`build_ded_sheet_s200_floor_plan`](../src/core/ded_engine/sheets_ded_plans.rs) (**Sheet `S-200`**, true-scale `1:100` target architectural/structural plan) and [`build_ded_sheet_s201_framing_plan`](../src/core/ded_engine/sheets_ded_plans.rs) (**Sheet `S-201`**, true-scale `1:50` target beam/column/slab framing layout with dashed hidden soffits & member mark tags).

### Update 1/10 (`v0.9.8.1` -> `v0.9.9`) — Add Pure-Vector DED 2D Engine Foundation, Orthogonal Projection & ISO 128 Hierarchy

- **Auto DED 2D Kernel (`src/core/ded_engine/{mod.rs, projection.rs}`, `src/core/mod.rs`)**:
  - Added [`OrthogonalViewport2D`](../src/core/ded_engine/projection.rs) (`420mm x 297mm` ISO A3 landscape exact scale mapping `1:20`–`1:200` / `Auto`), [`CutPlaneKind`](../src/core/ded_engine/projection.rs) (`PlanZ`, `SectionX`, `SectionY`), [`Iso128LineWeight`](../src/core/ded_engine/projection.rs) (`0.50mm` cut, `0.25mm` projection, `0.18mm` hidden, `0.15mm` grid, `0.13mm` dimension, `0.10mm` hatch), reusable A3 ISO title block + true graphic scale bar + north arrow, and SHA-256 provenance seals.

---

## [v0.9.8] - 2026-12-20

### Update 10/10 (`v0.9.8` Milestone Release) — Version Bump, Full Native & `wasm32` Verification & Cloudflare Workers Production Deployment

- **Release Bump (`v0.9.7` -> `v0.9.8`) (`Cargo.toml`, `Cargo.lock`, `index.html`, `sw.js`, `src/views/settings.rs`, `src/core/vector_dossier/sheets_modern_and_binder.rs`, `README.md`, `docs/IFCX Earth.md`, `docs/ROADMAP_V1.md`)**:
  - Bumped crate version to `0.9.8`, PWA service worker cache (`eigengraph-pwa-v0.9.8-cf1`), boot splash telemetry pill (`v0.9.8`), pure-vector SVG title-block banners (`S-000`, `S-120`), `Settings -> About EigenGraph` (`v0.9.8 Release`, 28 catalog entries), `README.md`, `docs/ROADMAP_V1.md`, and `docs/IFCX Earth.md` (`Phase 98`).
- **Full Milestone Verification & Deployment Cleanup**:
  - Verified full native test suite (`cargo test --lib`), `wasm32-unknown-unknown` debug check (`cargo check --bin eigengraph --target wasm32-unknown-unknown`), and optimized WebAssembly release build (`cargo build --bin eigengraph --target wasm32-unknown-unknown --release`), pushed `main` to deploy Cloudflare Workers (`eigengraph.net` / `www.eigengraph.net`), and cleaned local `target/` + stray `.DS_Store` files.

### Update 9/10 (`v0.9.7.9` -> `v0.9.8`) — Add 15-Story & 30-Story High-Rise Sparse FEM Stress & Equilibrium Benchmarks

- **High-Rise Stress Benchmarks (`src/core/verification_benchmarks.rs`)**:
  - Added `benchmark_sparse_fem_high_rise_15_and_30_story_stress`:
    - `15`-story `3×2`-bay RC tower (`192` nodes, `1,152` total / `1,080` free DOFs ≥ `GPU_COMPUTE_AUTO_DOF_THRESHOLD`): verifies `> 20×` CSR memory compression, `Auto` backend fallback telemetry badge formatting, PCG convergence (`< 1e-8`), and global static equilibrium (`< 1e-6`).
    - `30`-story slender core RC tower (`124` nodes, `744` total / `720` free DOFs): verifies `> 15×` CSR compression, numerical stability on tall aspect ratios, and global static equilibrium (`< 1e-5`).

### Update 8/10 (`v0.9.7.8` -> `v0.9.8`) — Add `/solver-bench` Slash Command & Compact Sparse Backend Telemetry Badge

- **HUD Telemetry & Slash Command (`src/core/sparse_fem/backend.rs`, `src/views/spatial_workspace/{types.rs, commands.rs}`)**:
  - Added [`SparseSolverTelemetry::format_badge`](../src/core/sparse_fem/backend.rs) generating a single-line WASM-safe telemetry readout (backend, fallback indicator, free DOFs, `nnz`, CSR compression ratio, iteration count, residual, and optional native elapsed ms).
  - Registered `/solver-bench` (`| /sparse-bench | /fem-bench`, optional `[auto|cpu|gpu]`) in `SLASH_COMMANDS` and wired live execution into `commands.rs` with `#[cfg(not(target_arch = "wasm32"))]` timing guards.

### Update 7/10 (`v0.9.7.7` -> `v0.9.8`) — Add Batched Parallel `EigenGate` `N-1` Sherman–Morrison WGSL Kernel (`eigengate_sm.wgsl`)

- **Parallel GPU Disruption Sweep (`src/core/sparse_fem/shaders/eigengate_sm.wgsl`, `src/core/sparse_fem/eigengate_gpu.rs`)**:
  - Added [`EIGENGATE_SM_WGSL`](../src/core/sparse_fem/shaders/eigengate_sm.wgsl) (`cs_eigengate_sm`, `@workgroup_size(64)`) computing per-member spectral leverage `h_e = clamp(k_elem * a_dot_v, 0, 1)`, stability margin `1 - h_e`, SVD mechanism gating, and exact post-damage force redistribution scale `f_init / (1 - h_e)`.
  - Added [`dispatch_eigengate_sm_wgpu`](../src/core/sparse_fem/eigengate_gpu.rs), [`evaluate_eigengate_sm_cpu_ref`](../src/core/sparse_fem/eigengate_gpu.rs), [`ShermanMorrisonMemberInput`](../src/core/sparse_fem/eigengate_gpu.rs), [`ShermanMorrisonMemberOutput`](../src/core/sparse_fem/eigengate_gpu.rs), and [`EigenGateSmBatchReport`](../src/core/sparse_fem/eigengate_gpu.rs) with contract and exact formula parity unit tests.

### Update 6/10 (`v0.9.7.6` -> `v0.9.8`) — Add Dual-Backend Sparse FEM Dispatcher (`WebGpuCompute` <-> `CpuVectorReference`)

- **Dual-Backend Dispatcher & Telemetry (`src/core/sparse_fem/backend.rs`, `src/core/sparse_fem/mod.rs`, `src/core/mod.rs`)**:
  - Added [`SparseBackendPreference`](../src/core/sparse_fem/backend.rs) (`Auto`, `ForceCpuBlockJacobi`, `PreferWebGpuMixed`), [`SparseSolverTelemetry`](../src/core/sparse_fem/backend.rs), [`SparseBackendOutcome`](../src/core/sparse_fem/backend.rs), and [`solve_sparse_with_backend`](../src/core/sparse_fem/backend.rs) mirroring the `gpu_fragility_mc.rs` fallback architecture.
  - Routes large systems (`>= 1024` free DOFs in `Auto` mode) to live WebGPU mixed-precision `@compute` when attached, transparently falling back to deterministic `f64` nodal Block-Jacobi PCG with explicit fallback reasons when headless or precision-limited.

### Update 5/10 (`v0.9.7.5` -> `v0.9.8`) — Add Pure WGSL `@compute` Sparse PCG Kernels (`spmv.wgsl`, `dot_axpy.wgsl`) & Mixed-Precision Driver (`pcg_wgsl.rs`)

- **Pure WebGPU `@compute` Sparse Linear Algebra (`src/core/sparse_fem/shaders/{spmv.wgsl, dot_axpy.wgsl}`, `src/core/sparse_fem/pcg_wgsl.rs`)**:
  - Added [`SPMV_WGSL`](../src/core/sparse_fem/shaders/spmv.wgsl) (`cs_spmv` CSR matrix-vector product kernel, `@workgroup_size(64)`).
  - Added [`DOT_AXPY_WGSL`](../src/core/sparse_fem/shaders/dot_axpy.wgsl) (`cs_precond_apply`, `cs_axpy_scale`, `cs_xpby`, and workgroup-tree `cs_dot_reduce`).
  - Added [`dispatch_spmv_wgpu`](../src/core/sparse_fem/pcg_wgsl.rs), [`validate_sparse_wgsl_pipelines`](../src/core/sparse_fem/pcg_wgsl.rs), [`GpuPcgConfig`](../src/core/sparse_fem/pcg_wgsl.rs), [`GpuPcgResult`](../src/core/sparse_fem/pcg_wgsl.rs), and [`solve_mixed_precision_pcg_cpu_ref`](../src/core/sparse_fem/pcg_wgsl.rs) (scaled `f32` inner PCG with `f64` outer iterative refinement + exact `f64` Block-Jacobi safeguard).
  - Added shader contract & mixed-precision dense parity unit tests in `pcg_wgsl.rs`.

### Update 4/10 (`v0.9.7.4` -> `v0.9.8`) — Integrate CSR Block-Jacobi PCG into `FemSolver` & Add Zero-Dense `FemSolver::solve_sparse`

- **Transparent Sparse Integration (`src/core/solver.rs`, `src/core/mod.rs`, `src/core/verification_benchmarks.rs`)**:
  - Added [`SPARSE_AUTO_DOF_THRESHOLD`](../src/core/solver.rs) (`360` free DOFs) so `FemSolver::solve` automatically routes large systems through CSR Block-Jacobi PCG (falling back to dense Cholesky if needed) while keeping `AnalysisResult` 100% backward-compatible.
  - Added [`SparseAnalysisResult`](../src/core/solver.rs), `FemSolver::solve_sparse`, and `FemSolver::solve_sparse_default` with **zero dense matrix allocation**, sharing member force/moment/DCR post-processing via `post_process_member_forces`.
  - Updated [`docs/ROADMAP_V1.md`](ROADMAP_V1.md) to the condensed **`v0.9.8` → `v1.1.0`** 40-update plan covering all 7 flagship pillars, and added `solve_sparse_default` vs auto-routed `FemSolver::solve` parity check to `verification_benchmarks.rs`.

### Update 3/10 (`v0.9.7.3` -> `v0.9.8`) — Add Canonical Sparse FEM Accuracy, Memory Compression & Equilibrium Verification Benchmarks

- **Zero-WASM-Overhead Canonical Benchmarks (`src/core/verification_benchmarks.rs`)**:
  - Added `benchmark_sparse_fem_closed_form_cantilever_and_axial_bar`: validates exact uniaxial bar elongation (`δ = PL/EA`, `< 1e-10` relative error), Euler-Bernoulli 3D cantilever tip deflection/rotation (`< 0.5%` covering `1e-3` rotational stabilization), and exact sparse-vs-dense parity (`< 1e-9` relative error).
  - Added `benchmark_sparse_fem_multistory_compression_and_equilibrium`: validates a `3×3`-bay, `6`-story 3D RC moment frame (`112` nodes, `672` total / `576` free DOFs), asserting `> 10×` CSR memory compression over dense `f64`, Block-Jacobi PCG convergence (`< 1e-10` residual, `0` fallback blocks), and exact global static force equilibrium (`ΣR_base = ΣF_applied` within `< 1e-7` relative error).

### Update 2/10 (`v0.9.7.2` -> `v0.9.8`) — Add Nodal 6×6 Block-Jacobi Sparse PCG Solver (`src/core/sparse_fem/pcg_cpu.rs`)

- **Nodal Block-Jacobi Preconditioned Conjugate Gradient (`src/core/sparse_fem/{pcg_cpu.rs, mod.rs}`, `src/core/mod.rs`)**:
  - Added [`BlockJacobiPreconditioner`](../src/core/sparse_fem/pcg_cpu.rs), [`SparsePcgConfig`](../src/core/sparse_fem/pcg_cpu.rs), [`SparsePcgResult`](../src/core/sparse_fem/pcg_cpu.rs), and [`solve_sparse_pcg`](../src/core/sparse_fem/pcg_cpu.rs) operating directly on `SparseLinearSystem` with zero per-iteration heap allocations.
  - Groups active free DOFs by physical node (`global_dof / 6`) into `k×k` (`k ≤ 6`) blocks inverted via diagonally equilibrated SPD Cholesky (with scalar diagonal fallback for ill-conditioned blocks), capturing coupled translational-rotational frame stiffness (`EI/L`, `EI/L²`).
  - Added true exit residual recomputation against drift, zero-RHS short-circuiting, non-SPD/mechanism breakdown errors, and unit tests verifying dense-Cholesky displacement parity (`< 1e-6`), Block-Jacobi vs scalar Jacobi convergence efficiency, Winkler spring coupling, and indefinite matrix rejection.

### Update 1/10 (`v0.9.7.1` -> `v0.9.8`) — Publish `v1.0.0` Flagship Roadmap & Add Direct O(nnz) CSR Sparse FEM Assembler (`src/core/sparse_fem/`)

- **Flagship Three-Pillar Roadmap ([`docs/ROADMAP_V1.md`](ROADMAP_V1.md))**:
  - Defined the sequential 30-update production roadmap from `v0.9.7` to `v1.0.0`:
    1. **`v0.9.8` (Pillar 1)**: High-Scale CSR Sparse FEM & WebGPU `@compute` Solver (`spmv.wgsl`, `dot_axpy.wgsl`, `eigengate_sm.wgsl`, CPU Block-Jacobi PCG parity).
    2. **`v0.9.9` (Pillar 2)**: Auto DED 2D Parametric Vector Engine (`S-200`–`S-205` plans, framing, `1:20` RC detailing, sections, BBS & IFCX revision clouds).
    3. **`v1.0.0` (Pillar 3)**: Open V&V Trust Lab (analytical, SNI/ASCE/ACI, OpenSeesPy golden reference suite, Sheet `S-099` Certificate, public contract freeze).
- **Direct O(nnz) CSR Sparse Stiffness Assembler (`src/core/sparse_fem/{mod.rs, csr.rs}`, `src/core/solver.rs`, `src/core/mod.rs`)**:
  - Exposed `FemSolver::element_stiffness_truss` and `FemSolver::element_stiffness_frame` as `pub(crate)` so sparse assembly shares the exact reference element stiffness formulation with zero duplication.
  - Added [`assemble_sparse_system`](../src/core/sparse_fem/csr.rs), [`SparseLinearSystem`](../src/core/sparse_fem/csr.rs), [`SparseAssemblyStats`](../src/core/sparse_fem/csr.rs), and [`CsrBuffersF32`](../src/core/sparse_fem/csr.rs) reusing `crate::core::linalg::CsrMatrix` to assemble global stiffness, Winkler/SSI foundation springs, nodal loads, and partitioned `K_ff * u_ff = f_ff` directly in CSR format (zero dense global allocation) plus WebGPU `@compute`-ready packed `f32`/`u32` buffer export.
  - Added unit tests covering exact dense-vs-sparse matrix equivalence (`< 1e-12` relative error), Winkler spring coupling, sorted canonical CSR indices, sparse memory compression ratio, PCG displacement parity, `CsrBuffersF32` export, and error guards.

---

## [v0.9.7] - 2026-12-20

### Update 10/10 (`v0.9.7` Milestone Release) — Version Bump, Full Native & `wasm32` Verification & Cloudflare Workers Production Deployment

- **Release Bump (`v0.9.6` -> `v0.9.7`) (`Cargo.toml`, `Cargo.lock`, `index.html`, `sw.js`, `src/views/settings.rs`, `src/core/vector_dossier/sheets_modern_and_binder.rs`, `README.md`, `docs/IFCX Earth.md`)**:
  - Bumped crate version to `0.9.7`, PWA service worker cache (`eigengraph-pwa-v0.9.7-cf1`), boot splash telemetry pill (`v0.9.7`), pure-vector SVG title-block banners (`S-000`, `S-120`), `Settings -> About EigenGraph` (`v0.9.7 Release`, 27 catalog entries), `README.md`, and `docs/IFCX Earth.md` (`Phase 97`).
- **Full Milestone Verification & Deployment Cleanup**:
  - Verified full native test suite (`cargo test --lib`), `wasm32-unknown-unknown` debug check (`cargo check --bin eigengraph --target wasm32-unknown-unknown`), and optimized WebAssembly release build (`cargo build --bin eigengraph --target wasm32-unknown-unknown --release`), pushed `main` to deploy Cloudflare Workers (`eigengraph.net` / `www.eigengraph.net`), and cleaned local `target/` + stray `.DS_Store` files.

### Update 9/10 (`v0.9.6.9` -> `v0.9.7`) — Add End-to-End `docs/USER_GUIDE.md` & Sync `README.md` Modular Links

- **End-User Workflow Documentation ([`docs/USER_GUIDE.md`](docs/USER_GUIDE.md))**:
  - Added a concise workflow guide covering browser/WebGPU requirements, local-first privacy, Multi-Layer Dynamic Island navigation (`Layer 1 → Layer 5`, unified `Esc`/`Back` unwinding), end-to-end modeling/analysis/code-audit workflows (`SNI 1726` drift, `SNI 2847` slab & footing punching, `EigenGate`, `EigenFlow`), 3D BCF review pins, pure-vector `S-100`–`S-122` & `/binder` exports, `EigenThink (Qwen 3.5 4B)` (37 deterministic tools), and IFCX collaboration (`EIGEN-IFCX-COLLAB-1.0`, 3-way peer merge).
- **`README.md` Modular Path Sync ([`README.md`](README.md))**:
  - Updated links for the newly modularized [`src/core/agent_tools/`](src/core/agent_tools/mod.rs) and [`src/core/vector_dossier/`](src/core/vector_dossier/mod.rs) directories and indexed [`docs/USER_GUIDE.md`](docs/USER_GUIDE.md).

### Update 8/10 (`v0.9.6.8` -> `v0.9.7`) — Add PWA/Version Parity & Cloudflare Workers 25 MiB WASM Size Gates to CI

- **CI/CD Hardening (`.github/workflows/deploy.yml`)**:
  - Added `Verify PWA Manifest, Precache Assets & Version Parity` step in the `test` job validating `manifest.webmanifest` JSON & icon paths, every `sw.js` `PRECACHE_URLS` file, and version parity between `Cargo.toml` and `sw.js` `CACHE_NAME`.
  - Added `Verify Dist Artifacts & WASM Asset Size Budget` step in `build-and-deploy` after `trunk build --release` asserting `dist/index.html` and `dist/*.wasm` exist, logging raw + gzipped `.wasm` sizes to `$GITHUB_STEP_SUMMARY`, and blocking deployment if any `.wasm` artifact reaches Cloudflare Workers' 25 MiB static asset limit.

### Update 7/10 (`v0.9.6.7` -> `v0.9.7`) — Harden IFCX 3-Way Merge Semantics & Collaboration Bundle Schema Guard

- **IFCX Collaboration Hardening (`src/core/ifcx_collab.rs`)**:
  - Added `COLLAB_BUNDLE_FORMAT_VERSION` (`"EIGEN-IFCX-COLLAB-1.0"`) and enforced strict schema-version validation in [`IfcxCollabBundle::from_verified_json`](src/core/ifcx_collab.rs) so unsupported handover package versions are rejected even if re-hashed.
  - Updated [`three_way_merge_ifcx`](src/core/ifcx_collab.rs) to compute a deduplicated URI union of `local.imports` and `incoming.imports` so peer branch schema imports are never silently dropped.
  - Fixed Delete-vs-Modify attribute conflict initialization (`lv.or(rv)` → `lv`) so the initial merged document strictly matches the default `ConflictResolution::KeepLocal` state instead of silently resurrecting incoming attributes over local deletions.
  - Added regression test `v097_merge_delete_modify_conflict_imports_union_and_bundle_version_guard`.

### Update 6/10 (`v0.9.6.6` -> `v0.9.7`) — Couple Footing Punching-Shear Demand (`Vu`) to Factored `1.2*DL + 1.6*LL`

- **Physics Consistency Fix (`src/core/slab_audit.rs`)**:
  - Scaled footing two-way punching-shear demand (`col_vu_approx_kn`) in [`evaluate_slab_audit`](src/core/slab_audit.rs) by `load_scale = qu_kpa / (1.2 * 4.8 + 1.6 * 2.5)` (exact `1.0` at default service loads for backward compatibility), ensuring both Column and Footing punching-shear `Vu` and DCR respond proportionally to `service_dl_kpa` / `service_ll_kpa`.
- **Tightened Verification Assertions (`src/core/verification_benchmarks.rs`)**:
  - Updated `benchmark_sni2847_slab_punching_b0_phi_vc_and_monotonicity` to assert strict monotonicity and exact `qu_ll5 / qu_base` proportionality across **all** punching zones (both `Column` and `Footing`).

### Update 5/10 (`v0.9.6.5` -> `v0.9.7`) — Add Canonical SNI 1726, SNI 2847, EigenGate & `S-122` Verification Benchmark Suite

- **Zero-WASM-Overhead Verification Suite (`src/core/verification_benchmarks.rs`, `src/core/mod.rs`)**:
  - Added `#[cfg(test)] mod verification_benchmarks` (`0` bytes in production WebAssembly builds) covering analytical hand-calculation & code-compliance benchmarks:
    1. `benchmark_sni1726_story_drift_scaling_and_code_limits`: verifies SNI 1726 Table 4 (`Ie`), Table 20 (`Δa/h`), exact `Cd / Ie` inelastic drift linearity, `θ_max = min(0.5 / Cd, 0.25)`, and `Ax ∈ [1.0, 3.0]` bounds.
    2. `benchmark_sni2847_slab_punching_b0_phi_vc_and_monotonicity`: verifies exact SNI 2847 §22.6.5.2 critical perimeters `b0` (corner/edge/interior) and `φVc` (`φ = 0.75`), exact `L/240` vs `L/360` (`1.5×`) allowable deflection scaling, `f'c` monotonicity (`30 → 45 MPa`), and slab live-load monotonicity (`Column` `Vu` rises strictly; `Footing` soil-pressure proxy stays invariant).
    3. `benchmark_eigengate_determinism_and_s122_sha256_seal_integrity`: verifies finite `[0, 1]` `ARI` bounds & deterministic repeatability across `EigenGateEngine::evaluate_redundancy_fast`, plus deterministic SHA-256 seals and zero `<image` tags on Sheet `S-122`.

### Update 4/10 (`v0.9.6.4` -> `v0.9.7`) — Modularize `src/core/agent_tools.rs` (6,211 Lines) into 5 Cohesive Submodules

- **Zero-API-Break Modular Split (`src/core/agent_tools/`)**:
  - Replaced the monolithic `src/core/agent_tools.rs` (`6,211` lines) with 5 focused submodules under [`src/core/agent_tools/`](src/core/agent_tools/mod.rs):
    1. [`mod.rs`](src/core/agent_tools/mod.rs) (`366` lines): tool structs/enums, `TOOL_NAMES` (37 tools), `registered_tool_names`, `tool_schema_for_names`, `execute_headless_tool`, and full public re-exports.
    2. [`schema.rs`](src/core/agent_tools/schema.rs) (`936` lines): `gemini_function_declarations()` JSON schemas.
    3. [`helpers.rs`](src/core/agent_tools/helpers.rs) (`198` lines): JSON argument parsers, level lookup, opening/VG normalizers, and FEM summary helper.
    4. [`dispatch.rs`](src/core/agent_tools/dispatch.rs) (`4,434` lines): `execute_headless_tool_with_city` deterministic execution dispatcher.
    5. [`tests.rs`](src/core/agent_tools/tests.rs) (`294` lines): unit tests for the 37-tool registry and headless execution.

### Update 3/10 (`v0.9.6.3` -> `v0.9.7`) — Modularize `src/core/vector_dossier.rs` (8,822 Lines) into 7 Cohesive Submodules

- **Zero-API-Break Modular Split (`src/core/vector_dossier/`)**:
  - Replaced the monolithic `src/core/vector_dossier.rs` (`8,822` lines) with 7 focused submodules under [`src/core/vector_dossier/`](src/core/vector_dossier/mod.rs):
    1. [`mod.rs`](src/core/vector_dossier/mod.rs) (`148` lines): shared types (`VectorDossierInput`, `VectorDossierExport`), `pub(super)` SVG helpers, and full public re-exports.
    2. [`sheet_s100_general.rs`](src/core/vector_dossier/sheet_s100_general.rs) (`905` lines): Sheet `S-100` General Calculation Dossier SVG.
    3. [`sheets_core_structural.rs`](src/core/vector_dossier/sheets_core_structural.rs) (`2,160` lines): Sheets `S-102`–`S-108` (Permit, Fabrication BBS, EigenFlow, Extreme Events, Seismic Isolation, Wind, RC Shear Wall).
    4. [`sheets_advanced_structural.rs`](src/core/vector_dossier/sheets_advanced_structural.rs) (`1,505` lines): Sheets `S-109`–`S-113` (Steel Connection, Prestress Tendon, Composite Deck, Reliability FORM/SORM, Deep Foundation).
    5. [`sheets_aec_infra.rs`](src/core/vector_dossier/sheets_aec_infra.rs) (`1,609` lines): Sheets `S-114`–`S-118` (4D/5D/6D LCA, Feasibility Brief, MEP, 3D Clash/BCF, Urban Utilities & Smart Intersections).
    6. [`sheets_modern_and_binder.rs`](src/core/vector_dossier/sheets_modern_and_binder.rs) (`1,863` lines): Sheets `S-000`, `S-119`–`S-122`, and Unified Multi-Sheet Dossier Binder HTML exporter.
    7. [`tests.rs`](src/core/vector_dossier/tests.rs) (`676` lines): unit tests for pure-vector SVGs, SHA-256 seals, and Unified Binder.

### Update 2/10 (`v0.9.6.2` -> `v0.9.7`) — Sync Spatial UI Architecture Contract (`v0.9.6+`) & Align `EigenThink 4B` ML Script Naming

- **Spatial UI Architecture Contract (`docs/UI_ARCHITECTURE.md`)**:
  - Rewrote [`docs/UI_ARCHITECTURE.md`](docs/UI_ARCHITECTURE.md) to reflect the `v0.9.6+` architecture: 100% fixed-height (`106.0px`) multi-layer horizontal-slide Dynamic Island Ribbon Decks across core overlays and all 31 engineering studio decks (`5 + 6 + 7 + 6 + 7`), unified `Back`/`Esc` focus unwinding, retired legacy vertical drawers, `EigenThink (Qwen 3.5 4B)` with 37 deterministic tools and optional read-only Cloudflare R2 weights, and 23 sealed archival sheets (`S-100`–`S-122`) plus `S-000` and `/binder`.
- **`ml/eigenthink/` Naming Alignment (`ml/eigenthink/`, `src/views/spatial_workspace/tests.rs`)**:
  - Renamed [`train_eigenthink_4b_qlora.py`](ml/eigenthink/train_eigenthink_4b_qlora.py) (from `train_eigenthink_9b_qlora.py`) and [`EigenThink_4B_Colab_QLoRA_MLC.ipynb`](ml/eigenthink/EigenThink_4B_Colab_QLoRA_MLC.ipynb) (from `EigenThink_9B_Colab_QLoRA_MLC.ipynb`) to match the active `Qwen/Qwen3.5-4B` target model.
  - Removed the superseded `ml/eigenthink/build_mlc_webgpu_9b.sh` script (replaced by [`build_mlc_webgpu_4b.sh`](ml/eigenthink/build_mlc_webgpu_4b.sh) targeting Cloudflare R2).
  - Updated active cross-references in [`ml/eigenthink/README.md`](ml/eigenthink/README.md) and `test_v0948_eigenthink_37_tools_and_ml_pipeline_sync` ([`tests.rs`](src/views/spatial_workspace/tests.rs)).

### Update 1/10 (`v0.9.6.1` -> `v0.9.7`) — Prune Dead Legacy Drawers & Smart Inspector Code (~16,070 Lines Removed) & Migrate Unit Tests to Ribbon Decks

- **Dead Legacy Drawer Removal (`src/views/spatial_workspace/{drawers.rs, smart_popup.rs, island_ui.rs}`)**:
  - Removed 29 unreachable `#[allow(dead_code)]` legacy vertical drawer functions plus their orphaned helpers (`render_vault_workspace_bar`, `render_project_browser_left_pane`, `render_properties_pane_body`) from [`drawers.rs`](src/views/spatial_workspace/drawers.rs), retaining only the live `render_slash_palette_box` (`12,551` → `129` lines).
  - Removed the 2 unreachable `#[allow(dead_code)]` inspector wrappers, their orphaned inner bodies, legacy popup body, and unreferenced 2D preview helpers from [`smart_popup.rs`](src/views/spatial_workspace/smart_popup.rs), retaining only the 3 live shared helpers (`sync_edit_draft_from_target`, `describe_target`, `render_active_lens_colorbar_strip`; `3,939` → `345` lines).
  - Removed the newly unused `width_first_pair` helper from [`island_ui.rs`](src/views/spatial_workspace/island_ui.rs) (`-54` lines) for zero compiler warnings across `eigengraph` lib.
- **Unit Test Migration (`src/views/spatial_workspace/tests.rs`)**:
  - Migrated 4 responsive/alignment unit tests (`test_v0910_eigen_fusion_cockpit_ui_and_v091_release_readiness`, `test_v0923_unified_layer2_view_modes_project_browser_and_contextual_tools`, `test_v0929_layer2_smart_inspector_properties_and_eigenthink_finetuned_weights`, and `test_v0945_slab_audit_slash_command_and_responsive_drawer`) from deleted legacy drawer calls to their active Dynamic Island Ribbon Deck counterparts (`render_eigenflow_ribbon_deck`, `render_project_browser_ribbon_deck`, `render_properties_ribbon_deck`, `render_slab_audit_ribbon_deck`).

---

## [v0.9.6] - 2026-12-14

### Update 10/10 (`v0.9.6` Milestone Release) — Version Bump, Full Native & `wasm32` Verification & Cloudflare Workers Production Deployment

- **Release Bump (`v0.9.5` -> `v0.9.6`) (`Cargo.toml`, `index.html`, `sw.js`, `src/views/settings.rs`, `src/core/vector_dossier.rs`, `README.md`, `docs/IFCX Earth.md`)**:
  - Bumped crate version to `0.9.6`, PWA service worker cache (`eigengraph-pwa-v0.9.6-cf1`), boot splash telemetry pill (`v0.9.6`), pure-vector SVG title-block banners (`S-000`, `S-120`), `Settings -> About EigenGraph` (`v0.9.6 Release`, 26 catalog entries), `README.md`, and `docs/IFCX Earth.md` (`Phase 96`).
- **Full Milestone Verification & Deployment Cleanup**:
  - Verified full native test suite (`cargo test --lib`), `wasm32-unknown-unknown` debug check (`cargo check --bin eigengraph --target wasm32-unknown-unknown`), and optimized WebAssembly release build (`cargo build --bin eigengraph --target wasm32-unknown-unknown --release`), then pushed `main` to deploy Cloudflare Workers (`eigengraph.net` / `www.eigengraph.net`).

### Update 9/10 (`v0.9.5.9` -> `v0.9.6`) — Final Dynamic Island Fallback Pruning, Focus Precedence Alignment & Unified Esc/Mobile UX Audit

- **Unreachable Fallback Removal & Dead-Code Audit (`src/views/spatial_workspace/{island_ui.rs, drawers.rs, smart_popup.rs}`)**:
  - Removed ~2,710 lines of unreachable legacy vertical drawer fallback blocks (`project_browser`, `properties`, `view_mode_menu`, `selected_target`, `vault`, `context_picker`, `history_popover`, `api_key_popover`) and 6 dead private legacy drawer helpers (`render_ground_motion_replay_drawer`, `paint_ground_motion_vector_charts`, `paint_spectrum_and_fragility_vector_charts`, `render_gpu_compute_and_mc_panel`, `render_shm_digital_twin_drawer`, `render_evacuation_lifelines_drawer`) from [`island_ui.rs`](src/views/spatial_workspace/island_ui.rs).
  - Annotated retained unit-test-referenced legacy inspector/drawer entry points in [`drawers.rs`](src/views/spatial_workspace/drawers.rs) and [`smart_popup.rs`](src/views/spatial_workspace/smart_popup.rs) with `#[allow(dead_code)]` for zero compiler warnings.
- **Focus Precedence & Unified `Esc` Unwind (`src/views/spatial_workspace/{mod.rs, ribbon_ui.rs}`)**:
  - Aligned [`active_focus_layer_info`](src/views/spatial_workspace/mod.rs) with Ribbon Deck dispatch so `slash_mode` always takes top precedence over any active drawer/selection, and `selected_target` yields to explicitly opened engineering studios.
  - Wired `Key::Escape` inside [`render_smart_layer2_header`](src/views/spatial_workspace/ribbon_ui.rs) so Slash Commands (`/`), EigenThink AI Chat, and embedded panels unwind cleanly back to the Layer 1 Categorized Ribbon Deck alongside all 25 studio Ribbon Decks.
  - Added [`test_v0959_all_studios_esc_unwind_slash_isolation_and_mobile_ux`](src/views/spatial_workspace/tests.rs) verifying focus precedence, multi-step `Esc` unwinding (`Layer 3` → `Layer 2` → `Layer 1`), Slash isolation, and zero horizontal overflow across `1280×800`, `768×900`, and `390×844`.

### Update 8/10 (`v0.9.5.8` -> `v0.9.6`) — 100% Engineering Studio Ribbon Deck Parity (MEP, 3D Clash/BCF, Urban Utilities, City-to-BIM Hub, 4D/5D/6D Construction LCA, Field QA/QC & Collab Governance)

- **MEP, Infrastructure, Construction & Governance Studio Ribbon Decks (`src/views/spatial_workspace/{types.rs, mod.rs, infra_ops_ribbon_decks.rs, ribbon_decks.rs, island_ui.rs, drawers.rs}`)**:
  - Migrated the final seven MEP, urban infrastructure, construction, and governance studios into pixel-identical `106.0px` fixed-height multi-layer horizontal-slide Dynamic Island Ribbon Decks (`Layer 2` → `Layer 3`), achieving 100% Ribbon Deck parity across all 25 engineering studios:
    1. **Building MEP Systems Studio** ([`MepRibbonLayer`](src/views/spatial_workspace/types.rs)): `Root` (HVAC presets, `Run MEP`, `3D MEP`, `S-116`, `.ifcx`, GFA/HVAC/Plumbing/Electrical scorecard), `DesignParams` (fire hazard class, occupant density, plenum drop, OTTV load toggle, 3D discipline visibility filters), and `FireAndRisers` (NFPA 13 sprinkler hydraulics & 3D conduit riser ledger).
    2. **3D Clash & BCF 2.1 Guardrail** ([`ClashRibbonLayer`](src/views/spatial_workspace/types.rs)): `Root` (`Scan`, `Auto-Fix`, `3D Pins`, `S-117`, `.ifcx`, hard/clearance/sleeve scorecard), `RulesAndTolerance` (clearance tolerance & discipline pair toggles), and `BcfIssueLedger` (BCF 2.1 issue cards & recommended resolution actions).
    3. **Subsurface Urban Utilities & Underground X-Ray** ([`UtilitiesRibbonLayer`](src/views/spatial_workspace/types.rs)): `Root` (`Evaluate`, `X-Ray`, `3D Pipes`, `S-118`, `.ifcx`, Water/Sewer/20kV capacity balance), `CapacitiesAndLayers` (corridor toggles & rainfall/WTP/SWD/substation tuners), and `PipesAndPlants` (trunk totals & plant facility cards).
    4. **City-to-BIM Hub & Smart Road Intersections** ([`CityHubRibbonLayer`](src/views/spatial_workspace/types.rs)): `Root` (`Promote Max`, `Junctions`, `Roundabout`, `S-118`, `.ifcx`, promoted BIM scorecard), `PromoteParcels` (district parcel promotion & demo coastal city generator), `Intersections` (roundabout/crosswalk/snap/PHF controls & HCM LOS cards), and `RealWorldEarth` (global geocode search, radius selector, DEM+OSM loader, contour/auto-grade/LOD400 actions).
    5. **4D/5D/6D Construction Sequence, S-Curve & Carbon LCA** ([`ConstructionLcaRibbonLayer`](src/views/spatial_workspace/types.rs)): `Root` (`Run 4D/5D`, `3D 4D-Seq`, `S-114`, `.ifcx`, steel smelting & concrete mix toggles), `SequenceAndCrews` (active day scrubber, crane crews, haul distance, rain delay & 5D S-Curve QTO card), and `CarbonLcaAndQto` (pure-vector `44px` EN 15978 A1-A5 carbon comparison bar chart).
    6. **Field QA/QC & Rebar BBS** ([`FieldQaqcRibbonLayer`](src/views/spatial_workspace/types.rs)): `Root` (`12m`/`6m` master bar selector, `Optimize`, `3D QA/QC`, `S-103`, `BBS .csv`, `Cut .csv`, `.ifcx`), `CutPatternsAndBbs` (pure-vector `46px` 1D cutting-stock pattern bars & BBS mark cards), and `WaypointsAndItp` (`Clear Hold`, `Log NCR`, scorecard & ENU waypoint cards with `Fly`).
    7. **IFCX Governance, District Risk Field & Permit Compliance** ([`CollabRibbonLayer`](src/views/spatial_workspace/types.rs)): `Root` (SHA-256 checkpoint label/discipline composer, `+ CP`, `Approve`, `Export`, `Import`, interactive checkpoint lineage tiles), `PeerRelayAndMerge` (WebSocket sync relay & 3-way conflict resolution), `DistrictRiskField` (risk heatmap controls, `44px` distribution bar & hotspot cards with `Fly`), and `TradeStudyAndPermit` (6-scenario Trade-Study adoption & 10-clause Permit Compliance matrix).
  - Removed all 7 remaining legacy vertical fallback drawer blocks and wide-mode flags from [`island_ui.rs`](src/views/spatial_workspace/island_ui.rs) and added [`test_v0958_mep_urban_construction_collab_ribbon_decks_parity`](src/views/spatial_workspace/tests.rs) verifying `.parent()` chains, Tab-1/Tab-2 mappings, `<= 235px` desktop height, and zero-overflow responsiveness across `1280px`, `768px`, and `390px`.

### Update 7/10 (`v0.9.5.7` -> `v0.9.6`) — Multi-Layer Dynamic Island Ribbon Decks for Architecture, Massing & Environmental Studios (Zoning, Program, Massing, AI Design Agent, Solar OTTV & Interior Daylight)

- **Architecture, Massing & Environmental Studio Ribbon Decks (`src/views/spatial_workspace/{types.rs, mod.rs, arch_env_ribbon_decks.rs, ribbon_decks.rs, island_ui.rs, drawers.rs}`)**:
  - Migrated six architecture, massing, and building physics studios into pixel-identical `106.0px` fixed-height multi-layer horizontal-slide Dynamic Island Ribbon Decks (`Layer 2` → `Layer 3`):
    1. **Site Zoning & 3D Buildable Envelope** ([`ZoningRibbonLayer`](src/views/spatial_workspace/types.rs)): `Root` (district presets, `Evaluate`, `3D Env`, `.ifcx`, GFA/KDB/height scorecard), `LotAndSetbacks` (lot `W/D/H`, podium/stepback, `KDB`/`KLB`/`KDH`, front/side/rear setbacks), and `SolarPathAndAudit` (solar month/hour, 3D Sun Path toggle, 5-clause audit cards).
    2. **Spatial Program, Adjacency & 3D Stack/Pack** ([`ProgramRibbonLayer`](src/views/spatial_workspace/types.rs)): `Root` (typology presets, `Stack/Pack`, `3D Stack`, `.ifcx`, NFA/GFA/efficiency scorecard), `SpaceSchedule` (add/remove space, department cycler, unit count & area/unit tuners), `StackingAndFilter` (circulation/core ratios & story filter pills), and `FloorPlateAndAdjacency` (pure-vector `46px` 2D packed floor-plate preview & adjacency matrix cards).
    3. **Multi-Option Massing Explorer & 1-Click Mass-to-BIM** ([`MassingRibbonLayer`](src/views/spatial_workspace/types.rs)): `Root` (archetype selector, `Evaluate`, `3D Mass`, 1-click `Mass->BIM`, `S-115`, `.ifcx`), `OptionsMatrix` (selectable 4-option comparison cards with `Adopt`), `FramingGrid` (structural framing systems, bay/core/WWR tuners, footing & 3D grid toggles), and `TradeOffChart` (pure-vector `46px` composite score bar chart & cost/carbon readout).
    4. **AI Building Design Agent (6-Stage Concept-to-BIM)** ([`DesignAgentRibbonLayer`](src/views/spatial_workspace/types.rs)): `Root` (`Run 6-Stg`, 4 quick RFP presets, `S-115`, `.ifcx`, one-click studio jumps to Zoning/Program/Massing, pipeline verdict), `BriefEditor` (single-line brief editor + `Run`/`Clear`), and `PipelineTrace` (6 chained execution trace cards).
    5. **Solar Irradiation, Cast Shadow & SNI 6389 OTTV** ([`SolarRibbonLayer`](src/views/spatial_workspace/types.rs)): `Root` (glazing presets, `Evaluate`, `3D Solar`, `.ifcx`, SNI 6389 OTTV/RTTV scorecard), `ShadingAndTuners` (shading strategies, WWR/SHGC/depth/OTTV limit/sun time, cast shadows toggle), and `OrientationChart` (pure-vector `46px` N/E/S/W/Roof OTTV bar chart vs limit threshold).
    6. **Interior Daylight Autonomy, Glare & Room Finishes** ([`DaylightRibbonLayer`](src/views/spatial_workspace/types.rs)): `Root` (finish palettes, `Evaluate`, `3D Lux`, `.ifcx`, EN 17037/LEED v4.1 scorecard), `OpticalAndPlane` (space typologies, VLT, shading transmittance, WWR, active story, work-plane height & lux grid density), and `LuxGridAndRooms` (pure-vector `46px` 2D floor-plate lux heatmap & room finish/FF&E BOQ cards).
  - Removed the 6 legacy vertical fallback drawer blocks from [`island_ui.rs`](src/views/spatial_workspace/island_ui.rs) and added [`test_v0957_arch_massing_env_ribbon_decks_parity`](src/views/spatial_workspace/tests.rs) verifying `.parent()` chains, Tab-1 mappings, `<= 235px` desktop height, and zero-overflow responsiveness across `1280px`, `768px`, and `390px`.

### Update 6/10 (`v0.9.5.6` -> `v0.9.6`) — Multi-Layer Dynamic Island Ribbon Decks for Dynamic Hazard, Digital Twin, Nonlinear & Resilience Studios (IFCX Diff, Portfolio, Ground-Motion, SHM, Evacuation, EigenFlow & Extreme Events)

- **Hazard, Digital Twin & Nonlinear Studio Ribbon Decks (`src/views/spatial_workspace/{types.rs, mod.rs, hazards_ribbon_decks.rs, ribbon_decks.rs, island_ui.rs, drawers.rs}`)**:
  - Migrated seven hazard, digital twin, nonlinear & resilience studios into pixel-identical `106.0px` fixed-height multi-layer horizontal-slide Dynamic Island Ribbon Decks (`Layer 2` → `Layer 3`):
    1. **Multi-Layer IFCX Visual Diff** ([`IfcxDiffRibbonLayer`](src/views/spatial_workspace/types.rs)): `Root` (`Snapshot`, `3D Overlay`, `Filter`, `Diff .ifcx`, `Dossier`, summary) and `Entries` (clickable delta cards focusing BIM nodes).
    2. **District Portfolio Pareto Optimizer** ([`PortfolioRibbonLayer`](src/views/spatial_workspace/types.rs)): `Root` (budget `±$50k`, CO2 `±25t`, objective cycle, `3D Overlay`, `.ifcx`), `ParetoFrontier` (pure-vector Pareto scatter & selectable frontier points), and `BuildingDecisions` (parcel retrofit cards with Earth `Fly`).
    3. **Earthquake Replay & FEMA P-58 / GPU Monte Carlo** ([`GroundMotionRibbonLayer`](src/views/spatial_workspace/types.rs)): `Root` (built-in records, `.at2` loader/sample, `Run Async`, `SF ±0.25x`, hysteresis, tri-dir, `SSI`), `TimeHistory` (playback & waveform scrubber), `SpectrumAndFragility` (FEMA P-58 & Async CRC), and `GpuMonteCarlo` (WebGPU `@compute` particles & `1k`/`4k`/`16k` MC).
    4. **SHM Digital Twin & ATC-20 Watchdog** ([`ShmRibbonLayer`](src/views/spatial_workspace/types.rs)): `Root` (fault scenarios, severity, target story, sample/upload CSV, `.ifcx`), `SensorsAndPsd` (Welch PSD & story stiffness retention), `Atc20Triage`, and `WatchdogStream` (WebSocket telemetry & STA/LTA simulator).
    5. **Evacuation & Emergency Lifelines** ([`EvacuationRibbonLayer`](src/views/spatial_workspace/types.rs)): `Root` (`Run A*`, `.ifcx`, modes, flood/liquefaction/bridge toggles, debris factor), `NetworkMap` (pure-vector lifeline minimap), and `RoutesList`.
    6. **EigenFlow Non-Linear & 4-Pillar Fusion** ([`EigenFlowRibbonLayer`](src/views/spatial_workspace/types.rs)): `Root`, `WoodburyP1P2`, `PushoverAdrs` (pure-vector Pushover & ADRS curves + step playback), `CascadeRetrofit`, and `EigenFusion` (4-pillar closed-loop trace).
    7. **Extreme Events (Blast & Fire)** ([`ExtremeEventsRibbonLayer`](src/views/spatial_workspace/types.rs)): `Root`, `BlastWave` (`TNT`/`ANFO`/`C-4`, standoff, `P(t)/y(t)` plot & `Send P1`), and `StructuralFire` (`ISO 834`/`ASTM`/`HC`, protection, `Tg/Tm/kE` plot & `Therm P1`).
  - Removed 630+ lines of legacy vertical fallback drawer blocks from [`island_ui.rs`](src/views/spatial_workspace/island_ui.rs) and added [`test_v0956_hazard_twin_nonlinear_ribbon_decks_parity`](src/views/spatial_workspace/tests.rs) verifying parent chains, `<= 235px` desktop height, and zero-overflow responsiveness across `1280px`, `768px`, and `390px`.

### Update 5/10 (`v0.9.5.5` -> `v0.9.6`) — Multi-Layer Dynamic Island Ribbon Decks for Remaining Structural Studios (Connection, Prestress, Composite, Reliability, Isolation & Wind)

- **100% Structural Engineering Studio Ribbon Parity (`src/views/spatial_workspace/{types.rs, mod.rs, structural_ribbon_decks.rs, studio_ribbon_decks.rs, ribbon_decks.rs, island_ui.rs, drawers.rs}`)**:
  - Migrated the remaining six structural engineering studio drawers into pixel-identical `106.0px` fixed-height multi-layer horizontal-slide Dynamic Island Ribbon Decks (`Layer 2` → `Layer 3`):
    1. **Steel Connection & Panel-Zone** ([`ConnectionRibbonLayer`](src/views/spatial_workspace/types.rs)): `Root` (`Joints 3D`, `.ifcx`, `S-109`, `4E Plate`/`Shear Tab`, `A325-X`/`A490-X`/`10.9`), `SizingParams` (`Bolt M`, `Plate tp`, `Beam d`), `BoltPattern` (pure-vector bolt grid schematic & joint schedule), and `LimitStatesAndPanelZone` (AISC 358/360 limit states & column panel zone).
    2. **PT & Prestressed Tendon** ([`PrestressRibbonLayer`](src/views/spatial_workspace/types.rs)): `Root` (`Tendons 3D`, `.ifcx`, `S-110`, drape profiles & sequence), `TendonParams` (`Strands`, `e_mid`, `f'c`), `ProfileAndLosses` (draped tendon curve & immediate/time-dependent losses), and `StressAndCamber` (transfer/service fiber stresses, strength & camber).
    3. **Composite Deck & AISC DG11 Vibration** ([`CompositeRibbonLayer`](src/views/spatial_workspace/types.rs)): `Root` (`Deck 3D`, `.ifcx`, `S-111`, rib orientation, shoring), `DeckParams` (`Studs/Bay`, `Slab h`, `Damping %`), `SectionAndStuds` (composite cross-section & flexure/studs), and `VibrationAndDeflection` (AISC DG11 walking acceleration & `L/360`/`L/240` deflections).
    4. **Structural Reliability FORM/SORM** ([`ReliabilityRibbonLayer`](src/views/spatial_workspace/types.rs)): `Root` (`Run FORM`, `3D Risk`, `.ifcx`, `S-112`, solver & limit states), `RandomVariables` (`Target β`, `Mean DCR`, `Seismic %`, COVs), `SensitivityAudit` (FOSM/FORM/SORM & α² sensitivities), and `FragilityAndHotspots` (FEMA P-58 fragility & 3D member hotspots).
    5. **Seismic Base Isolation & Damper** ([`IsolationRibbonLayer`](src/views/spatial_workspace/types.rs)): `Root` (`Iso 3D`, `.ifcx`, `S-106`, `LRB`/`HDRB`/`FPS`/`FVD` & outer diameters), `SizingAndMoat` (fixed vs isolated performance & bearing schedule), and `HysteresisAndAudit` (bilinear hysteresis loop & ASCE 7-22/SNI 1726 checks).
    6. **Wind Aeroelasticity & ISO 10137 Comfort** ([`WindRibbonLayer`](src/views/spatial_workspace/types.rs)): `Root` (`Wind 3D`, `.ifcx`, `S-107`, exposure & enclosure, residential/office comfort), `WindParams` (`Speed V`, `Azimuth`), `ProfileAndCladding` (MWFRS pressure profile & top-story cladding), and `ComfortAndEnvelope` (ISO 10137 acceleration & wind vs seismic envelope).
  - Reused shared header navigation helper (`handle_studio_header_nav`) from [`studio_ribbon_decks.rs`](src/views/spatial_workspace/studio_ribbon_decks.rs), removed legacy vertical fallback blocks from [`island_ui.rs`](src/views/spatial_workspace/island_ui.rs), and added [`test_v0955_remaining_structural_studios_ribbon_decks_parity`](src/views/spatial_workspace/tests.rs) verifying parent chains, `<= 235px` desktop height, and zero-overflow responsiveness across `1280px`, `768px`, and `390px`.

### Update 4/10 (`v0.9.5.4` -> `v0.9.6`) — Multi-Layer Dynamic Island Ribbon Decks for Core Structural Studios (Story Drift, Slab Audit, Grids & Levels, Shear Wall & Deep Foundation)

- **Core Structural Studio Ribbon Decks (`src/views/spatial_workspace/{types.rs, mod.rs, studio_ribbon_decks.rs, ribbon_decks.rs, island_ui.rs, drawers.rs}`)**:
  - Migrated five core structural & modeling studios into pixel-identical `106.0px` fixed-height multi-layer horizontal-slide Dynamic Island Ribbon Decks sharing Row A breadcrumb navigation (`[< Back] | <Icon> <Breadcrumb> ... [× Done] [⚙] [↓]`):
    1. **Story Drift & Irregularity Audit** ([`StoryDriftRibbonLayer`](src/views/spatial_workspace/types.rs)): `Root` (`3D Bands`, `Cat I/II/III/IV`, `Cd` cycle, KPI summary, `S-122`), `DriftProfile` (pure-vector inter-story drift bar chart), and `StoryTable` (per-story drift, torsion `ηT/Ax`, soft-story stiffness, and P-Delta `θ` cards).
    2. **Slab Deflection & Punching Audit** ([`SlabAuditRibbonLayer`](src/views/spatial_workspace/types.rs)): `Root` (`3D Map`, `Deflect`/`Crack W`/`Punch b0`, `L/240`/`L/360`, `f'c` cycle, summary, `S-122`), `Panels`, and `PunchingZones` (`b0`, `Vu/φVc`, DCR).
    3. **3D Grids & Level Elevations** ([`DatumRibbonLayer`](src/views/spatial_workspace/types.rs), `Layer 2` → `Layer 4`): `Root` (`3D Datum`, `+ Grid X`, `+ Grid Y`, `+ Story`, active level stepper), `Grids` -> `GridDetail(id)` (`-0.5m` / `+0.5m` / `Delete`), and `Levels` -> `LevelDetail(id)` (`Set Active` / cascading `±0.25m`, `±0.5m` elevation handles).
    4. **RC Shear Wall & SBE Studio** ([`ShearWallRibbonLayer`](src/views/spatial_workspace/types.rs)): `Root` (`SBE 3D`, `.ifcx`, `S-108`, `fc 30/35/45`, `X-D22/25/29`), `GeometrySliders` (`Web tw`, `Drift %`, `CB ln`), `PierAndSbe` (pure-vector SBE schematic & flexure/shear readout), and `CouplingAndAudit` (X-Cage schematic & ACI 318/SNI 2847 scorecard).
    5. **Deep Foundation & Winkler Studio** ([`FoundationRibbonLayer`](src/views/spatial_workspace/types.rs)): `Root` (`Run Piles`, `3D Piles`, `.ifcx`, `S-113`, soil strata & `2x2`/`3x3`/`4x4` grids), `SizingAndLoads`, `PileGroup` (Converse-Labarre & concrete take-off), and `WinklerAndPunching` (6-DOF Winkler springs, Wolf/Veletsos-Meek SSI & ACI 318 punching shear).
  - Updated `render_active_focus_ribbon_deck` priority dispatch so explicitly opened studio decks take precedence over an active 3D element selection, and added [`test_v0954_core_structural_studio_ribbon_decks_parity`](src/views/spatial_workspace/tests.rs) verifying parent chains, `<= 235px` desktop height, and zero-overflow responsiveness across `1280px`, `768px`, and `390px`.

### Update 3/10 (`v0.9.5.3` -> `v0.9.6`) — Hide Duplicate Main-Surface EigenThink Download Progress Bar

- **Cleaner Dynamic Island Surface (`src/views/spatial_workspace/island_ui.rs`)**:
  - Removed the compact `Downloading EigenThink (Qwen 3.5 4B)...` progress bar from the main Dynamic Island Layer 0/1 view (`!command_bar_expanded`), keeping the full download & WebLLM status card exclusively inside the **`EigenThink Spatial Agent`** menu drawer.

### Update 2/10 (`v0.9.5.2` -> `v0.9.6`) — Pixel-Identical Multi-Layer Dynamic Island Ribbon Decks for Project Browser, Properties, View Modes, Vault & Core Overlays

- **Unified Fixed-Height Multi-Layer Ribbon Architecture (`src/views/spatial_workspace/{types.rs, mod.rs, ribbon_ui.rs, ribbon_decks.rs, island_ui.rs}`, `src/app.rs`)**:
  - Replaced vertical scroll drawer forms for **Project Browser** (`Layer 2` → `Layer 5`, 18 layers across Levels/Views, BIM Element Categories, City & CAD, Dossier Sheets, Visibility/Graphics BIM/Overlays/CAD Layers, USD-style IFCX Stack/Variants/Sweep/IFCXQL, and Vault), **Live Properties & Smart Element Inspector** (`Layer 2` → `Layer 4` for Project, Earth Site, 2D CAD Sketch, and 3D Column/Beam/Wall/Slab/Footing), **View Modes**, **Engineering Vault** (`Layer 2` → `Layer 4`), **Attach `@Context`**, **Conversation History**, **Gemini API Key** (`Layer 2` → `Layer 3`), plus embedded **Vault Setup**, **Import Workspace**, and **Shortcuts & Quick-Jump** (`Layer 2` → `Layer 3`) with pixel-identical `106.0px` horizontal-slide Ribbon Decks.
  - Added shared Row A breadcrumb header [`SpatialWorkspaceState::render_ribbon_deck_row_a_header`](src/views/spatial_workspace/ribbon_ui.rs) (`[< Back] | <Icon> <Breadcrumb> ... [× Done] [⚙] [↓]`) and aligned `render_smart_layer2_header` so every remaining specialized Studio Drawer inherits the exact same Dynamic Island header chrome.

### Update 1/10 (`v0.9.5.1` -> `v0.9.6`) — Pixel-Identical Multi-Layer Ribbon Settings Deck (`Layer 2` → `Layer 5`)

- **Hierarchical Horizontal-Slide Settings Ribbon Deck (`src/views/settings.rs`, `src/views/spatial_workspace/{mod.rs, island_ui.rs, ribbon_ui.rs}`, `src/app.rs`)**:
  - Replaced the vertical scrollable Settings form inside Spatial Mode's Dynamic Island with [`SettingsRibbonLayer`](src/views/settings.rs) (`Layer 2` → `Layer 5`) and [`SettingsView::render_dynamic_island_ribbon_deck`](src/views/settings.rs) rendering pixel-identically to Layer 1 Main Ribbon and Layer 2 `Terraform Brush`:
    - **Shared Row A Header**: `[< Back] | <Icon> <Breadcrumb> ... [× Done] [⚙] [↓]` with automatic multi-level `Back` / `Esc` stack unwinding (`Layer 5 -> Layer 4 -> Layer 3 -> Layer 2 -> Exit`).
    - **Shared Row B Horizontal-Slide Ribbon Tray (`106px` max height)**: Uses `render_ribbon_tray_frame`, `ribbon_group`, and `ribbon_tool_tile` across `Root` (Layer 2), `Appearance`, `UnitsAndStandards`, `CanvasAndGrid`, `Solver`, `Vault` (Layer 3) -> `VaultCreate` (Layer 4), `Archive`, and `AboutCategories` (Layer 3) -> `AboutCategoryItems` (Layer 4) -> `AboutFeatureDetail` (Layer 5 with Prev/Next stepping).
  - Added `SpatialWorkspaceState::embedded_uses_ribbon_deck` so `render_dynamic_island_with_host` hosts multi-layer ribbon Settings directly inside the single morphing `antigravity_glass_frame` without nested drawer trays or expanded modal chrome.

## [v0.9.5] - 2026-12-13

### Update 10/10 (`v0.9.5` Milestone Release) — Version Bump, Full Native & `wasm32` Verification & Cloudflare Workers Production Deployment

- **Release Bump (`v0.9.4` -> `v0.9.5`) (`Cargo.toml`, `index.html`, `sw.js`, `src/views/settings.rs`, `src/core/vector_dossier.rs`, `README.md`, `docs/IFCX Earth.md`)**:
  - Bumped crate version to `0.9.5`, PWA service worker cache (`eigengraph-pwa-v0.9.5-cf1`), boot splash telemetry pill (`v0.9.5`), feature billboard (`37 deterministic solvers`, `S-100 to S-122`), pure-vector SVG title-block banners (`S-000`, `S-120`), `Settings -> About EigenGraph` (`v0.9.5 Release`), `README.md`, and `docs/IFCX Earth.md` (`Phase 95`).
- **Full Milestone Verification & Deployment Cleanup**:
  - Verified full native test suite (`cargo test --lib`), `wasm32-unknown-unknown` debug check (`cargo check --bin eigengraph --target wasm32-unknown-unknown`), and optimized WebAssembly release bundle (`cargo build --bin eigengraph --target wasm32-unknown-unknown --release`), then pushed `main` to deploy Cloudflare Workers (`eigengraph.net` / `www.eigengraph.net`).

### Update 9/10 (`v0.9.4.9` -> `v0.9.5`) — Unified Multi-Sheet Dossier Binder (`S-000` + Active Sheets) & `README.md` Sync

- **Unified Multi-Sheet Engineering Dossier Binder (`src/core/vector_dossier.rs`, `src/core/mod.rs`, `src/app.rs`, `src/views/spatial_workspace/{types.rs, ribbon_ui.rs, commands.rs}`)**:
  - Added [`DossierBinderSheet`](src/core/vector_dossier.rs), [`UnifiedDossierBinderExport`](src/core/vector_dossier.rs), and [`build_unified_dossier_binder_html`](src/core/vector_dossier.rs) combining `S-000` Master Index, `S-100` General Calculation, active specialized annexes (`S-116`, `S-117`, `S-118`, `S-119` when evaluated), `S-120` Rebar BBS, `S-121` Force Diagrams, and `S-122` Drift & Slab Punching Audit into a single offline, print-ready (`@page { size: A3 landscape; margin: 0; }`, `0` raster pixels, cryptographic master SHA-256 seal) HTML5/SVG engineering binder.
  - Added `SpatialHudActions::export_unified_dossier_binder`, `/binder` (`| /dossier-binder | /export-binder`) slash command, Deliverables Ribbon `"Binder"` tile, and live `app.rs` export handler saving `{project}_unified_dossier_binder.html`.
- **Platform Documentation Sync (`README.md`)**:
  - Updated [`README.md`](README.md) from `v0.8.8` to `v0.9.4` covering `EigenThink (Qwen 3.5 4B)` (`37` deterministic Rust tools, optional read-only Cloudflare R2 weights, 100% local client-side user data), Pure WebGPU architectural rendering, SNI 1726 drift & SNI 2847 slab punching audits, 3D force diagrams & direct manipulation, `23` sealed sheets (`S-100`–`S-122`), and the Unified Multi-Sheet Dossier Binder.

### Update 8/10 (`v0.9.4.8` -> `v0.9.5`) — EigenThink `Qwen 3.5 4B` 37-Tool Parity & Bilingual ML / Cloudflare R2 Pipeline Sync

- **Deterministic Engineering Tool Registry Expansion (`34` → `37` Tools) (`src/core/agent_tools.rs`, `src/views/spatial_workspace/commands.rs`)**:
  - Added [`ToolDriftSlabCommand`](src/core/agent_tools.rs), [`ToolLoadsGridsCommand`](src/core/agent_tools.rs), and [`ToolCameraSunCommand`](src/core/agent_tools.rs) plus registered tools #35–#37:
    - `query_story_drift_irregularity`: Evaluates SNI 1726 / ASCE 7 3D story drift, torsional irregularity (`1a`/`1b` + `Ax`), soft-story stiffness, and P-Delta (`θ`) plus optional SNI 2847 / ACI 318 slab deflection, crack width, and two-way punching-shear `b0` contours, toggling 3D WebGPU overlays and queuing Sheet `S-122`.
    - `manage_loads_and_grids`: Executes custom structural loads (`add_point_load`/`add_line_load`/`add_area_load`/`clear_loads`), parametric grids (`add_grid_x`/`add_grid_y`/`move_grid`/`delete_grid`), `shift_level`, `rotate_elements`/`mirror_elements`/`split_beam`/`join_beams`/`add_brace`, and 3D BCF Review Pins (`add_review_pin`/`resolve_review_pin`/`export_review_pins_ifcx`).
    - `control_camera_and_sun`: Controls solar presets/azimuth/altitude/hour, `06:00–18:30` sun-path timelapse, PBR glazing reflectivity, sky dome intensity, WGSL architectural edge/crease outlines, saved camera presets (`save`/`load`/`list`/`delete`), and smooth camera flythrough tours.
  - Wired live viewport/canvas execution in `SpatialWorkspaceState::apply_agent_tool_outcome` and added schema examples to `build_webllm_geobim_system_prompt`.
- **`ml/eigenthink/` Training, Evaluation & Cloudflare R2 Notebook Sync (`ml/eigenthink/`)**:
  - Updated [`ml/eigenthink/generate_dataset.py`](ml/eigenthink/generate_dataset.py) and [`ml/eigenthink/eval_eigenthink.py`](ml/eigenthink/eval_eigenthink.py) to cover all **37 deterministic tools** with bilingual (English + Indonesian) multi-turn SFT scenarios and strict `<tool_call>` validation.
  - Updated [`ml/eigenthink/train_eigenthink_9b_qlora.py`](ml/eigenthink/train_eigenthink_9b_qlora.py), [`ml/eigenthink/EigenThink_9B_Colab_QLoRA_MLC.ipynb`](ml/eigenthink/EigenThink_9B_Colab_QLoRA_MLC.ipynb), and [`ml/eigenthink/README.md`](ml/eigenthink/README.md) to default to **`Qwen/Qwen3.5-4B`** and **Cloudflare R2** static shard hosting (`https://models.eigengraph.net/eigenthink-4b/`).

### Update 7/10 (`v0.9.4.7` -> `v0.9.5`) — Pure-Vector Archival Sheet `S-122` (Drift & Slab Audit), 3D Review Pins (BCF/IFCX) & EigenThink `Qwen 3.5 4B` + Cloudflare R2 Hosting

- **Pure-Vector Archival Sheet `S-122` & Master Register `S-000` (`S-100`–`S-122`) (`src/core/vector_dossier.rs`, `src/core/mod.rs`)**:
  - Added [`build_drift_and_slab_audit_dossier_svg`](src/core/vector_dossier.rs) rendering A3 landscape Archival Sheet `S-122` (SNI 1726 / ASCE 7 inter-story drift bar chart + `ηT/Ax` + soft-story + `P-Δ θ` table alongside SNI 2847 slab `L/240`/`L/360` deflection, crack width $w_k$, and critical two-way punching-shear `b0` audit table) sealed with cryptographic SHA-256 (`0` raster pixels).
  - Registered `S-122` in `evaluate_master_dossier_entries` and updated Master Index `S-000` to register all 23 deliverables (`S-100`–`S-122`).
- **3D Review Pins (BCF) & Non-Destructive IFCX Layer (`src/core/ifcx.rs`, `src/views/universal_canvas/mod.rs`, `src/views/spatial_workspace/{types.rs, ribbon_ui.rs, commands.rs}`, `src/app.rs`)**:
  - Added `ns::EG_REVIEW_PINS_BCF` (`eigengraph::annotation::review_pins_bcf`), [`IfcxReviewPinStatus`](src/core/ifcx.rs), [`IfcxReviewPinSeverity`](src/core/ifcx.rs), [`IfcxReviewPinBcf`](src/core/ifcx.rs), [`IfcxReviewPinsOverlay`](src/core/ifcx.rs), `IfcxStage::compose_with_review_pins_overlay`, and `IfcxDocument::extract_review_pins_overlay`.
  - Added ENU-projected 3D BCF review pin stems and status badges (`paint_review_pins_3d_overlay`), Modeling/Deliverables Ribbon tiles (`"Drift S-122"`, `"Pin BCF"`), `/s122`, and `/pin [add|critical|list|resolve|clear|ifcx]`.
- **EigenThink `Qwen 3.5 4B` + Cloudflare R2 Static Asset Hosting (`src/core/web_bridge.rs`, `index.html`, `src/views/spatial_workspace/{mod.rs, island_ui.rs, types.rs, commands.rs}`, `ml/eigenthink/`)**:
  - Upgraded the default built-in local WebGPU reasoning engine from `Qwen 3.5 9B` (`~6.0 GB VRAM`) to **`Qwen 3.5 4B`** (`Qwen3.5-4B-q4f16_1-MLC` / `Qwen3.5-4B-q4f32_1-MLC`, `~3.8 GB VRAM`) for faster browser cold-start and broader GPU compatibility.
  - Switched default fine-tuned model shard hosting from HuggingFace Hub to static Cloudflare R2 (`EIGENTHINK_R2_BUCKET_NAME = "eigengraph-models"`, `https://models.eigengraph.net/eigenthink-4b/`), keeping 100% of user BIM/IFCX project data strictly local on-device, and added [`ml/eigenthink/build_mlc_webgpu_4b.sh`](ml/eigenthink/build_mlc_webgpu_4b.sh).

### Update 6/10 (`v0.9.4.6` -> `v0.9.5`) — WebGPU Crisp Architectural Polish (Edge Crease Outlines, Sun-Path Timelapse & Camera Flythrough Tour)

- **WGSL Screen-Space Architectural Edge/Crease Outlines (`src/views/webgpu_earth/mod.rs`, `src/core/gis/earth_globe.rs`)**:
  - Added `edge_outline_strength` (`0.0..=1.0`, default `0.42`) to `GlobeCamera` and `RtcCameraUniforms` packed cleanly into `golden_pad[3]`.
  - Evaluated uniform-control-flow `dpdx`/`dpdy` normal crease derivatives at the entry of `EARTH_WGSL::fs_main` (before `discard;`) and composited subtle crisp architectural ink outlines along building facades, BIM structural frames, glazing, and rebar edges.
- **Real-Time 06:00–18:30 Sun-Path Timelapse & Smooth Camera Flythrough Tour (`src/core/gis/earth_globe.rs`, `src/views/universal_canvas/{mod.rs, interaction.rs}`)**:
  - Added `GlobeCamera::set_sun_timelapse` and `step_sun_timelapse` driving live 2048px PCF hardware shadows across daylight hours.
  - Added `UniversalCanvasState::{start_camera_tour, stop_camera_tour, tick_camera_tour}` smoothly interpolating saved viewpoint presets (`lat`, shortest-arc `lon`, `zoom`, `tilt`, `heading`, optics, and solar time), auto-seeding 3 orbit presets if fewer than 2 exist, and cancelling automatically on manual orbit drag.
- **Layer-2 `View Modes` Controls & Slash Commands (`src/views/spatial_workspace/{ribbon_ui.rs, types.rs, commands.rs}`)**:
  - Added `Edges` slider & `Timelapse` toggle pill in `Sun & Glaze`, `"Tour"` play/pause tile in `Saved Views`, and `/outlines`, `/timelapse`, and `/tour` slash commands.

### Update 5/10 (`v0.9.4.5` -> `v0.9.5`) — 3D Slab Deflection, Crack-Width & Punching-Shear Perimeter Contours (SNI 2847 / ACI 318)

- **Core Slab Serviceability & Punching-Shear Engine (`src/core/slab_audit.rs`, `src/core/mod.rs`)**:
  - Added [`SlabContourMetric`](src/core/slab_audit.rs) (`Deflection`, `CrackWidth`, `PunchingShear`), [`SlabComplianceStatus`](src/core/slab_audit.rs) (`Pass` / `Warning` / `Fail`), [`SlabAuditConfig`](src/core/slab_audit.rs), [`SlabContourCell`](src/core/slab_audit.rs), [`PunchingShearZone`](src/core/slab_audit.rs), [`SlabPanelSummary`](src/core/slab_audit.rs), [`SlabAuditReport`](src/core/slab_audit.rs), and [`evaluate_slab_audit`](src/core/slab_audit.rs) computing Branson's $I_e$ service deflection (`L/240` & `L/360`), Gergely–Lutz flexural crack widths ($w_k$), and SNI 2847 §22.6.5.2 / ACI 318 critical `b0` (`d/2`) two-way punching-shear DCR across floor slabs and foundation footings.
- **Pure WebGPU 3D Slab Contours & Critical `b0` Rings (`material_kind = 46.0`) (`src/views/webgpu_earth/{mesh_builders.rs, mod.rs}`, `src/views/universal_canvas/mod.rs`)**:
  - Added [`SlabAuditGpuInput`](src/views/webgpu_earth/mesh_builders.rs), [`build_rtc_slab_audit_mesh`](src/views/webgpu_earth/mesh_builders.rs), `EARTH_WGSL` `kind >= 45.5`, and `slab_audit` GPU slot rendering interior slab contour grids and raised `b0` punching perimeters, plus O(1)-cached `ensure_slab_audit_report` and `paint_slab_audit_badges_overlay` screen-space DCR/deflection flags.
- **Dynamic Island Slab Audit Drawer, Ribbon Tile & `/slab-audit` Command (`src/views/spatial_workspace/{mod.rs, island_ui.rs, drawers.rs, ribbon_ui.rs, types.rs, commands.rs}`)**:
  - Added `render_slab_audit_drawer` with metric selector, `L/240`/`L/360` limit toggles, concrete strength `f'c` presets, and horizontally scrollable panel & punching-shear audit tables, plus `"Slab"` Modeling Ribbon tile and `/slab-audit [on|off|deflection|crack|punching|l240|l360|fc <mpa>]`.

### Update 4/10 (`v0.9.4.4` -> `v0.9.5`) — Advanced 3D BIM Manipulation (Rotate/Mirror Gizmo, Split/Join Beam & Diagonal Bracing) + Cloudflare-Palette Loading Splash

- **Parametric 3D Manipulation & Bracing `BimCommand`s (`src/core/bim.rs`)**:
  - Added undoable `RotateElementsBatch` (updating column orientation angles and rotating element endpoints/polygons about selection centroid or custom pivot), `MirrorElementsBatch` (reflecting elements across X, Y, or arbitrary structural grid axes with optional mirror-copy and slab winding reversal), `SplitBeamRun` (0.1–0.9 ratio interpolation), `JoinBeamRuns` (collinear same-level merge within 150 mm tolerance), and `AddDiagonalBrace` (single diagonal or crossing `RunCategory::StructuralBrace` X-bracing automatically coupled into the 6-DOF FEM solver).
  - Added shared `BimProject::selection_centroid_mm` and `BimProject::default_bracing_bay` helpers.
- **Pure WebGPU 3D Rotate Ring Gizmo (`GizmoAxis::RotZ`) (`src/views/webgpu_earth/mesh_builders.rs`, `src/views/universal_canvas/{mod.rs, interaction.rs}`)**:
  - Added `GizmoAxis::RotZ` and a 24-segment horizontal Cloudflare Amber/Orange 3D rotation ring with cardinal ticks inside `build_rtc_direct_manip_mesh` (`material_kind = 37.0`).
  - Extended `hit_test_3d_gizmo_axis`, `compute_gizmo_rotate_angle_deg` (`15°` snap, `5°` with Shift), HUD delta telemetry, and `commit_gizmo_drag_to_bim_commands`.
- **Smart Inspector Controls, Modeling Ribbon Tiles & Slash Commands (`src/views/spatial_workspace/{smart_popup.rs, ribbon_ui.rs, types.rs, commands.rs}`)**:
  - Added `Rot -15°`, `Rot +15°`, `Rot 90°`, `Mirror X`, `Mirror Y`, `Split 50%`, and `+X-Brace` controls to Smart Inspector, `"X-Brace"` & `"Split"` tiles to the Modeling Ribbon, and `/rotate`, `/mirror`, `/split`, `/brace` slash commands.
- **Cloudflare-Palette Initial Loading Splash (`index.html`)**:
  - Restyled `#loading_overlay`, CSS tokens, hero pills, boot dock stepper, progress bar, feature billboards, structural skyline parallax, highway, and galloping wireframe horse renderer using the `#F48120` (Orange), `#FAAD3F` (Amber), and `#404041` (Charcoal Slate) palette.

### Update 3/10 (`v0.9.4.3` -> `v0.9.5`) — Interactive 3D Structural Grid Bubbles, Parametric Level Elevation Handles & Unified Dynamic Island Settings UI

- **Parametric Grid & Level Elevation `BimCommand`s (`src/core/bim.rs`)**:
  - Added undoable `AddGridLine`, `MoveGridLine` (synchronizing aligned columns, footings, beams, and walls), `DeleteGridLine`, and `ShiftLevelStoryHeight` (with optional upper-story cascade and automatic elevation suffix updates), plus `BimProject::grids` hashing in `content_revision_hash()`.
- **Pure WebGPU 3D Structural Grid Lines & Level Datum Frames (`material_kind = 45.0`) (`src/views/webgpu_earth/{mesh_builders.rs, mod.rs}`, `src/views/universal_canvas/mod.rs`)**:
  - Added [`GridDatumGpuInput`](src/views/webgpu_earth/mesh_builders.rs), [`build_rtc_grid_datum_mesh`](src/views/webgpu_earth/mesh_builders.rs), `EARTH_WGSL` `kind >= 44.5`, and `grid_datum` GPU slot rendering ground-plane/active-level grid axes and active-story highlighted datum frames.
  - Added `paint_3d_grid_and_level_bubbles_overlay` on `UniversalCanvasState` rendering 3D screen-space circular grid bubbles (`1, 2, ...`, `A, B, ...`) and level elevation flags (`L0 +0.00m`, ...).
- **Dynamic Island `"Grid & Levels"` Drawer, Ribbon Tile & `/datum` / `/level` (`src/views/spatial_workspace/{mod.rs, island_ui.rs, drawers.rs, ribbon_ui.rs, types.rs, commands.rs}`)**:
  - Added `render_datum_grid_levels_drawer` for interactive grid addition/shifting/deletion and parametric level story-height shifting inside the Layer-2 frosted tray, plus the `"Grids/Lvls"` ribbon tile and `/datum` & `/level` slash commands.
- **Unified Dynamic Island Liquid Glass Settings UI (`src/views/settings.rs`, `src/app.rs`, `src/views/spatial_workspace/island_ui.rs`)**:
  - Restyled `SettingsView` (`Workspace` and `About EigenGraph`) to use the exact `glass_subpill_frame`, `glass_chip_style`, segmented glass subtab bar, compact typography, and dynamic tool count (`34 AI Tools`) of the main Dynamic Island, added `show_with_scroll(..., false)` inside `SpatialIslandHost` to eliminate nested double scrollbars, and aligned Classic modal chrome with `glass_capsule_frame`.

### Update 2/10 (`v0.9.4.2` -> `v0.9.5`) — 3D Story Drift, Torsional Irregularity, Soft-Story & P-Delta Audit (SNI 1726 / ASCE 7)

- **Core Story Drift, Irregularity & P-Delta Engine (`src/core/story_drift.rs`, `src/core/mod.rs`)**:
  - Added [`DriftRiskCategory`](src/core/story_drift.rs) (`CatI_II` `2.0% h`, `CatIII` `1.5% h`, `CatIV` `1.0% h` with $I_e$), [`TorsionalIrregularityStatus`](src/core/story_drift.rs) (`Regular`, `Torsional1a` $\eta_T > 1.20$, `ExtremeTorsional1b` $\eta_T > 1.40$ + amplification factor $A_x$), [`SoftStoryStatus`](src/core/story_drift.rs) (`Regular`, `SoftStory1a`, `ExtremeSoftStory1b`), [`PDeltaStatus`](src/core/story_drift.rs) ($\theta$ vs $\theta_{\max}$), and [`evaluate_story_drift_and_irregularity`](src/core/story_drift.rs).
- **Pure WebGPU 3D Story Compliance Bands & Screen-Space Badges (`src/views/webgpu_earth/{mesh_builders.rs, mod.rs}`, `src/views/universal_canvas/mod.rs`)**:
  - Added [`StoryDriftGpuInput`](src/views/webgpu_earth/mesh_builders.rs) and [`build_rtc_story_drift_mesh`](src/views/webgpu_earth/mesh_builders.rs) (`material_kind = 44.0`, WGSL `kind >= 43.5`) emitting color-coded story perimeter compliance bands (`Pass` / `Warning` / `Fail`), outward sway direction shafts, and corner torsional irregularity beacons.
  - Added `ensure_story_drift_report` O(1) caching and `paint_story_drift_badges_overlay` on `UniversalCanvasState` rendering per-story `Δ/h%`, `ηT`, `θ`, and compliance pill badges.
- **Dynamic Island Story Drift Drawer, Ribbon Tile & `/drift` Command (`src/views/spatial_workspace/{mod.rs, drawers.rs, island_ui.rs, ribbon_ui.rs, types.rs, commands.rs}`)**:
  - Added `render_story_drift_drawer` inside the Layer-2 frosted Dynamic Island tray with Risk Category selector, $C_d$ amplification toggle, pure-vector horizontal drift profile bar chart, and horizontally scrollable per-story telemetry grid.
  - Added `"Drift"` tile in the Modeling `Force Diagrams` ribbon group and dedicated `/drift [on|off|overlay|cat2|cat3|cat4|cd <val>]` slash command.

### Update 1/10 (`v0.9.4.1` -> `v0.9.5`) — Interactive 3D Force Station Inspector, 3D Structural Load Arrows Overlay & Custom Load Authoring

- **Core Solver Station Evaluation & Applied Load Vectors (`src/core/solver.rs`, `src/core/mod.rs`)**:
  - Added [`MemberForceStation`](src/core/solver.rs) and `MemberForceDiagram::{length_m, evaluate_station, sample_stations, governing_moment_station}` evaluating axial force ($N$), linear shear ($V$), and quadratic Lagrange bending moment ($M$) plus analytical extrema along any member (`0.0 <= x/L <= 1.0`).
  - Added [`AppliedLoadKind`](src/core/solver.rs), [`AppliedLoadArrow`](src/core/solver.rs), and `StructuralForceDiagramSnapshot::applied_loads` aggregating gravity and lateral nodal load vectors across individual LRFD combinations and governing `EnvelopeMax`.
- **Custom Structural Load Authoring & 6-DOF FEM Coupling (`src/core/bim.rs`, `src/core/massing_agent.rs`, `src/core/mod.rs`)**:
  - Added [`BimCustomLoadKind`](src/core/bim.rs) (`PointNodal`, `LineDistributed`, `AreaFloor`), [`BimCustomLoad`](src/core/bim.rs), `BimProject::custom_loads`, and undoable `BimCommand::{AddCustomLoad, RemoveCustomLoad, ClearCustomLoads}` mixed into `content_revision_hash()`.
  - Implemented `BimProject::apply_custom_loads_to_model` coupled into both `to_structural_model_with_map` and `to_structural_model_with_site_loads_and_ssi`.
- **Pure WebGPU 3D Structural Load Arrows (`material_kind = 43.0`) & Interactive Station Callouts (`src/views/webgpu_earth/{mesh_builders.rs, mod.rs}`, `src/views/universal_canvas/{mod.rs, interaction.rs}`)**:
  - Added [`LoadArrowsGpuInput`](src/views/webgpu_earth/mesh_builders.rs) and [`build_rtc_load_arrows_mesh`](src/views/webgpu_earth/mesh_builders.rs) emitting 3D WebGPU force arrows for gravity/lateral nodal loads, custom point loads, 5-arrow line UDL rails, and 3×3 floor area load pads (`EARTH_WGSL` `kind >= 42.5`).
  - Added `pick_force_station_at_screen` (`22 px` member-axis hover/click station probing) and `paint_force_station_callout_overlay` displaying live `M / V / N` station callout badges and custom load tags.
- **Smart Inspector Force Station Card, Ribbon Toggle & Slash Commands (`src/views/spatial_workspace/{smart_popup.rs, ribbon_ui.rs, types.rs, commands.rs}`)**:
  - Added `render_member_force_station_inspector_card` inside Smart Inspector (`Calculations` and active-diagram `Properties`) featuring an interactive scrubbable pure-vector `BMD`/`SFD`/`AFD` chart, `x/L` slider (`0%`/`50%`/`Peak`/`100%`), and element-scoped quick load buttons (`+15 kN/m UDL`, `-100 kN Point`, `Clear Loads`).
  - Added the `"Loads"` tile in the Modeling `Force Diagrams` ribbon group alongside `/loads [on|off|list|clear|add point|add line|add area]` and `/station [0..100|start|mid|end|peak]` slash commands.

---

## [0.9.4] — 2026-12-08 (10/10 Milestone Release)

### Update 10/10 (`v0.9.4` Milestone Release) — Full Native/WASM Verification, Version Alignment & Cloudflare Workers Production Deployment

- **Milestone Version Bump (`v0.9.3 -> v0.9.4`) Across App & PWA Assets**:
  - Updated [`Cargo.toml`](Cargo.toml), [`index.html`](index.html) boot splash (`v0.9.4`, `34 deterministic solvers`, `SHEET S-121` `S-100 to S-121`), [`sw.js`](sw.js) service worker cache (`eigengraph-pwa-v0.9.4-cf1`), [`vector_dossier.rs`](src/core/vector_dossier.rs) archival headers, [`settings.rs`](src/views/settings.rs) `Settings -> About EigenGraph` (`v0.9.4 Release`), and [`docs/IFCX Earth.md`](docs/IFCX%20Earth.md).
- **Full Native + `wasm32-unknown-unknown` Release Verification**:
  - Verified the complete native unit test suite (`cargo test --lib`), WebAssembly binary check (`cargo check --bin eigengraph --target wasm32-unknown-unknown`), and optimized WASM release build (`cargo build --bin eigengraph --target wasm32-unknown-unknown --release`) prior to pushing to `origin main` for Cloudflare Workers deployment (`eigengraph.net` / `www.eigengraph.net`).

### Update 9/10 (`v0.9.3.9` -> `v0.9.4`) — WebGPU PBR Glazing Reflections, Real-Time Sun-Angle & Sky Dome Control + Saved Camera Presets Sync

- **Real-Time Solar Azimuth/Altitude & Sky Dome State (`src/core/gis/earth_globe.rs`, `src/views/webgpu_earth/mod.rs`)**:
  - Extended [`GlobeCamera`](src/core/gis/earth_globe.rs) with backwards-compatible `sun_manual_override`, `sun_azimuth_deg`, `sun_altitude_deg`, `glazing_reflectivity`, and `sky_dome_intensity` controls (`set_sun_angles`, `reset_sun_auto`, `local_sun_dir_enu`, `set_glazing_and_sky`).
  - Packed PBR glazing reflectivity and sky dome intensity into `RtcCameraUniforms` (`golden_pad[1..=2]`), upgraded `EARTH_WGSL` curtain-wall & facade window reflections (`eval_sky_ibl` solar aureole/disc, wispy cloud scatter, horizon band reflection, and low-E Fresnel edge tint), and added a dynamic vertical gradient sky dome backdrop via [`compute_sky_dome_zenith_horizon_colors`](src/views/webgpu_earth/mod.rs).
- **Saved Camera Presets Sync, Frosted Ribbon Sliders & Slash Commands (`src/views/{universal_canvas,spatial_workspace}/`)**:
  - Added [`SavedCameraPreset`](src/views/universal_canvas/types.rs) with `capture_camera_preset`, `recall_camera_preset`, and `delete_camera_preset` synchronizing Earth 3D camera, `BuildView` yaw/pitch, sun-angle overrides, PBR glazing/sky settings, and `SectionBoxConfig`.
  - Exposed live `Az` / `Alt` / `Glaze` / `Sky` sliders and `Saved Views` tiles in [`render_view_modes_layer2_deck`](src/views/spatial_workspace/ribbon_ui.rs), `+ Save View` pills in the Project Browser drawer, and `/sun`, `/glaze`, and `/cam` slash commands in [`commands.rs`](src/views/spatial_workspace/commands.rs).

### Update 8/10 (`v0.9.3.8` -> `v0.9.4`) — `EigenThink 9B` 34-Tool Parity (`query_force_diagrams` & `manage_3d_measurements`) & `ml/eigenthink/` Sync

- **Expanded Headless Engineering Tool Registry (`32 -> 34` Tools in `src/core/{agent_tools.rs, mod.rs}`)**:
  - Added [`ToolForceDiagramCommand`](src/core/agent_tools.rs) and `query_force_diagrams` solving deterministic `BMD` / `SFD` / `AFD` & support reactions for SNI 1727 / ASCE 7 combinations with optional 3D WebGPU overlay activation and Archival Sheet `S-121` SVG export.
  - Added [`ToolMeasurementCommand`](src/core/agent_tools.rs) and `manage_3d_measurements` supporting agentic `pin_distance`, `pin_clear_height`, `pin_polygon_area`, `activate` / `deactivate`, visibility toggling, clearing, and native IFCX (`eigengraph::annotation::measurements_3d`) export.
- **Dynamic Island Viewport Synchronization & Prompt Examples (`src/views/spatial_workspace/commands.rs`)**:
  - Wired `force_diagram_command` and `measurement_command` side-effects inside [`apply_agent_tool_outcome`](src/views/spatial_workspace/commands.rs) and updated `build_webllm_geobim_system_prompt` with usage examples.
- **ML Pipeline Sync (`ml/eigenthink/`)**:
  - Updated [`generate_dataset.py`](ml/eigenthink/generate_dataset.py), [`eval_eigenthink.py`](ml/eigenthink/eval_eigenthink.py), [`README.md`](ml/eigenthink/README.md), and [`EigenThink_9B_Colab_QLoRA_MLC.ipynb`](ml/eigenthink/EigenThink_9B_Colab_QLoRA_MLC.ipynb) to cover all 34 deterministic tools with bilingual EN/ID training templates and `<tool_call>` validation self-tests.

### Update 7/10 (`v0.9.3.7` -> `v0.9.4`) — Pure-Vector Archival Sheet `S-121` Structural Force Diagrams & Reactions Dossier + Native IFCX Measurement Layer

- **Archival A3 Sheet `S-121` & Master Register `S-100`–`S-121` (`src/core/vector_dossier.rs`, `src/core/mod.rs`)**:
  - Added [`build_force_diagrams_dossier_svg`](src/core/vector_dossier.rs) generating a 100% pure-vector `1600×1131` A3 dossier (`0` raster pixels, SHA-256 sealed) featuring governing member `BMD` (parabolic moment profile), `SFD`, and `AFD` diagrams alongside top-10 member force and top-8 nodal support reaction (`R = K·u - F`) schedules.
  - Expanded [`evaluate_master_dossier_entries`](src/core/vector_dossier.rs) and [`build_master_dossier_index_svg`](src/core/vector_dossier.rs) (`S-000`) from 21 sheets (`S-100`–`S-120`) to 22 sheets (`S-100`–`S-121`).
- **Native IFCX 3D Measurement Annotation Overlay (`src/core/ifcx.rs`, `src/views/universal_canvas/mod.rs`)**:
  - Added `ns::EG_MEASUREMENTS_3D` (`"eigengraph::annotation::measurements_3d"`), [`IfcxMeasurementAnnotation`](src/core/ifcx.rs), [`IfcxMeasurementOverlay`](src/core/ifcx.rs), [`IfcxStage::compose_with_measurements_3d_overlay`](src/core/ifcx.rs), and [`IfcxDocument::extract_measurements_3d_overlay`](src/core/ifcx.rs) emitting native `IfcAnnotation` nodes (`/earth/annotations/measurements_3d` + `pin_{id}` children).
  - Added `export_measurements_3d_ifcx_overlay` and `import_measurements_3d_ifcx_overlay` on `UniversalCanvasState`.
- **Export Ribbon, Slash Commands & App Dispatch (`src/views/spatial_workspace/{types.rs, ribbon_ui.rs, commands.rs}`, `src/app.rs`)**:
  - Added `"Forces S-121"` and `"Measure .ifcx"` tiles in Export Ribbon, `/forces-s121` (`/s121`), `/measure-ifcx`, and `/measure export` slash commands, and wired file save handlers in `src/app.rs`.

### Update 6/10 (`v0.9.3.6` -> `v0.9.4`) — Interactive 3D Measurement & Annotation Overlays (Point-to-Point Distance, Clear-Height & Polygon Area in WebGPU + `/measure`)

- **3D Measurement Geometry & State Model (`src/views/universal_canvas/types.rs`)**:
  - Added [`SpatialMeasureMode`](src/views/universal_canvas/types.rs) (`Distance3D`, `ClearHeight`, `PolygonArea`), [`SpatialMeasurementAnnotation`](src/views/universal_canvas/types.rs) (true 3D Euclidean length, horizontal `ΔXY`, vertical `ΔZ`, slope angle, Newell 3D polygon area & closed perimeter), and [`SpatialMeasure3DState`](src/views/universal_canvas/types.rs) with polygon loop auto-closure, note tagging, undo, and millimeter-quantized `content_hash()`.
- **Unclipped Pure WebGPU 3D Measurement Rendering (`src/views/webgpu_earth/{mesh_builders.rs, mod.rs}`)**:
  - Added [`Measure3DOverlayGpuInput`](src/views/webgpu_earth/mesh_builders.rs) and [`build_rtc_measure_3d_mesh`](src/views/webgpu_earth/mesh_builders.rs) (`material_kind = 42.0`) emitting cyan `Distance3D` segments + `ΔXY`/`ΔZ` right-triangle projection guides, amber `ClearHeight` vertical plumb shafts with end cap bars, emerald `PolygonArea` perimeter tubes + double-sided translucent area fills, and warm-gold live rubber-band previews.
  - Added WGSL `kind >= 41.5` analytical shading and wired the hash-cached `measure_3d` GPU mesh slot rendered via `site_unclipped_bind_group`.
- **3D BIM Vertex Snapping, Screen-Space Callout Pills & `/measure` (`src/views/universal_canvas/{mod.rs, interaction.rs, cad_ops.rs}`, `src/views/spatial_workspace/{mod.rs, types.rs, ribbon_ui.rs, commands.rs}`)**:
  - Added `collect_bim_snap_points_enu_m`, `pick_3d_measure_point_enu` (`16 px` BIM column/beam/wall/slab/footing vertex snap + TIN ground fallback), `paint_3d_measurements_overlay`, Contextual Measure Deck mode tiles (`3D Dist`, `Clear H`, `Area 3D`, `Geodesic`, `BIM Snap`, `Pins`, `Finish Poly`, `Undo Pt`, `Clear All`), and `/measure [dist|height|area|geodesic|snap|show|hide|finish|undo|clear|off|note <text>|p2p <6 coords>]` commands.

### Update 5/10 (`v0.9.3.5` -> `v0.9.4`) — Layer-2 Frosted Chrome Parity for All Studio Drawers & Live `EigenThink` Tool Timeline Card

- **Unified Layer-2 Frosted Chrome Across All Studio Drawers (`src/views/spatial_workspace/{ribbon_ui.rs, island_ui.rs}`)**:
  - Added [`SpatialWorkspaceState::render_layer2_frosted_drawer_tray`](src/views/spatial_workspace/ribbon_ui.rs) wrapping `layer2_frosted_tray_frame` (`theme.ribbon_tray_fill()`, `10px` corner radius, `0.8px` subtle border, flush `cap_w - 17.6` inner span) and unified all remaining Dynamic Island Studio Drawers, embedded panels, Vault, Slash Palette, `@Context` picker, History/API Key popovers, Chat Drawer, and Autopilot Progress Card.
  - Extended `wide_t` responsive widening to cover all analysis, zoning, MEP, clash, LCA, foundation, urban utility, and city-to-BIM drawers while avoiding double borders on self-framed `Project Browser`, `Properties`, `View Modes`, and `Smart Inspector`.
- **Live `EigenThink` Tool Timeline Card (`src/views/spatial_workspace/{types.rs, mod.rs, commands.rs, island_ui.rs}`)**:
  - Added [`EigenThinkToolTimeline`](src/views/spatial_workspace/types.rs), [`EigenThinkToolStep`](src/views/spatial_workspace/types.rs), [`EigenThinkToolStepStatus`](src/views/spatial_workspace/types.rs), and [`EigenThinkTimelineRunStatus`](src/views/spatial_workspace/types.rs) tracking live multi-hop WebGPU tool calls, JSON self-repairs, sanitized argument previews, BIM mutation tags, and post-step model health.
  - Instrumented `execute_spatial_input`, `poll_webllm_replies`, `handle_webllm_reply`, `start_new_conversation`, and `/eigenthink timeline [show|hide|clear]` alongside [`render_eigenthink_tool_timeline_card`](src/views/spatial_workspace/island_ui.rs) (both full Chat Drawer mode and compact dock mode with `Stop`, `Undo Turn`, `Details/Collapse`, and live token stream preview).

### Update 4/10 (`v0.9.3.4` -> `v0.9.4`) — Interactive 3D Section-Box Face Handles (`±X / ±Y / ±Z`), Unclipped WebGPU Cage (`material_kind = 41.0`) & Architectural Cut-Section Hatch Fill

- **`SectionBoxFaceHandle` & Snapped Face Geometry (`src/views/universal_canvas/types.rs`)**:
  - Added [`SectionBoxFaceHandle`](src/views/universal_canvas/types.rs) (`MinX`, `MaxX`, `MinY`, `MaxY`, `MinZ`, `MaxZ`), `face_center_enu`, `apply_face_drag` (`0.25 m` snapping with `>= 0.75 m` minimum span clamping), and `reset_to_default_fit`.
- **Unclipped 3D Section-Box Cage & Architectural Cut-Section Hatch (`src/views/webgpu_earth/{mesh_builders.rs, mod.rs}`)**:
  - Added [`SectionBoxGizmoGpuInput`](src/views/webgpu_earth/mesh_builders.rs) and [`build_rtc_section_box_gizmo_mesh`](src/views/webgpu_earth/mesh_builders.rs) (`material_kind = 41.0`) emitting the 12-edge wireframe cage, 6 axis-colored grip cubes + outward arrow tips, and translucent cutting-plane highlight quads rendered via `site_unclipped_bind_group`.
  - Upgraded `EARTH_WGSL::fs_main` with `@builtin(front_facing) is_front`, `kind >= 40.5` gizmo shading, and 45° diagonal architectural cut-section hatch poche on clipped interior structural backfaces.
- **3D Face Handle Hit-Testing, Live Dragging, Ribbon `"Cage"` & `/section-box` (`src/views/universal_canvas/{mod.rs, interaction.rs}`, `src/views/spatial_workspace/{ribbon_ui.rs, types.rs, commands.rs}`)**:
  - Added `project_site_enu_m`, `hit_test_section_box_face`, `compute_section_box_face_drag_delta_m`, `paint_section_box_handles_overlay` (`±X/±Y/±Z` handle pills + live bound readout), `"Cage"` ribbon tile in `Section`, and `/section-box [on|off|fit|cage|reset|site|z <m>]` command aliases.

### Update 3/10 (`v0.9.3.3` -> `v0.9.4`) — Multi-Element 3D Selection (`Shift+Click` / Marquee Box-Select), Atomic Batch Move/Copy/Delete & Parametric Array

- **Atomic Batch & Parametric Array `BimCommand`s (`src/core/bim.rs`)**:
  - Added `MoveElementsBatch`, `CopyElementsOffset`, `ArrayElements` (linear, 2D grid, and multi-story `+3500 mm` replication with auto-level creation and 400-element safety cap), and `DeleteElementsBatch` executing inside 1-turn atomic Undo snapshots.
- **Multi-Selection WebGPU Halos, `Shift+Click`, Marquee Box-Select & Batch Gizmo (`src/views/webgpu_earth/{mesh_builders.rs, mod.rs}`, `src/views/universal_canvas/{mod.rs, interaction.rs}`)**:
  - Extended `DirectManipOverlayState` / `DirectManipGpuInput` and `build_rtc_direct_manip_mesh` to render amber-gold halos and synchronized drag-ghost previews across all multi-selected BIM elements.
  - Added `Shift+Click` additive/toggle picking, `Shift+Drag` & `"Box Sel"` marquee rectangle selection (`select_bim_elements_in_screen_rect`), category filtering (`select_bim_elements_by_filter`), multi-selection canvas badge count, and batch gizmo commit (`MoveElementsBatch`).
- **Dynamic Island Controls, SmartPopup Batch Actions & Slash Commands (`src/views/spatial_workspace/{smart_popup.rs, ribbon_ui.rs, mod.rs, types.rs, commands.rs}`)**:
  - Added `"Box Sel"` tile in Modeling Ribbon (`Esc` cancellation), batch status & `+Copy` / `Array 3x1` / `Copy Up` / `Del (N)` controls in `render_3d_gizmo_nudge_controls`, and `/select`, `/copy`, `/move`, `/array`, `/delete-selected` slash commands.

### Update 2/10 (`v0.9.3.2` -> `v0.9.4`) — Hardware WebGPU Depth Shadow Mapping (2048×2048 `Depth32Float` + 9-Tap PCF Soft Self-Shadows)

- **Dedicated `Depth32Float` Sun Shadow Pass & Texel-Snapped Orthographic Projection (`src/views/webgpu_earth/mod.rs`)**:
  - Added `SHADOW_MAP_SIZE = 2048`, `build_sun_shadow_ortho_mvp` (texel-snapped ENU light-space orthographic projection preventing shadow shimmer during camera orbit), `SHADOW_DEPTH_WGSL`, `ShadowPassUniforms`, and `eigengraph_earth_shadow_pass` rendering `site`, `rebar_cages`, and opaque `bim` casters prior to the main site pass.
  - Tightly frames active `BimProject` extents (`36.0..=140.0 m`) in `WebGpuEarthState::schedule_paint_pass` via `RtcCameraUniforms::with_hardware_shadows`.
- **9-Tap Uniform-Flow PCF Sampling & PBR Direct-Light Coupling (`src/views/webgpu_earth/mod.rs`)**:
  - Extended `EarthPassUniforms` and `uniform_bgl` with `light_vp`, `shadow_params`, `shadow_map` (`texture_depth_2d`), and `shadow_sampler` (`sampler_comparison`), plus uniform-control-flow-safe `sample_shadow_pcf` (3×3 9-tap PCF with slope-aware normal bias and frustum edge fade) hoisted ahead of section-box `discard`.
  - Attenuated direct solar irradiance & specular highlights across walls, concrete/steel, roofs, rebar cages, glazing, biome terrain, and site roads while keeping sky/ground IBL ambient intact and softening ground contact shadow AO (`kind >= 38.5`).
- **Dynamic Island `View Modes` Toggle & `/shadows` Command (`src/views/universal_canvas/mod.rs`, `src/views/spatial_workspace/{types.rs, ribbon_ui.rs, commands.rs}`)**:
  - Added `hardware_shadows_enabled` (default `true`), `"Shadows"` tile in Layer-2 `View Modes`, and `/shadows [on|off]` slash command with unit & `wgpu` validation tests.

### Update 1/10 (`v0.9.3.1` -> `v0.9.4`) — 3D WebGPU Structural Force Diagrams (`BMD` / `SFD` / `AFD` & Support Reactions) & SNI 1727 / ASCE 7 Load Combination Switcher

- **Core Solver Load Combinations, Internal Force Sampling & Support Reaction Equilibrium (`src/core/model.rs`, `src/core/solver.rs`, `src/core/mod.rs`)**:
  - Added [`LoadCombinationPreset`](src/core/model.rs) (`EnvelopeMax`, `Lc1_14D`, `Lc2_12D16L`, `Lc3_12D10W10L`, `Lc4_12D10E10L`, `Lc5_09D10W`, `Lc6_09D10E`) with gravity/lateral load scaling factors and CLI/slash-command parsing.
  - Added [`ForceDiagramKind`](src/core/solver.rs), [`MemberForceDiagram`](src/core/solver.rs), [`SupportReactionVector`](src/core/solver.rs), [`StructuralForceDiagramSnapshot`](src/core/solver.rs), and [`FemSolver::solve_force_diagrams_for_combination`](src/core/solver.rs) computing signed bending moment profiles (including multi-member horizontal beam midspan parabolic sag), signed shear, axial forces, and exact nodal support reactions (`R = K * u - F`) for individual combinations or governing `EnvelopeMax`.
- **3D Pure WebGPU Force Diagram Ribbons & Reaction Vectors (`src/views/webgpu_earth/mesh_builders.rs`, `src/views/webgpu_earth/mod.rs`)**:
  - Added [`ForceDiagramGpuInput`](src/views/webgpu_earth/mesh_builders.rs) and [`build_rtc_force_diagram_mesh`](src/views/webgpu_earth/mesh_builders.rs) emitting `material_kind = 40.0` double-sided translucent force ribbons with crisp outer boundary stems (sky-cyan positive / coral-orange negative) and 3D pyramid bearing/uplift/base-shear reaction arrows + support rings.
  - Added analytical `kind >= 39.5` shading in `EARTH_WGSL::fs_main` and wired the hash-cached `force_diagrams` GPU mesh slot in `WebGpuEarthResources` and `WebGpuEarthState::schedule_paint_pass`.
- **Dynamic Island Ribbon, Layer-2 View Modes & Slash Commands (`src/views/universal_canvas/mod.rs`, `src/views/spatial_workspace/{types.rs, ribbon_ui.rs, commands.rs}`)**:
  - Added `ensure_force_diagram_snapshot` O(1) caching on `UniversalCanvasState`, the `"Force Diagrams"` group (`BMD`, `SFD`, `AFD`, `React`, LRFD combo cycle, amplitude scale cycle) in Modeling Ribbon, a quick force-diagram toggle in Layer-2 `View Modes`, `SpatialLens` synchronization, and `/bmd`, `/sfd`, `/afd`, `/reactions`, `/combo` slash commands.

## [0.9.3] - 2026-12-06

### Update 10/10 (`v0.9.3` Milestone Release) — Full 420+ Unit Test Verification, WebAssembly Release Build & Cloudflare Workers Deployment

- **Milestone `v0.9.3` Release Bump & Provenance (`Cargo.toml`, `index.html`, `sw.js`, `src/core/vector_dossier.rs`, `src/views/settings.rs`, `docs/IFCX Earth.md`, `src/views/spatial_workspace/tests.rs`)**:
  - Bumped crate, WebGPU boot splash badge, PWA Service Worker cache (`eigengraph-pwa-v0.9.3-cf1`), pure-vector SVG dossier stamps (`S-000` / `S-120`), `Settings -> About EigenGraph` (`ENGINEERING_MATH_CATALOG`), and `docs/IFCX Earth.md` (`Phase 93`) to `0.9.3`.
  - Added `test_v0930_milestone_release_version_bump_and_capabilities` and verified the full native unit test suite (`cargo test --lib`) plus `wasm32-unknown-unknown` debug/release compilation prior to Cloudflare Workers deployment on `eigengraph.net`.

### Update 9/10 (`v0.9.2.9` -> `v0.9.3`) — Unified Layer-2 Smart Inspector / Properties Tray & Fine-Tuned `EigenThink 9B` Weight Pipeline

- **Unified Layer-2 Frosted Chrome for `Properties`, `Smart Inspector` & `Earth Site Inspector` (`src/views/spatial_workspace/ribbon_ui.rs`, `smart_popup.rs`, `drawers.rs`)**:
  - Added shared `SpatialWorkspaceState::layer2_frosted_tray_frame` helper (`theme.ribbon_tray_fill()`, `10px` radius, `0.8px` subtle border, flush `cap_w - 17.6` width math) matching `View Modes`, `Project Browser`, and `Contextual Tool Deck`.
  - Refactored `render_embedded_smart_inspector_in_island`, `render_earth_site_inspector_strip`, and `render_properties_drawer` to share this identical Layer-2 Liquid Glass frosted tray and `glass_pill_button` / `glass_icon_button` tab/action chrome, eliminating double outer borders inside Split `Project Browser + Properties` and ensuring zero overflow across `1280px`, `820px`, and `390px` viewports.
- **Fine-Tuned `EigenThink 9B` Weight Pipeline & Automatic Prebuilt Fallback (`src/core/web_bridge.rs`, `index.html`, `src/views/spatial_workspace/commands.rs`)**:
  - Added canonical fine-tuned MLC constants (`EIGENTHINK_FINETUNED_MODEL_ID`, `EIGENTHINK_FINETUNED_DEFAULT_HF_URL`, `EIGENTHINK_FINETUNED_DEFAULT_WASM_URL`), HTTPS URL sanitization (`normalize_eigenthink_https_url`), and `resolve_eigenthink_weight_target` in Rust alongside `resolveSavedOrQueryWeights()`, prebuilt Qwen 3.5 `model_lib` inheritance, and automatic fallback to prebuilt `Qwen3.5-9B-q4f16_1-MLC` / `q4f32_1-MLC` in `index.html`.
  - Added `/eigenthink weights finetuned | <https_url> [wasm_url] | reset` and `/eigenthink status` slash commands while preserving zero-config default startup.
- **32-Tool `ml/eigenthink` Training Sync & Compositional Verification (`ml/eigenthink/`, `src/views/spatial_workspace/tests.rs`)**:
  - Synced `EigenThink_9B_Colab_QLoRA_MLC.ipynb`, `generate_dataset.py`, `eval_eigenthink.py`, and `ml/eigenthink/README.md` to all 32 tools including `batch_bim_commands` and `run_what_if_branch`.
  - Added `test_v0929_layer2_smart_inspector_properties_and_eigenthink_finetuned_weights` verifying Layer-2 alignment/zero-overflow, fine-tuned weight URL validation/commands, and end-to-end `handle_webllm_reply` execution of `batch_bim_commands` and `run_what_if_branch`.

### Update 8/10 (`v0.9.2.8` -> `v0.9.3`) — Pure-WGSL Cook-Torrance GGX PBR Materials, Soft Sun-Projected BIM Shadows & Aerial Perspective

- **Cook-Torrance GGX PBR Lighting, Sky/Ground IBL & Filmic Highlight Rolloff (`src/views/webgpu_earth/mod.rs` -> `EARTH_WGSL`)**:
  - Added analytical pure-WGSL PBR functions (`fresnel_schlick`, `distribution_ggx`, `geometry_schlick_ggx`, `geometry_smith`, `eval_sky_ibl`, `eval_pbr_surface`, and `filmic_aces_soft`) with zero external game engines or raster textures.
  - Upgraded material classes: architectural walls/buildings (`kind = 2.0`) with stucco micro-grain, ground-contact AO, and GGX sky-reflected glazing; structural concrete columns/beams/slabs & coated steel (`kind = 3.0`) with concrete formwork lift seams (`1.2 m`), micro-aggregate texture, and saturation-aware concrete/steel roughness/metallic; high-metalness ribbed rebar (`kind = 38.0`); standing-seam metallic trims/roofs (`kind = 35.0`); and Fresnel reflective glass (`kind = 34.0`).
  - Upgraded atmospheric fog to height-aware aerial perspective with subtle Mie sun forward-scattering toward the horizon.
- **Real-Time Soft Sun-Projected Ground Contact Shadows (`src/views/webgpu_earth/mesh_builders.rs`, `mod.rs`)**:
  - Added `build_rtc_bim_ground_shadows_mesh` emitting feathered umbra (`phase = 1.0`) and penumbra (`phase = 0.0`) shadow polygons (`material_kind = 39.0`) projected dynamically from active `BimProject` slabs, walls, and columns according to `uniforms.sun_dir_site`, wired into a dedicated `bim_shadows` GPU mesh slot.
  - Updated `build_rtc_city_ambience_mesh` city tower ground shadows to route through the new `material_kind = 39.0` cool sky-tinted night-attenuated shadow shader.

### Update 7/10 (`v0.9.2.7` -> `v0.9.3`) — Fix Boot Footer Clipping & Icon-Digitized Articulated Wireframe Horse (`82` Vertices / `307` Edges)

- **Fixed Clipped Text Below Loading Progress Bar (`index.html`)**:
  - Enforced `box-sizing: border-box` on `#loading_overlay, #loading_overlay *` and `.eg-splash-shell`, set `#loading_overlay` height to `100dvh`, added `env(safe-area-inset-top)` / `env(safe-area-inset-bottom)` responsive padding, added `flex-shrink: 0` on `.eg-boot-dock` with `min-height: 20px` on `.eg-progress-foot`, and raised `roadY` (`height - 178`) so `#eg_load_bytes` and `#eg_gpu_pill` below the loading bar never clip on desktop or mobile screens.
- **Icon-Digitized Articulated EigenGraph Horse (`index.html` -> `ICON_GRAPH_NODES`, `ICON_GRAPH_EDGES`)**:
  - Replaced synthetic body geometry with an exact `82`-vertex, `307`-edge wireframe graph digitized directly from `assets/eigengraph-mark.png`, driven by hierarchical 2-bone rotary gallop leg articulation (`artFront` / `artHind`), flowing S-curve tail whip, 3-lock mane ripple, depth-dimmed far limbs (`0.72` alpha), sharp ear/hoof vertices paired with round joint/tip nodes, and the exact `#ff2414 -> #d9143f -> #9c1450 -> #511260` EigenGraph gradient.

### Update 6/10 (`v0.9.2.6` -> `v0.9.3`) — Icon-Accurate Articulated EigenGraph Wireframe Horse Splash Animation

- **High-Fidelity EigenGraph Graph-Horse Animation (`index.html` -> `#eg_horse_stage` / `drawGraphHorse`)**:
  - Upgraded the loading splash silhouette to match `assets/eigengraph-mark.png` & `assets/icon.png` with an upward-leaping ~18° posture, dense multi-tier Delaunay torso/ribcage/shoulder/pelvis truss, sculpted head with twin pointed ears and beveled polygonal muzzle, swept 3-lock flowing mane with bold tip nodes, S-curve triangulated tail, 3-segment tapered double-rail legs (`buildLegGeometry`) with depth-dimmed far limbs, and faceted angular polygonal hooves.
  - Applied the signature EigenGraph vertical gradient (`#ff2a14` vermilion crest → `#e1123a` crimson → `#8b0e54` magenta → `#460d5c` deep violet hooves), glowing joint nodes, and live graph signal pulses traveling along core anatomical edges.

### Update 5/10 (`v0.9.2.5` -> `v0.9.3`) — Upgraded WebGPU Boot Splash Screen & Flush Right-Aligned Dynamic Island Minimize Button

- **Upgraded Initial WebGPU Loading Screen (`index.html`)**:
  - Added a 4-stage live boot progress stepper (`Fetch WASM`, `Compile`, `WebGPU`, `Launch`) wired dynamically to `applyBootDom()`, a Liquid Glass hero header badge with version pill and architecture capability chips (`IFCX 5 OpenBIM`, `WebGPU Earth`, `EigenThink 9B`), and refined frosted `.eg-boot-dock` chrome with responsive mobile layout rules.
  - Elevated the interactive `#eg_horse_stage` splash canvas with two-layer parallax structural skylines (far silhouettes + diagrid towers & cable-stayed spans), volumetric radial horse spotlight + layered wireframe bloom glow, hoof impact ripple rings, Liquid Glass feature telemetry billboards, and updated `EIGENTHINK` (`EigenThink 9B Local AI` / `32 deterministic solvers`) + `SHEET S-120` copy.
- **Flush Right-Aligned Minimize Icon (`src/views/spatial_workspace/ribbon_ui.rs`, `src/views/spatial_workspace/island_ui.rs`)**:
  - Removed the legacy `7.0px` right-hand inset (`ui.add_space(7.0)`) on all Dynamic Island header rows (`render_categorized_ribbon_deck` desktop/mobile, `render_contextual_tool_layer2_deck`, `render_smart_layer2_header`, and Layer-0 compact resting capsule) so the `ChevronDown` minimize icon aligns flush (`<= 1.0px`) with both the Toolbox tray and Command Box right edges.

### Update 4/10 (`v0.9.2.4` -> `v0.9.3`) — Live `EigenThink` Download Progress & Auto-Run (No `EigenAI Copilot` Fallback)

- **Removed `EigenAI Copilot` Branding & Pre-Download Fallback (`src/views/ai_assistant.rs`, `src/core/vault.rs`, `src/views/spatial_workspace/{mod.rs, commands.rs}`)**:
  - Replaced legacy `"EigenAI Copilot"` labels and welcome messages with `EigenThink`, and removed the `ai_assistant.execute_prompt` fallback path when `EigenThink` is still downloading or initializing WebGPU.
  - Prompts submitted before `EigenThink` finishes downloading are automatically queued (`webllm_pending_prompt`) and executed directly on `EigenThink` (`poll_webllm_replies`) the instant `snap.ready` becomes true.
- **Unified Live Download Progress Card & Auto-Retry (`src/views/spatial_workspace/island_ui.rs`, `src/app.rs`)**:
  - Added `render_eigenthink_download_card` showing real-time download/WebGPU shader compilation progress (`%` bar + WebLLM phase text) both inside the Chat Drawer and compactly above the Composer bar while `EigenThink` is downloading, with `Cancel` for queued prompts and `Retry Download` on transient errors (hiding automatically once `EigenThink` is ready).
  - Updated `wasm32` frame loop scheduling in `src/app.rs` so progress bars animate smoothly throughout model initialization.

### Update 3/10 (`v0.9.2.3` -> `v0.9.3`) — Unified Dynamic Island Layer-2 Navigation (`View Modes`, `Project Browser` & Contextual Active Tool Decks)

- **Unified Layer-2 `View Modes` & `Project Browser` Chrome**:
  - Replaced the floating `eg_view_modes_popover` with an integrated Dynamic Island Layer-2 focus deck (`toggle_exclusive_drawer("view_modes")` -> `render_view_modes_layer2_deck`), matching the exact frosted ribbon tray geometry (`render_ribbon_tray_frame`), grouped tool tiles (`Camera Views`, `Inspection & Fit`), and responsive wrap layout across desktop (`1280px`), tablet (`820px`), and mobile (`390px`).
  - Updated `render_project_browser_drawer` to adopt the unified frosted tray surface (`theme.ribbon_tray_fill()`, `CornerRadius::same(10)`, `Stroke(0.8)`, `cap_w - 17.6`) and removed redundant internal chrome headers.
- **Contextual Active Tool Layer-2 Deck (`Line`, `Rectangle`, `Circle`, `Column`, `Beam`, `Wall`, `Footing`, `Slab`, `Door`, `Window`, `Road`, `Bridge`, `Zone`, `Measure`, `Terraform`)**:
  - Whenever an authoring, measurement, or terrain sculpting tool becomes active, Dynamic Island swaps the Layer-1 Toolbox for a dedicated contextual Layer-2 tool deck (`render_contextual_tool_layer2_deck`) featuring `[← Back]`, active tool context badge, `[Done]` exit control, and grouped contextual trays (`Draw Mode` / `Author Tool`, `Parameters`, `Layer & Style`, `Story & Level`, `Actions`) instead of cramped inline bottom strips.
  - Added `SpatialWorkspaceState::active_contextual_tool_info` (`spatial_workspace/mod.rs`) and `render_ribbon_tray_frame` (`ribbon_ui.rs`), wired cleanly into `render_dynamic_island_with_host` (`island_ui.rs`).

### Update 2/10 (`v0.9.2.2` -> `v0.9.3`) — Goal-Driven `EigenThink 9B` Agentic Orchestrator, Self-Repair, KV Compaction & Compositional Primitives (`30 -> 32` Tools)
- **Compositional & Sandbox Agent Tools (`src/core/agent_tools.rs`, `src/core/mod.rs`)**:
  - Expanded registered deterministic engineering tools (`30 -> 32`) with [`batch_bim_commands`](src/core/agent_tools.rs) (atomic up-to-32-step BIM/IFCX command execution with rollback on failure and 1-snapshot undo collapse) and [`run_what_if_branch`](src/core/agent_tools.rs) (sandbox structural evaluation comparing baseline vs. candidate FEM Max DCR, Min EigenGate ARI, steel mass, and concrete volume with safe `commit_if_improved` gating).
  - Added [`tool_schema_for_names`](src/core/agent_tools.rs) for targeted on-demand JSON schema injection.
- **Self-Repair Parser & WebGPU KV-Cache Efficiency (`src/core/web_bridge.rs`, `index.html`)**:
  - Added [`ParsedWebLlmTurn`](src/core/web_bridge.rs) and [`parse_webllm_geobim_turn`](src/core/web_bridge.rs) capturing malformed/unclosed `<tool_call>` JSON diagnostics alongside parsed calls and cleaned prose.
  - Raised default `max_tokens` (`1024 -> 2048`) in `webllm_send_messages` & `index.html`, and configured `CreateMLCEngine` `chatOpts: { context_window_size: 8192 }` to keep WebGPU KV-cache VRAM lean alongside the 3D Earth renderer.
- **Goal-Driven Loop, Duplicate Guard, Compaction & 1-Turn Atomic Undo (`src/views/spatial_workspace/{mod.rs, commands.rs}`, `src/views/settings.rs`, `ml/eigenthink/generate_dataset.py`)**:
  - Upgraded [`handle_webllm_reply`](src/views/spatial_workspace/commands.rs) with `WEBLLM_MAX_TOOL_LOOP_DEPTH = 8`, automatic malformed-JSON self-repair (up to 2 retries), failed-tool `expected_schema` feedback, canonical [`build_webllm_tool_signature`](src/views/spatial_workspace/commands.rs) duplicate-call guard, 1-turn atomic Undo collapse on `bim_bus`, and [`compact_webllm_tool_loop_messages`](src/views/spatial_workspace/commands.rs) compressing older observation payloads to 1-line summaries.
  - Updated [`build_webllm_geobim_system_prompt`](src/views/spatial_workspace/commands.rs) to support open conceptual engineering reasoning, multi-step Plan -> Act -> Audit -> Refine workflows, and compositional primitives; synced `ml/eigenthink/generate_dataset.py` and `Settings -> About` (`32 Tools`).

### Update 1/10 (`v0.9.2.1` -> `v0.9.3`) — Model-Agnostic `ml/eigenthink/` ML Workspace Rename
- **ML Pipeline Directory Consolidation (`ml/eigenthink/`)**:
  - Renamed `ml/qwen35_geobim/` to [`ml/eigenthink/`](ml/eigenthink/) so the training, evaluation, and WebGPU MLC compilation workspace stays decoupled from any single model series.
  - Updated active CLI and Colab notebook repository paths in [`ml/eigenthink/README.md`](ml/eigenthink/README.md) and [`EigenThink_9B_Colab_QLoRA_MLC.ipynb`](ml/eigenthink/EigenThink_9B_Colab_QLoRA_MLC.ipynb).

## [0.9.2] - 2026-12-02

### Update 10/10 (`v0.9.2` Milestone Release) — Multi-Mode Viewport View Switcher (`CAMERA_PRESETS` & Inspection Modes) & Full WebGPU/WASM Release
- **Multi-Mode View Switcher Beside Redo (`src/views/spatial_workspace/{types.rs, mod.rs, ribbon_ui.rs}`)**:
  - Replaced the single static `"Default 3D Isometric Earth / BIM View"` button next to Redo with an interactive **View Modes** toggle & Liquid Glass popover (`eg_view_modes_popover`) backed by [`ViewportViewMode`](src/views/spatial_workspace/types.rs) (`3D Isometric`, `Top Plan`, `Front (S)`, `Right (E)`, `Rear (N)`, `Left (W)`, `Street Orbit`, `Earth Globe`, `Concrete X-Ray`, `Section Box`, and `Fit Model`).
  - Extended [`SpatialWorkspaceState::apply_camera_preset`](src/views/spatial_workspace/mod.rs) with `"right"`, `"back"`, `"left"`, `"street"`, and `"globe"` presets and added [`SpatialWorkspaceState::apply_viewport_view_mode`](src/views/spatial_workspace/mod.rs).
- **Milestone `v0.9.2` Release Bump & Full Verification (`Cargo.toml`, `src/views/settings.rs`, `docs/IFCX Earth.md`, `src/views/spatial_workspace/tests.rs`)**:
  - Bumped crate and documentation versions to `0.9.2`, added `test_v0920_milestone_release_view_mode_switcher_and_version_bump`, and verified full `cargo test --lib` + `wasm32-unknown-unknown` release build.

### Update 9/10 (`v0.9.1.9` -> `v0.9.2`) — Pixel-Aligned Dynamic Island Toolbox, Minimize Icon & Execute Command + SNI 2847 Rebar BBS Audit & Archival Sheet `S-120`
- **Dynamic Island Right-Edge Alignment (`src/views/spatial_workspace/island_ui.rs`, `src/views/spatial_workspace/ribbon_ui.rs`)**:
  - Unified inner horizontal spans across the Categorized Ribbon Deck (`deck_w = cap_w`), Row B Toolbox Tray (`inner_w = deck_w - 17.6` matching its `8px` left/right margin + `0.8px` border stroke), Row 4 Composer Frame (`row_w = cap_w - 14.0` matching its `6px` margin + `1.0px` border stroke), Layer 0 Compact bar, and Layer 2 Header so the Toolbox tray border sits flush with the Composer border.
  - Right-anchored `Minimize Dynamic Island` (`AppIcon::ChevronDown`) and Layer 4 `Execute Command or AI Prompt` (`AppIcon::ArrowRight`) with identical `7.0px` right inset on Desktop, Tablet, and Mobile (`deck_w < 795px` utility pins right edge cleanly instead of hiding inside horizontal scroll).
- **SNI 2847 Bar Bending Schedule (BBS) & Congestion Audit (`src/core/bim.rs`, `src/core/mod.rs`)**:
  - Added [`RebarDiameterSummary`](src/core/bim.rs), [`MemberRebarAudit`](src/core/bim.rs), [`RebarBbsReport`](src/core/bim.rs), and [`BimProject::compute_rebar_bbs_report`](src/core/bim.rs) aggregating rebar lengths/tonnages by bar diameter & grade, computing concrete steel intensity (`kg/m³`), and checking SNI 2847 reinforcement ratios ($\rho\%$) and congestion thresholds per structural column and beam.
- **Pure-Vector Archival Sheet `S-120` & Master Register `S-100`–`S-120` (`src/core/vector_dossier.rs`, `src/views/spatial_workspace/{types.rs, commands.rs, ribbon_ui.rs, smart_popup.rs}`, `src/app.rs`)**:
  - Added [`build_rebar_bbs_dossier_svg`](src/core/vector_dossier.rs) (`1600×1131` pure-vector A3 SVG with KPI summary cards, 135° seismic hook column/beam cross-sections, diameter tonnage table, member $\rho\%$ audit ledger, and SHA-256 seal).
  - Expanded [`evaluate_master_dossier_entries`](src/core/vector_dossier.rs) and [`build_master_dossier_index_svg`](src/core/vector_dossier.rs) from 20 sheets (`S-100`–`S-119`) to 21 sheets (`S-100`–`S-120`).
  - Wired `/rebar-bbs` (`/s120`), Export Ribbon `"Rebar S-120"` tile, SmartPopup member `Rebar` $\rho\%$ badge + `"BBS S-120"` quick export button, and `SpatialHudActions::export_rebar_bbs_s120` SVG handler in `src/app.rs`.

### Update 8/10 (`v0.9.1.8` -> `v0.9.2`) — 3D WebGPU SNI 2847 Rebar Cages (`material_kind = 38.0`), Concrete X-Ray Mode & Galloping Graph-Horse Splash Screen with Parallax Feature Billboards
- **3D WebGPU SNI 2847 Rebar Cage Detailing (`src/views/webgpu_earth/mesh_builders.rs`, `src/views/webgpu_earth/mod.rs`)**:
  - Added [`RebarCageGpuInput`](src/views/webgpu_earth/mesh_builders.rs), [`push_rebar_segment_enu`](src/views/webgpu_earth/mesh_builders.rs), and [`build_rtc_rebar_cage_mesh`](src/views/webgpu_earth/mesh_builders.rs) emitting 3D metallic longitudinal reinforcement bars (`material_kind = 38.0`, `phase = 0.2`) and closed confinement stirrups (`phase = 0.8`) directly inside structural columns and beams with active selected-host gold highlighting.
  - Added analytical ribbed metallic specular steel shading (`kind >= 37.5`) in `EARTH_WGSL::fs_main`, `WebGpuEarthResources::rebar_cages`, `pending_rebar_cages`, and hash-cached rebuilds inside `WebGpuEarthState::schedule_paint_pass`.
- **Concrete X-Ray Rendering & Spatial Controls (`src/views/webgpu_earth/mod.rs`, `src/views/universal_canvas/mod.rs`, `src/views/spatial_workspace/{types.rs, commands.rs, ribbon_ui.rs, smart_popup.rs}`)**:
  - Added Concrete X-Ray rendering order in `WebGpuEarthResources::render`: solid opaque depth-tested `rebar_cages` drawn before translucent concrete BIM geometry (`v.meta[0] < 33.5` softened to `alpha <= 0.24` in `translucent_pipeline`).
  - Added `UniversalCanvasState::rebar_3d_visible` & `concrete_xray_mode`, Modeling Ribbon tiles (`"3D Rebar"`, `"X-Ray RC"`), SmartPopup quick `"X-Ray RC"` toggle inside `render_3d_gizmo_nudge_controls`, and `/rebar-3d` & `/xray-concrete` (`/xray-rc`) slash commands with automatic `ReinforceAllConcrete` population when `project.rebars` is empty.
- **Galloping Wireframe Graph-Horse Splash Screen with Parallax Feature Billboards (`index.html`)**:
  - Replaced the static centered splash emblem with a fullscreen Cloudflare Dark canvas (`<canvas id="eg_horse_stage">`) rendering an articulated 4-beat galloping triangulated graph horse matching the red-orange-to-violet EigenGraph emblem over a structural grid highway with hoof sparks and distant skyline parallax.
  - Added 9 illuminated steel-truss roadside feature billboards (`IFCX 5`, `WebGPU Earth`, `EigenThink`, `Eigen-Fusion`, `LOD 400`, `6-DoF Seismic`, `Autopilot`, `3D Gizmo`, `Sheet S-119`) scrolling right-to-left locked to the horse's stride, while retaining the bottom loading progress dock (`.eg-boot-dock` preserving `#eg_load_stage`, `#eg_load_pct`, `#eg_load_bar_fill`, `#eg_load_bytes`, and `#eg_gpu_pill`) and honoring `prefers-reduced-motion`.

### Update 7/10 (`v0.9.1.7` -> `v0.9.2`) — Interactive 3D Direct Manipulation, WebGPU Selection/Hover Halo (`material_kind = 37.0`), 3D XYZ Gizmo & Snapping + Click-on-Bottleneck `Eigen-Fusion` Retrofit
- **3D WebGPU Selection/Hover Halo & XYZ Translation Gizmo (`src/views/webgpu_earth/mesh_builders.rs`, `src/views/webgpu_earth/mod.rs`)**:
  - Added [`GizmoAxis`](src/views/webgpu_earth/mesh_builders.rs), [`DirectManipOverlayState`](src/views/webgpu_earth/mesh_builders.rs), [`DirectManipGpuInput`](src/views/webgpu_earth/mesh_builders.rs), and [`build_rtc_direct_manip_mesh`](src/views/webgpu_earth/mesh_builders.rs) emitting `material_kind = 37.0` geometry (sky-cyan hover halo, Cloudflare orange selection + live drag ghost halo, and high-contrast 3D X/Y/Z shafts, arrowheads, and XY grip cube).
  - Wired `EARTH_WGSL::fs_main` `kind >= 36.5` shading (solid gizmo highlight + pulsed Fresnel rim halo), `WebGpuEarthResources::direct_manip`, `pending_direct_manip`, and hash-cached `active_direct_manip` synthesis in `schedule_paint_pass`.
- **Interactive 3D Hover, Gizmo Hit-Testing, Snapped Drag & Atomic Commit (`src/views/universal_canvas/mod.rs`, `src/views/universal_canvas/interaction.rs`)**:
  - Added `hovered_bim_element`, `gizmo_enabled`, `gizmo_active_axis`, `gizmo_hovered_axis`, `gizmo_drag_delta_mm`, `gizmo_snap_step_mm` (default `250 mm`), `hit_test_3d_gizmo_axis`, `compute_gizmo_drag_delta_mm`, `commit_gizmo_drag_to_bim_commands`, and screen-space XYZ axis tip badges & live delta telemetry pills in `paint_selected_element_badge_overlay`.
  - Updated `handle_canvas_interaction` (`SelectPan`) to hover-highlight hovered BIM elements/axes, lock primary pointer drags onto hit gizmo handles without orbiting the globe, and enqueue undoable `BimCommand::MoveElement` / `SetLevelElevation` transactions on release.
- **Click-on-Bottleneck `Eigen-Fusion` Retrofit, Precision Nudge & `/gizmo` Command (`src/views/spatial_workspace/{smart_popup.rs,types.rs,commands.rs}`)**:
  - Added [`render_eigen_fusion_quick_retrofit_card`](src/views/spatial_workspace/smart_popup.rs) showing matching bottleneck strategy & $\Delta\text{ARI}/\text{ton}$ with 1-click Undoable `Apply 1-Click Retrofit` and [`render_3d_gizmo_nudge_controls`](src/views/spatial_workspace/smart_popup.rs) (`3D Gizmo: ON/OFF`, `100/250/500/1000 mm` snap steps, `-X/+X/-Y/+Y` nudge buttons) in SmartPopup, plus `/gizmo` slash command.

### Update 6/10 (`v0.9.1.6` -> `v0.9.2`) — EigenThink Autonomous End-to-End Pipeline (Tool #30, `/autopilot` & Live Dynamic Island Stepper) + Polished Responsive Settings (`Workspace` & `About`)
- **EigenThink 4-Stage Autonomous Engineering Pipeline (`src/core/eigen_pipeline.rs`, `src/core/mod.rs`)**:
  - Added [`AutonomousPipelineRequest`](src/core/eigen_pipeline.rs), [`AutonomousPipelineReport`](src/core/eigen_pipeline.rs), [`AutonomousPipelineStep`](src/core/eigen_pipeline.rs), [`AutonomousStepStatus`](src/core/eigen_pipeline.rs), [`is_autonomous_pipeline_intent`](src/core/eigen_pipeline.rs), [`parse_autonomous_brief`](src/core/eigen_pipeline.rs) (bilingual EN/ID city, coordinate, story count, typology, shape, structural system & 3x3 Photo-to-BIM parameter parser), and [`run_autonomous_engineering_pipeline`](src/core/eigen_pipeline.rs): **Stage 1 (`Earth & Site`)** -> **Stage 2 (`LOD 400 BIM`)** -> **Stage 3 (`Eigen-Fusion`)** -> **Stage 4 (`Dossier S-119/S-000`)**.
- **Deterministic AI Tool #30 & ML Dataset Sync (`src/core/agent_tools.rs`, `ml/qwen35_geobim/generate_dataset.py`)**:
  - Expanded the registered solver suite (`29 -> 30`) with [`run_autonomous_engineering_pipeline`](src/core/agent_tools.rs) and added a matching bilingual Indonesian/English SFT scenario in `generate_dataset.py`.
- **`/autopilot`, Natural-Language/Photo Orchestration & Live Stepper Card (`src/views/spatial_workspace/{mod.rs,types.rs,commands.rs,island_ui.rs}`)**:
  - Added `/autopilot` slash command, [`run_autonomous_pipeline_from_brief`](src/views/spatial_workspace/commands.rs) (auto-routing matching full-workflow briefs and photo+workflow prompts directly into the 4-stage orchestrator), and [`render_autonomous_pipeline_progress_card`](src/views/spatial_workspace/island_ui.rs) inside the Dynamic Island with 4 stage pills and 1-click `Fusion 3D`, `Sheet S-119 .svg`, `Master S-000 .svg`, and `Fusion Cockpit` actions.
- **Polished Responsive `Settings -> Workspace` & `Settings -> About` (`src/views/settings.rs`)**:
  - Replaced jagged horizontal scroll trays with clean responsive grids (`two_col` on Desktop/wide tablets, single-column stacked on phones) with uniform icon+title headers, full-width Engineering Vault card, crisp About hero badge header, search + clean category filter toolbar, and aligned 2-column engine catalog cards with equation boxes (`30 Tools`).

### Update 5/10 (`v0.9.1.5` -> `v0.9.2`) — 3D WebGPU `Eigen-Fusion` Lens (`material_kind = 36.0`), Archival Sheet `S-119` (`S-000` Register `S-100`–`S-119`), Wrapper-Only Active Toolbox Tiles & Realistic Daylight Initial Earth
- **3D WebGPU `Eigen-Fusion` Lens (`src/views/webgpu_earth/mesh_builders.rs`, `src/views/webgpu_earth/mod.rs`, `src/views/universal_canvas/mod.rs`)**:
  - Added `EigenFusionGpuInput` and `build_rtc_eigen_fusion_mesh` emitting RTC WebGPU geometry with `material_kind = 36.0` (bottleneck amber-crimson structural sleeves, gatekeeper emerald compliance sleeves, and rooftop convergence crown with 4 corner beacons).
  - Wired `WebGpuEarthResources::eigen_fusion`, `WebGpuEarthPaintCallback::pending_eigen_fusion`, and hash-cached `active_eigen_fusion_overlay` synthesis inside `schedule_paint_pass` plus dedicated WGSL halo shading in `EARTH_WGSL::fs_main` and `UniversalCanvasState::eigen_fusion_overlay_visible`.
- **Archival Sheet `S-119` & Master Index `S-000` Expansion (`src/core/vector_dossier.rs`, `src/core/mod.rs`)**:
  - Implemented `build_eigen_fusion_proof_svg(...)` (pure-vector A3 `1600x1131` archival dossier sheet with 4-pillar architecture diagram, baseline vs. optimized KPI comparison bars, iteration convergence ledger, and SHA-256 seal).
  - Expanded `evaluate_master_dossier_entries` and `build_master_dossier_index_svg` from 19 sheets (`S-100`–`S-118`) to 20 sheets (`S-100`–`S-119`).
- **Spatial Cockpit & Slash Commands (`src/views/spatial_workspace/{types.rs,commands.rs,drawers.rs,ribbon_ui.rs}`, `src/app.rs`)**:
  - Added `/fusion-3d` and `/fusion-svg` (with `/s119` alias) slash commands, `toggle_eigen_fusion_3d` / `export_eigen_fusion_s119` actions, `Fusion 3D` / `Sheet S-119 .svg` controls in Eigen-Fusion Tab 3, and the `Fusion S-119` Ribbon export tile.
- **Wrapper-Only Active Toolbox Tiles (`src/views/spatial_workspace/ribbon_ui.rs`)**:
  - Updated `ribbon_tool_tile` so active toolbox items highlight only their outer wrapper (`fill` and `stroke`), keeping vector icons and text captions in `theme.text_primary`.
- **Realistic Daylight Initial Startup Earth (`src/core/gis/{world_vectors.rs,map_widget.rs,earth_globe.rs}`, `src/views/webgpu_earth/mod.rs`)**:
  - Switched `VectorEarthTheme` default and `SlippyMapState::default().tile_provider` to vivid satellite `VectorEarthTheme::CityDaylight`, aligned `GlobeCamera` noon solar illumination (`12.2h`, `118.0°E`), and boosted daylight ambient/ocean/cloud/Rayleigh Fresnel shading in `EARTH_WGSL::fs_main`.

### Update 4/10 (`v0.9.1.4` -> `v0.9.2`) — Real-World Earth v2 (OSM Building/Roof Semantics, Auto-Hazard Coupling & 1-Click Replace OSM -> LOD 400 + Grade) + Restored White Circular Browser Favicon
- **Restored White Circular EigenGraph Browser Favicon (`assets/favicon-circle.png`, `assets/favicon-48.png`, `favicon.ico`, `index.html`)**:
  - Regenerated `assets/favicon-circle.png` (`384×384`), `assets/favicon-48.png` (`48×48`), and multi-resolution `favicon.ico` (`16×16`, `32×32`, `48×48`) with the **EigenGraph** wireframe horse emblem centered over a crisp pure-white (`#FFFFFF`) circular background with subtle `#E4E4E7` hairline edge, and bumped favicon cache-buster URLs to `?v=5` in `index.html`.
- **Real-World Earth v2: OSM Semantics, Auto-Hazard Coupling & 1-Click Replace OSM -> LOD 400 + Grade ([`real_world_stream.rs`](src/core/gis/real_world_stream.rs), [`gis/mod.rs`](src/core/gis/mod.rs), [`core/mod.rs`](src/core/mod.rs), [`universal_canvas/mod.rs`](src/views/universal_canvas/mod.rs), [`spatial_workspace/{types.rs, commands.rs, drawers.rs}`](src/views/spatial_workspace/drawers.rs), [`app.rs`](src/app.rs))**:
  - Added [`OsmRoofShape`](src/core/gis/real_world_stream.rs), [`OsmBuildingSemantics`](src/core/gis/real_world_stream.rs), [`RealWorldSiteHazardProfile`](src/core/gis/real_world_stream.rs), [`parse_osm_building_semantics_tags`](src/core/gis/real_world_stream.rs) (extracting `height` in `m`/`ft`, `building:levels`, `roof:shape`, `roof:angle`, `amenity`, and typology), [`compute_real_world_site_hazard_profile`](src/core/gis/real_world_stream.rs) (deriving seismic $S_s/S_1$, design wind speed, mean DEM slope, coastal flood risk, and recommended `SC`/`SD`/`SE` site class), and [`parse_overpass_osm_to_geobim_with_semantics`](src/core/gis/real_world_stream.rs).
  - Enriched [`build_real_world_ifcx_node`](src/core/gis/real_world_stream.rs) (`eigengraph::gis::real_world_site`) with site hazard metrics, pitched roof counts, and typology breakdown.
  - Added [`UniversalCanvasState::replace_osm_footprint_with_lod400_bim`](src/views/universal_canvas/mod.rs) converting any streamed OSM footprint into an Architectural LOD 400 [`BimProject`](src/core/bim.rs) matching OSM `levels` & `roof_slope_deg`, suppressing its OSM shell, recentering the Earth site, and auto-grading a Cut/Fill pad on the DEM TIN, wired to City Hub Tab 2 (`Replace OSM -> LOD 400 + Grade`), `/replace-osm`, and `app.rs` FEM sync.
- **Verification**: Added [`test_v0914_real_world_earth_v2_osm_semantics_hazard_replace_and_white_favicon`](src/views/spatial_workspace/tests.rs) verifying white circular favicon PNGs + `?v=5`, OSM semantics extraction, live hazard profile + IFCX export, LOD 400 OSM replacement + Cut/Fill grading, `/replace-osm`, and zero-overflow City Hub Tab 2 rendering.

### Update 3/10 (`v0.9.1.3` -> `v0.9.2`) — Architectural LOD 400 3D WebGPU Geometry & Shaders + Always-ON Hidden `100% Pure WebGPU`
- **Architectural LOD 400 3D WebGPU Geometry & WGSL Shaders ([`mesh_builders.rs`](src/views/webgpu_earth/mesh_builders.rs), [`webgpu_earth/mod.rs`](src/views/webgpu_earth/mod.rs))**:
  - Added two analytical WGSL material shaders in `EARTH_WGSL::fs_main`: `material_kind = 34.0` (Fresnel sky-reflective architectural glazing, interior night glow, and laminated balcony glass balustrades) and `material_kind = 35.0` (window/door casing frames, mullions/transoms, exterior sills & drip hoods, timber/glazed doors with hardware, metallic stair handrails/stanchions, standing-seam pitched roofs, and parapet copings).
  - Upgraded `build_rtc_active_bim_fem_mesh_with_visibility` with segmented walls around true window/door cutouts (`emit_lod400_wall_with_openings_enu`), glass balcony railings (`emit_lod400_balcony_railing_enu`), stairwell slab cutout splitting & `+550 mm` overhang `straight_skeleton_roof` gable/hip geometry + flat roof parapet copings (`emit_lod400_slab_or_roof_enu`), 3D dog-leg/straight staircase flights inside stairwell openings (`emit_lod400_staircase_in_opening_enu`), thin `push_slab_prism_enu` support (`>= 0.02 m`), and opening/roof-slope cache invalidation in [`compute_active_bim_hash`](src/views/webgpu_earth/mod.rs).
- **Always-ON `100% Pure WebGPU` Policy & Hidden Ribbon Toggle ([`webgpu_earth/mod.rs`](src/views/webgpu_earth/mod.rs), [`ribbon_ui.rs`](src/views/spatial_workspace/ribbon_ui.rs), [`commands.rs`](src/views/spatial_workspace/commands.rs), [`types.rs`](src/views/spatial_workspace/types.rs), [`UI_ARCHITECTURE.md`](docs/UI_ARCHITECTURE.md))**:
  - Added `ALWAYS_ON_PURE_WEBGPU = true` and `SHOW_PURE_WEBGPU_TOGGLE = false`, defaulted `WebGpuEarthState::enabled = true`, hid the manual `"WebGPU"` toggle button from the `Planning -> Earth & Sun` ribbon, and locked `/gpu` to keep Pure WebGPU permanently active.
- **Verification**: Added [`test_v0913_architectural_lod400_webgpu_and_always_on_pure_webgpu`](src/views/spatial_workspace/tests.rs) verifying Always-ON Pure WebGPU state, LOD 400 `material_kind = 34.0`/`35.0` vertices, pitched roof ridge elevation, 3D stairwell treads, BIM hash invalidation, and zero-overflow responsive Ribbon UI.

### Update 2/10 (`v0.9.1.2` -> `v0.9.2`) — Cloudflare Dark/Light UI Parity, Hidden `EigenThink` Settings Card, Auto-Download/Auto-Enable `EigenThink` & `UI_ARCHITECTURE.md` Sync
- **Cloudflare Dark/Light Surface Parity ([`src/theme.rs`](src/theme.rs), [`island_ui.rs`](src/views/spatial_workspace/island_ui.rs), [`ribbon_ui.rs`](src/views/spatial_workspace/ribbon_ui.rs), [`drawers.rs`](src/views/spatial_workspace/drawers.rs), [`smart_popup.rs`](src/views/spatial_workspace/smart_popup.rs), [`UI_ARCHITECTURE.md`](docs/UI_ARCHITECTURE.md))**:
  - Added canonical semantic surface helpers on [`MacTheme`](src/theme.rs) (`chart_surface_fill`, `ribbon_tray_fill`, `ribbon_group_footer_fill`, `composer_surface`, and `user_chat_bubble_fill`), eliminating leftover Coastal Marine Teal (`#2B4963` / `#5B92A5` / `#D0EBE1`) and blue-slate fills across the Dynamic Island prompt composer, user chat bubbles, hysteresis curve strokes, ribbon trays/footers, studio chart backgrounds, and 2D RC section concrete fills.
  - Updated [`UI_ARCHITECTURE.md`](docs/UI_ARCHITECTURE.md) to codify the Cloudflare Dark (`#121214`, `#404041`, `#F48120`, `#FAAD3F`) & Engineering Daylight Liquid Glass contract and background `EigenThink` lifecycle.
- **Hidden `EIGENTHINK AI ASSISTANT` Card & Background Auto-Download + Auto-Enable (`index.html`, [`settings.rs`](src/views/settings.rs), [`spatial_workspace/{mod.rs, commands.rs}`](src/views/spatial_workspace/commands.rs), [`app.rs`](src/app.rs))**:
  - Added `SHOW_EIGENTHINK_SETTINGS_CARD = false` in [`settings.rs`](src/views/settings.rs) to hide the `EIGENTHINK AI ASSISTANT` card from `Workspace Settings`, keeping Settings focused on Theme, Canvas/Grid, Vault, Units, and Solver Guardrails.
  - Reduced the WebGPU auto-download startup delay in `EigenGraphWebLlmBridge::probeWebGpuAndCache()` (`2000ms -> 120ms`), exposed `ensureAutoLoad()`, added [`SpatialWorkspaceState::apply_eigenthink_auto_lifecycle_snapshot`](src/views/spatial_workspace/commands.rs) (automatically enabling `AgentModelChoice::WebLlmLocal` and triggering one-shot background download when WebGPU is supported while silently falling back to `EigenAiProFem` otherwise and respecting explicit user overrides), eliminated raw `[EigenThink Notice]` chat errors, and guarded [`app.rs`](src/app.rs) settings synchronization against overwriting auto-enabled model state.
- **Verification**: Added [`test_v0912_cloudflare_theme_parity_hidden_eigenthink_settings_and_auto_enable`](src/views/spatial_workspace/tests.rs) verifying theme surface helpers, hidden Settings flags, auto-enable/auto-download/fallback lifecycle transitions, and zero-overflow responsive Settings rendering across `ProDark` and `EngineeringLight`.

### Update 1/10 (`v0.9.1.1` -> `v0.9.2`) — Cloudflare Dark Mode Palette, Wireframe Horse Splash/Logo, Horizontal-Slide Settings & Zero-Chrome Auto-Load `EigenThink`
- **Cloudflare Dark Mode Color System & Branding ([`src/theme.rs`](src/theme.rs), [`island_ui.rs`](src/views/spatial_workspace/island_ui.rs), [`manifest.webmanifest`](manifest.webmanifest), [`sw.js`](sw.js), `assets/`)**:
  - Updated `ProDark` (`Cloudflare Dark`) and `EngineeringLight` themes around Cloudflare's official Dark Charcoal (`#121214`, `#404041`), Primary Orange (`#F48120`), and Amber Highlight (`#FAAD3F`) palette across base surfaces, glass capsules, interactive pills, and horizontal slide trays.
  - Replaced legacy app/splash emblems with the new **EigenGraph** wireframe jumping horse logo (`assets/eigengraph-mark.png`, `assets/logo.png`, `assets/icon.png`, `assets/favicon-circle.png`, `assets/favicon-48.png`, `favicon.ico`) and redesigned `#loading_overlay` in `index.html` with a Cloudflare Dark loading card and `.eg-bar-fill` gradient (`#F48120 -> #FAAD3F`).
- **Silent Auto-Load `EigenThink` & WebGPU Limit Guard (`index.html`, [`commands.rs`](src/views/spatial_workspace/commands.rs), [`mod.rs`](src/views/spatial_workspace/mod.rs), [`island_ui.rs`](src/views/spatial_workspace/island_ui.rs))**:
  - Added `maxStorageBuffersPerShaderStage >= 10` pre-flight compatibility check in `EigenGraphWebLlmBridge::probeWebGpuAndCache()` (silently routing unsupported WebGPU adapters to the built-in deterministic engine without triggering 6 GB downloads or runtime errors) plus automatic background warmup (`2s` idle auto-load) on compatible GPUs.
  - Wired `webllm_pending_user_text` silent deterministic replay in [`poll_webllm_replies`](src/views/spatial_workspace/commands.rs) so chat never displays raw WebGPU `ERROR` / notice banners.
- **Horizontal-Slide Dynamic Island Settings & Hidden Diagnostic Chrome ([`src/views/settings.rs`](src/views/settings.rs))**:
  - Added `SHOW_EIGENTHINK_RUNTIME_DIAGNOSTICS = false` to hide technical headers (`EIGENTHINK LOCAL AI (QWEN 3.5 9B • WEBGPU)`), VRAM hints, `WebGPU Diagnostics`, `ERROR` badges, and manual Load/Unload buttons from Settings.
  - Redesigned `Workspace Settings` and `About EigenGraph` into sleek horizontal-slide card trays (`ScrollArea::horizontal()` matching the Dynamic Island toolbox) with strict viewport width clamping and zero horizontal overflow across Desktop, Tablet, and Mobile (`390px`), adding [`test_v0911_cloudflare_dark_palette_clean_settings_horizontal_slide_and_autoload`](src/views/spatial_workspace/tests.rs).

---

## [0.9.1] — 2026-12-01

### Update 10/10 (`v0.9.1` Milestone Release) — `Eigen-Fusion` 4-Pillar Cockpit UI, Dissertation Exporters (`.tex`/`.csv`/`.ifcx`), Version Alignment & Full Native/WASM Verification
- **Unified `Eigen-Fusion` 4-Pillar Cockpit & Dissertation Exporters ([`drawers.rs`](src/views/spatial_workspace/drawers.rs), [`ribbon_ui.rs`](src/views/spatial_workspace/ribbon_ui.rs), [`types.rs`](src/views/spatial_workspace/types.rs), [`mod.rs`](src/views/spatial_workspace/mod.rs), [`commands.rs`](src/views/spatial_workspace/commands.rs), [`app.rs`](src/app.rs))**:
  - Added Tab `3` (`Eigen-Fusion`) inside the EigenFlow/Cascade Dynamic Island drawer (`open_eigenflow_drawer(3)`), rendering a 4-pillar stepper (`EigenGraph` SHA-256 provenance -> `EigenGate` gatekeeper classification -> selective `EigenFlow` invocations & `compute_savings_pct` -> `EigenThink` retrofit convergence), Before/After ARI/DCR/RRR convergence metrics, iteration telemetry, and 1-click `Run Fusion`, `Auto-Converge & Delta`, `LaTeX .tex`, `CSV`, and `Fusion .ifcx` (`eigengraph::fusion`) buttons.
  - Added an `Eigen-Fusion` quick-launch tile under `Construction -> Field QA/QC`, `Fusion .tex` & `Fusion .csv` tiles in the `Export` ribbon tab, and routed `/fusion` & `SyncFusionReport` directly to the new cockpit tab.
- **Release Alignment & Full Milestone Verification (`Cargo.toml`, `sw.js`, [`settings.rs`](src/views/settings.rs), [`docs/IFCX Earth.md`](docs/IFCX%20Earth.md))**:
  - Bumped crate version (`0.9.0` -> `0.9.1`), refreshed [`sw.js`](sw.js) PWA cache key (`eigengraph-pwa-v0.9.1`), added the 22nd `Eigen-Fusion` / LOD 350+ / Real-World Earth catalog entry to `Settings -> About EigenGraph`, documented Phase 91 in [`docs/IFCX Earth.md`](docs/IFCX%20Earth.md), added [`test_v0910_eigen_fusion_cockpit_ui_and_v091_release_readiness`](src/views/spatial_workspace/tests.rs), and ran full `cargo test --lib` + `wasm32-unknown-unknown` debug/release verification prior to deploying `eigengraph.net`.

### Update 9/10 (`v0.9.0.9` -> `v0.9.1`) — LOD 350+ Detailed Architectural Building Synthesizer (`design_detailed_building` Tool #29) & 3x3 Facade Photo Analyzer
- **Detailed Architectural & Structural Building Engine ([`src/core/bim.rs`](src/core/bim.rs), [`src/core/mod.rs`](src/core/mod.rs))**:
  - Added [`BuildingPlanShape`](src/core/bim.rs) (`Rectangular`, `LShape`, `UShape`, `PodiumSetback`), [`DetailedBuildingSpec`](src/core/bim.rs), [`DetailedBuildingReport`](src/core/bim.rs), and [`BimCommandBus::create_detailed_building`](src/core/bim.rs) generating multi-morphology floor/roof slabs, stairwell/core shaft cutouts & core shear walls, interior room partitions with pass-through doors and typology-aware room names (`Living & Family Hall`, `Master Bedroom`, `Main Lobby`, etc.), multi-bay rhythmic facade windows, cantilevered porch/carport canopies & upper balcony decks with parapets, exterior plan dimensions, and SNI 2847 3D longitudinal/stirrup reinforcement in one atomic Undo transaction.
- **Deterministic Tool #29 (`design_detailed_building`) & 3x3 Facade Photo Analyzer ([`agent_tools.rs`](src/core/agent_tools.rs), `index.html`, [`web_bridge.rs`](src/core/web_bridge.rs), [`commands.rs`](src/views/spatial_workspace/commands.rs), [`generate_dataset.py`](ml/qwen35_geobim/generate_dataset.py))**:
  - Expanded the registered tool suite (`28 -> 29`) with `design_detailed_building` and geo-anchored `target_lat`/`target_lon` placement.
  - Upgraded `analyzeCanvasPixels` in `index.html` and [`analyze_reference_image_metadata`](src/core/web_bridge.rs) with 3x3 facade zone inspection (`estimated_window_bays`, `estimated_floors_visual`, `has_canopy_or_porch`, `roof_hex`, `suggested_plan_shape`), routed offline Visual-to-BIM synthesis through `create_detailed_building`, updated `EigenThink` few-shot prompts, and aligned [`generate_dataset.py`](ml/qwen35_geobim/generate_dataset.py) to all `29` tools.
- **Verification**: Updated tool-count assertions (`28 -> 29`) in [`agent_tools.rs`](src/core/agent_tools.rs) & [`tests.rs`](src/views/spatial_workspace/tests.rs) and added [`test_v0909_detailed_architectural_building_synthesizer_and_3x3_facade_vision`](src/views/spatial_workspace/tests.rs).

### Update 8/10 (`v0.9.0.8` -> `v0.9.1`) — Reference Image Upload & Geo-Anchored Visual-to-BIM Authoring for `EigenThink`
- **Browser & Native Reference Photo Bridge (`index.html`, [`src/core/web_bridge.rs`](src/core/web_bridge.rs))**:
  - Added `EigenGraphImageRefBridge` in `index.html` (`.jpg`/`.jpeg`/`.png`/`.webp` file picker + canvas downscale to max `512px` JPEG + client-side architectural pixel feature extraction + drag-and-drop image ingestion) and upgraded the inline WebLLM chat worker with automatic multimodal-to-text fallback when running text-only MLC weights.
  - Added pure-Rust JPEG (`SOF0..SOF2`) & PNG (`IHDR`) dimension parsers (`parse_image_dimensions_from_bytes`), Base64 encoder (`encode_base64_standard`), [`build_reference_image_from_bytes`](src/core/web_bridge.rs), [`analyze_reference_image_metadata`](src/core/web_bridge.rs), [`trigger_image_reference_picker`](src/core/web_bridge.rs), and [`poll_reference_images`](src/core/web_bridge.rs).
- **Dynamic Island Upload Button, Geo-Anchored `create_building` & Multimodal Dispatch ([`island_ui.rs`](src/views/spatial_workspace/island_ui.rs), [`drawers.rs`](src/views/spatial_workspace/drawers.rs), [`types.rs`](src/views/spatial_workspace/types.rs), [`commands.rs`](src/views/spatial_workspace/commands.rs), [`agent_tools.rs`](src/core/agent_tools.rs), [`app.rs`](src/app.rs))**:
  - Added a dedicated **Upload Reference Photo** button directly in the Dynamic Island composer bar (plus `Reference Photo...` in the `@` context popover and `/ref-image` slash command) and `AiContextAttachment::ReferenceImage`.
  - Extended `create_building` in [`agent_tools.rs`](src/core/agent_tools.rs) with `target_lat` / `target_lon` Earth anchoring, wired multimodal `image_url` / `inline_data` payloads to `EigenThink` WebGPU & Gemini Vision, and added deterministic offline Visual-to-BIM synthesis anchoring uploaded photos onto the pointed Earth coordinates.
- **Verification**: Added [`test_v0908_eigenthink_reference_image_upload_and_geo_anchored_building`](src/views/spatial_workspace/tests.rs) verifying JPEG/PNG parsing, Visual-to-BIM geo-anchoring, `create_building(target_lat, target_lon)`, and zero-overflow UI across Desktop, Tablet, and Mobile.

### Update 7/10 (`v0.9.0.7` -> `v0.9.1`) — Closed-Loop 4-Pillar `Eigen-Fusion` Orchestrator (`EigenGraph` + `EigenGate` + `EigenFlow` + `EigenThink`)
- **Unified `Eigen-Fusion` Core Pipeline ([`src/core/eigen_fusion.rs`](src/core/eigen_fusion.rs), [`src/core/mod.rs`](src/core/mod.rs))**:
  - Added [`run_eigen_fusion_pipeline`](src/core/eigen_fusion.rs), [`EigenFusionConfig`](src/core/eigen_fusion.rs), [`FusionGateDecision`](src/core/eigen_fusion.rs) (`PassLinear`, `EscalateNonlinear`, `KinematicReject`), [`EigenFusionIterationRecord`](src/core/eigen_fusion.rs), [`EigenFusionIfcxOverlay`](src/core/eigen_fusion.rs) (`eigengraph::fusion`), and [`EigenFusionReport`](src/core/eigen_fusion.rs) with built-in `.tex` (`to_latex_table`) and `.csv` (`to_csv`) dissertation benchmark exporters.
  - Bridges Stage 1 (`EigenGraph` IFCX SHA-256 baseline + Earth environmental coupling) into Stage 2 (`EigenGate` SVD Kinematic Guard + $N-1$ / Woodbury $N-2$ screening), selectively escalates only critical bottlenecks into Stage 3 (`EigenFlow` $P_1 \to P_2$ cascade + ADRS pushover while reporting `compute_savings_pct`), and optionally executes Stage 4 closed-loop $\Delta\text{ARI}/\text{ton}$ retrofits & re-verification inside one atomic `BimCommandBus` Undo transaction.
- **Deterministic AI Tool #28 (`run_eigen_fusion_loop`) & `/fusion` Command ([`agent_tools.rs`](src/core/agent_tools.rs), [`universal_canvas/mod.rs`](src/views/universal_canvas/mod.rs), [`spatial_workspace/commands.rs`](src/views/spatial_workspace/commands.rs), [`generate_dataset.py`](ml/qwen35_geobim/generate_dataset.py))**:
  - Expanded registered tools (`27 -> 28`) with [`run_eigen_fusion_loop`](src/core/agent_tools.rs) and `ToolEigenFlowCommand::SyncFusionReport`, wired `UniversalCanvasState::last_eigen_fusion_report` & [`run_eigen_fusion_studio`](src/views/universal_canvas/mod.rs), added `/fusion` & `/fusion auto` slash commands, enriched [`build_webllm_geobim_system_prompt`](src/views/spatial_workspace/commands.rs), and aligned [`generate_dataset.py`](ml/qwen35_geobim/generate_dataset.py).
- **Verification**: Fixed floating analytical node offsets in [`apply_eigengate_retrofit_to_bim`](src/core/eigengate.rs) (`AddParallelTieOrBrace` now connects strictly between existing level/column joints), updated `27 -> 28` tool registry checks in [`agent_tools.rs`](src/core/agent_tools.rs) & [`tests.rs`](src/views/spatial_workspace/tests.rs), and added [`test_v0907_eigen_fusion_four_pillar_closed_loop_pipeline`](src/views/spatial_workspace/tests.rs).

### Update 6/10 (`v0.9.0.6` -> `v0.9.1`) — EigenThink AI Building Authoring, Drawing & Parametric Modification Suite (`27` Deterministic GeoBIM Tools)
- **Full-Building Parametric Synthesis & Atomic Transform Kernel ([`src/core/bim.rs`](src/core/bim.rs), [`src/core/mod.rs`](src/core/mod.rs))**:
  - Added [`ParametricBuildingSpec`](src/core/bim.rs), [`ParametricBuildingReport`](src/core/bim.rs), [`BimCommandBus::create_parametric_building`](src/core/bim.rs) (one-transaction synthesis of multi-story levels, structural grids, pad footings, RC/Steel WF columns & primary beams, floor/sloped-roof slabs, compound perimeter walls, doors, windows, and room topology), and [`BuildingTransformOp`](src/core/bim.rs) / [`BimCommandBus::transform_building`](src/core/bim.rs) (`AddStories`, `RemoveTopStory`, `ScaleAllColumns`, `ScaleAllBeams`, `SetUniformStoryHeight`, `AddPerimeterWalls`, `AddSlopedRoof`).
  - Extended `BimCommand::MoveElement` to translate footings and slabs (plus boundaries/openings) and `BimCommand::RotateElement` to rotate beams/runs, and upgraded [`BimCommandBus::execute_natural_language`](src/core/bim.rs) with bilingual EN/ID full-building commands.
- **Expanded Deterministic AI Tool Registry (`23 -> 27` Tools) ([`src/core/agent_tools.rs`](src/core/agent_tools.rs))**:
  - Added `create_building`, `draw_bim_element` (`wall`, `column`, `beam`, `brace`, `footing`, `slab`, `roof`, `door`, `window`, `opening` using meter coordinates), `modify_bim_element` (`move`, `rotate`, `delete`, `resize_wall`, `resize_footing`, `resize_column`, `resize_beam`, `offset_wall`, `split_wall`, `trim_extend_walls`, `mirror`, `set_level_elevation`, `reinforce_host`, `reinforce_all`, `auto_detect_rooms`, `undo`, `redo`, `clear`), and `transform_building` (with optional IFCX `UserDelta` capture), and enriched `inspect_model` with wall/slab/footing samples and plan extents.
- **EigenThink WebGPU Prompting, Offline Fallback & ML Dataset Sync ([`spatial_workspace/commands.rs`](src/views/spatial_workspace/commands.rs), [`ai_assistant.rs`](src/views/ai_assistant.rs), [`generate_dataset.py`](ml/qwen35_geobim/generate_dataset.py))**:
  - Extended [`handle_webllm_reply`](src/views/spatial_workspace/commands.rs) multi-tool synthesis depth to `4`, anchored newly authored buildings onto `SpatialCanvasMode::EarthGlobe` inside [`apply_agent_tool_outcome`](src/views/spatial_workspace/commands.rs), added bilingual EN/ID few-shot building authoring examples to [`build_webllm_geobim_system_prompt`](src/views/spatial_workspace/commands.rs), expanded [`AiAssistantView`](src/views/ai_assistant.rs) offline NL triggers, and updated `REGISTERED_TOOLS` + SFT scenarios in [`generate_dataset.py`](ml/qwen35_geobim/generate_dataset.py) to all `27` tools.
- **Verification**: Updated [`test_v0874_headless_tool_registry_and_execution`](src/core/agent_tools.rs) & [`test_v0899_ifcxql_research_tools_20_to_23_and_low_profile_horizontal_island`](src/views/spatial_workspace/tests.rs) (`27` tools) and added [`test_v0906_eigenthink_building_authoring_and_modification_tools`](src/views/spatial_workspace/tests.rs).

### Update 5/10 (`v0.9.0.5` -> `v0.9.1`) — Real-World Earth Streamer (Live Geocoding, Open-Meteo DEM Contours & OSM Existing Buildings/Roads → IFCX 3D)
- **Pure-Rust Real-World Earth Streamer ([`src/core/gis/real_world_stream.rs`](src/core/gis/real_world_stream.rs), [`vector_layers.rs`](src/core/gis/vector_layers.rs), [`gis/mod.rs`](src/core/gis/mod.rs), [`core/mod.rs`](src/core/mod.rs))**:
  - Added [`RealWorldGeocodeHit`](src/core/gis/real_world_stream.rs), [`RealWorldSiteBundle`](src/core/gis/real_world_stream.rs), `parse_raw_lat_lon`, `search_offline_city_catalog`, `parse_nominatim_geocode_json`, `parse_open_meteo_elevation_to_tin` (watertight `TinSurfaceMesh` grid), `parse_overpass_osm_to_geobim` (converting OSM buildings into promotable `IfcxSpatialZone` parcels, highways into `IfcxRoadSegment`s, and waterways into `UrbanVectorFeature`s), offline geodetic fallback synthesis, and composable `eigengraph::gis::real_world_site` IFCX nodes.
- **Browser Geo Stream Bridge & Canvas Integration (`index.html`, [`web_bridge.rs`](src/core/web_bridge.rs), [`universal_canvas/mod.rs`](src/views/universal_canvas/mod.rs))**:
  - Added non-blocking `EigenGraphGeoStreamBridge` in `index.html` querying Nominatim, Open-Meteo `/v1/elevation`, and Overpass OSM (`overpass-api.de` + `overpass.kumi.systems` fallback) alongside [`GeoStreamEvent`](src/core/web_bridge.rs) polling and [`UniversalCanvasState::apply_real_world_site_bundle`](src/views/universal_canvas/mod.rs).
- **Dynamic Island `Real-World Earth` Tab, Ribbon Tile & Slash Commands ([`spatial_workspace/{mod.rs, types.rs, commands.rs, drawers.rs, ribbon_ui.rs}`](src/views/spatial_workspace/drawers.rs), [`app.rs`](src/app.rs))**:
  - Added Tab `2` (`Real-World Earth`) inside City Hub with address/coordinate search, `150m`–`500m` radius presets, `Fly & Load`, live DEM/OSM telemetry, and 1-click `Contours ON/OFF`, `Promote Building -> BIM`, and `Auto-Grade Cut/Fill Pad` shortcuts, plus the `Planning -> Site & GIS -> Real Earth` ribbon tile and `/real-earth` & `/load-site` commands.
- **Verification**: Added [`test_v0905_real_world_earth_streamer_dem_osm_and_ui`](src/views/spatial_workspace/tests.rs) verifying Nominatim/DEM/OSM parsing, IFCX node generation, `/real-earth` bundle hydration, and zero-overflow UI rendering across Desktop, Tablet, and Mobile.

### Update 4/10 (`v0.9.0.4` -> `v0.9.1`) — Prebuilt `Qwen3.5-9B` MLC WebGPU (`q4f16_1`/`q4f32_1` Auto-Fallback) & Live WASM Download Splash Screen
- **Zero-Setup Prebuilt `EigenThink` Runtime (`src/core/web_bridge.rs`, `index.html`, `src/views/spatial_workspace/commands.rs`)**:
  - Switched `EIGENTHINK_MODEL_ID` to `@mlc-ai/web-llm@0.2.89`'s official prebuilt `Qwen3.5-9B-q4f16_1-MLC` (with automatic fallback to `Qwen3.5-9B-q4f32_1-MLC` when `shader-f16` is absent), removing the requirement to train or upload custom weights to HuggingFace Hub before using local AI.
  - Enriched [`build_webllm_geobim_system_prompt`](src/views/spatial_workspace/commands.rs) with compact few-shot GeoBIM `<tool_call>` examples (`run_structural_audit`, `resize_column`, `query_ifcx_graph`).
- **Redesigned Architectural Splash Loading Screen (`index.html`)**:
  - Added a safe pass-through `.wasm` `window.fetch` stream progress wrapper feeding a Liquid-Glass blueprint splash card (`#loading_overlay`) with an animated pure-vector structural node-graph SVG emblem, capability pills (`WebGPU`, `WASM`, `IFCX 5`), live download stage & percentage (`#eg_load_bar_fill`, `#eg_load_pct`), transferred MB telemetry (`#eg_load_bytes`), and live `WebGPU Ready` / `WebGPU Required` status pill.
- **Verification**: Updated [`test_v0901_eigenthink_9b_single_model_streaming_think_strip_and_settings`](src/views/spatial_workspace/tests.rs) and verified `cargo check --lib`, targeted unit tests, and inline JS syntax in `index.html`.

### Update 3/10 (`v0.9.0.3` -> `v0.9.1`) — Hardened Colab Notebook for T4/L4/A100, `Qwen3_5ForConditionalGeneration` VLM Loader & Safe GPU Probe
- **Colab Runtime & Architecture Fixes ([`EigenThink_9B_Colab_QLoRA_MLC.ipynb`](ml/qwen35_geobim/EigenThink_9B_Colab_QLoRA_MLC.ipynb), [`train_eigenthink_9b_qlora.py`](ml/qwen35_geobim/train_eigenthink_9b_qlora.py), [`eval_eigenthink.py`](ml/qwen35_geobim/eval_eigenthink.py))**:
  - Removed hardcoded `gpuType: "A100"` lock from notebook metadata so Colab Free/Pro attaches `T4`, `L4`, or `A100` GPUs without falling back to CPU, and replaced raw `nvidia-smi` call with a safe `shutil.which` + `torch.cuda` probe.
  - Preserved Colab's preinstalled CUDA `torch` wheel, verified `qwen3_5` `transformers` support (with automatic GitHub fallback upgrade), and switched model loading to `AutoModelForImageTextToText` (`Qwen3_5ForConditionalGeneration`) with `AutoModelForCausalLM` fallback.
  - Enabled `gradient_checkpointing`, VRAM-adaptive batch/sequence sizing, CPU-safe FP16 LoRA merge (`device_map="cpu"`), CUDA-wheel-to-CPU fallback for `mlc-llm-nightly`, and `--conv-template qwen3_5 -> qwen2` fallback during `mlc_llm gen_config`.
  - Pushed the hardened notebook directly to the user's live Google Colab file (`1dKrbMKvgwk0_-TUYxv0rADlpb1RYStiT`).

### Update 2/10 (`v0.9.0.2` -> `v0.9.1`) — One-Click Google Colab / Kaggle Notebook for `EigenThink` 9B QLoRA, MLC WebGPU Compilation & HuggingFace Upload
- **Standalone Cloud GPU Notebook ([`EigenThink_9B_Colab_QLoRA_MLC.ipynb`](ml/qwen35_geobim/EigenThink_9B_Colab_QLoRA_MLC.ipynb))**:
  - Added an 8-cell ready-to-run Colab/Kaggle notebook covering GPU/disk diagnostics, HuggingFace auth (`HF_TOKEN` / `notebook_login()`), standalone embedded bilingual 23-tool dataset generation, 4-bit QLoRA training + FP16 merge (with `SKIP_FINE_TUNING = True` rapid base-model MLC WebGPU option), greedy schema/tool-call evaluation, Emscripten + `mlc_llm` `q4f16_1` WebGPU compilation (`EigenThink-Qwen3.5-9B-q4f16_1-webgpu.wasm`), model card generation, and automatic upload to `haridsirawan/EigenThink`.
- **ML Pipeline Documentation ([`ml/qwen35_geobim/README.md`](ml/qwen35_geobim/README.md))**:
  - Added the Colab/Kaggle Quickstart section documenting `HF_TOKEN` setup and smoke-test/QLoRA execution.

### Update 1/10 (`v0.9.0.1` -> `v0.9.1`) — Zero-Config `EigenThink` (`Qwen 3.5 9B` Local WebGPU on HuggingFace Hub), Simplified Settings, Streaming Worker & QLoRA/MLC Pipeline
- **Single Built-In `EigenThink` Local WebGPU Bridge (`src/core/web_bridge.rs`, `index.html`)**:
  - Consolidated `WEBLLM_PRESETS` into a single zero-config canonical model [`EIGENTHINK_MODEL_ID`](src/core/web_bridge.rs) (`EigenThink-Qwen3.5-9B-q4f16_1-MLC`) hosted on HuggingFace Hub (`haridsirawan/EigenThink`), with normalized preference migration (`webllm_load_prefs`) and 1-click [`webllm_load_eigenthink`](src/core/web_bridge.rs), [`webllm_interrupt_chat`](src/core/web_bridge.rs), and [`webllm_clear_cache`](src/core/web_bridge.rs).
  - Upgraded `EigenGraphWebLlmBridge` in `index.html` with WebGPU `shader-f16` & `maxBufferSize` diagnostics, IndexedDB cache detection, throttled `stream: true` token streaming (`chat_delta`), `interrupt`, and `clear_cache` worker handlers.
  - Added [`strip_qwen_think_blocks`](src/core/web_bridge.rs) (handling closed and unclosed streaming `<think>` blocks) and trailing-comma JSON recovery inside [`parse_webllm_geobim_tool_calls`](src/core/web_bridge.rs).
- **Simplified Settings & Zero-Friction Dynamic Island UX (`src/views/settings.rs`, `src/views/spatial_workspace/{types.rs, mod.rs, commands.rs, island_ui.rs}`, `src/app.rs`)**:
  - Hid external Cloud API controls (`SHOW_EXTERNAL_API_SETTINGS = false`), removed preset dropdowns and custom HuggingFace/WASM URL fields, and defaulted WebGPU-capable browsers to `EigenThink 9B` with a clean `Load EigenThink` / `Unload` / `Clear Cache` panel.
  - Added first-prompt auto-load (`webllm_pending_prompt`) that downloads/initializes `EigenThink` and automatically executes the queued prompt once ready, inline Dynamic Island WebGPU progress bar + live streamed `<think>`-filtered preview + `Stop` interrupt button, `/eigenthink` slash command, and automatic `EigenAI Pro` fallback on non-WebGPU runtimes.
- **End-to-End `EigenThink` QLoRA & MLC WebGPU Pipeline (`ml/qwen35_geobim/`)**:
  - Added bilingual (English + Indonesian) 23-tool dataset generator ([`generate_dataset.py`](ml/qwen35_geobim/generate_dataset.py)), 4-bit QLoRA training & merge script ([`train_eigenthink_9b_qlora.py`](ml/qwen35_geobim/train_eigenthink_9b_qlora.py)), schema/tool-call evaluator ([`eval_eigenthink.py`](ml/qwen35_geobim/eval_eigenthink.py)), [`requirements.txt`](ml/qwen35_geobim/requirements.txt), and [`build_mlc_webgpu_9b.sh`](ml/qwen35_geobim/build_mlc_webgpu_9b.sh) targeting `haridsirawan/EigenThink`.
- **Verification**: Updated `test_v0898_webllm_qwen35_bridge_and_settings_consolidation` and added [`test_v0901_eigenthink_9b_single_model_streaming_think_strip_and_settings`](src/views/spatial_workspace/tests.rs) verifying `EigenThink` constants, `<think>` stripping, `/eigenthink` fallback, and zero-overflow responsive Settings & Dynamic Island layouts.

---

## [0.9.0] — 2026-12-01

### Update 10/10 (`v0.9.0` Milestone Release) — Version Release, PWA Cache Refresh, `About` Catalog & Full Native/WASM Verification
- **Release Alignment**: Bumped `Cargo.toml` version (`0.8.9` -> `0.9.0`), refreshed [`sw.js`](sw.js) PWA cache key (`eigengraph-pwa-v0.9.0`), added the 21st `IFCXQL` & Local WebGPU WebLLM (Qwen 3.5) Research Workbench entry to `Settings -> About EigenGraph` ([`src/views/settings.rs`](src/views/settings.rs)), and documented Phase 90 in [`docs/IFCX Earth.md`](docs/IFCX%20Earth.md).
- **Full Milestone Verification**: Verified full native unit test suite (`cargo test --lib`), WebAssembly check (`cargo check --bin eigengraph --target wasm32-unknown-unknown`), and `wasm32` release build (`cargo build --bin eigengraph --target wasm32-unknown-unknown --release`) cleanly prior to pushing to `origin main` for Cloudflare Workers deployment.

### Update 9/10 (`v0.8.9.9` -> `v0.9.0`) — Low-Profile Horizontal-Slide Dynamic Island, `IFCXQL` Graph Query Engine & Native Research Tools `#20`–`#23`
- **Low-Profile Horizontal-Slide Dynamic Island ([`island_ui.rs`](src/views/spatial_workspace/island_ui.rs), [`ribbon_ui.rs`](src/views/spatial_workspace/ribbon_ui.rs), [`drawers.rs`](src/views/spatial_workspace/drawers.rs), [`mod.rs`](src/views/spatial_workspace/mod.rs))**:
  - Introduced shared [`horizontal_slide_tray`](src/views/spatial_workspace/island_ui.rs) with crisp 5 px horizontal scrollbars (matching the middle toolbox style) and converted Slash Commands (`/`), Context Picker (`@`), Agent Session History, Narrow `width_first_pair` cards, Variant Sets, and `IFCXQL` hit cards into sideways-sliding card strips.
  - Lowered default vertical caps (`expand_max_h`, `panel_max_h`, `chat_h`) so menus stay compact along the bottom without rising up to obscure the 3D WebGPU Earth/BIM canvas, while adding a 1-click **Tall / Compact** toggle pill (`island_height_expanded`) and `/island-height`.
- **`IFCXQL` Deterministic Graph Query & Provenance Audit ([`src/core/ifcx.rs`](src/core/ifcx.rs), [`src/core/mod.rs`](src/core/mod.rs))**:
  - Added [`IfcxQueryFilter`](src/core/ifcx.rs), [`IfcxQueryHit`](src/core/ifcx.rs), [`IfcxQueryResult`](src/core/ifcx.rs) (`to_csv`, `to_summary`), [`parse_ifcxql_expression`](src/core/ifcx.rs), and [`IfcxDocument::query_graph`](src/core/ifcx.rs) with `IfcBuildingStorey` ancestry lookup and 16-hex SHA-256 canonical document provenance prefix.
  - Added the `IFCXQL` sub-tab (`Layer Stack | Variant Sets | Sweep | IFCXQL`) inside `Project Browser -> IFCX Stack` and `/ifcxql`.
- **Native Research Tools `#20`–`#23` ([`src/core/agent_tools.rs`](src/core/agent_tools.rs), [`commands.rs`](src/views/spatial_workspace/commands.rs))**:
  - Registered `query_ifcx_graph`, `manage_ifcx_stack`, `manage_ifcx_variants`, and `run_parametric_sweep` (`TOOL_NAMES.len() == 23`) and wired [`ToolResearchCommand`](src/core/agent_tools.rs) into the shared [`apply_agent_tool_outcome`](src/views/spatial_workspace/commands.rs) router for both **Gemini Cloud** and **Local WebGPU WebLLM (Qwen 3.5)**.
- **Verification**: Added [`test_v0899_ifcxql_research_tools_20_to_23_and_low_profile_horizontal_island`](src/views/spatial_workspace/tests.rs) verifying Tools `#20`–`#23`, `IFCXQL` deterministic graph query & SHA-256 provenance, Qwen 3.5 tool routing, and `<= 360px` low-profile / zero-overflow Dynamic Island rendering across Desktop, Tablet, and Mobile.

### Update 8/10 (`v0.8.9.8` -> `v0.9.0`) — Monorepo WebLLM Local WebGPU (Qwen 3.5 GeoBIM) Bridge & Unified AI Configuration in `Settings`
- **Monorepo ML Guardrails (`.gitignore`, `.github/workflows/deploy.yml`, [`ml/qwen35_geobim/README.md`](ml/qwen35_geobim/README.md))**:
  - Ignored Python virtual environments, checkpoints, raw datasets, and MLC `.wasm`/`.safetensors`/`.bin` weight shards under `ml/**` so heavy fine-tuning assets stay on local SSD / HuggingFace Hub outside Git & Google Drive.
  - Added `paths-ignore: ["ml/**"]` to `.github/workflows/deploy.yml` so ML iterations do not trigger Rust/WASM Cloudflare Workers builds.
- **Browser WebGPU WebLLM Worker Bridge (`index.html`, [`src/core/web_bridge.rs`](src/core/web_bridge.rs))**:
  - Added `EigenGraphWebLlmBridge` in `index.html` running `@mlc-ai/web-llm@0.2.87` inside an ES Module Web Worker with IndexedDB caching, VRAM load/unload progress streaming, and custom fine-tuned HuggingFace Qwen 3.5 MLC URL + WebGPU `.wasm` overrides.
  - Added `WEBLLM_PRESETS` (`Qwen3.5-2B-q4f16_1-MLC`, `Qwen3.5-4B-q4f16_1-MLC`, `Qwen3.5-0.8B-q4f16_1-MLC`, `Qwen2.5-3B`, `Llama-3.2-3B`), `WebLlmEngineSnapshot`, `WebLlmConfigPrefs`, `webllm_send_messages`, `webllm_poll_responses`, and deterministic [`parse_webllm_geobim_tool_calls`](src/core/web_bridge.rs) supporting Qwen `<tool_call>` blocks and fenced JSON envelopes.
- **Agent Model Routing & Dynamic Island Cleanup ([`types.rs`](src/views/spatial_workspace/types.rs), [`mod.rs`](src/views/spatial_workspace/mod.rs), [`commands.rs`](src/views/spatial_workspace/commands.rs), [`ribbon_ui.rs`](src/views/spatial_workspace/ribbon_ui.rs), [`island_ui.rs`](src/views/spatial_workspace/island_ui.rs), [`settings.rs`](src/views/settings.rs), [`app.rs`](src/app.rs))**:
  - Added `AgentModelChoice::WebLlmLocal`, `build_webllm_geobim_system_prompt`, `poll_webllm_replies`, shared [`apply_agent_tool_outcome`](src/views/spatial_workspace/commands.rs) deterministic solver routing, and `/model webllm`, `/webllm`, `/webllm-load`, `/webllm-unload` slash commands.
  - Removed the `Configure Gemini API Key` (`Lock`), `Agent Mode / Planning` (`SlidersPanel`), and `AI Model / EigenAI Pro` (`Bot`) utility icons from both Dynamic Island bars (`ribbon_ui.rs` and `island_ui.rs`), consolidating all AI Engine, Agent Execution Policy (`Planning` / `Fast`), Gemini API Key / Custom Model ID / Native Tools, and Local WebGPU Qwen 3.5 controls into **Settings -> Workspace Settings -> AI COPILOT, AGENT MODE & LOCAL WEBLLM (QWEN 3.5)**.
- **Verification**: Added [`test_v0898_webllm_qwen35_bridge_and_settings_consolidation`](src/views/spatial_workspace/tests.rs) verifying WebLLM/Gemini exclusivity, Qwen `<tool_call>` + JSON tool parsing, preferences round-trip, deterministic solver dispatch, and responsive `SettingsView` + Dynamic Island layout across Desktop & Mobile.

### Update 7/10 (`v0.8.9.7` -> `v0.9.0`) — Parametric Experiment Sweep Runner (`eigengraph::ifcx::experiment_sweep`), Live Sensitivity Curve & Publication Exports (`.ifcx` / `.csv` / `.tex` / `.svg`)
- **Parametric Experiment Sweep Core Engine (`src/core/{ifcx.rs, mod.rs}`)**:
  - Registered `ns::EG_EXPERIMENT_SWEEP` (`"eigengraph::ifcx::experiment_sweep"`), [`ExperimentSweepParameter`](src/core/ifcx.rs) (`ColumnSizeScale`, `BeamDepthScale`, `DamageRetentionLambda`, `SlabThicknessMm`), [`ExperimentSweepConfig`](src/core/ifcx.rs), [`ExperimentSweepPoint`](src/core/ifcx.rs), [`ExperimentSweepReport`](src/core/ifcx.rs), and [`run_parametric_experiment_sweep`](src/core/ifcx.rs) with [`evaluate_bim_variant_metrics_with_lambda`](src/core/ifcx.rs).
  - Implemented `to_ifcx_document`, `extract_experiment_sweep`, `to_csv`, `to_latex` (`booktabs`), and pure-vector SHA-256-sealed `to_svg_chart` (0% raster).
- **Universal Canvas, `Sweep` Sub-Tab, Export Hub & Slash Commands (`src/views/universal_canvas/mod.rs`, `src/app.rs`, `src/views/spatial_workspace/{types.rs, commands.rs, drawers.rs, ribbon_ui.rs}`)**:
  - Added the `Sweep` sub-tab (`Layer Stack | Variant Sets | Sweep`) inside `Project Browser -> IFCX Stack` featuring parameter presets, `Start`/`End`/`Steps` controls, `Run Sweep`, live dual-curve `Min EigenGate` vs `Max DCR%` plot, and per-step ledger.
  - Consolidated `Sweep .ifcx`, `Sweep CSV`, `Sweep LaTeX`, and `Sweep Chart` into `RibbonCategoryTab::Export -> Data & Reports`, wired file saving + `.ifcx` auto-import hydration in `src/app.rs`, and added `/sweep`, `/sweep-ifcx`, `/sweep-csv`, `/sweep-latex`, and `/sweep-svg`.
- **Verification**: Added [`test_v0897_parametric_experiment_sweep_ifcx_exports_and_responsive_ui`](src/views/spatial_workspace/tests.rs) verifying `ColumnSizeScale` & `DamageRetentionLambda` sweeps, IFCX round-trip, CSV/LaTeX/SVG outputs, and zero horizontal overflow across Desktop, Tablet, and Mobile.

### Update 6/10 (`v0.8.9.6` -> `v0.9.0`) — 1-Click Apply Retrofit (`Delta .ifcx` + `EigenGate -> EigenFlow` Validation) & Unified `Export` Ribbon Tab Beside `Industrialization`
- **1-Click Retrofit Delta Application & Before/After Validation (`src/core/{eigengate.rs, mod.rs}`, `src/views/universal_canvas/mod.rs`, `src/app.rs`, `src/views/spatial_workspace/{drawers.rs, types.rs, commands.rs}`)**:
  - Added [`RetrofitDeltaValidationReport`](src/core/eigengate.rs) and [`apply_eigengate_retrofit_to_bim`](src/core/eigengate.rs) supporting `SectionUpgrade25Pct`, `SectionUpgrade50Pct`, and `AddParallelTieOrBrace` (including structural `EG-TieBrace` member insertion).
  - Added [`UniversalCanvasState::apply_eigengate_retrofit_as_delta_ifcx`](src/views/universal_canvas/mod.rs) stacking a sparse non-destructive `EngineeringOverlay` delta into `ifcx_stage_stack`, registering a comparative variant in `ifcx_variant_set`, and running Before/After EigenGate + EigenFlow Cascade validation.
  - Added `"Apply Delta"` buttons beside `"Test P1"`, an inline **Before -> After Delta Validation** scorecard with `Open IFCX Stack` / `Variant Matrix` shortcuts in [`EigenFlow Studio`](src/views/spatial_workspace/drawers.rs), and `/apply-retrofit`.
- **Unified `Export` Ribbon Hub Beside `Industrialization` (`src/views/spatial_workspace/{types.rs, ribbon_ui.rs, island_ui.rs, commands.rs}`)**:
  - Added `RibbonCategoryTab::Export` (`AppIcon::UploadImport`) immediately to the right of `Industrialization` on Row A (11 category icons total, `deck_w >= 795.0`) and `/export-tab`.
  - Consolidated all scattered IFCX, `.eigen.json`, Stage/Variant (`.ifcx`/`.csv`/`.tex`), Analysis IFCX, Archival Pure-Vector Sheets (`S-000`, `S-100`, `S-103`, `S-104`, `S-114`–`S-118`), and BBS/CutList/Permit exports into 5 clean groups under `RibbonCategoryTab::Export`.
- **Verification**: Updated `test_v0862` for 11 Ribbon tabs and added [`test_v0896_retrofit_delta_validation_and_unified_export_ribbon_tab`](src/views/spatial_workspace/tests.rs) verifying non-destructive Retrofit Delta rollback, Before/After cascade metrics, and zero horizontal overflow across Desktop, Tablet, and Mobile.

### Update 5/10 (`v0.8.9.5` -> `v0.9.0`) — IFCX Variant Sets (`eigengraph::ifcx::variant_set`), 1-Click 3D Design Switching & Research Benchmark Matrix (`.ifcx` / `.csv` / `.tex`)
- **IFCX Variant Sets Core Engine (`src/core/{ifcx.rs, mod.rs}`)**:
  - Registered `ns::EG_VARIANT_SET` (`"eigengraph::ifcx::variant_set"`), [`IfcxVariantMetrics`](src/core/ifcx.rs), [`IfcxVariantOption`](src/core/ifcx.rs), [`IfcxVariantSet`](src/core/ifcx.rs), [`evaluate_bim_variant_metrics`](src/core/ifcx.rs) (evaluating EigenGate redundancy, LRFD DCR%, EigenFlow cascade verdict, SNI 1726 modal $T_1$, concrete/steel quantities, USD cost, and embodied $\text{tCO}_2\text{e}$), single-file multi-variant `.ifcx` composition & extraction (`compose_into_ifcx_document`, `extract_variant_set`), and publication-ready `to_comparison_csv` & `to_comparison_latex` (`booktabs`) exporters.
- **Universal Canvas Variant Suite & Persistence (`src/views/universal_canvas/{types.rs, mod.rs}`, `src/app.rs`)**:
  - Added `ifcx_variant_set` to [`UniversalCanvasState`](src/views/universal_canvas/mod.rs) and [`UnifiedWorkspaceArchive`](src/views/universal_canvas/types.rs), with `ensure_ifcx_variant_baseline`, `capture_ifcx_variant`, `generate_research_variant_suite` (controlled 5-option structural research suite), transactional `switch_ifcx_variant`, and `.ifcx` / `.csv` / `.tex` export + auto-import hydration in `src/app.rs`.
- **`Variant Sets` Sub-Tab & Research Slash Commands (`src/views/spatial_workspace/{mod.rs, types.rs, commands.rs, drawers.rs}`)**:
  - Added the `Layer Stack | Variant Sets` switcher inside `Project Browser -> IFCX Stack` with `+ Capture`, `+ Research Suite`, `Variants .ifcx`, `CSV`, `LaTeX`, `Switch 3D`, and color-coded structural/cascade/carbon badges, plus `/variants`, `/variant-suite`, `/variant-capture`, `/variant-ifcx`, `/variant-csv`, and `/variant-latex` slash commands.
- **Verification**: Added [`test_v0895_ifcx_variant_sets_research_matrix_exports_and_responsive_ui`](src/views/spatial_workspace/tests.rs) verifying controlled physics evaluation, 1-click 3D variant switching & rollback, single-file multi-variant `.ifcx` round-trip, CSV/LaTeX exports, `.eigen.json` persistence, and zero horizontal overflow across Desktop, Tablet, and Mobile.

### Update 4/10 (`v0.8.9.4` -> `v0.9.0`) — Interactive IFCX Multi-Layer Stage Stack (USD-Style Composition, Sparse Delta Capture, Mute/Solo/Reorder & Flatten/Delta Export)
- **IFCX Multi-Layer Stage Stack Core (`src/core/{ifcx.rs, mod.rs}`)**:
  - Registered `ns::EG_LAYER_STACK` (`"eigengraph::ifcx::layer_stack"`), [`IfcxStageLayerKind`](src/core/ifcx.rs) (`BaseModel`, `Drafting2D`, `CityContext`, `EngineeringOverlay`, `UserDelta`, `ExternalReference`), [`IfcxStageLayerEntry`](src/core/ifcx.rs), and [`IfcxStageStack`](src/core/ifcx.rs) with `ensure_base_layer`, `push_layer`, `toggle_mute`, `solo_layer`, `unmute_all`, `toggle_lock`, `move_layer_up`/`move_layer_down`, `cycle_ghost_opacity`, `remove_layer` (lock-protected), [`IfcxStageStack::compute_delta_document`](src/core/ifcx.rs), `compose_active_stage`, `export_flattened_document`, and `export_active_delta_document`.
- **Universal Canvas Stage Stack & `.eigen.json` Persistence (`src/views/universal_canvas/{types.rs, mod.rs}`, `src/app.rs`)**:
  - Added `ifcx_stage_stack` to [`UniversalCanvasState`](src/views/universal_canvas/mod.rs) and [`UnifiedWorkspaceArchive`](src/views/universal_canvas/types.rs), with `sync_ifcx_base_layer`, `capture_ifcx_delta_layer`, `capture_drafting_2d_stage_layer`, `stack_external_ifcx_layer`, `apply_composed_ifcx_stage_to_bim`, `export_flattened_stage_ifcx`, and `export_active_layer_delta_ifcx`.
  - Wired `export_flattened_ifcx` / `export_delta_ifcx` file saves and automatic external `.ifcx` layer stacking in `src/app.rs`.
- **Project Browser `IFCX Stack` Tab, Ribbon Tile & Slash Commands (`src/views/spatial_workspace/{mod.rs, types.rs, commands.rs, ribbon_ui.rs, drawers.rs}`)**:
  - Added Tab `2` (`IFCX Stack`) inside `Project Browser` (moving `Vault` to Tab `3`) featuring `+ Delta`, `+ 2D Layer`, `Unmute All`, `Apply Stack`, `Flatten .ifcx`, `Delta .ifcx`, priority-ordered `L{idx}` layer cards (`Live`/`Muted`, `Solo`, `Lock`, `Up`/`Dn`, ghost opacity `100%`/`60%`/`30%`, `Del`), and named delta capture.
  - Added the `"IFCX Stack"` tile in `Drafting -> Layers` and `/ifcx-stack`, `/delta-layer`, `/flatten-ifcx`, `/stage-delta-ifcx` slash commands.
- **Verification**: Added [`test_v0894_ifcx_multi_layer_stage_stack_delta_composition_and_responsive_ui`](src/views/spatial_workspace/tests.rs) verifying sparse delta capture, mute/unmute BIM rollback, flatten/delta exports, `.eigen.json` persistence, and zero horizontal overflow across Desktop, Tablet, and Mobile.

### Update 3/10 (`v0.8.9.3` -> `v0.9.0`) — IFCX-Native 2D Drafting & Layer Schema (`eigengraph::drafting::sketch_2d`), Spatial DXF Retirement, Row A Icon Spacing & IFCX-First Policy
- **IFCX-Native 2D Drafting & Layer Schema (`src/core/{ifcx.rs, mod.rs}`, `src/views/universal_canvas/mod.rs`, `src/app.rs`)**:
  - Registered `ns::EG_DRAFTING_SKETCH_2D` (`"eigengraph::drafting::sketch_2d"`) with `IfcxDraftingLayer`, `IfcxDraftingShape2D`, `IfcxDraftingEntity2D`, and `IfcxDraftingSketchOverlay`, plus `IfcxStage::compose_with_drafting_sketch_overlay` and `IfcxDocument::extract_drafting_sketch_overlay`.
  - Added lossless round-trip on `UniversalCanvasState` (`build_ifcx_drafting_overlay`, `apply_ifcx_drafting_overlay`, `export_drafting_ifcx`), embedded drafting layers/entities into `export_vg_filtered_ifcx`, and auto-restored 2D drafting layers & entities on `.ifcx` import in `src/app.rs`.
- **Spatial DXF Retirement & IFCX-First Policy (`AGENTS.md`, `src/core/agent_tools.rs`, `src/views/spatial_workspace/{types.rs, commands.rs, ribbon_ui.rs, drawers.rs}`)**:
  - Removed `UniversalCanvasState::export_cad_dxf`, replaced Spatial DXF export triggers (`Draft .ifcx` in Ribbon, `Drafting .ifcx` in `Layers / VG`, `/export-drafting-ifcx` slash command, and `ToolCadLayerCommand::ExportDraftingIfcx` in Gemini Tool #17), and locked the **100% IFCX-First Data Format Policy** in `AGENTS.md`.
- **Dynamic Island Row A & Resting Icon Spacing Polish (`src/views/spatial_workspace/{ribbon_ui.rs, island_ui.rs}`)**:
  - Increased horizontal `item_spacing.x` from `3.0 px` to `6.0 px` across Row A (`Vault`, `Save`, `Undo`, `Redo`, `3D`, `Project Browser`, `Properties`, 10 AEC category tabs, and right utilities including `Settings`) and resting Dynamic Island icon rows, raising the horizontal scroll breakpoint to `deck_w >= 760.0` so tablets stay zero-overflow.
- **Verification**: Updated VG/Drafting/Tool #17 tests and added [`test_v0893_ifcx_drafting_roundtrip_dxf_retirement_and_row_a_icon_spacing`](src/views/spatial_workspace/tests.rs).

### Update 2/10 (`v0.8.9.2` -> `v0.9.0`) — Icon-Only AEC Lifecycle Category Tabs Beside `Properties` on Row A
- **Unified Row A Icon Strip (`src/views/spatial_workspace/ribbon_ui.rs`)**:
  - Consolidated all 10 AEC Engineering Lifecycle category tabs (`Planning`, `Drafting`, `Modeling`, `Scheduling`, `Budgeting`, `Sustainability`, `Facility`, `Safety`, `Construction`, `Industrialization` via `RibbonCategoryTab::icon()`) into compact icon-only buttons immediately to the right of the `Properties` (`AppIcon::SlidersPanel`) icon on Row A, removing the separate Row B text-tab bar.
  - Added a width-adaptive horizontal `ScrollArea` on narrow/mobile viewports (`deck_w < 660.0`) so Row A stays completely single-line with zero horizontal overflow across Desktop, Tablet, and Mobile while reducing expanded Dynamic Island height.

### Update 1/10 (`v0.8.9.1` -> `v0.9.0`) — Compact Icon-Only `Project Browser` & `Properties` Triggers Beside `3D Isometric Earth`
- **Row A Compact Icon Cluster (`src/views/spatial_workspace/ribbon_ui.rs`)**:
  - Replaced the centered `Project Browser` and `Properties` text pills on Row A with crisp icon-only buttons (`AppIcon::Layers` and `AppIcon::SlidersPanel`) positioned directly to the right of the `Default 3D Isometric Earth / BIM View` (`AppIcon::Cube3D`) button across Desktop, Tablet, and Mobile viewports, freeing horizontal breathing room on Row A while preserving VG filter amber highlighting and dynamic selection tooltips.

## [0.8.9] — 2026-11-28

### Update 10/10 (`v0.8.9` Milestone Release) — Native Gemini Tools #18–#19, Cascade IFCX/Sheet `S-104` Parity & Release `v0.8.9`
- **Native Gemini Engineering Tools #18 & #19 (`src/core/{agent_tools.rs, mod.rs}`, `src/views/spatial_workspace/commands.rs`)**:
  - Registered `"run_eigengate_n2_sensitivity"` (Woodbury `N-2` mechanism screening + $\Delta\text{ARI}/\text{Ton}$ sensitivity ranking) and `"run_eigenflow_cascade"` (sequential `N-1 -> N-k` collapse cascade + UFC DIF) in [`TOOL_NAMES`](src/core/agent_tools.rs) (19 native tools total), [`gemini_function_declarations()`](src/core/agent_tools.rs), and [`execute_headless_tool_with_city`](src/core/agent_tools.rs).
  - Wired `outcome.eigenflow_command` inside [`SpatialWorkspaceState::handle_gemini_reply`](src/views/spatial_workspace/commands.rs) and surfaced live Cascade & EigenGate Sensitivity telemetry in [`SpatialWorkspaceState::build_gemini_copilot_system_prompt`](src/views/spatial_workspace/commands.rs).
- **IFCX & Archival Sheet `S-104` Cascade Parity (`src/core/{eigenflow.rs, vector_dossier.rs}`)**:
  - Enriched [`EigenFlowIfcxOverlay`](src/core/eigenflow.rs) (`eigengraph::eigenflow`) with `cascade_waves_count`, `cascade_failed_elements`, `cascade_damage_ratio_pct`, `cascade_ufc_dif`, and `cascade_verdict`.
  - Updated pure-vector Sheet `S-104` ([`build_eigenflow_nonlinear_annex_svg`](src/core/vector_dossier.rs)) to embed `report.cascade.summary_verdict`.
- **Milestone Verification & Release (`v0.8.9`)**:
  - Bumped platform version to `0.8.9` in [`Cargo.toml`](Cargo.toml), [`About EigenGraph`](src/views/settings.rs), [`docs/CHANGELOG.md`](docs/CHANGELOG.md), and [`docs/IFCX Earth.md`](docs/IFCX%20Earth.md).
  - Verified full native test suite (`cargo test --lib`) plus `wasm32-unknown-unknown` check and release build before deploying to `origin main`.

### Update 9/10 (`v0.8.8.9` -> `v0.8.9`) — Interactive EigenFlow Cascade & Retrofit Studio Tab, 3D Multi-Wave Overlays, Live Properties Failure Trigger & `/eigenflow-cascade` Slash Commands
- **Dynamic Island `Cascade & Retrofit` Studio Tab (`src/views/spatial_workspace/{mod.rs, drawers.rs}`)**:
  - Expanded [`EigenFlow Studio`](src/views/spatial_workspace/drawers.rs) to 3 tabs (`Woodbury P1->P2`, `Pushover & ADRS`, `Cascade & Retrofit`) featuring a `Wave Prev` / `Wave Next` scrubber, UFC DIF & verdict badges, clickable wave pills, and the ranked EigenGate Sensitivity & Retrofit Advisor table with 1-click `"Test P1"` testing.
- **3D WebGPU & CPU Fallback Multi-Wave Cascade Rendering (`src/views/webgpu_earth/{mesh_builders.rs, mod.rs}`, `src/views/universal_canvas/{mod.rs, render_layers.rs}`)**:
  - Updated [`EigenFlowGpuInput`](src/views/webgpu_earth/mesh_builders.rs), [`build_rtc_eigenflow_mesh`](src/views/webgpu_earth/mesh_builders.rs), GPU revision hashing, and [`paint_cpu_eigenflow_fallback`](src/views/universal_canvas/render_layers.rs) to display progressive `Wave 1+` cascade struts and octants (`P1` crimson -> `Wave 1` orange -> `Wave 2+` violet) in 3D.
- **1-Click `Simulate Failure (EigenFlow)` & Slash Commands (`src/views/spatial_workspace/{smart_popup.rs, types.rs, commands.rs}`)**:
  - Added `"Simulate Failure (EigenFlow)"` inside `Live Properties` / Smart Inspector for Columns and Beams, and registered `/eigenflow-cascade` & `/retrofit-advisor` in `SLASH_COMMANDS`.
- **Verification**: Added [`test_v0889_eigenflow_cascade_tab_retrofit_advisor_and_slash_commands`](src/views/spatial_workspace/tests.rs) and verified `cargo check --lib` alongside targeted WebGPU/UI regression suites.

### Update 8/10 (`v0.8.8.8` -> `v0.8.9`) — EigenFlow Sequential Cascade (`N-1 -> N-k` + UFC DIF), EigenGate Spectral Sensitivity & Uniform Dynamic Island Margins
- **Uniform Symmetric Dynamic Island Padding (`src/views/spatial_workspace/{island_ui.rs, drawers.rs, smart_popup.rs}`)**:
  - Normalized Dynamic Island capsule, Embedded Panel, Prompt Composer, Project Browser, Live Properties, and Smart Inspector padding to equal `Margin::same(...)` edges (`left == right == top == bottom`) with matched inner widths so spacing is crisp and symmetric on every side.
- **EigenFlow Sequential Progressive Collapse Cascade (`src/core/eigenflow.rs`)**:
  - Added [`EigenFlowCascadeVerdict`](src/core/eigenflow.rs), [`EigenFlowCascadeWave`](src/core/eigenflow.rs), [`EigenFlowCascadeReport`](src/core/eigenflow.rs), and [`evaluate_eigenflow_cascade`](src/core/eigenflow.rs) (also embedded in `EigenFlowStudioReport::cascade`), simulating sequential multi-wave Woodbury load redistribution (`N-1 -> N-2 -> ... -> N-k`) with UFC 4-023-03 Dynamic Increase Factor (DIF) and deterministic `Arrested` / `PartialCollapse` / `GlobalMechanism` verdicts.
- **EigenGate Spectral Sensitivity & Optimal Retrofit Advisor (`src/core/eigengate.rs`, `src/core/mod.rs`)**:
  - Added [`RetrofitStrategyKind`](src/core/eigengate.rs), [`EigenGateRetrofitCandidate`](src/core/eigengate.rs), [`EigenGateSensitivityReport`](src/core/eigengate.rs), and [`EigenGateEngine::evaluate_sensitivity_and_retrofit_advisor`](src/core/eigengate.rs) to rank optimal `+25%` / `+50%` section upgrades and parallel tie/brace additions by `delta_ARI / ton`.
- **Verification**: Added deterministic unit tests across `core::eigenflow`, `core::eigengate`, and `views::spatial_workspace` (`test_v0888_*`) and verified responsive zero-overflow stability across Desktop, Tablet, and Mobile viewports.

### Update 7/10 (`v0.8.8.7` -> `v0.8.9`) — Remove Floating Checkmark Above Dynamic Island, DXF `BYLAYER` ACI Parity & CAD Slash Commands
- **Clean Resting Dynamic Island Surface (`src/views/spatial_workspace/{island_ui.rs, ribbon_ui.rs}`)**:
  - Removed the floating green checkmark / alert icon row above the resting Dynamic Island capsule (`island_ui.rs`) so the HUD remains visually distraction-free while preserving internal `recent_trace_chips` diagnostics.
  - Added amber VG filter state accenting on the Row A `Project Browser` pill and mobile icon button whenever BIM categories are hidden or locked (`ribbon_ui.rs`).
- **AutoCAD AC1015 DXF `BYLAYER` (`62 / 256`) & Table Merge Parity (`src/views/universal_canvas/mod.rs`)**:
  - Updated [`UniversalCanvasState::export_cad_dxf`](src/views/universal_canvas/mod.rs) to emit DXF group `62 = 256` (`BYLAYER`) for CAD entities when `color_by_layer` is active (or explicit entity ACI color otherwise) and merge overlapping CAD layer table colors/flags seamlessly.
- **Drafting & Layer Standard Slash Commands (`src/views/spatial_workspace/{types.rs, commands.rs}`)**:
  - Added `/bylayer`, `/preset-aia`, and `/preset-iso` to [`SLASH_COMMANDS`](src/views/spatial_workspace/types.rs) and wired execution inside [`execute_spatial_input`](src/views/spatial_workspace/commands.rs).
- **Verification**: Added [`test_v0887_hide_floating_checkmark_dxf_bylayer_aci_and_cad_slash_commands`](src/views/spatial_workspace/tests.rs) and verified `cargo check --lib` alongside targeted DXF/HUD regression tests.

### Update 6/10 (`v0.8.8.6` -> `v0.8.9`) — AIA/ISO 13567 CAD Layer Presets, SVG `ByLayer` Parity, Drafting Ribbon `ByLayer` Toggle & Extended Tool #17
- **AIA & ISO 13567 Drafting Layer Standards (`src/views/universal_canvas/{types.rs, mod.rs}`)**:
  - Added [`CadLayerStandardPreset`](src/views/universal_canvas/types.rs) (`AiaStructural`, `Iso13567`) and idempotent [`VisibilityGraphicsState::apply_standard_preset`](src/views/universal_canvas/types.rs) to populate standard BIM/CAD discipline layers non-destructively.
  - Updated [`UniversalCanvasState::export_svg`](src/views/universal_canvas/mod.rs) to emit active `ByLayer` stroke colors when `visibility_graphics.color_by_layer` is enabled.
- **Drafting Ribbon & `Layers / VG` Preset Controls (`src/views/spatial_workspace/{ribbon_ui.rs, drawers.rs}`)**:
  - Added a `"ByLayer"` toggle tile inside the `Drafting -> Layers` ribbon group and `+ AIA` / `+ ISO 13567` quick-apply preset pills inside the `Layers / VG` drawer header.
- **Extended Gemini Tool #17 & Copilot Telemetry (`src/core/agent_tools.rs`, `src/views/spatial_workspace/commands.rs`)**:
  - Extended `"manage_cad_layers"` (`ToolCadLayerCommand`) with `SetByLayer`, `IsolateLayer`, `ShowAllLayers`, `DeleteLayer` (protecting `"0-Sketch"`), and `ApplyPreset`, wired through `handle_gemini_reply`, and surfaced `ByLayer=...` telemetry in `build_gemini_copilot_system_prompt`.
- **Verification**: Added [`test_v0886_cad_presets_svg_bylayer_and_extended_tool17`](src/views/spatial_workspace/tests.rs) and verified `cargo check --lib` plus targeted unit tests.

### Update 5/10 (`v0.8.8.5` -> `v0.8.9`) — AutoCAD `"ByLayer"` Color Mode, Custom CAD Layer Lifecycle, Entity Layer Reassignment & Model Tree 3D Sync
- **`ByLayer` Color Override & Full Custom CAD Layer Lifecycle (`src/views/universal_canvas/{types.rs, cad_ops.rs, render_layers.rs}`)**:
  - Added `color_by_layer` plus [`layer_color_rgb`](src/views/universal_canvas/types.rs), [`cycle_layer_color`](src/views/universal_canvas/types.rs), [`isolate_cad_layer`](src/views/universal_canvas/types.rs), [`show_all_cad_layers`](src/views/universal_canvas/types.rs), and [`delete_custom_layer`](src/views/universal_canvas/types.rs) on `VisibilityGraphicsState` (with updated `content_revision_hash`).
  - Added lock-guarded [`UniversalCanvasState::reassign_entity_layer`](src/views/universal_canvas/cad_ops.rs) and [`UniversalCanvasState::delete_cad_layer_and_reassign_entities`](src/views/universal_canvas/cad_ops.rs) with full Undo history support and automatic migration to `"0-Sketch"`.
  - Updated [`UniversalCanvasState::paint_entities`](src/views/universal_canvas/render_layers.rs) to honor `ByLayer` stroke colors and dim locked CAD layer entities.
- **`Layers / VG`, `Model Tree` & `Live Properties` UX Upgrades (`src/views/spatial_workspace/{drawers.rs, smart_popup.rs}`)**:
  - Upgraded the `Layers / VG` CAD section with `ByLayer`, `All On`, `Export .dxf`, clickable color swatches to cycle layer stroke color, `Solo` isolation, and safe custom layer deletion.
  - Synced `Model Tree` BIM element selection directly to `universal_canvas.highlighted_bim_element` for instant 3D viewport highlight + badge callout, and added searchable 2D CAD entity quick-pick pills.
  - Added a `"Layer:"` reassignment pill bar inside `Live Properties` for selected 2D CAD shapes (`SmartSelectionTarget::SketchEntity`).
- **Verification**: Added [`test_v0885_cad_bylayer_reassignment_delete_migration_and_model_tree_sync`](src/views/spatial_workspace/tests.rs) and verified `cargo check --lib` alongside CAD/VG/Dynamic Island regression suites.

### Update 4/10 (`v0.8.8.4` -> `v0.8.9`) — Gemini Copilot Native VG/CAD Tools #16–#17, Prompt Telemetry & 3D Selected Element Callout Badge
- **Native Gemini Engineering Tools #16 & #17 (`src/core/{agent_tools.rs, mod.rs}`)**:
  - Registered `"set_visibility_graphics"` (`ToolVgCommand`: `SetCategory`, `IsolateCategory`, `ShowAllBim`, `ResetAll`, `ClearOverlays`, `ExportVgIfcx`) and `"manage_cad_layers"` (`ToolCadLayerCommand`: `AddLayer`, `SetActiveLayer`, `ConfigureLayer`, `ExportDxf`) inside [`TOOL_NAMES`](src/core/agent_tools.rs) (17 native tools total), [`gemini_function_declarations()`](src/core/agent_tools.rs), and [`execute_headless_tool_with_city`](src/core/agent_tools.rs).
  - Updated [`test_v0874_headless_tool_registry_and_execution`](src/core/agent_tools.rs) to assert all 17 declarations and deterministic execution of both new VG/CAD tools.
- **Gemini Copilot Dispatch & Live VG/CAD Telemetry (`src/views/spatial_workspace/commands.rs`)**:
  - Wired `outcome.vg_command` and `outcome.cad_layer_command` inside [`SpatialWorkspaceState::handle_gemini_reply`](src/views/spatial_workspace/commands.rs) to toggle/lock BIM categories, isolate views, clear 3D overlays, create/activate/lock CAD layers, and trigger VG-filtered `.ifcx` or layer-aware `.dxf` exports.
  - Added live `VG: hidden=[...], locked=[...]` and `ActiveCADLayer=...` state telemetry to [`SpatialWorkspaceState::build_gemini_copilot_system_prompt`](src/views/spatial_workspace/commands.rs).
- **3D Selected/Locked Element Callout Badge (`src/views/universal_canvas/mod.rs`)**:
  - Added [`UniversalCanvasState::paint_selected_element_badge_overlay`](src/views/universal_canvas/mod.rs) to render a pure-vector pill badge above the selected 3D BIM element displaying live dimensions/span and an amber `· LOCKED` indicator whenever the category is locked.
- **Verification**: Added [`test_v0884_gemini_tools_vg_cad_layers_and_prompt_telemetry`](src/views/spatial_workspace/tests.rs) and verified `cargo check --lib` alongside targeted VG/CAD/Gemini/Dynamic Island regression suites.

### Update 3/10 (`v0.8.8.3` -> `v0.8.9`) — 3D BIM Picking/Authoring VG Guards, CPU Fallback Parity, Contextual `VG Filter:` Ribbon Strip & VG-Filtered IFCX Export
- **3D Viewport BIM Picking, Authoring Lock Guards & CPU Fallback Parity (`src/views/universal_canvas/{interaction.rs, render_layers.rs, types.rs}`)**:
  - Added [`BimCategoryVisibility::is_bim_kind_visible`](src/views/universal_canvas/types.rs), `any_locked`, `unlock_all`, `reset_all`, `hidden_labels`, `locked_labels`, and [`filter_bim_project`](src/views/universal_canvas/types.rs).
  - Guarded [`UniversalCanvasState::pick_bim_element_at_screen`](src/views/universal_canvas/interaction.rs) (both 3D Globe & 2D fallback) and 2D/3D CPU vector fallback loops in [`render_layers.rs`](src/views/universal_canvas/render_layers.rs) so hidden BIM categories cannot be clicked or drawn, and blocked 3D `EarthBimTool` placement onto locked BIM categories.
- **Contextual `VG Filter:` Ribbon Strip & VG-Filtered IFCX Export (`src/core/ifcx.rs`, `src/views/universal_canvas/mod.rs`, `src/views/spatial_workspace/{ribbon_ui.rs, drawers.rs, types.rs, commands.rs}`, `src/app.rs`)**:
  - Registered `eigengraph::view::visibility_graphics` + [`IfcxStage::compose_with_visibility_graphics_overlay`](src/core/ifcx.rs) and added [`UniversalCanvasState::export_vg_filtered_ifcx`](src/views/universal_canvas/mod.rs), `/export-vg-ifcx`, and `Export VG .ifcx` pill in `Layers / VG`.
  - Added conditional 1-row `VG Filter:` strip inside [`render_categorized_ribbon_deck`](src/views/spatial_workspace/ribbon_ui.rs) showing hidden/locked category badges alongside 1-click `Reset VG`, `Layers / VG`, and `VG .ifcx` when active.
- **Verification (`src/views/spatial_workspace/tests.rs`)**:
  - Added [`test_v0883_viewport_vg_picking_ifcx_filter_and_context_bar`](src/views/spatial_workspace/tests.rs).

### Update 2/10 (`v0.8.8.2` -> `v0.8.9`) — True BIM/CAD Layer Lock Enforcement, Layer-Aware AutoCAD DXF & SVG Export, and Drafting Layers Ribbon
- **True BIM Category & 2D CAD Layer Lock Enforcement (`src/views/universal_canvas/{types.rs, cad_ops.rs, interaction.rs}`, `src/views/spatial_workspace/smart_popup.rs`)**:
  - Added [`BimCategoryVisibility::is_bim_kind_locked`](src/views/universal_canvas/types.rs) / [`set_bim_kind_locked`](src/views/universal_canvas/types.rs) and [`VisibilityGraphicsState`](src/views/universal_canvas/types.rs) active-layer helpers (`active_cad_layer_color_rgb`, `is_active_cad_layer_locked`, `set_cad_layer_locked`, `cycle_active_cad_layer`).
  - Locked 2D CAD layers block creation, eraser removal, translation, rotation, and deletion (`unlocked_target_entity_indices`), while hidden CAD layers are skipped by marquee selection and hit-testing.
  - Wired an inline lock banner with 1-click **`Unlock`** inside [`render_embedded_smart_inspector_in_island`](src/views/spatial_workspace/smart_popup.rs) disabling `Resize*` / `Delete` controls when a BIM category or 2D CAD layer is locked.
- **Layer-Aware AutoCAD DXF & SVG Export + Drafting Ribbon `"Layers"` Group (`src/views/universal_canvas/mod.rs`, `src/views/spatial_workspace/{ribbon_ui.rs, types.rs, commands.rs}`, `src/app.rs`)**:
  - Updated [`UniversalCanvasState::export_svg`](src/views/universal_canvas/mod.rs) with `data-layer` attributes and visibility filtering, and added [`UniversalCanvasState::export_cad_dxf`](src/views/universal_canvas/mod.rs) emitting AutoCAD `AC1015` `.dxf` files honoring BIM `VG` flags (`S-GRID`, `S-WALL`, `S-COLS`, `S-BEAMS`, `S-SLAB`, `S-FND`) alongside visible custom 2D CAD drafting layers.
  - Added the **`"Layers"`** group (`cycle active CAD layer`, `Lock/Unlock`, `VG / Layers`, `DXF`) in `RibbonCategoryTab::Drafting` plus `/export-dxf` (`/dxf`) command dispatch.
- **Verification (`src/views/spatial_workspace/tests.rs`)**:
  - Added [`test_v0882_layer_lock_enforcement_dxf_export_and_drafting_ribbon`](src/views/spatial_workspace/tests.rs).

### Update 1/10 (`v0.8.8.1` -> `v0.8.9`) — Row A `Project Browser` & `Properties` Quick Pills + Unified `Layers / VG` Manager inside Dynamic Island
- **Row A Centered `Project Browser` & `Properties` Quick Pills (`src/views/spatial_workspace/ribbon_ui.rs`)**:
  - Replaced the static centered project/level label in Row A with interactive 1-click **`Project Browser`** and dynamic **`Properties`** pills (`Properties · <Selected>`) on Desktop/Tablet, collapsing smoothly into icon buttons on Mobile (`< 540 px`) with zero added capsule height.
- **Unified Split `Project Browser` (`Model Tree` | `Layers / VG` | `Vault`) & Live `Properties` Drawer (`src/views/spatial_workspace/{mod.rs, island_ui.rs, drawers.rs, types.rs, commands.rs}`)**:
  - Added [`render_project_browser_drawer`](src/views/spatial_workspace/drawers.rs) displaying a side-by-side Split `Project Browser` + `Properties` layout on wide desktop viewports (`>= 820 px`) and clean responsive stacking on Tablet/Mobile, hosting searchable Levels/Views, BIM elements (`Columns`, `Beams`, `Walls`, `Slabs`, `Footings`), City & Utilities links, direct `S-000` / `S-116`–`S-118` archival exports, `Layers / VG`, and Vault explorer.
  - Added standalone [`render_properties_drawer`](src/views/spatial_workspace/drawers.rs) plus `/browser`, `/properties`, `/layers`, and `/vg` slash commands.
- **Persistent Revit-Style `VG` Categories, Overlay Reset & 2D CAD Drafting Layers (`src/views/universal_canvas/{types.rs, mod.rs, render_layers.rs, cad_ops.rs, interaction.rs}`, `src/views/webgpu_earth/{mod.rs, mesh_builders.rs}`)**:
  - Added [`BimCategoryVisibility`](src/views/universal_canvas/types.rs), [`CadDraftingLayer`](src/views/universal_canvas/types.rs) (`0-Sketch`, `S-Grid`, `A-Anno`, `C-Survey`, plus custom `+ Layer` creation), and [`VisibilityGraphicsState`](src/views/universal_canvas/types.rs) persisted inside `.eigen.json` archives with [`UniversalCanvasState::hide_all_engineering_overlays`](src/views/universal_canvas/mod.rs).
  - Wired [`build_rtc_active_bim_fem_mesh_with_visibility`](src/views/webgpu_earth/mesh_builders.rs) and `WebGpuEarthState::bim_visibility` so toggling `Columns`, `Beams`, `Walls`, `Slabs`, `Footings`, or `Isolate` immediately updates 3D WebGPU meshes and filters 2D CAD layers.
- **Verification (`src/views/spatial_workspace/tests.rs`)**:
  - Added [`test_v0881_row_a_project_browser_properties_and_layers_vg_responsive`](src/views/spatial_workspace/tests.rs) verifying slash dispatch, WebGPU BIM category triangle pruning, archive persistence, and zero horizontal overflow across Desktop (`1440×900`), Tablet (`768×900`), and Mobile (`390×844`).

---

## [v0.8.8] — 2026-11-27

### Update 10/10 (`v0.8.8` Milestone Release) — Master Index `S-000` (`S-100`–`S-118`), Full Native + WASM Verification & Production Release
- **Master Engineering Dossier Index `S-000` Expanded (`S-100`–`S-118`, `src/core/vector_dossier.rs`, `src/core/ifcx.rs`, `src/app.rs`, `src/views/spatial_workspace/types.rs`)**:
  - Extended [`evaluate_master_dossier_entries`](src/core/vector_dossier.rs) and [`build_master_dossier_index_svg`](src/core/vector_dossier.rs) to register and summarize **19 pure-vector deliverable sheets** (`S-100`–`S-118`) including `S-116` (Building MEP Systems), `S-117` (Unified 3D Clash & BCF 2.1 Coordination), and `S-118` (Subsurface Urban Utilities & Smart Road Intersections) with SHA-256 governance sealing and non-destructive `eigengraph::governance::master_dossier_index` IFCX metadata (`S-100..S-118`).
  - Wired cached `last_mep_report`, `last_clash_report`, `last_urban_utilities_report`, and `last_intersection_report` telemetry into `S-000` export in [`EigenGraphApp`](src/app.rs).
- **Release Finalization, Feature Catalog & Cross-Target Verification (`Cargo.toml`, `src/views/settings.rs`, `sw.js`, `docs/IFCX Earth.md`, `README.md`, `docs/CHANGELOG.md`)**:
  - Bumped semantic crate version `0.8.7` -> `0.8.8` and PWA cache namespace `sw.js` -> `eigengraph-pwa-v0.8.8`.
  - Expanded [`ENGINEERING_MATH_CATALOG`](src/views/settings.rs) in `Settings -> About EigenGraph` from `18` -> `20` documented engineering engines covering Section Box/Underground X-Ray, Building MEP, Unified 3D Clash/BCF, Subsurface Urban Utilities, Smart Road Intersections (HCM LOS), and 15-Tool Native Gemini Function Calling, alongside [`test_v088_milestone_release_version_and_about_catalog`](src/views/settings.rs).
  - Updated `docs/IFCX Earth.md` (Phase 88) and `README.md`, and verified full native `cargo test --lib` plus `wasm32-unknown-unknown` debug check & release build prior to deployment to `eigengraph.net`.

### Update 9/10 (`v0.8.7.9` -> `v0.8.8`) — Archival Pure-Vector Engineering Sheets `S-116`–`S-118` & Dynamic 15-Tool Gemini Copilot Prompt
- **Archival Pure-Vector Engineering Sheets `S-116`, `S-117` & `S-118` (`src/core/vector_dossier.rs`, `src/core/mod.rs`)**:
  - Added [`build_mep_systems_annex_svg`](src/core/vector_dossier.rs) (`Sheet S-116` — 4-discipline Building MEP sizing across ASHRAE HVAC, IPC Plumbing, IEC Electrical, and NFPA 13 Fire Sprinkler, vector vertical core riser schematic, 3D ENU conduit schedule & plant equipment schedule).
  - Added [`build_clash_bcf_annex_svg`](src/core/vector_dossier.rs) (`Sheet S-117` — Unified 3D Structure × MEP × Openings clash scorecard, ceiling plenum clearance diagram, and BCF 2.1 topic ledger).
  - Added [`build_urban_utilities_intersections_annex_svg`](src/core/vector_dossier.rs) (`Sheet S-118` — Municipal Utilities Demand vs. Supply balance, subsurface roadway utility trench cross-section, plant nodes `WTP-01`/`SWD-01`/`SUB-01`, Active City-to-BIM summary, and Smart Road Intersections HCM LOS ledger).
  - All three sheets are `1600×1131` A3 landscape, 0% raster (`<image` forbidden), and FIPS 180-4 SHA-256 sealed.
- **Studio UI, Deliverables Ribbon, Slash Commands & Dynamic Copilot System Prompt (`src/views/spatial_workspace/`, `src/app.rs`)**:
  - Added `/sheet-s116`, `/sheet-s117`, `/sheet-s118` slash commands, Deliverables Ribbon tiles (`MEP S-116`, `Clash S-117`, `City S-118`), drawer export buttons, and `src/app.rs` file export wiring.
  - Replaced the static Gemini Copilot prompt with [`SpatialWorkspaceState::build_gemini_copilot_system_prompt`](src/views/spatial_workspace/commands.rs) dynamically enumerating all 15 registered engineering tools (`registered_tool_names()`) alongside live Section Box, MEP, Clash BCF, Urban Utilities, Road Intersections, and Promoted City Parcel telemetry.
- **Verification (`src/core/vector_dossier.rs`, `src/views/spatial_workspace/tests.rs`)**:
  - Added [`test_v0879_pure_vector_sheets_s116_s117_s118_and_sha256_seals`](src/core/vector_dossier.rs) and [`test_v0879_sheets_s116_s118_slash_commands_and_copilot_prompt_polish`](src/views/spatial_workspace/tests.rs).

### Update 8/10 (`v0.8.7.8` -> `v0.8.8`) — Interactive City-to-BIM Promotion & Smart Road Intersections (`T-Junction`, `4-Way Cross`, `Roundabout`, `HCM LOS`) & Gemini Tools #14–#15
- **City-to-BIM Promotion & Smart Road Intersections Core (`src/core/gis/city_promotion.rs`, `src/core/gis/city_builder.rs`, `src/core/gis/mod.rs`, `src/core/mod.rs`, `src/core/ifcx.rs`)**:
  - Added `city_promotion` (`NS_EG_CITY_INTERSECTIONS = "eigengraph::gis::city_intersections"`) automatically detecting road endpoint hubs and spline crossings across ground `IfcRoad` networks, classifying `TJunction`, `FourWayCross`, `Roundabout`, and `MergeJunction` nodes, and computing HCM 6th Edition control delay & `LOS A..F`.
  - Implemented [`promote_city_building_to_bim`](src/core/gis/city_promotion.rs) converting any procedural city parcel building (`IfcxSpatialZone`) into a full parametric, 6-DOF FEM-solvable OpenBIM `BimProject` while setting `IfcxCityScene::promoted_zone_id`, recentering surrounding roads/parcels via [`IfcxCityScene::recenter_origin_enu`](src/core/gis/city_builder.rs), and composing non-destructive IFCX overlays via [`IfcxStage::compose_with_city_intersections_overlay`](src/core/ifcx.rs).
- **3D WebGPU Intersection Geometry, City Hub Drawer, Ribbon & Gemini Tools #14–#15 (`src/views/webgpu_earth/`, `src/views/universal_canvas/`, `src/views/spatial_workspace/`, `src/core/agent_tools.rs`, `src/app.rs`)**:
  - Upgraded [`push_city_builder_scene_enu`](src/views/webgpu_earth/mesh_builders.rs) to suppress promoted procedural tower shells (zero Z-fighting) and render 16-sided asphalt junction aprons, zebra crosswalks, landscaped roundabout islands with trees, and LOS-colored traffic signal poles.
  - Added [`paint_cpu_city_intersections_fallback`](src/views/universal_canvas/render_layers.rs), width-first 2-tab [`render_city_hub_drawer`](src/views/spatial_workspace/drawers.rs), `"City -> BIM"` group (`Promote` & `Junctions`) in `RibbonCategoryTab::Planning`, `/promote-bim`, `/intersections`, `/roundabout`, `/intersections-ifcx` commands, and Tools #14 (`evaluate_road_intersections`) & #15 (`promote_city_building_to_bim`) in [`agent_tools.rs`](src/core/agent_tools.rs).
- **Verification (`src/core/gis/city_promotion.rs`, `src/views/webgpu_earth/tests.rs`, `src/views/spatial_workspace/tests.rs`)**:
  - Added [`test_v0878_city_to_bim_promotion_and_smart_road_intersections`](src/core/gis/city_promotion.rs), [`test_v0878_city_intersections_3d_webgpu_roundabout_and_promoted_shell_suppression`](src/views/webgpu_earth/tests.rs), and [`test_v0878_city_to_bim_drawer_slash_commands_and_gemini_tools`](src/views/spatial_workspace/tests.rs).

### Update 7/10 (`v0.8.7.7` -> `v0.8.8`) — Subsurface Urban Utilities Network (`Water`, `Sewer/Storm`, `20kV Power`), WebGPU Underground X-Ray & Gemini Tool #13
- **Road-Following Subsurface Urban Utilities Core Engine & Non-Destructive IFCX Overlay (`src/core/gis/urban_utilities.rs`, `src/core/gis/mod.rs`, `src/core/mod.rs`, `src/core/ifcx.rs`)**:
  - Added `urban_utilities` (`NS_EG_URBAN_UTILITIES = "eigengraph::gis::urban_utilities"`) automatically routing staggered 3D buried potable water mains, sanitary/stormwater trunk sewers, and 20 kV underground power feeders along authored `IfcRoad` straight/curved splines and under-deck `IfcBridge` utility sleeves, plus parcel/building service laterals and municipal plant facilities (`WTP-01`, `SWD-01`, `SUB-01`).
  - Evaluates city-scale Demand vs. Supply capacity balance (peak + NFPA hydrant water `L/s` & Hazen-Williams DN/headloss, Rational storm + sanitary `L/s` & Manning DN, 20 kV feeder `MVA` & voltage drop `%`), persists `urban_utilities_config` in `.eigen.json`, and composes non-destructive IFCX overlays via [`IfcxStage::compose_with_urban_utilities_overlay`](src/core/ifcx.rs).
- **WebGPU Underground X-Ray Pass (`material_kind = 33.0`), Drawer, Ribbon & Gemini Tool #13 (`src/views/webgpu_earth/`, `src/views/universal_canvas/`, `src/views/spatial_workspace/`, `src/core/agent_tools.rs`, `src/app.rs`)**:
  - Added [`build_rtc_urban_utilities_mesh`](src/views/webgpu_earth/mesh_builders.rs), `kind >= 32.5` WGSL flow shader branch, dedicated `xray_pipeline` (`wgpu::CompareFunction::Always`), `urban_utilities` GPU slot, CPU fallback [`paint_cpu_urban_utilities_fallback`](src/views/universal_canvas/render_layers.rs), width-first 2-tab [`render_urban_utilities_drawer`](src/views/spatial_workspace/drawers.rs), `"Utilities"` group (`Utilities` & `X-Ray`) under `RibbonCategoryTab::Planning`, `/utilities`, `/water-net`, `/sewer-net`, `/power-grid`, `/xray-util`, `/utilities-ifcx` commands, and Tool #13 (`run_urban_utilities`) in [`agent_tools.rs`](src/core/agent_tools.rs).
- **Verification (`src/core/gis/urban_utilities.rs`, `src/views/webgpu_earth/tests.rs`, `src/views/spatial_workspace/tests.rs`)**:
  - Added [`test_v0877_urban_utilities_road_splines_capacity_and_ifcx_overlay`](src/core/gis/urban_utilities.rs), [`test_v0877_urban_utilities_3d_webgpu_xray_and_section_box`](src/views/webgpu_earth/tests.rs), and [`test_v0877_urban_utilities_drawer_slash_commands_and_gemini_tool`](src/views/spatial_workspace/tests.rs).

### Update 6/10 (`v0.8.7.6` -> `v0.8.8`) — Unified 3D Clash Detection & BCF Coordination Guardrail (`Structure × MEP × Openings`), WebGPU Clash Beacons & Gemini Tool #12
- **Unified 3D Spatial Clash Detection & BCF Guardrail (`src/core/clash_engine.rs`, `src/core/mod.rs`, `src/core/ifcx.rs`)**:
  - Added `clash_engine` (`NS_EG_CLASH_GUARDRAIL = "eigengraph::coordination::clash_bcf"`) evaluating exact 3D ENU AABB interferences across `MepVsBeam`, `MepVsColumn`, `MepVsWall` (skipping conduits passing cleanly inside hosted Door/Window openings), `MepVsMep`, and `MepVsSlabSleeve` riser penetrations.
  - Computes `recommended_plenum_drop_m` for 1-click beam soffit auto-resolution (`UniversalCanvasState::auto_resolve_mep_clashes`), generates BCF 2.1 topic JSON (`to_bcf_topics_json`), persists `clash_config` in `.eigen.json`, and composes non-destructive IFCX overlays via [`IfcxStage::compose_with_clash_guardrail_overlay`](src/core/ifcx.rs).
- **Pure WebGPU 3D Clash Beacons (`material_kind = 32.0`), Drawer, Ribbon & Gemini Tool #12 (`src/views/webgpu_earth/`, `src/views/universal_canvas/`, `src/views/spatial_workspace/`, `src/core/agent_tools.rs`, `src/app.rs`)**:
  - Added [`build_rtc_clash_guardrail_mesh`](src/views/webgpu_earth/mesh_builders.rs), `kind >= 31.5` pulsing WGSL beacon shader, `clash_guardrail` GPU slot, CPU fallback [`paint_cpu_clash_guardrail_fallback`](src/views/universal_canvas/render_layers.rs), width-first 2-tab [`render_clash_guardrail_drawer`](src/views/spatial_workspace/drawers.rs), `"Clash"` & `"Clash 3D"` Ribbon tiles, `/clash`, `/bcf`, `/clash-3d`, `/clash-fix`, `/clash-ifcx` commands, and Tool #12 (`run_clash_detection`) in [`agent_tools.rs`](src/core/agent_tools.rs).
- **Verification (`src/core/clash_engine.rs`, `src/views/webgpu_earth/tests.rs`, `src/views/spatial_workspace/tests.rs`)**:
  - Added [`test_v0876_clash_detection_structure_mep_auto_resolve_and_ifcx_overlay`](src/core/clash_engine.rs), [`test_v0876_clash_guardrail_3d_webgpu_beacons_and_section_box`](src/views/webgpu_earth/tests.rs), and [`test_v0876_clash_guardrail_drawer_slash_commands_and_gemini_tool`](src/views/spatial_workspace/tests.rs).

### Update 5/10 (`v0.8.7.5` -> `v0.8.8`) — Building MEP Engine (`HVAC`, `Plumbing`, `Electrical`, `Fire Sprinkler`), 3D WebGPU Conduits, IFCX Overlay & Gemini Tool
- **Building MEP Core Engine & Non-Destructive IFCX Overlay (`src/core/mep_engine.rs`, `src/core/mod.rs`, `src/core/ifcx.rs`)**:
  - Added `mep_engine` (`NS_EG_MEP_SYSTEMS = "eigengraph::mep::systems"`) evaluating ASHRAE HVAC cooling & supply duct sizing (optionally coupled with SNI 6389 Solar OTTV load), IPC/Hunter plumbing DN pipe sizing, IEC 3-phase feeder/breaker/voltage drop, and NFPA 13 fire sprinkler head count, hydraulic main DN, pump flow/head, and 60-min reserve water tank.
  - Synthesizes coordinated 3D ENU core risers, ceiling-plenum trunks/branches, and rooftop/ground plant equipment (`MepConduitSegment3D`, `MepEquipmentNode3D`), persisted in `.eigen.json` (`UnifiedWorkspaceArchive::mep_config`) and composed via [`IfcxStage::compose_with_mep_systems_overlay`](src/core/ifcx.rs).
- **Pure WebGPU 3D MEP Conduits (`material_kind = 31.0`), CPU Fallback & Studio UX (`src/views/webgpu_earth/`, `src/views/universal_canvas/`, `src/views/spatial_workspace/`, `src/core/agent_tools.rs`, `src/app.rs`)**:
  - Added [`build_rtc_mep_systems_mesh`](src/views/webgpu_earth/mesh_builders.rs), `kind >= 30.5` animated flow WGSL shader branch, `mep_systems` GPU mesh slot (section-box clippable), CPU fallback [`paint_cpu_mep_systems_fallback`](src/views/universal_canvas/render_layers.rs), width-first 2-tab [`render_mep_systems_drawer`](src/views/spatial_workspace/drawers.rs), `"MEP Systems"` group in `RibbonCategoryTab::Modeling`, `/mep`, `/hvac`, `/plumbing`, `/sprinkler`, `/mep-3d`, `/mep-ifcx` commands, and Tool #11 (`run_mep_systems`) inside [`agent_tools.rs`](src/core/agent_tools.rs).
- **Verification (`src/core/mep_engine.rs`, `src/views/webgpu_earth/tests.rs`, `src/views/spatial_workspace/tests.rs`)**:
  - Added [`test_v0875_mep_systems_hvac_plumbing_electrical_fire_and_ifcx_overlay`](src/core/mep_engine.rs), [`test_v0875_mep_systems_3d_webgpu_mesh_and_section_box_clipping`](src/views/webgpu_earth/tests.rs), and [`test_v0875_mep_studio_ribbon_slash_commands_and_headless_tool`](src/views/spatial_workspace/tests.rs).

### Update 4/10 (`v0.8.7.4` -> `v0.8.8`) — Native Gemini Function Calling Loop, Headless Engineering Tool Registry, Custom Model ID & Ribbon Scrollbar Clearance
- **Headless Deterministic Engineering Tool Registry (`src/core/agent_tools.rs`, `src/core/mod.rs`)**:
  - Added `agent_tools` (`wasm32`-safe, zero `egui` dependency) exposing 10 structured `functionDeclarations` schemas (`inspect_model`, `run_structural_audit`, `run_solar_ottv`, `run_daylight_analysis`, `resize_column`, `resize_beam`, `add_story`, `auto_repair_model`, `set_section_box`, `fly_to_location`) via [`gemini_function_declarations`](src/core/agent_tools.rs) and deterministic execution via [`execute_headless_tool`](src/core/agent_tools.rs).
- **Native Gemini Function Calling Client & Multi-Step Autonomous Loop (`src/core/web_bridge.rs`, `src/views/spatial_workspace/`)**:
  - Upgraded [`parse_gemini_turn_response`](src/core/web_bridge.rs), [`build_gemini_tool_contents_payload`](src/core/web_bridge.rs), and [`gemini_send_raw_contents`](src/core/web_bridge.rs) to preserve candidate `content` (`thoughtSignature`) and dispatch multi-turn `functionCall` / `functionResponse` payloads cleanly across native `curl` and browser `wasm32` `fetch`.
  - Wired closed-loop tool verification inside [`SpatialWorkspaceState::handle_gemini_reply`](src/views/spatial_workspace/commands.rs) (up to 5 autonomous physics-check iterations), added `custom_gemini_model_id` & `gemini_native_tools_enabled` toggles inside the Gemini API Key Quick Setup popover (`island_ui.rs`), and added `/model` and `/tools` slash commands.
- **Ribbon Toolbox Horizontal Scrollbar Clearance (`src/views/spatial_workspace/ribbon_ui.rs`)**:
  - Upgraded Row C `smart_ribbon_tools` in [`SpatialWorkspaceState::render_categorized_ribbon_deck`](src/views/spatial_workspace/ribbon_ui.rs) with `egui::style::ScrollStyle::solid()`, `bar_width = 5.0`, `bar_inner_margin = 5.0`, `ScrollBarVisibility::AlwaysVisible`, and `max_height(98.0)` so the horizontal scrollbar reserves a dedicated track below group footer pills without overlapping captions or drifting across frames.
- **Verification (`src/core/agent_tools.rs`, `src/views/spatial_workspace/tests.rs`)**:
  - Added [`test_v0874_headless_tool_registry_and_execution`](src/core/agent_tools.rs) and [`test_v0874_gemini_function_calling_loop_custom_model_and_ribbon_scrollbar_clearance`](src/views/spatial_workspace/tests.rs).

### Update 3/10 (`v0.8.7.3` -> `v0.8.8`) — Hardware WebGPU 3D Section Box, Active Level Cut Plane & Ribbon Row B Cleanup
- **Hardware WGSL 3D Section Box & Active Level Cut Plane (`src/views/webgpu_earth/mod.rs`, `src/views/universal_canvas/types.rs`, `src/views/universal_canvas/mod.rs`)**:
  - Added [`SectionBoxConfig`](src/views/universal_canvas/types.rs) (`fit_to_bim_project`, `apply_level_cut`, `normalized_bounds`) with `.eigen.json` persistence in [`UnifiedWorkspaceArchive`](src/views/universal_canvas/types.rs), [`UniversalCanvasState::toggle_section_box`](src/views/universal_canvas/mod.rs), [`UniversalCanvasState::toggle_level_cut`](src/views/universal_canvas/mod.rs), and 3D cyan wireframe cage + cut-elevation badge projection [`UniversalCanvasState::paint_section_box_wireframe_overlay`](src/views/universal_canvas/mod.rs).
  - Extended [`EarthPassUniforms`](src/views/webgpu_earth/mod.rs) and `EARTH_WGSL` (`clip_min_and_mode`, `clip_max_and_band`) with real-time RTC ENU fragment clipping (`discard`) and luminous cyan section-cut edge highlighting, plus dual `site_unclipped_bind_group` routing so Pass 1 Planetary Globe never clips and `IfcSite` terrain/water/city clipping stays optional (`clip_terrain_and_city`).
- **Modeling Ribbon `"Section"` Group, Live Bounds Bar & Redundant `File` Pill Removal (`src/views/spatial_workspace/ribbon_ui.rs`, `src/views/spatial_workspace/types.rs`, `src/views/spatial_workspace/commands.rs`)**:
  - Removed the redundant blue `File` pill next to `Planning` in Row B of [`SpatialWorkspaceState::render_categorized_ribbon_deck`](src/views/spatial_workspace/ribbon_ui.rs) (keeping the top-left Vault/File button in Row A).
  - Added the `"Section"` tile group (`Sec Box`, `Lvl Cut`, `Fit Box`, `Site Cut`) under `RibbonCategoryTab::Modeling`, coupled `Datum` story cycling to active Level Cut elevation updates, added the compact contextual `X0..X1 / Y0..Y1 / Z0..Z1` live bounds bar (`Wire`, `Site`, `Fit`, `Off`), and registered `/section`, `/level-cut`, and `/section-reset` slash commands.
- **Verification (`src/views/webgpu_earth/tests.rs`, `src/views/spatial_workspace/tests.rs`)**:
  - Added [`test_v0873_webgpu_section_box_and_level_cut_gpu_clipping`](src/views/webgpu_earth/tests.rs) (live headless `wgpu` fragment `discard` pixel reduction check) and [`test_v0873_ribbon_no_redundant_file_pill_and_section_box_responsive`](src/views/spatial_workspace/tests.rs).

### Update 2/10 (`v0.8.7.2` -> `v0.8.8`) — Revit-Style Categorized Ribbon Polish, Startup Visibility, Width-First CI Fix & PWA Cache Bust
- **Revit-Style Categorized Ribbon Visual Polish & Default Startup Visibility (`src/views/spatial_workspace/ribbon_ui.rs`, `src/app.rs`)**:
  - Upgraded [`SpatialWorkspaceState::ribbon_tool_tile`](src/views/spatial_workspace/ribbon_ui.rs) (`52..96 × 50 px`, `19 px` vector icon above crisp `9.8 px` label) and [`SpatialWorkspaceState::ribbon_group`](src/views/spatial_workspace/ribbon_ui.rs) (`15.5 px` bottom pill footer, `64 px` vertical divider), added Row A quick-access separators & centered truncated project/level title, and enlarged Row B/Row C `ScrollArea::horizontal()` caps (`30 px` tab bar, `84 px` ribbon tool tray) for the 10 AEC categories (`Planning`, `Drafting`, `Modeling`, `Scheduling`, `Budgeting`, `Sustainability`, `Facility`, `Safety`, `Construction`, `Industrialization`).
  - Enabled `app.spatial_workspace.mobile_deck_pinned = true` inside [`EigenGraphApp::new`](src/app.rs) so the Categorized Ribbon opens immediately on app launch while leaving [`SpatialWorkspaceState::default`](src/views/spatial_workspace/mod.rs) collapsed for hover tests.
- **Width-First Desktop Cap & PWA Cache Bust (`src/views/spatial_workspace/island_ui.rs`, `sw.js`, `src/views/spatial_workspace/tests.rs`)**:
  - Updated desktop `expanded_w` (`(vp.x * 0.78).clamp(540.0, 1260.0)`) and `wide_w` (`(vp.x * 0.80).clamp(600.0, 1280.0)`) so wide `1600 px` displays expand cleanly past `1200 px` (`test_phase78_watchdog_slash_commands_and_width_first_dynamic_island`) without stretching edge-to-edge.
  - Bumped [`sw.js`](sw.js) cache namespace to `eigengraph-pwa-v0.8.7-2` and switched static `.wasm`/`.js`/`.css` fetches to network-first with cache fallback so web deployments refresh immediately.

### Update 1/10 (`v0.8.7.1` -> `v0.8.8`) — Dynamic Island Strict Dimension Clamping & Ribbon ScrollArea Fix
- **Root-Cause Fix for Uncontrolled Dynamic Island Expansion (`src/views/spatial_workspace/ribbon_ui.rs`, `src/views/spatial_workspace/island_ui.rs`, `src/views/spatial_workspace/mod.rs`)**:
  - Replaced `Frame` + `ui.centered_and_justified` inside [`SpatialWorkspaceState::ribbon_group`](src/views/spatial_workspace/ribbon_ui.rs) with content-fitted exact-size footer allocation (`footer_w = tiles_resp.response.rect.width().max(label_w + 16.0)` by `15.0 px`) so group labels inside `ScrollArea::horizontal()` no longer claim full viewport height.
  - Constrained both horizontal `ScrollArea` trays in [`SpatialWorkspaceState::render_categorized_ribbon_deck`](src/views/spatial_workspace/ribbon_ui.rs) (`smart_ribbon_category_tabs` capped at `28.0 px` with `.auto_shrink([false, true])`, `smart_ribbon_tools` capped at `78.0 px` with `.auto_shrink([false, true])`), enforced `TextWrapMode::Extend` inside both horizontal Ribbon `ScrollArea` trays so category tabs and tiles stay single-line rather than wrapping letter-by-letter vertically on tablet/mobile widths, and enforced `TextWrapMode::Truncate` inside single-line Ribbon/Layer-2 headers.
  - Clamped desktop width caps in [`SpatialWorkspaceState::render_dynamic_island_with_host`](src/views/spatial_workspace/island_ui.rs) (`compact_w <= 420.0`, `expanded_w <= 920.0`, `wide_w <= 1060.0`), enforced `ui.set_max_height(vp.y - 28.0)` on the `Area`, kept deterministic current-frame centered `LEFT_BOTTOM` anchoring, and tightened expanded hover hysteresis (`hover_margin = 12.0`) in [`SpatialWorkspaceState::is_dynamic_island_expanded`](src/views/spatial_workspace/mod.rs).
- **Regression Coverage (`src/views/spatial_workspace/tests.rs`)**:
  - Updated [`test_v0862_smart_layered_ribbon_dynamic_island`](src/views/spatial_workspace/tests.rs) with strict `height <= 260.0` bounds and added [`test_v0871_dynamic_island_strict_height_and_width_stability`](src/views/spatial_workspace/tests.rs) verifying zero runaway growth across Layer 0, all 10 Layer 1 Ribbon tabs, and Layer 2 overlays at Desktop (`1440x900`), Tablet (`768x900`), and Mobile (`390x844`).

---

## [0.8.7] — 2026-11-27

### Update 10/10 (`v0.8.7` Milestone Release) — Unified Living City IFCX Export, Full Native + WASM Verification & Release Cut
- **Unified Living City IFCX Bundle Export (`src/core/gis/city_builder.rs`, `src/views/universal_canvas/mod.rs`, `src/views/spatial_workspace/`)**:
  - Added [`UniversalCanvasState::export_living_city_ifcx_bundle`](src/views/universal_canvas/mod.rs) composing the active `BimProject`, sculpted `IfcSite` terraform overlay (`eigengraph::gis::site_terraform`), curved `IfcRoad` alignments, coastal cable-stayed `IfcBridge` spans, road-snapped `IfcSpatialZone` lots, and procedural `IfcBuilding` towers into one SHA-256 sealed `EigenGraph_Living_City_v087.ifcx` document, alongside Ribbon `Export City`, `/export-city`, and [`test_v087_full_living_city_ifcx_bundle_roundtrip`](src/core/gis/city_builder.rs).
- **Release Finalization & Cross-Target Verification (`Cargo.toml`, `src/views/settings.rs`, `docs/IFCX Earth.md`, `docs/CHANGELOG.md`)**:
  - Bumped crate version `0.8.6` -> `0.8.7`, updated `Settings -> About EigenGraph` Entry #18 and `docs/IFCX Earth.md` Phase 87 documentation, and verified full native `cargo test --lib` + `wasm32-unknown-unknown` build targets.

### Update 9/10 (`v0.8.6.9` -> `v0.8.7`) — Living City Ambience (Procedural Forests, Dynamic Sun Shadows & Animated Road Traffic)
- **Living City Ambience Kernel (`src/core/gis/city_builder.rs`, `src/core/gis/mod.rs`, `src/core/mod.rs`)**:
  - Added [`CityAmbienceConfig`](src/core/gis/city_builder.rs), [`ForestTreeInstance`](src/core/gis/city_builder.rs), [`BuildingShadowQuad`](src/core/gis/city_builder.rs), and [`TrafficVehicleSample`](src/core/gis/city_builder.rs).
  - Implemented [`IfcxCityScene::synthesize_biome_forest_trees`](src/core/gis/city_builder.rs) (biome elevation band `4.2..52 m` above sea level, gentle `<= 28°` hillsides outside roads & zones), astronomical shadow projection [`IfcxCityScene::compute_dynamic_building_shadows`](src/core/gis/city_builder.rs), bidirectional curved road traffic sampler [`IfcxCityScene::sample_animated_traffic`](src/core/gis/city_builder.rs), and [`test_v0869_living_city_forests_shadows_and_animated_traffic`](src/core/gis/city_builder.rs).
- **Animated Traffic, Emissive Headlights (`material_kind = 30.0`) & WebGPU Ambience Pass (`src/views/webgpu_earth/`)**:
  - Added [`CityAmbienceGpuInput`](src/views/webgpu_earth/mesh_builders.rs), [`build_rtc_city_ambience_mesh`](src/views/webgpu_earth/mesh_builders.rs), analytical WGSL headlight/taillight emission (`kind >= 29.5`), `city_ambience` GPU mesh slot, and live headless `wgpu` validation test [`test_v0869_living_city_ambience_traffic_and_shadows_webgpu_mesh`](src/views/webgpu_earth/tests.rs).
- **One-Click `Live City` Showcase, Solar Time Cycle, Ribbon `"Ambience"` & Slash Commands (`src/views/universal_canvas/mod.rs`, `src/views/spatial_workspace/`)**:
  - Added [`synthesize_full_living_coastal_city`](src/views/universal_canvas/mod.rs), [`cycle_living_earth_time_of_day`](src/views/universal_canvas/mod.rs) (`Morning -> Noon -> Golden Dusk -> Night Twin`), Smart Ribbon `"Ambience"` group (`Forests`, `Traffic`, `Shadows`, `Day/Dusk`, `Live City`), and `/living-city`, `/forests`, `/traffic`, `/shadows`, `/time` commands.

### Update 8/10 (`v0.8.6.8` -> `v0.8.7`) — Road-Snapped Parcel Zoning Grid & Procedural IFCX Building Spawner (`IfcSpatialZone` -> `IfcBuilding`)
- **Density Tiers, Auto-Zoning & Procedural `IfcBuilding` Spawner (`src/core/gis/city_builder.rs`, `src/core/gis/mod.rs`, `src/core/mod.rs`)**:
  - Added [`ZoneDensityTier`](src/core/gis/city_builder.rs) (`LowDensity`, `MediumDensity`, `HighDensity`), [`ProceduralCityBuilding`](src/core/gis/city_builder.rs), and [`CityDistrictMetrics`](src/core/gis/city_builder.rs) with backward-compatible `density` / `active_zone_density` fields.
  - Implemented [`IfcxSpatialZone::synthesize_procedural_building`](src/core/gis/city_builder.rs), [`IfcxCityScene::district_metrics`](src/core/gis/city_builder.rs), [`IfcxCityScene::auto_zone_parcels_along_roads`](src/core/gis/city_builder.rs) (skipping bridges, coastal water, cliffs `> 26°`, and origin BIM setbacks), native `IfcBuilding` node emission (`NS_EG_CITY_BUILDING`), and [`test_v0868_road_snapped_parcel_zoning_and_procedural_ifcx_buildings`](src/core/gis/city_builder.rs).
- **Multi-Massing Podium + Tower + Penthouse WebGPU Extrusion (`src/views/webgpu_earth/mesh_builders.rs`, `src/views/webgpu_earth/tests.rs`)**:
  - Upgraded `push_city_builder_scene_enu` to extrude tiered podium bases, setback glazed tower shafts (`material_kind = 2.0`), and mechanical penthouses/crowns seated flush on sculpted TIN elevations, plus [`test_v0868_road_snapped_zoning_and_procedural_towers_webgpu_mesh`](src/views/webgpu_earth/tests.rs).
- **Road-Snapped Zoning Brush, Parcel Preview, Ribbon `"City Zoning"` & Slash Commands (`src/views/universal_canvas/`, `src/views/spatial_workspace/`)**:
  - Upgraded `EarthBimTool::Zone` with `22 m` road setback & tangent snapping + submerged water guard, live rotated 3D parcel preview [`paint_zone_parcel_preview`](src/views/universal_canvas/mod.rs), [`auto_populate_road_parcels`](src/views/universal_canvas/mod.rs), Smart Ribbon `"City Zoning"` group + live Pop/Jobs/GFA demand strip, and `/zone-res`, `/zone-com`, `/zone-ind`, `/zone-park`, `/auto-zone`, `/density` commands.

### Update 7/10 (`v0.8.6.7` -> `v0.8.7`) — Cities: Skylines II Curved Road & Auto-Bridge Spline Authoring (`IfcRoad` / `IfcBridge`)
- **Curved Quadratic Bézier Road & Auto-Bridge Kernel (`src/core/gis/city_builder.rs`, `src/core/evacuation_routing.rs`, `src/core/gis/mod.rs`, `src/core/mod.rs`)**:
  - Added [`RoadDrawMode`](src/core/gis/city_builder.rs) (`Straight`, `CurvedSpline`) and [`RoadProfileSample`](src/core/gis/city_builder.rs) plus backward-compatible `control_enu_m`, `auto_bridge_over_water`, and `elevation_offset_m` fields on [`IfcxRoadSegment`](src/core/gis/city_builder.rs).
  - Implemented [`IfcxRoadSegment::sample_centerline`](src/core/gis/city_builder.rs), vertical-smoothed [`IfcxRoadSegment::sample_3d_profile`](src/core/gis/city_builder.rs), junction snapping [`IfcxCityScene::snap_road_endpoint`](src/core/gis/city_builder.rs), automatic coastal/river water crossing promotion [`IfcxCityScene::add_curved_road_with_auto_bridge`](src/core/gis/city_builder.rs), curved setback snapping, multi-segment IFCX `UsdGeomMesh` emission, and [`test_v0867_curved_spline_road_and_auto_bridge_over_water`](src/core/gis/city_builder.rs).
- **3D Sloped Spline Extrusion, Piers & Cable-Stayed Coastal Bridges (`src/views/webgpu_earth/mesh_builders.rs`, `src/views/webgpu_earth/tests.rs`)**:
  - Upgraded [`push_city_builder_scene_enu`](src/views/webgpu_earth/mesh_builders.rs) with [`push_sloped_ribbon_strip_enu`](src/views/webgpu_earth/mesh_builders.rs) and [`push_curved_road_or_bridge_enu`](src/views/webgpu_earth/mesh_builders.rs) generating continuous mitered curved decks, guardrails, dashed center striping, terrain-grounded piers, diagonal stay cables & twin pylons on coastal water spans `>= 65 m`, plus [`test_v0867_curved_road_and_auto_bridge_webgpu_mesh`](src/views/webgpu_earth/tests.rs).
- **3-Click Curved Spline UX, Live Preview, Ribbon `"Roads"` & Slash Commands (`src/views/universal_canvas/`, `src/views/spatial_workspace/`)**:
  - Added 3-click `Start -> Bend -> End` curved spline authoring in `interaction.rs`, real-time 3D `[AUTO-BRIDGE]` corridor preview (`paint_road_spline_preview`), [`synthesize_demo_coastal_highway`](src/views/universal_canvas/mod.rs), Smart Ribbon `"Roads"` group (`Curve Rd`, `Straight`, `Bridge`, `Road Type`, `Undo Rd`) + live elevation/auto-bridge bar, and `/road-curve`, `/road-straight`, `/bridge-curve`, `/road-demo` commands.

### Update 6/10 (`v0.8.6.6` -> `v0.8.7`) — Interactive 3D Terrain & Water Sculpting (`IfcSite` Live Terraform)
- **Live 3D TIN Sculpting Engine (`src/core/gis/tin_surface.rs`, `src/core/gis/mod.rs`, `src/core/mod.rs`)**:
  - Added [`TerrainSculptBrush`](src/core/gis/tin_surface.rs) (`Raise`, `Lower`, `Flatten`, `Smooth`, `CarveWater`), [`TerrainSculptConfig`](src/core/gis/tin_surface.rs), [`TerrainSculptStrokeResult`](src/core/gis/tin_surface.rs), and [`SiteTerraformIfcxOverlay`](src/core/gis/tin_surface.rs).
  - Added `revision` tracking, [`TinSurfaceMesh::apply_sculpt_brush`](src/core/gis/tin_surface.rs) with quadratic falloff, selective triangle slope recomputation, cut/fill earthwork volume accumulation (`m³`), [`TinSurfaceMesh::restore_elevations_snapshot`](src/core/gis/tin_surface.rs) undo support, and [`test_v0866_interactive_terrain_sculpt_raise_flatten_smooth_and_carve_water`](src/core/gis/tin_surface.rs).
- **`IfcSite` IFCX Sync & Real-Time WebGPU Mesh Rebuild (`src/core/ifcx.rs`, `src/views/webgpu_earth/mod.rs`)**:
  - Registered namespace `eigengraph::gis::site_terraform` via [`IfcxStage::compose_with_site_terraform_overlay`](src/core/ifcx.rs) and coupled `TinSurfaceMesh::revision` into WebGPU site & coastal water cache hashes so sculpt strokes immediately update biome cliffs, seabed depth, and shoreline foam.
- **3D Raycast Sculpting, Brush Ring HUD, Persistence & Ribbon UX (`src/views/universal_canvas/`, `src/views/spatial_workspace/`)**:
  - Wired live raycast sculpting (`interaction.rs`), projected 3D falloff brush ring overlay (`paint_terrain_sculpt_brush_ring`), undo stack, `.eigen.json` `terrain_sculpt` persistence, horizontal `"Terraform"` ribbon group + live Radius/Power/Sea/Cut-Fill bar (`ribbon_ui.rs`), and `/raise`, `/lower`, `/flatten`, `/smooth`, `/carve`, `/sealevel`, `/sculpt-ifcx` commands.

### Update 5/10 (`v0.8.6.5` -> `v0.8.7`) — Realistic Living Earth Landscape Engine (`Cities: Skylines II × IFCX`: Mountains, Biomes, Ocean Waves & Shoreline Foam)
- **Coastal & Mountain Morphology Presets (`src/core/gis/tin_surface.rs`)**:
  - Extended [`DemTerrainPreset`](src/core/gis/tin_surface.rs) with `ArchipelagoBayAndVolcano`, `FjordRiverValley`, and `CoastalIslandMetropolis` featuring sub-sea bathymetry (`< -2 m MSL`), graded buildable urban harbor terraces (`~ +3.2 m` at site origin), meandering fjord waterways, and volcanic peaks up to `+90 m`, plus [`DemTerrainPreset::has_coastal_water`](src/core/gis/tin_surface.rs) and [`test_v0865_realistic_landscape_presets_have_sea_and_mountains`](src/core/gis/tin_surface.rs).
- **Pure WebGPU Biome Mountains (`material_kind = 28.0`) & Coastal Ocean Water (`material_kind = 29.0`) (`src/views/webgpu_earth/mesh_builders.rs`, `src/views/webgpu_earth/mod.rs`, `src/views/webgpu_earth/tests.rs`)**:
  - Added [`build_rtc_site_scene_mesh_with_landscape`](src/views/webgpu_earth/mesh_builders.rs) emitting smooth area-weighted terrain normals with elevation/slope biome metadata and [`build_rtc_coastal_water_mesh`](src/views/webgpu_earth/mesh_builders.rs) (`CoastalWaterGpuInput`) with optical depth and horizon sea skirts.
  - Implemented analytical WGSL terrain FBM biomes (seabed sandbars, wet/dry beach, meadow grass, hillside forest, stratified basalt rock cliffs, alpine snow caps, `5 m` contour hairlines) and animated ocean water (4-train Gerstner wave normals, Beer-Lambert depth absorption, dual-band shoreline surf foam, Schlick Fresnel sky reflections, Blinn-Phong sun specular) inside `EARTH_WGSL` + `water_surface` GPU mesh slot.
  - Added GPU mesh & live headless `wgpu` validation test [`test_v0865_realistic_biome_and_coastal_water_gpu_meshes`](src/views/webgpu_earth/tests.rs).
- **Canvas Controls, Persistence & Ribbon UX (`src/views/universal_canvas/`, `src/views/spatial_workspace/`, `src/views/settings.rs`)**:
  - Added [`UniversalCanvasState::apply_landscape_preset`](src/views/universal_canvas/mod.rs) plus persisted `realistic_landscape_enabled`, `sea_level_m`, and `show_water_surface` fields in [`UnifiedWorkspaceArchive`](src/views/universal_canvas/types.rs).
  - Added horizontal `"Landscape"` ribbon tiles (`Bay & Peak`, `Fjord`, `Island`, `Ocean`, `Biomes`) under `RibbonCategoryTab::Planning` and `/landscape`, `/bay`, `/fjord`, `/island` slash commands, plus updated `Settings -> About EigenGraph` Entry #18.

### Update 4/10 (`v0.8.6.4` -> `v0.8.7`) — Interior Daylight Autonomy (`sDA / ASE / DGP`), LEED v4.1 & Architectural Finishes Engine
- **Daylight Autonomy, Glare & Room Finishes Core (`src/core/daylight_interior.rs`, `src/core/mod.rs`, `src/core/ifcx.rs`)**:
  - Added [`evaluate_daylight_interior`](src/core/daylight_interior.rs) computing BRE Split-Flux Daylight Factor (`DF%`), spatial Daylight Autonomy (`sDA 300/50%`), Annual Sunlight Exposure (`ASE 1000,250h`), Useful Daylight Illuminance (`UDI 300-3000 lx`), simplified Wienold Daylight Glare Probability (`DGP`), `LEED v4.1 EQ` credits (`0-3`), `SNI 6197` lighting energy dimming savings (`kWh/m²/yr`), and per-zone room architectural finish + FF&E BOQ items under [`InteriorFinishPalette`](src/core/daylight_interior.rs) and [`InteriorSpaceTypology`](src/core/daylight_interior.rs).
  - Registered non-destructive IFCX namespace `eigengraph::design::daylight_interior` via [`IfcxStage::compose_with_daylight_interior_overlay`](src/core/ifcx.rs).
- **Pure WebGPU Work-Plane Lux Heatmap (`material_kind = 27.0`), CPU Fallback & Smart Ribbon Studio (`src/views/webgpu_earth/`, `src/views/universal_canvas/`, `src/views/spatial_workspace/`, `src/views/settings.rs`, `src/app.rs`)**:
  - Added [`build_rtc_daylight_interior_mesh`](src/views/webgpu_earth/mesh_builders.rs), WGSL shader branch `kind >= 26.5`, CPU vector fallback [`paint_cpu_daylight_interior_fallback`](src/views/universal_canvas/render_layers.rs), `.eigen.json` `daylight_config` persistence, 2-tab [`render_daylight_interior_drawer`](src/views/spatial_workspace/drawers.rs), `"Daylight & Interior"` horizontal tiles under `RibbonCategoryTab::Sustainability`, `/daylight`, `/lux`, `/sda`, `/daylight-3d`, `/daylight-ifcx` commands, Gemini directives, and updated `Settings -> About EigenGraph` Entry #15.

### Update 3/10 (`v0.8.6.3` -> `v0.8.7`) — `Settings -> About EigenGraph`: Complete Feature Catalog & Mathematical Logic Reference
- **Feature & Mathematical Formulation Catalog (`src/views/settings.rs`)**:
  - Replaced chronological release highlights inside [`SettingsView::render_about`](src/views/settings.rs) with [`ENGINEERING_MATH_CATALOG`](src/views/settings.rs) (`18` core computational engines grouped across `8` domain tabs [`ABOUT_MATH_CATEGORIES`](src/views/settings.rs)), detailing governing equations (`Sherman-Morrison`, `Woodbury Rank-2`, `HHT-alpha`, `Bouc-Wen`, `Kingery-Bulmash`, `ISO 834`, `ASCE 7/41`, `ACI 318 / SNI 2847`, `Hasofer-Lind FORM/SORM`, `Seed-Idriss`, `SNI 6389 OTTV/RTTV`, `CPM/AHSP/EN 15978`, `STA/LTA`, `MAC`, `A*`, `BSP CSG`, `ECEF->RTC ENU`) and applicable engineering standards.
  - Added interactive domain filter pills and live keyword search (`about_category_filter`, `about_search_query`) plus unit test [`test_v0863_about_feature_catalog_and_math_logic_filters`](src/views/settings.rs).

### Update 2/10 (`v0.8.6.2` -> `v0.8.7`) — Smart Layered Ribbon Dynamic Island (`10-Category AEC Lifecycle Ribbon`)
- **10-Category Horizontal AEC Lifecycle Ribbon (`src/views/spatial_workspace/types.rs`, `src/views/spatial_workspace/ribbon_ui.rs`, `src/views/spatial_workspace/mod.rs`)**:
  - Added [`RibbonCategoryTab`](src/views/spatial_workspace/types.rs) (`Planning`, `Drafting`, `Modeling`, `Scheduling`, `Budgeting`, `Sustainability`, `Facility`, `Safety`, `Construction`, `Industrialization`) paired with a highlighted `File` Vault trigger pill, Quick-Access bar (`Vault`, `Save`, `Undo`, `Redo`, `3D`, `Project · Level`, utilities), horizontal grouped icon-above-caption tool tiles (`ribbon_tool_tile`), and soft-pill group footers (`ribbon_group`).
- **Exclusive Smart Layer Switching (`src/views/spatial_workspace/island_ui.rs`, `src/views/spatial_workspace/tests.rs`)**:
  - Added [`active_focus_layer_info`](src/views/spatial_workspace/mod.rs) and [`close_focus_layer_return_to_ribbon`](src/views/spatial_workspace/mod.rs) with [`render_smart_layer2_header`](src/views/spatial_workspace/ribbon_ui.rs) (`← Ribbon | Active Overlay | ×`) so opening Project Browser (Vault), Studio Drawers, Smart Inspector, Slash Commands, or AI Chat swaps into Layer 2 in-place without stacking Layer 1 Ribbon underneath while preserving a single thin AI Prompt bar at the bottom.
  - Added [`test_v0862_smart_layered_ribbon_dynamic_island`](src/views/spatial_workspace/tests.rs) verifying all 10 categories at Desktop (`1000px`), Tablet (`700px`), and Mobile (`390px`) plus Layer 2 breadcrumb switching.

### Update 1/10 (`v0.8.6.1` -> `v0.8.7`) — 3D Solar Irradiation, Cast Shadow & OTTV Facade Envelope Engine (`SNI 6389 / ASHRAE 90.1`)
- **3D Solar Irradiation & OTTV/RTTV Envelope Engine (`src/core/solar_envelope.rs`, `src/core/mod.rs`, `src/core/ifcx.rs`)**:
  - Added [`evaluate_solar_envelope`](src/core/solar_envelope.rs) coupling active BIM geometry (or active 3D massing study) and `SiteEnvironmentalCoupling` latitude into astronomical sun altitude/azimuth vectors, orientation-resolved Solar Factors (`North`, `East`, `South`, `West`, `Roof`), glazing presets (`ClearSingle`, `TintedDouble`, `LowESpectrallySelective`, `TripleHighPerf`), external shading devices (`None`, `HorizontalOverhang`, `VerticalFins`, `EggCrateLouvers`), SNI 6389 / ASHRAE 90.1 OTTV & RTTV compliance (`35 W/m²` limit), annual cooling energy intensity (`kWh/m²/yr`), per-story 3D ENU irradiance heatmap panels, and analytical cast ground shadows.
  - Registered non-destructive IFCX namespace `eigengraph::design::solar_ottv` via [`IfcxStage::compose_with_solar_ottv_overlay`](src/core/ifcx.rs).
- **Pure WebGPU Solar Thermal Heatmap & Cast Shadow Pass (`src/views/webgpu_earth/mesh_builders.rs`, `src/views/webgpu_earth/mod.rs`, `src/views/universal_canvas/`)**:
  - Added `material_kind = 26.0` WGSL emissive thermal irradiance shader branch and dedicated `solar_envelope` GPU slot rendered via [`build_rtc_solar_envelope_mesh`](src/views/webgpu_earth/mesh_builders.rs) with sun vector beam + beacon, alongside pure-vector CPU fallback [`paint_cpu_solar_envelope_fallback`](src/views/universal_canvas/render_layers.rs) and `.eigen.json` persistence (`solar_envelope_config`).
- **Solar OTTV Dynamic Island Studio, Slash Commands & Icon-Only Deck Triggers (`src/views/spatial_workspace/`, `src/app.rs`)**:
  - Added 2-tab width-first [`render_solar_envelope_drawer`](src/views/spatial_workspace/drawers.rs) (Glazing/Shading presets, WWR%/SHGC/Depth/Month/Hour tuning, OTTV vs `35 W/m²` scorecard, and pure-vector `N/E/S/W/Roof` OTTV bar chart), icon-only `AppIcon::Sun` triggers in Hover Studio Deck, `/solar`, `/ottv`, `/shadow`, `/solar-3d`, `/solar-ifcx` commands, and Gemini directives (`[[RUN_SOLAR_OTTV:...]]`, `[[TOGGLE_SOLAR_3D]]`, `[[EXPORT_SOLAR_IFCX]]`).

## [v0.8.6] — 2026-11-26

### Update 10/10 (`v0.8.6` Milestone Release) — Master Index `S-000` (`S-100`–`S-115`), Full Verification & Production Release
- **Master Engineering Dossier Index (`src/core/vector_dossier.rs`, `src/app.rs`, `src/views/spatial_workspace/`)**:
  - Integrated Sheet `S-115` (*Zoning, Spatial Program & Concept Feasibility Brief*) into [`evaluate_master_dossier_entries`](src/core/vector_dossier.rs) and [`build_master_dossier_index_svg`](src/core/vector_dossier.rs) (`16` deliverable sheets `S-100`–`S-115` on Archival A3 Landscape Sheet `S-000` with SHA-256 governance seal).
- **Version Bump, Documentation & Full Verification (`Cargo.toml`, `src/views/settings.rs`, `docs/`, `README.md`, `sw.js`)**:
  - Bumped semantic version to `v0.8.6` across `Cargo.toml`, `Settings -> About EigenGraph`, `docs/CHANGELOG.md`, `docs/IFCX Earth.md`, `README.md`, `docs/UI_ARCHITECTURE.md`, and `sw.js`.
  - Executed full native library unit tests (`cargo test --lib`), `wasm32-unknown-unknown` verification (`cargo check`), and release WebAssembly build before pushing to `origin main`.

### Update 9/10 (`v0.8.5.9` -> `v0.8.6`) — Chained 6-Stage AI Building Design Agent (`Concept -> Engineered BIM`) & Archival Sheet `S-115`
- **Chained AI Building Design Pipeline (`src/core/design_agent.rs`, `src/core/ifcx.rs`, `src/core/mod.rs`)**:
  - Added [`parse_design_brief_prompt`](src/core/design_agent.rs), [`looks_like_building_design_brief`](src/core/design_agent.rs), and [`execute_chained_design_pipeline`](src/core/design_agent.rs) chaining 6 autonomous engineering stages from a natural-language brief or RFP (`Brief Extraction` -> `Site Zoning & Solar` -> `Spatial Program Stack & Pack` -> `Multi-Option Massing Explorer` -> `1-Click Mass-to-Engineered-BIM` -> `EigenGate 6-DOF Redundancy Audit`) plus non-destructive `eigengraph::design::concept_pipeline` IFCX composition (`IfcxStage::compose_with_design_pipeline_overlay`).
- **Archival A3 Pure-Vector Sheet `S-115` (`src/core/vector_dossier.rs`)**:
  - Added [`build_feasibility_brief_annex_svg`](src/core/vector_dossier.rs) (`1600 x 1131` A3 landscape pure-vector SVG, `0` `<image>` tags, SHA-256 governance seal) uniting site setback plan & solar compliance, department stack/adjacency bars, 4-option massing cost/carbon comparison, and the 6-stage pipeline & `EigenGate` audit ledger.
- **Design Agent Drawer, Icon-Only Island Triggers, NLP Interception & App Wiring (`src/views/universal_canvas/mod.rs`, `src/views/spatial_workspace/`, `src/app.rs`)**:
  - Added `render_design_agent_drawer` with quick RFP presets, multiline brief editor, and live 6-stage trace; icon-only `AppIcon::Sparkles` & `AppIcon::Document` triggers inside the minimalist Hover Studio Deck; `/design`, `/rfp`, `/sheet-s115`, `/design-ifcx` commands; natural-language brief interception in both `Planning` and `Fast` modes; and `[[RUN_DESIGN_PIPELINE:...]]` / `[[EXPORT_FEASIBILITY_S115]]` / `[[EXPORT_DESIGN_IFCX]]` Gemini directives.

### Update 8/10 (`v0.8.5.8` -> `v0.8.6`) — Multi-Option Massing Explorer & 1-Click Mass-to-Engineered-BIM (`eigengraph::design::massing_study`)
- **Multi-Option Architectural Massing & 1-Click Mass-to-BIM Engine (`src/core/massing_agent.rs`, `src/core/ifcx.rs`, `src/core/mod.rs`)**:
  - Added [`evaluate_massing_options`](src/core/massing_agent.rs) coupling active `SiteZoningReport`, `SpatialProgramReport`, and `SiteEnvironmentalCoupling` into four comparative architectural archetypes (`PodiumTower`, `CourtyardBlock`, `LinearSlabBar`, `SteppedTerrace`) across three structural framing systems (`RcMomentCore`, `CompositeSteelCore`, `DiagridHybrid`), computing `GFA`, `KDB/KLB`, daylighting score, physics-coupled `EigenGate` redundancy index (`ARI`), `Max DCR%`, `5D` cost (`USD` & `IDR`), `6D` embodied carbon (`tCO2e`), and composite ranking, plus `.eigen.json` persistence (`UnifiedWorkspaceArchive::massing_config`) and non-destructive `eigengraph::design::massing_study` IFCX overlays (`IfcxStage::compose_with_massing_study_overlay`).
  - Added [`convert_massing_option_to_bim`](src/core/massing_agent.rs) for 1-click synthesis of a complete parametric `BimProject` (levels, structural grids, columns, steel/RC beams, central shear-wall core with access opening, compound exterior/courtyard walls with WWR-scaled openings, slabs with courtyard cutouts, and pad footings) ready for live 6-DOF FEM + `EigenGate` evaluation.
- **3D Pure WebGPU (`wgpu` + WGSL) Multi-Option Massing Explorer + CPU Fallback (`src/views/webgpu_earth/`, `src/views/universal_canvas/`)**:
  - Added [`build_rtc_massing_study_mesh`](src/views/webgpu_earth/mesh_builders.rs) (`MassingStudyGpuInput`, `material_kind = 25.0`, WGSL `kind >= 24.5` tiered massing ribbons, core highlight, optional structural bay columns & roof ARI beacon, 0% raster), dedicated `massing_study` GPU slot inside `WebGpuEarthResources`, and pure-vector CPU fallback (`paint_cpu_massing_study_fallback`).
- **Massing Studio Drawer, Icon-Only Dynamic Island Triggers, Commands & Directives (`src/views/spatial_workspace/`, `src/app.rs`)**:
  - Added the 2-tab width-first **Multi-Option Massing Explorer & 1-Click Mass-to-BIM** drawer (`Options & Mass-to-BIM` + `Grid, Framing & Trade-Off` with vector trade-off bar chart), icon-only `AppIcon::Building` triggers inside the minimalist Dynamic Island, `/massing`, `/mass-to-bim`, `/massing-3d`, `/massing-ifcx` slash commands, `[[RUN_MASSING_STUDY:...]]` / `[[ADOPT_MASSING_TO_BIM]]` / `[[TOGGLE_MASSING_3D]]` / `[[EXPORT_MASSING_IFCX]]` Gemini directives, and live BIM adoption + IFCX checkpointing in `app.rs`.

### Update 7/10 (`v0.8.5.7` -> `v0.8.6`) — Spatial Programming, Adjacency Matrix & 3D Stack/Pack Engine (`eigengraph::design::spatial_program`)
- **Spatial Programming, Stacking & Deterministic 2D Floor-Plate Packing (`src/core/program_agent.rs`, `src/core/ifcx.rs`, `src/core/mod.rs`)**:
  - Added [`evaluate_spatial_program`](src/core/program_agent.rs) with 5 building typology presets (`MixedUseTower`, `OfficeHeadquarters`, `ResidentialApartment`, `HealthcareHospital`, `UniversityCampus`), editable unit counts and unit areas (`ProgramSpaceEntry`), vertical story stacking into active `SiteZoningReport` podium/tower plates, deterministic binary slicing-tree 2D floor-plate packing (`PackedRoomBlock3D`), 5-rule AEC adjacency scoring (`AdjacencyPairScore`), `.eigen.json` persistence (`UnifiedWorkspaceArchive::program_config`), and non-destructive `eigengraph::design::spatial_program` IFCX overlays (`IfcxStage::compose_with_spatial_program_overlay`).
- **3D Pure WebGPU (`wgpu` + WGSL) Stacked & Packed Space Blocks + CPU Fallback (`src/views/webgpu_earth/`, `src/views/universal_canvas/`)**:
  - Added [`build_rtc_spatial_program_mesh`](src/views/webgpu_earth/mesh_builders.rs) (`SpatialProgramGpuInput`, `material_kind = 24.0`, WGSL `kind >= 23.5` analytical block shading & Fresnel rim shader, 0% raster), dedicated `spatial_program` GPU slot inside `WebGpuEarthResources`, and pure-vector CPU fallback (`paint_cpu_spatial_program_fallback`).
- **Program Studio Drawer, Icon-Only Triggers, Commands & Directives (`src/views/spatial_workspace/`, `src/app.rs`)**:
  - Added the 2-tab width-first **Spatial Program, Adjacency & 3D Stack/Pack Studio** drawer (`Program Table & Stack` with live 2-way schedule editing & story filter + `Adjacency & Floor-Plate` with pure-vector 2D room-packing plan), icon-only `AppIcon::BoxPackage` triggers inside the minimalist Dynamic Island, `/program`, `/stack`, `/pack`, `/adjacency`, `/program-3d`, `/program-ifcx` slash commands, and `[[RUN_SPATIAL_PROGRAM:...]]` / `[[TOGGLE_PROGRAM_3D]]` / `[[EXPORT_PROGRAM_IFCX]]` Gemini directives.

### Update 6/10 (`v0.8.5.6` -> `v0.8.6`) — Site Zoning & 3D Buildable Envelope Engine (`KDB/KLB/GSB` + Sun Path) & Minimalist Icon-Only Dynamic Island
- **Site Zoning & 3D Buildable Envelope Core Engine (`src/core/zoning_agent.rs`, `src/core/ifcx.rs`, `src/core/mod.rs`)**:
  - Added [`evaluate_site_zoning`](src/core/zoning_agent.rs) with 5 urban district presets (`CommercialCbd`, `MixedUseUrban`, `ResidentialHighDensity`, `MidRiseInstitutional`, `LowRiseSuburban`), deterministic `KDB/BCR`, `KLB/FAR`, `KDH/Green`, `GSB` front/side/rear setback, and height cap calculations coupled against active `BimProject` footprint/stories and `SiteEnvironmentalCoupling` latitude.
  - Synthesizes 3D ENU lot boundary, podium, and stepped-back tower buildable envelope prisms (`ZoningTierPrism3D`), hourly analytical diurnal Sun Path trajectories (`SunPositionPoint3D`), 5-clause regulatory compliance audits (`ZoningComplianceItem`), `.eigen.json` persistence (`UnifiedWorkspaceArchive::zoning_config`), and non-destructive `eigengraph::design::zoning_envelope` IFCX overlays (`IfcxStage::compose_with_zoning_envelope_overlay`).
- **3D Pure WebGPU (`wgpu` + WGSL) Buildable Envelope & Sun Path + CPU Fallback (`src/views/webgpu_earth/`, `src/views/universal_canvas/`)**:
  - Added [`build_rtc_zoning_envelope_mesh`](src/views/webgpu_earth/mesh_builders.rs) (`ZoningEnvelopeGpuInput`, `material_kind = 23.0`, WGSL `kind >= 22.5` analytical envelope grid & Fresnel rim shader, 0% raster), dedicated `zoning_envelope` GPU slot inside `WebGpuEarthResources`, and pure-vector CPU fallback (`paint_cpu_zoning_envelope_fallback`).
- **Minimalist Icon-Only Dynamic Island, Zoning Drawer, Commands & Directives (`src/views/spatial_workspace/`, `src/app.rs`)**:
  - Redesigned the resting Dynamic Island and 4-tab Hover Studio Deck (`View & Lens`, `BIM & Story`, `GIS & Site`, `CAD & Export`) into a compact, minimalist **100% icon-only** Liquid Glass capsule (zero static button words or composer placeholder sentences; full descriptions preserved in hover tooltips), tightened resting capsule width (`320–440 px` desktop), and added the 2-tab width-first **Site Zoning & 3D Buildable Envelope** drawer (`Zoning & Envelope` + `Solar Path & Compliance`), `/zoning`, `/envelope`, `/far`, `/kdb`, `/klb`, `/sunpath`, `/zoning-3d`, `/zoning-ifcx` slash commands, and `[[RUN_SITE_ZONING:...]]` / `[[TOGGLE_ZONING_3D]]` / `[[EXPORT_ZONING_IFCX]]` Gemini directives.

### Update 5/10 (`v0.8.5.5` -> `v0.8.6`) — Horizontal EigenGate & EigenFlow Banner Logos & README Engine Documentation
- Added horizontal `1024×571` rounded banner logos [`assets/eigengate-logo.png`](assets/eigengate-logo.png) and [`assets/eigenflow-logo.png`](assets/eigenflow-logo.png) matching `assets/logo.png`, with shared wordmark typography height and seamless white cards.
- Placed **EigenGraph**, **EigenGate**, and **EigenFlow** horizontal banner logos side-by-side at the top of `README.md` alongside a dedicated **Core Computational Engines: EigenGate & EigenFlow** explanation section and `v0.8.5` header badges.

### Update 4/10 (`v0.8.5.4` -> `v0.8.6`) — High-Res EigenGraph, EigenGate & EigenFlow Brand Icon Triad Refresh
- Replaced `assets/icon.png` (1024×1024), `assets/favicon-circle.png` (384×384), `assets/favicon-48.png` (48×48), root `favicon.ico` (48/32/16), and `assets/logo.png` (1024×571) with the high-resolution crimson-to-plum leaping horse `EigenGraph` brand artwork.
- Added companion `assets/eigengate-icon.png` and `assets/eigenflow-icon.png` (1024×1024) brand icons to `assets/` and showcased the EigenGate / EigenGraph / EigenFlow triad in `README.md`.
- Bumped favicon cache-busters to `?v=3` in `index.html` and PWA Service Worker cache key to `eigengraph-pwa-v0.8.5-4` in `sw.js`.

### Update 3/10 (`v0.8.5.3` -> `v0.8.6`) — Root `favicon.ico`, Canonical URL & Google Favicon Cache-Busting
- Added multi-resolution root `favicon.ico` (48×48, 32×32, 16×16) generated from the circular crimson graph-horse emblem and copied via Trunk so `/favicon.ico` serves a real `image/x-icon` instead of the SPA HTML fallback.
- Added `<link rel="canonical" href="https://eigengraph.net/" />`, `?v=2` favicon cache-buster URLs in `index.html`, and refreshed PWA cache key (`eigengraph-pwa-v0.8.5-3`) in `sw.js`.

### Update 2/10 (`v0.8.5.2` -> `v0.8.6`) — Unified Crimson Graph-Horse Brand Icons & Logo Refresh
- Replaced all application, web, PWA, and documentation brand icons (`assets/icon.png` 1024×1024, `assets/favicon-circle.png` 384×384, `assets/favicon-48.png` 48×48, and `assets/logo.png` 1024×571) with the unified crimson triangulated graph-horse emblem.
- Bumped PWA Service Worker cache key (`eigengraph-pwa-v0.8.5-2`) in `sw.js` to refresh cached icons immediately upon deployment.

### Update 1/10 (`v0.8.5.1` -> `v0.8.6`) — Circular Google Search Favicon & Building Information Modeling Web Metadata
- Added circular anti-aliased search favicons (`assets/favicon-circle.png` 384×384 and `assets/favicon-48.png` 48×48, exact 48px multiples per Google Search favicon guidelines) cropped cleanly from the white-backed 3D graph emblem without drop-shadow borders, while preserving `assets/icon.png` for desktop and PWA app icons.
- Updated `index.html`, `manifest.webmanifest`, and `sw.js` with `<title>EigenGraph — Building Information Modeling</title>`, Open Graph tags, `WebSite` JSON-LD structured data, Trunk favicon asset copy links, and PWA cache refresh (`v0.8.5`).

---

## [v0.8.5] — 2026-11-25

### Update 10/10 (`v0.8.5` Milestone Release) — Master Engineering Dossier Index (`S-000` / `S-100`–`S-114`), Unified Verification & Production Deployment
- **Master Engineering Dossier Index (`src/core/vector_dossier.rs`, `src/core/ifcx.rs`, `src/core/mod.rs`)**:
  - Added [`evaluate_master_dossier_entries`](src/core/vector_dossier.rs) and [`build_master_dossier_index_svg`](src/core/vector_dossier.rs) (`SHEET S-000`, `1600 x 1131` pure vector, 0 `<image>` tags) indexing all 15 sheets (`S-100` through `S-114`) with SHA-256 governance sealing and non-destructive `eigengraph::governance::master_dossier_index` IFCX composition (`IfcxStage::compose_with_master_dossier_overlay`).
- **Dynamic Island, Slash Commands & Version Bump (`Cargo.toml`, `src/views/settings.rs`, `docs/IFCX Earth.md`, `src/views/spatial_workspace/`, `src/app.rs`)**:
  - Added `Dossier S-000` toolbar pill, `/master-dossier` & `/dossier-index` commands, `[[EXPORT_MASTER_DOSSIER_INDEX]]` Gemini directive, and bumped semantic version across `Cargo.toml`, `Settings -> About EigenGraph`, `docs/CHANGELOG.md`, and `docs/IFCX Earth.md` to `v0.8.5`.

### Update 9/10 (`v0.8.4.9`) — 4D/5D/6D Construction Sequence, Cost S-Curve & Embodied Carbon LCA 3D Studio (`CPM` / `AHSP` / `EN 15978`) + Sheet `S-114`
- **BIM-Coupled 4D/5D/6D Construction & LCA Engine (`src/core/construction_lca_studio.rs`, `src/core/ifcx.rs`, `src/core/mod.rs`)**:
  - Added [`evaluate_construction_lca_studio`](src/core/construction_lca_studio.rs) coupling `BimProject` levels/footprint/quantities and site rain delay + remote logistics multipliers into [`ScheduleEngine::compute_cpm`](src/core/schedule.rs), [`ScheduleEngine::generate_scurve`](src/core/schedule.rs), [`CostEngine`](src/core/cost.rs), and [`CarbonSteelRoute`](src/core/carbon.rs), evaluating EN 15978 A1–A5 embodied carbon (`BF-BOF` / `EAF` / `DRI-H2` + `OPC` / `GGBS 30%` / `Geopolymer`), GBCI Greenship / LEED tiers, 3D ENU story erection sequence prisms & slewing tower crane, `.eigen.json` persistence (`UnifiedWorkspaceArchive::construction_lca_config`), and non-destructive `eigengraph::analysis::construction_4d5d6d` IFCX overlays (`IfcxStage::compose_with_construction_lca_overlay`).
- **3D Pure WebGPU (`wgpu` + WGSL) Story Sequence & Slewing Crane + Sheet `S-114` (`src/views/webgpu_earth/`, `src/views/universal_canvas/`, `src/core/vector_dossier.rs`)**:
  - Added [`build_rtc_construction_lca_mesh`](src/views/webgpu_earth/mesh_builders.rs) (`ConstructionLcaGpuInput`, `material_kind = 22.0`, WGSL `kind >= 21.5` 4D erection scan & Fresnel rim glow shader, 0% raster), dedicated `construction_lca` GPU slot inside `WebGpuEarthResources`, pure-vector CPU fallback (`paint_cpu_construction_lca_fallback`), and archival A3 landscape Sheet `S-114` Pure-Vector Annex SVG (`build_construction_lca_annex_svg`, 0 `<image>` tags).
- **Width-First Dynamic Island `4D/5D/6D Studio`, Commands & Directives (`src/views/spatial_workspace/`, `src/app.rs`)**:
  - Added the 2-tab width-first Dynamic Island drawer (`4D Sequence & 5D S-Curve` + `6D Carbon LCA & QTO`), `4D/5D/6D` toolbar pill, `/4d-studio`, `/sequence`, `/scurve`, `/lca`, `/4d-3d`, `/4d-ifcx`, `/4d-svg` slash commands, and `[[RUN_CONSTRUCTION_LCA:...]]` / `[[TOGGLE_CONSTRUCTION_3D]]` / `[[EXPORT_CONSTRUCTION_ANNEX]]` Gemini directives.

### Update 8/10 (`v0.8.4.8`) — Deep Foundation Pile Group, Winkler Springs & Punching Shear 3D Studio (`ACI 318-19 §22.6` / `SNI 8460:2017`) + Sheet `S-113`
- **BIM-Coupled Deep Foundation & SSI Engine (`src/core/foundation_studio.rs`, `src/core/ifcx.rs`, `src/core/mod.rs`)**:
  - Added [`evaluate_foundation_studio`](src/core/foundation_studio.rs) coupling `BimProject` footings/columns/levels and site seismic hazard into [`GeotechEngine::evaluate_pile_group`](src/core/geotech.rs), [`GeotechEngine::compute_winkler_springs`](src/core/geotech.rs), [`GeotechEngine::audit_punching_shear`](src/core/geotech.rs), and [`GeotechEngine::evaluate_ssi_modal_shift`](src/core/geotech.rs), computing Converse-Labarre group efficiency (`Eg`), biaxial pile load envelopes, 6-DOF Winkler subgrade springs, two-way punching shear `vu` vs `phi*Vc`, 3D ENU pile caps/shafts/spring nodes, `.eigen.json` persistence (`UnifiedWorkspaceArchive::foundation_studio_config`), and non-destructive `eigengraph::analysis::deep_foundation` IFCX overlays (`IfcxStage::compose_with_foundation_overlay`).
- **3D Pure WebGPU (`wgpu` + WGSL) Pile Caps, Shafts & Springs + Sheet `S-113` (`src/views/webgpu_earth/`, `src/views/universal_canvas/`, `src/core/vector_dossier.rs`)**:
  - Added [`build_rtc_foundation_mesh`](src/views/webgpu_earth/mesh_builders.rs) (`FoundationGpuInput`, `material_kind = 21.0`, WGSL `kind >= 20.5` subsurface soil wave & load rim glow shader, 0% raster), dedicated `deep_foundation` GPU slot inside `WebGpuEarthResources`, pure-vector CPU fallback (`paint_cpu_foundation_fallback`), and archival A3 landscape Sheet `S-113` Pure-Vector Annex SVG (`build_deep_foundation_annex_svg`, 0 `<image>` tags).
- **Width-First Dynamic Island `Foundation Studio`, Commands & Directives (`src/views/spatial_workspace/`, `src/app.rs`)**:
  - Added the 2-tab width-first Dynamic Island drawer (`Pile Group & Cap` + `Winkler SSI & Punching`), `Foundation` toolbar pill, `/foundation`, `/pile-group`, `/punching`, `/winkler`, `/foundation-3d`, `/foundation-ifcx`, `/foundation-svg` slash commands, and `[[RUN_FOUNDATION:...]]` / `[[TOGGLE_FOUNDATION_3D]]` / `[[EXPORT_FOUNDATION_ANNEX]]` Gemini directives.

### Update 7/10 (`v0.8.4.7`) — Structural Reliability (`FORM/SORM` β-Index, Sensitivity & FEMA P-58 Fragility) 3D Studio (`ASCE 7-22` / `EN 1990` / `ISO 2394`) + Sheet `S-112`
- **BIM-Coupled Probabilistic Reliability & Fragility Engine (`src/core/reliability_studio.rs`, `src/core/ifcx.rs`, `src/core/mod.rs`)**:
  - Added [`evaluate_reliability_studio`](src/core/reliability_studio.rs) coupling `BimProject` columns/levels and site seismic demands into Rackwitz-Fiessler Hasofer-Lind First-Order Reliability Method (`FORM`), Breitung curvature-corrected Second-Order Reliability Method (`SORM`), Log-Normal `FOSM`, 4-variable Hasofer-Lind directional sensitivity importance tornado (`alpha^2 %`), FEMA P-58 multi-state seismic fragility curves, `.eigen.json` persistence (`UnifiedWorkspaceArchive::reliability_studio_config`), and non-destructive `eigengraph::analysis::reliability_form` IFCX overlays (`IfcxStage::compose_with_reliability_overlay`).
- **3D Pure WebGPU (`wgpu` + WGSL) Member Beta Contours & Risk Beacons + Sheet `S-112` (`src/views/webgpu_earth/`, `src/views/universal_canvas/`, `src/core/vector_dossier.rs`)**:
  - Added [`build_rtc_reliability_mesh`](src/views/webgpu_earth/mesh_builders.rs) (`ReliabilityGpuInput`, `material_kind = 20.0`, WGSL `kind >= 19.5` beta-risk pulse & Fresnel rim glow shader, 0% raster), dedicated `reliability_form` GPU slot inside `WebGpuEarthResources`, pure-vector CPU fallback (`paint_cpu_reliability_fallback`), and archival A3 landscape Sheet `S-112` Pure-Vector Annex SVG (`build_reliability_form_annex_svg`, 0 `<image>` tags).
- **Width-First Dynamic Island `Reliability Studio`, Commands & Directives (`src/views/spatial_workspace/`, `src/app.rs`)**:
  - Added the 2-tab width-first Dynamic Island drawer (`FORM/SORM & Sensitivity` + `FEMA P-58 Fragility & Audit`), `Reliability` toolbar pill, `/reliability`, `/form`, `/sorm`, `/fragility`, `/reliability-3d`, `/reliability-ifcx`, `/reliability-svg` slash commands, and `[[RUN_RELIABILITY:...]]` / `[[TOGGLE_RELIABILITY_3D]]` / `[[EXPORT_RELIABILITY_ANNEX]]` Gemini directives.

### Update 6/10 (`v0.8.4.6`) — Composite Steel-Concrete Deck, Shear Stud Layout & AISC DG11 Floor Vibration 3D Studio (`AISC 360-16 Ch. I` / `DG11`) + Sheet `S-111`
- **BIM-Coupled Composite Deck & DG11 Vibration Engine (`src/core/composite_studio.rs`, `src/core/ifcx.rs`, `src/core/mod.rs`)**:
  - Added [`evaluate_composite_studio`](src/core/composite_studio.rs) coupling `BimProject` floor bays into [`CompositeBeamEngine::evaluate_composite_beam`](src/core/composite.rs), evaluating headed shear stud capacities (`Qn`, `Rg`, `Rp`), PNA tracking, unshored wet concrete safety, AISC Design Guide 11 walking excitation floor vibration (`f_n`, `%g` acceleration), 3D ENU composite slab strips & stud pin arrays, `.eigen.json` persistence (`UnifiedWorkspaceArchive::composite_studio_config`), and non-destructive `eigengraph::analysis::composite_deck` IFCX overlays (`IfcxStage::compose_with_composite_overlay`).
- **3D Pure WebGPU (`wgpu` + WGSL) Deck Strips & Shear Studs + Sheet `S-111` (`src/views/webgpu_earth/`, `src/views/universal_canvas/`, `src/core/vector_dossier.rs`)**:
  - Added [`build_rtc_composite_mesh`](src/views/webgpu_earth/mesh_builders.rs) (`CompositeGpuInput`, `material_kind = 19.0`, WGSL `kind >= 18.5` corrugated deck & rim glow shader, 0% raster), dedicated `composite_deck` GPU slot inside `WebGpuEarthResources`, pure-vector CPU fallback (`paint_cpu_composite_fallback`), and archival A3 landscape Sheet `S-111` Pure-Vector Annex SVG (`build_composite_deck_annex_svg`, 0 `<image>` tags).
- **Width-First Dynamic Island `Composite Studio`, Commands & Directives (`src/views/spatial_workspace/`, `src/app.rs`)**:
  - Added the 2-tab width-first Dynamic Island drawer (`Deck & Shear Studs` + `DG11 Vibration & Deflection`), `Composite` toolbar pill, `/composite`, `/studs`, `/floor-vib`, `/composite-3d`, `/composite-ifcx`, `/composite-svg` slash commands, and `[[RUN_COMPOSITE:...]]` / `[[TOGGLE_COMPOSITE_3D]]` / `[[EXPORT_COMPOSITE_ANNEX]]` Gemini directives.

### Update 5/10 (`v0.8.4.5`) — Post-Tensioned & Prestressed Tendon Drape, Prestress Losses & Camber 3D Studio (`ACI 318-19 Ch. 24` / `SNI 2847` / `PCI 8th Ed.`) + Sheet `S-110`
- **BIM-Coupled Prestressed & PT Tendon Studio (`src/core/prestress_studio.rs`, `src/core/ifcx.rs`, `src/core/mod.rs`)**:
  - Added [`evaluate_prestress_studio`](src/core/prestress_studio.rs) coupling `BimProject` girder spans/elevations into [`PrestressedConcreteEngine::evaluate_girder`](src/core/prestressed_concrete.rs), generating discretized 3D ENU draped tendon polylines (`Parabolic`, `HarpedTwoPoint`, `StraightEccentric`), live/dead anchorage zone blocks (`AnchorageZone3D`), immediate & long-term loss waterfalls, ACI Tension Class U/T/C checks, initial/long-term camber, `.eigen.json` persistence (`UnifiedWorkspaceArchive::prestress_studio_config`), and non-destructive `eigengraph::analysis::prestress_tendon` IFCX overlays (`IfcxStage::compose_with_prestress_overlay`).
- **3D Pure WebGPU (`wgpu` + WGSL) Draped Tendons & Anchorages + Sheet `S-110` (`src/views/webgpu_earth/`, `src/views/universal_canvas/`, `src/core/vector_dossier.rs`)**:
  - Added [`build_rtc_prestress_mesh`](src/views/webgpu_earth/mesh_builders.rs) (`PrestressGpuInput`, `material_kind = 18.0`, WGSL `kind >= 17.5` animated post-tensioning cable wave & Fresnel rim glow shader, 0% raster), dedicated `prestress` GPU slot inside `WebGpuEarthResources`, pure-vector CPU fallback (`paint_cpu_prestress_fallback`), and archival A3 landscape Sheet `S-110` Pure-Vector Annex SVG (`build_prestress_tendon_annex_svg`, 0 `<image>` tags).
- **Width-First Dynamic Island `PT / Tendon Studio`, Commands & Directives (`src/views/spatial_workspace/`, `src/app.rs`)**:
  - Added the 2-tab width-first Dynamic Island drawer (`Tendon Profile & Losses` + `Fiber Stress, Shear & Camber`), `PT / Tendon` toolbar pill, `/prestress`, `/tendon`, `/pt-losses`, `/prestress-3d`, `/prestress-ifcx`, `/prestress-svg` slash commands, and `[[RUN_PRESTRESS:...]]` / `[[TOGGLE_PRESTRESS_3D]]` / `[[EXPORT_PRESTRESS_ANNEX]]` Gemini directives.

### Update 4/10 (`v0.8.4.4`) — Steel Seismic Connection (`AISC 358-16` / `360-16` / `SNI 1729 & 7860`) & Bolt/Panel-Zone 3D Studio + Sheet `S-109`
- **BIM-Coupled Steel Connection & Panel-Zone Engine (`src/core/connection_studio.rs`, `src/core/ifcx.rs`, `src/core/mod.rs`)**:
  - Added [`evaluate_connection_studio`](src/core/connection_studio.rs) coupling active `BimProject` beam-column joints and site seismic accelerations into [`ConnectionEngine`](src/core/connection.rs) (`ExtendedEndPlate4E` & `ShearTabSinglePlate`), computing high-strength bolt groups (`BoltPin3D`), Panel Zone shear & doubler/continuity plate requirements (`ConnectionJoint3D`), building-wide bolt quantities, `.eigen.json` persistence (`UnifiedWorkspaceArchive::connection_studio_config`), and non-destructive `eigengraph::analysis::steel_connection` IFCX overlays (`IfcxStage::compose_with_connection_overlay`).
- **3D Pure WebGPU (`wgpu` + WGSL) Joint Plates, Bolts & Panel-Zone Halos + Sheet `S-109` (`src/views/webgpu_earth/`, `src/views/universal_canvas/`, `src/core/vector_dossier.rs`)**:
  - Added [`build_rtc_connection_mesh`](src/views/webgpu_earth/mesh_builders.rs) (`ConnectionGpuInput`, `material_kind = 17.0`, WGSL `kind >= 16.5` metallic glint & panel-zone DCR rim glow shader, 0% raster), dedicated `steel_connection` GPU slot inside `WebGpuEarthResources`, pure-vector CPU fallback (`paint_cpu_connection_fallback`), and archival A3 landscape Sheet `S-109` Pure-Vector Annex SVG (`build_steel_connection_annex_svg`, 0 `<image>` tags).
- **Width-First Dynamic Island `Steel Connection & Panel-Zone Studio`, Commands & Directives (`src/views/spatial_workspace/`, `src/app.rs`)**:
  - Added the 2-tab width-first Dynamic Island drawer (`Joint Sizing & Bolt Pattern` + `Limit States & Panel Zone`), `Connections` toolbar pill, `/connection`, `/endplate`, `/shear-tab`, `/connection-3d`, `/connection-ifcx`, `/connection-svg` slash commands, and `[[RUN_CONNECTION:...]]` / `[[TOGGLE_CONNECTION_3D]]` / `[[EXPORT_CONNECTION_ANNEX]]` Gemini directives.

### Update 3/10 (`v0.8.4.3`) — Special RC Shear Wall, Boundary Element (SBE) & Diagonal Coupling Beam 3D Studio (`ACI 318-19 §18.10` / `SNI 2847:2019`) + Sheet `S-108`
- **BIM-Coupled Special RC Shear Wall & Coupling Beam Engine (`src/core/shear_wall_studio.rs`, `src/core/ifcx.rs`, `src/core/mod.rs`)**:
  - Added [`evaluate_shear_wall_studio`](src/core/shear_wall_studio.rs) coupling active `BimProject` structural walls/levels and site seismic demands into [`ShearWallEngine::evaluate_wall`](src/core/shear_wall.rs), evaluating Special Boundary Element (SBE) displacement/stress triggers, confinement `Ash/s`, double-curtain web shear, diagonally reinforced X-Cage coupling beams (`ACI §18.10.7`), analytical `P-M` interaction envelopes, `.eigen.json` persistence (`UnifiedWorkspaceArchive::shear_wall_studio_config`), and non-destructive `eigengraph::analysis::shear_wall_sbe` IFCX overlays (`IfcxStage::compose_with_shear_wall_overlay`).
- **3D Pure WebGPU (`wgpu` + WGSL) SBE Zones & Diagonal X-Cage + Sheet `S-108` (`src/views/webgpu_earth/`, `src/views/universal_canvas/`, `src/core/vector_dossier.rs`)**:
  - Added [`build_rtc_shear_wall_mesh`](src/views/webgpu_earth/mesh_builders.rs) (`ShearWallGpuInput`, `material_kind = 16.0`, WGSL `kind >= 15.5` analytical SBE/rebar pulse & Fresnel rim glow shader, 0% raster), dedicated `shear_wall` GPU slot inside `WebGpuEarthResources`, pure-vector CPU fallback (`paint_cpu_shear_wall_fallback`), and archival A3 landscape Sheet `S-108` Pure-Vector Annex SVG (`build_shear_wall_annex_svg`, 0 `<image>` tags).
- **Width-First Dynamic Island `Shear Wall & SBE Studio`, Commands & Directives (`src/views/spatial_workspace/`, `src/app.rs`)**:
  - Added the 2-tab width-first Dynamic Island drawer (`Wall Pier & SBE Confinement` + `Coupling Beam & ACI/SNI Audit`), `Shear Wall` toolbar pill, `/shear-wall`, `/sbe`, `/coupling-beam`, `/shear-wall-3d`, `/shear-wall-ifcx`, `/shear-wall-svg` slash commands, and `[[RUN_SHEAR_WALL:...]]` / `[[TOGGLE_SHEAR_WALL_3D]]` / `[[EXPORT_SHEAR_WALL_ANNEX]]` Gemini directives.

### Update 2/10 (`v0.8.4.2`) — Wind Aeroelasticity, Facade Cladding Pressure & ISO 10137 Comfort 3D Studio (`ASCE 7-22 Ch. 26–30` / `SNI 1727:2020`) + Sheet `S-107`
- **BIM-Coupled Wind Aeroelasticity & ISO 10137 Comfort Engine (`src/core/wind_studio.rs`, `src/core/ifcx.rs`, `src/core/mod.rs`)**:
  - Added [`evaluate_wind_studio`](src/core/wind_studio.rs) coupling active `BimProject` footprint/story elevations and `SiteEnvironmentalCoupling` into [`WindEngine`](src/core/wind.rs) (`ASCE 7-22 Ch. 26–30` / `SNI 1727:2020`), computing directional wind exposure profiles (`ExposureB`/`C`/`D`), per-story `FacadePressurePanel3D` cladding zones (`Windward`, `Leeward`, `Sidewalls`), inflow & suction wake `WindVectorArrow3D` trajectories, ISO 10137 Residential (`15 mg`) / Office (`20 mg`) comfort audits, Wind vs. Seismic governing lateral base shear comparison, `.eigen.json` persistence (`UnifiedWorkspaceArchive::wind_studio_config`), and non-destructive `eigengraph::analysis::wind_aeroelasticity` IFCX overlays (`IfcxStage::compose_with_wind_studio_overlay`).
- **3D Pure WebGPU (`wgpu` + WGSL) Facade Pressures & Flow Vectors + Sheet `S-107` (`src/views/webgpu_earth/`, `src/views/universal_canvas/`, `src/core/vector_dossier.rs`)**:
  - Added [`build_rtc_wind_mesh`](src/views/webgpu_earth/mesh_builders.rs) (`WindGpuInput`, `material_kind = 15.0`, WGSL `kind >= 14.5` analytical wind flow pulse & Fresnel rim glow shader, 0% raster), dedicated `wind_aero` GPU slot inside `WebGpuEarthResources`, pure-vector CPU fallback (`paint_cpu_wind_fallback`), and archival A3 landscape Sheet `S-107` Pure-Vector Annex SVG (`build_wind_aero_annex_svg`, 0 `<image>` tags).
- **Width-First Dynamic Island `Wind Aeroelasticity & Comfort Studio`, Commands & Directives (`src/views/spatial_workspace/`, `src/app.rs`)**:
  - Added the 2-tab width-first Dynamic Island drawer (`Wind Profile & Cladding` + `ISO 10137 Comfort & Envelope`), `Wind / Aero` toolbar pill, `/wind-studio` (`/aero`, `/cladding`), `/wind-dir`, `/wind-exposure`, `/wind-3d`, `/wind-ifcx`, `/wind-svg` slash commands, and `[[RUN_WIND:...]]` / `[[TOGGLE_WIND_3D]]` / `[[EXPORT_WIND_ANNEX]]` Gemini directives.

### Update 1/10 (`v0.8.4.1`) — Seismic Base Isolation & Damper 3D Studio (`ASCE 7-22 Ch. 17–18` / `SNI 1726`) + Sheet `S-106`
- **BIM-Coupled Seismic Base Isolation Engine (`src/core/base_isolation_studio.rs`, `src/core/ifcx.rs`, `src/core/mod.rs`)**:
  - Added [`evaluate_isolation_studio`](src/core/base_isolation_studio.rs) coupling active `BimProject` column base anchors, building plan/height seismic weight, and site MCE_R spectral accelerations (`S_MS`, `S_M1`) into [`SeismicIsolationEngine`](src/core/isolation.rs) (`LRB`, `HDRB`, `FPS`, `FVD`), generating 3D isolator pads (`IsolatorPad3D`), seismic moat clearance ring (`SeismicMoatRect3D`), perimeter FVD struts (`DamperStrut3D`), Fixed-Base vs. Isolated reductions, `.eigen.json` persistence (`UnifiedWorkspaceArchive::isolation_studio_config`), and non-destructive `eigengraph::analysis::seismic_isolation` IFCX overlays (`IfcxStage::compose_with_isolation_overlay`).
- **3D Pure WebGPU (`wgpu` + WGSL) Pads, Moat Ring & FVD Dampers + Sheet `S-106` (`src/views/webgpu_earth/`, `src/views/universal_canvas/`, `src/core/vector_dossier.rs`)**:
  - Added [`build_rtc_isolation_mesh`](src/views/webgpu_earth/mesh_builders.rs) (`IsolationGpuInput`, `material_kind = 14.0`, WGSL `kind >= 13.5` oscillation & Fresnel shader, 0% raster), `isolation` GPU mesh slot in `WebGpuEarthResources`, pure-vector CPU fallback (`paint_cpu_isolation_fallback`), and A3 landscape Sheet `S-106` Pure-Vector Annex SVG (`build_seismic_isolation_annex_svg`, 0 `<image>` tags).
- **Width-First Dynamic Island `Seismic Base Isolation & Damper Studio`, Commands & Directives (`src/views/spatial_workspace/`, `src/app.rs`)**:
  - Added the 2-tab width-first Dynamic Island drawer (`Isolator Sizing & Moat` + `Hysteresis & ASCE/SNI Audit`), `Isolation` toolbar pill, `/isolation`, `/lrb`, `/fps`, `/fvd`, `/isolation-3d`, `/isolation-ifcx`, `/isolation-svg` slash commands, and `[[RUN_ISOLATION:...]]` / `[[TOGGLE_ISOLATION_3D]]` / `[[EXPORT_ISOLATION_ANNEX]]` Gemini directives.

---

## [v0.8.4] - 2026-11-25 — Extreme Events Studio: 3D WebGPU Blast (`UFC 3-340-02`) & Structural Fire (`ISO 834 / Eurocode`), Closed-Loop `EigenFlow` Coupling & Sheet `S-105`

### Added & Changed
- **Extreme Events Core Engine (`BlastEngine` & `FireEngine` Coupled to BIM + EigenFlow) (`src/core/extreme_events.rs`, `src/core/ifcx.rs`, `src/core/mod.rs`)**:
  - Added [`evaluate_extreme_events`](src/core/extreme_events.rs) coupling live BIM structural members to UFC 3-340-02 / Kingery–Bulmash 3D standoff blast scaling (`TNT`/`ANFO`/`C-4`, `SurfaceBurst`/`FreeAirBurst`, SDOF ductility & `UfcDamageLevel`) and ISO 834 / ASTM E119 / Eurocode Hydrocarbon thermal compartment exposure (`0–180 min`, `Unprotected`/`SFRM`/`Intumescent`, $T_g(t)$, $T_m(t)$, $k_E(T)$, $k_y(T)$).
  - Automatically derives residual stiffness retention $\lambda$ from blast damage and thermal softening $k_E(T)$ for closed-loop **EigenFlow** Woodbury (`P1 -> P2`) progressive collapse screening (`UFC 4-023-03`), persisted in `.eigen.json` (`UnifiedWorkspaceArchive::extreme_events_config`) and exported non-destructively via `IfcxStage::compose_with_extreme_events_overlay` (`eigengraph::hazard::extreme_events`).
- **3D Pure WebGPU (`wgpu` + WGSL) Shockwave Rings & Thermal Plume Renderer + Sheet `S-105` (`src/views/webgpu_earth/`, `src/views/universal_canvas/`, `src/core/vector_dossier.rs`)**:
  - Added [`build_rtc_extreme_events_mesh`](src/views/webgpu_earth/mesh_builders.rs) (`ExtremeEventsGpuInput`, `material_kind = 13.0`, analytical WGSL `kind >= 12.5` expanding shockwave pulse & thermal flicker, 0% raster), dedicated `extreme_events` GPU slot inside `WebGpuEarthResources`, pure-vector CPU fallback (`paint_cpu_extreme_events_fallback`), and archival A3 landscape Sheet `S-105` Pure-Vector Annex SVG (`build_extreme_events_annex_svg`, 0 `<image>` tags).
- **Width-First Dynamic Island `Extreme Events (Blast & Fire)` Studio, Commands & About EigenGraph (`src/views/spatial_workspace/`, `src/views/settings.rs`, `src/app.rs`)**:
  - Added the 2-tab width-first **`Extreme Events (Blast & Fire)`** Dynamic Island drawer (`Blast UFC 3-340-02` with $P(t)/y(t)$ chart + 1-click **"Send P1 to EigenFlow Studio"** & `Structural Fire ISO 834` with story selector, `0–180 min` Play/Pause scrubber, $T_g/T_m/k_E$ curves + **"Check Thermal EigenFlow"**), `/extreme`, `/blast`, `/fire`, `/fire-story`, `/extreme-3d`, `/extreme-ifcx`, `/extreme-svg` slash commands, `[[RUN_BLAST:...]]` / `[[RUN_FIRE:...]]` / `[[TOGGLE_EXTREME_3D]]` / `[[EXPORT_EXTREME_ANNEX]]` Gemini directives, and updated `Settings -> About EigenGraph` (`v0.8.4 • LATEST`).

---

## [v0.8.3] - 2026-11-24 — EigenFlow Non-Linear Studio, 3D WebGPU Woodbury Load-Path (`P1 -> P2`), Pushover ADRS & Sheet `S-104`

### Added & Changed
- **EigenFlow Non-Linear Woodbury (`P1 -> P2`) & Pushover ADRS Engine (`src/core/eigenflow.rs`, `src/core/nonlinear.rs`, `src/core/ifcx.rs`, `src/core/mod.rs`)**:
  - Upgraded `NonlinearEngine::evaluate_woodbury_disruption` and introduced [`evaluate_eigenflow_studio`](src/core/eigenflow.rs) with real node-adjacent 1-hop/2-hop topological load-transfer path discovery (`P1 -> P2`), stiffness-weighted leverage $h_e$, kinematic margin $m_s$, residual reserve ratio (`RRR`), per-member shed force $\Delta N_j$, post-yield DCR%, ductility demand $\mu$, and side-by-side **EigenGate (Linear)** vs. **EigenFlow (Non-Linear)** indexing.
  - Integrated site-coupled SNI 1726 / ATC-40 / ASCE 41-17 Pushover Capacity Curves & ADRS Capacity vs. Inelastic Demand Spectra (`FirstModeModal`, `UniformMass`, `InvertedTriangular`), 3D ENU plastic hinge step progression (`EigenFlowHingeMarker3D`), `.eigen.json` persistence (`UnifiedWorkspaceArchive::eigenflow_config`), and non-destructive `eigengraph::eigenflow` IFCX composition (`IfcxStage::compose_with_eigenflow_overlay`).
- **3D Pure WebGPU (`wgpu` + WGSL) Woodbury Load-Path & Hinge Renderer + Sheet `S-104` (`src/views/webgpu_earth/`, `src/views/universal_canvas/`, `src/core/vector_dossier.rs`)**:
  - Added [`build_rtc_eigenflow_mesh`](src/views/webgpu_earth/mesh_builders.rs) (`EigenFlowGpuInput`, `material_kind = 12.0`, analytical WGSL `kind >= 11.5` animated directional flow waves & Fresnel rim lighting, 0% raster), dedicated `eigenflow` GPU mesh slot inside `WebGpuEarthResources`, pure-vector CPU fallback (`paint_cpu_eigenflow_fallback`), and archival A3 landscape Sheet `S-104` Pure-Vector Annex SVG (`build_eigenflow_nonlinear_annex_svg`, 0 `<image>` tags).
- **Width-First Dynamic Island `EigenFlow Non-Linear Studio`, Commands & About EigenGraph (`src/views/spatial_workspace/`, `src/views/settings.rs`, `src/app.rs`)**:
  - Added the 2-tab width-first **`EigenFlow Non-Linear Studio`** Dynamic Island drawer (`Woodbury P1->P2` with $\lambda$ damage presets, `P1` selector, EigenGate vs. EigenFlow scorecard & `P2` bar chart + `Pushover & ADRS` with pattern switcher, Play/Pause/Prev/Next step scrubber, and Pushover/ADRS vector plots), `/eigenflow-studio`, `/pushover`, `/adrs`, `/eigenflow-3d`, `/eigenflow-ifcx`, `/eigenflow-svg` slash commands, `[[OPEN_EIGENFLOW_STUDIO]]` / `[[RUN_PUSHOVER:...]]` / `[[TOGGLE_EIGENFLOW_3D]]` / `[[EXPORT_EIGENFLOW_ANNEX]]` Gemini directives, and updated `Settings -> About EigenGraph` (`v0.8.3 • LATEST`).

---

## [v0.8.2] - 2026-11-24 — EigenGate / EigenFlow Migration, Field Construction QA/QC Spatial Waypoints, 1D Rebar BBS Cut-List & Sheet S-103 Shop Annex

### Added & Changed
- **Platform-Wide `ARI` → `EigenGate` (Linear) & `EigenFlow` (Non-Linear) Deep Refactor (`src/core/eigengate.rs`, `src/core/nonlinear.rs`, `src/core/ifcx.rs`, `src/core/optimizer.rs`, `src/core/vault.rs`, `src/models.rs`, `src/views/`)**:
  - Migrated `src/core/ari.rs` → `src/core/eigengate.rs` (`EigenGateEngine`, `EigenGateConfig`, `EigenGateTopologyOptimizer`, `EigenGateKnowledgeMemory`, `IfcxEigenGateOverlay`), translated all remaining legacy comments to professional Civil & Structural Engineering English, and aligned Branch 1 **EigenGate** (Linear Pre-Analysis & Gatekeeper, [haridsirawan/EigenGate](https://github.com/haridsirawan/EigenGate)) with Branch 2 **EigenFlow** (Non-Linear Woodbury & Pushover, [haridsirawan/EigenFlow](https://github.com/haridsirawan/EigenFlow)).
  - Preserved full backward compatibility with `#[serde(alias = ...)]` on persisted structs, legacy IFCX attribute fallbacks (`eigengraph::eigengate`), legacy vault memory reads, and `/ari` -> `/eigengate` command aliasing while enforcing zero legacy `"ARI"` terminology in UI labels and Sheet SVG/CSV reports.
- **Field Construction QA/QC Spatial Waypoints & 1D Rebar BBS Cut-List Engine (`src/core/field_fabrication.rs`, `src/core/ifcx.rs`, `src/core/mod.rs`)**:
  - Coupled `BimProject`, `CuttingStockOptimizer` (`12.0 m` / `6.0 m` Best-Fit Decreasing 1D rebar cut-list optimization & SNI 2847 / BS 8666 Bar Bending Schedules), and `FieldQualityControlLedger` (`ConcreteCylinderBatch` f'c 28-day tests, ITP hold points, and NCR punch items) into spatial 3D ENU waypoints (`FieldWaypoint`) and concrete pour-strip volumes (`PourStripZone`), emitted via non-destructive `eigengraph::construction::field_qaqc_bbs` IFCX overlays (`IfcxStage::compose_with_field_qaqc_overlay`).
- **3D Pure WebGPU (`wgpu` + WGSL) Field QA/QC Pour-Strips & NCR Beacons + Sheet `S-103` SVG (`src/views/webgpu_earth/`, `src/views/universal_canvas/`, `src/core/vector_dossier.rs`)**:
  - Added `build_rtc_field_qaqc_mesh` (`material_kind = 11.0`, WGSL `kind >= 10.5` analytical beacon pulse/rim glow, 0% raster), dedicated `field_qaqc` GPU slot in `WebGpuEarthResources`, pure-vector CPU fallback (`paint_cpu_field_qaqc_fallback`), and archival A3 landscape Sheet `S-103` Pure-Vector Shop-Drawing Annex SVG (`build_fabrication_bbs_shop_svg`, 0 `<image>`).
- **Width-First Dynamic Island `Field QA/QC & Rebar BBS` Drawer, Commands & About EigenGraph (`src/views/spatial_workspace/`, `src/views/settings.rs`, `src/app.rs`)**:
  - Added the 2-tab width-first **`Field QA/QC & Rebar BBS`** Dynamic Island drawer (`Rebar BBS & Cut-List` with pure-vector cutting-stock bar visualizer & CSV/SVG exports + `Field Waypoints & ITP/NCR` with 3D toggle, `Fly` camera buttons, `Clear Hold`, `Log NCR`, and `.ifcx` export), `/bbs`, `/cutlist`, `/qaqc-3d`, `/waypoint`, `/shop-svg`, `/eigengate`, `/eigenflow` slash commands, `[[RUN_BBS_OPTIMIZE:...]]` / `[[TOGGLE_QAQC_3D]]` / `[[EXPORT_SHOP_SVG]]` / `[[RUN_EIGENFLOW]]` Gemini directives, and updated `Settings -> About EigenGraph` (`v0.8.2 • LATEST`).
- **Verification**:
  - Verified clean native test suite (`cargo test --lib` — all unit tests passing with 0 warnings, including `test_field_fabrication_bim_rebar_and_cutlist_12m_vs_6m`, `test_field_qaqc_ledger_mutations_and_ifcx_overlay`, real Metal GPU `test_phase82_webgpu_field_qaqc_mesh_and_real_gpu_render`, Sheet `S-103` SVG assertions in `test_phase72_pure_vector_engineering_dossier_svg_and_sha256_seal`, and responsive width-first Dynamic Island test `phase82_field_qaqc_bbs_drawer_responsive_and_commands_and_directives` across `1600px`/`1280px`/`768px`/`390px`), `cargo check --bin eigengraph --target wasm32-unknown-unknown`, `cargo build --bin eigengraph --target wasm32-unknown-unknown --release`, zero WebGL/`glow`/`glutin` crates, zero `<image>` raster tags, and zero `"ARI"` in UI/reports.

---

## [v0.8.1] - 2026-11-24 — Parametric Trade-Study Matrix, Automated SNI/ASCE Permit Compliance Annex & Live Peer IFCX Sync Relay

### Added & Changed
- **Parametric 6-Scenario Trade-Study Matrix & 10-Clause Permit Compliance Auditor (`src/core/trade_study.rs`, `src/core/ifcx.rs`, `src/core/mod.rs`)**:
  - Evaluates `BaselineIntact`, `DuctileColumnsPlus100`, `LateralBracedCore`, `HighStrengthConcrete`, `LowCarbonHybrid`, and `SeismicBaseIsolated` across `ARI`, LRFD DCR%, story drift %, fundamental period `T1`, capital cost (USD), embodied carbon (`tCO2e`), and FEMA P-58 PML-90 loss under 4 selectable multi-criteria objectives (`Balanced`, `MaxSafetyAri`, `MinCost`, `MinCarbon`), with 1-click BIM adoption + auto-checkpoint and non-destructive `eigengraph::analysis::trade_study_matrix` IFCX composition (`IfcxStage::compose_with_trade_study_overlay`).
  - Audited 10 building-permit clauses (`SNI 1726` drift & pounding, `SNI 2847 / AISC 360` DCR%, `UFC 4-023-03 ARI`, `Spectral SVD Guard`, `SNI 8460` liquefaction, `ATC-20`, `NFPA/Lifelines`, `FEMA P-58 PML-90`, `IFC 5 SHA-256 Governance`) and added archival A3 Sheet `S-102` Pure-Vector SVG Annex exporter (`build_permit_compliance_annex_svg` in `src/core/vector_dossier.rs`).
- **Live Peer IFCX Delta Sync Relay & Bundle Import Verification (`src/core/web_bridge.rs`, `src/core/ifcx_collab.rs`, `src/app.rs`)**:
  - Added non-blocking WebSocket (`ws://` / `wss://` on `wasm32`) & native loopback Peer IFCX Sync Relay channels (`collab_relay_connect`, `collab_relay_publish_json`, `collab_relay_poll_events`, `IfcxCollabState::ingest_relay_peer_doc`) wired into per-frame 3-way merge ingestion and `.ifcx-bundle.json` SHA-256 verified file-picker import.
- **Width-First 3-Tab Governance/Trade-Study Drawer, Commands & About EigenGraph (`src/views/spatial_workspace/`, `src/views/settings.rs`)**:
  - Expanded the width-first `IFCX Governance, Risk & Permit` Dynamic Island drawer with Relay controls (`Checkpoints & Relay`) and the 3rd **`Trade-Study & Permit`** tab (pure-vector scenario utility bar chart, `Adopt` buttons, 10-clause ledger, `S-102` export), `/trade-study`, `/permit-check`, `/permit-svg`, `/relay`, `/sync-peer` slash commands, Gemini `[[RUN_TRADE_STUDY:...]]` / `[[EXPORT_PERMIT_ANNEX]]` / `[[SYNC_PEER_RELAY:...]]` directives, and prepended `v0.8.1 • LATEST` inside `Settings -> About EigenGraph`.
- **Verification**:
  - Verified clean native test suite (`cargo test --lib` — all 286 unit tests passing with 0 warnings, including `phase81_trade_study_matrix_adoption_ifcx_overlay_and_permit_compliance`, `phase81_collab_relay_loopback_and_peer_delta_merge`, `test_phase72_pure_vector_engineering_dossier_svg_and_sha256_seal` Sheet `S-102` assertions, and responsive width-first Dynamic Island test `test_phase81_trade_study_permit_and_relay_slash_commands_zero_overflow` across `1600px`/`1280px`/`768px`/`390px`), `cargo check --bin eigengraph --target wasm32-unknown-unknown`, `cargo build --bin eigengraph --target wasm32-unknown-unknown --release`, zero WebGL/`glow`/`glutin` crates, and zero external raster tokens.

---

## [v0.8.0] - 2026-11-24 — Collaborative Multi-Layer IFCX Governance, Signed Checkpoints & 3D WebGPU District Risk Field Heatmap

### Added & Changed
- **Collaborative Multi-Layer IFCX Governance, SHA-256 Checkpoints & Deterministic 3-Way Merge (`src/core/ifcx_collab.rs`, `src/core/ifcx.rs`, `src/core/mod.rs`, `src/core/vector_dossier.rs`)**:
  - Implemented cryptographically chained SHA-256 checkpoint records (`IfcxCheckpointRecord` + `IfcxCollabState`) tracking `Structural`, `Geotechnical`, `Architecture`, `EmergencyOps`, and `PeerReview` revisions with frozen `ARI`, `DCR%`, ATC-20 placard, FEMA P-58 PML-90, and evacuation connectivity KPIs, formal `Draft` -> `Approved` sign-off, tamper detection, `.ifcx-bundle.json` team handover packages, non-destructive `eigengraph::governance::checkpoint_seal` IFCX overlays (`IfcxStage::compose_with_governance_seal_overlay`), and A3 Pure-Vector SVG title-block checkpoint provenance.
  - Added deterministic path- and attribute-level Three-Way IFCX Merge (`three_way_merge_ifcx`, `synthesize_peer_branch_doc`, `apply_conflict_resolution`) supporting automated non-conflicting node composition plus interactive per-conflict `KeepLocal` / `KeepIncoming` / `KeepBothLayered` reconciliation.
- **3D Pure WebGPU (`wgpu` + WGSL) District Risk Field Heatmap (`src/views/webgpu_earth/mesh_builders.rs`, `src/views/webgpu_earth/mod.rs`, `src/views/universal_canvas/render_layers.rs`)**:
  - Implemented Inverse-Distance-Weighted (`evaluate_district_risk_field`) District Risk Field mapping `CompositeRisk`, `McPml90Loss`, `StructuralAri`, and `EvacuationIsolation` over `IfcSite` TIN terrain and `WorldSpatialIndex` buildings, rendered via analytical WGSL iso-contour lines (`material_kind = 10.0`, dedicated `risk_heatmap` GPU slot, 0% raster pixels) with pure-vector CPU fallback and `.eigen.json` configuration persistence.
- **Width-First Dynamic Island Governance Drawer, Slash Commands, Gemini Directives & About EigenGraph (`src/views/spatial_workspace/`, `src/views/settings.rs`, `src/app.rs`)**:
  - Added the exclusive 2-tab width-first `IFCX Governance & Risk` drawer (`Checkpoints & Merge` & `District Risk Field` with pure-vector tier distribution chart and clickable `Fly` hotspot list), `/checkpoint`, `/approve`, `/merge-ifcx`, `/risk-map`, `/collab-ifcx` slash commands, `[[CREATE_CHECKPOINT:...]]`, `[[APPROVE_CHECKPOINT]]`, `[[TOGGLE_RISK_HEATMAP:...]]` Gemini directives, and prepended `v0.8.0 • LATEST` inside `Settings -> About EigenGraph`.
- **Verification**:
  - Verified clean native test suite (`cargo test --lib` — all 283 unit tests passing with 0 warnings, including `phase80_ifcx_signed_checkpoints_three_way_merge_and_tamper_seal`, real Metal GPU `test_phase80_webgpu_district_risk_heatmap_mesh_and_real_gpu_render`, and responsive width-first Dynamic Island test `test_phase80_collab_and_risk_map_slash_commands_zero_overflow` across `1600px`/`1280px`/`768px`/`390px`), `cargo check --bin eigengraph --target wasm32-unknown-unknown`, `cargo build --bin eigengraph --target wasm32-unknown-unknown --release`, zero WebGL/`glow`/`glutin` crates, and zero external raster tokens.

---

## [v0.7.9] - 2026-11-24 — WebGPU `@compute` WGSL Multi-Hazard Particles & FEMA P-58 Monte Carlo Fragility Accelerator

### Added & Changed
- **Pure WebGPU `@compute` WGSL Multi-Hazard Particle Pass (`src/views/webgpu_earth/compute_pass.rs`, `src/views/webgpu_earth/mod.rs`, `src/views/universal_canvas/render_layers.rs`)**:
  - Added `GpuHazardParticlePipeline` (`HAZARD_COMPUTE_WGSL` `@compute @workgroup_size(64)`) dispatched before Pass 2 (`eigengraph_earth_site_pass`) writing 512–4,096 traveling seismic wavefield and obstacle-deflected Venturi wind particles directly into a shared `STORAGE | VERTEX` buffer with zero per-frame CPU-GPU readback stalls, backed by `step_hazard_particles_cpu` vector fallback.
- **High-Throughput FEMA P-58 Monte Carlo Accelerator (`src/core/gpu_fragility_mc.rs`, `src/core/ifcx.rs`, `src/core/vector_dossier.rs`, `src/views/spatial_workspace/`, `src/views/settings.rs`, `src/app.rs`)**:
  - Added `FRAGILITY_MC_WGSL` (`@compute @workgroup_size(64)` PCG32 + Box–Muller lognormal EDP simulator) and exact mathematical CPU fallback (`run_fema_p58_monte_carlo_cpu`) evaluating `256–16,384` realizations for Mean, P10, P50, PML-90, CVaR-95 repair cost, P50/P90 downtime, Arup REDi™ tier probabilities, collapse/red-tag probability, non-destructive `eigengraph::analysis::gpu_monte_carlo_loss` IFCX overlay (`IfcxStage::compose_with_monte_carlo_loss_overlay`), and pure-vector SVG dossier scorecard metrics.
  - Added width-first Dynamic Island **`GPU Compute & MC`** sub-tab (2 pure-vector charts: Loss Exceedance Curve $1 - \text{CDF}$ + Downtime & REDi™ Probabilities), `GPU Particles` & `GPU MC` toolbar pills, `/gpu-compute`, `/mc`, `/particles`, `/mc-ifcx` commands, `[[RUN_GPU_MONTE_CARLO:...]]` / `[[TOGGLE_GPU_PARTICLES]]` / `[[EXPORT_MC_IFCX]]` Gemini directives, and updated `Settings -> About EigenGraph` (`v0.7.9 • LATEST`).
- **Verification**:
  - Verified clean native test suite (`cargo test --lib` — all 280 unit tests passing with 0 warnings, including `phase79_fema_p58_monte_carlo_quantiles_determinism_and_ifcx_overlay`, real Metal GPU `@compute` test `test_phase79_webgpu_compute_pipelines_wgsl_particles_and_mc_gpu`, and responsive width-first Dynamic Island test `test_phase79_gpu_compute_slash_commands_and_width_first_zero_overflow` across `1600px`/`1280px`/`768px`/`390px`), `cargo check --bin eigengraph --target wasm32-unknown-unknown`, `cargo build --bin eigengraph --target wasm32-unknown-unknown --release`, zero WebGL/`glow`/`glutin` crates, and zero external raster tokens.

---

## [v0.7.8] - 2026-11-24 — Live WebSocket SHM Watchdog, Closed-Loop ATC-20 → Evacuation Cascade & Width-First Responsive Dynamic Island

### Added & Changed
- **Live WebSocket SHM Telemetry Streaming & Rolling-Window Watchdog (`src/core/web_bridge.rs`, `src/core/shm_watchdog.rs`, `src/core/ifcx.rs`, `src/core/mod.rs`, `src/core/vector_dossier.rs`)**:
  - Extended `ShmTelemetryPacket` with triaxial acceleration (`accel_x_g`, `accel_y_g`, `accel_z_g`), `story_number`, and `drift_ratio` support plus dual-queue fan-out (`shm_watchdog_poll_packets`) preserving 100% compatibility with `FacilityView`.
  - Implemented `ShmWatchdogState` sliding ring buffer with STA/LTA seismic onset trigger detection, rolling fundamental frequency shift tracking ($f_1(t)$ vs. baseline), hysteresis-guarded anomaly Z-scores, built-in deterministic stream simulator (`AmbientNominal`, `AftershockPulse`, `ProgressiveSoftStory`), closed-loop escalation (`Watchdog -> ATC-20 Placard -> A* Evacuation Rerouting`), non-destructive `eigengraph::analysis::shm_watchdog` IFCX overlay (`IfcxStage::compose_with_shm_watchdog_overlay`), and pure-vector A3 SVG dossier telemetry (`VectorDossierInput::watchdog_state`).
- **Width-First Responsive Dynamic Island & Live Stream Drawer (`src/views/spatial_workspace/`, `src/views/universal_canvas/`, `src/views/settings.rs`, `src/app.rs`)**:
  - Upgraded `render_dynamic_island_with_host` to expand **horizontally first** on wide viewports (`vp.x - 28 px`, up to `1520–1680 px`) laying out Studio Deck tabs, utility controls, sub-pill groups, and drawer charts side-by-side, wrapping upward only when horizontal bounds fill or on narrow/mobile screens (`1600px` / `1280px` / `768px` / `390px`, strictly `hud_rects.len() == 1`).
  - Added the `Live Stream & Watchdog` sub-tab inside the SHM drawer with `ws://`/`wss://` connection controls, live simulator pills, `Auto ATC-20` & `Auto Evac Reroute` toggles, 2 pure-vector rolling charts (Waveform + STA/LTA & $f_1(t)$ trend), Watchdog Alert Ledger, `/watchdog`, `/ws`, `/ws-stop`, `/ws-sim`, `/watchdog-ifcx` slash commands, `[[START_SHM_WATCHDOG]]` / `[[CONNECT_SHM_WS:...]]` / `[[TRIGGER_WATCHDOG_SIM:...]]` Gemini directives, and updated `Settings -> About EigenGraph` with `v0.7.8 • LATEST`.
- **Verification**:
  - Verified clean native test suite (`cargo test --lib` — all 277 unit tests passing with 0 warnings, including `phase78_websocket_triaxial_packet_parser_and_fanout`, `phase78_shm_watchdog_sta_lta_trigger_and_closed_loop_evac_cascade`, and responsive width-first Dynamic Island test `test_phase78_watchdog_slash_commands_and_width_first_dynamic_island` across `1600px`/`1280px`/`768px`/`390px`), `cargo check --bin eigengraph --target wasm32-unknown-unknown`, `cargo build --bin eigengraph --target wasm32-unknown-unknown --release`, zero WebGL/`glow`/`glutin` crates, and zero external raster tokens.

---

## [v0.7.7] - 2026-11-24 — Autonomous Multi-Hazard Evacuation Routing, Emergency Lifelines, Post-Disaster Road Network Connectivity & In-App Release Notes

### Added & Changed
- **Autonomous Multi-Hazard Evacuation Routing & Emergency Lifelines Kernel (`src/core/evacuation_routing.rs`, `src/core/ifcx.rs`, `src/core/mod.rs`, `src/core/vector_dossier.rs`)**:
  - Coupled Phase 76 ATC-20 Green/Yellow/Red building cordons, Phase 68 3D flood inundation & seismic PGA, and Phase 71 Seed–Idriss soil liquefaction onto the Phase 67 IFCX City-Builder (`IfcRoad` / `IfcBridge` / `IfcSpatialZone`) road graph (`evaluate_evacuation_and_lifelines`), including segment-segment intersection splitting and synthetic 3×3 contextual district street grid fallback when no user roads are authored.
  - Evaluates deterministic A\* safe pedestrian egress routes to `Park`/`Civic` assembly safe zones and emergency responder staging access routes, computing edge passability (`OpenSafe`, `DegradedDetour`, `BlockedClosed`), bridge seismic/liquefaction compromises, isolated building counts, network connectivity percentage, responder accessibility score, pure-vector A3 SVG dossier telemetry (`VectorDossierInput::evacuation_report`), and non-destructive IFCX overlay composition (`eigengraph::analysis::evacuation_lifelines`, `IfcxStage::compose_with_evacuation_lifelines_overlay`).
- **Pure WebGPU (`wgpu` + WGSL) Animated Flow Corridors, Debris Cordons & Assembly Beacons (`src/views/webgpu_earth/`, `src/views/universal_canvas/`)**:
  - Added `build_rtc_evacuation_lifelines_mesh` (`EvacuationLifelineGpuInput`, `material_kind = 9.0`), `EARTH_WGSL` (`kind >= 8.5`) directional animated flow chevrons & Fresnel rim lighting, and dedicated `evacuation` GPU slot inside the hardware 24-bit `Depth24PlusStencil8` offscreen pass, backed by `paint_cpu_evacuation_lifelines_fallback` and `.eigen.json` persistence (`UnifiedWorkspaceArchive::evacuation_routing`).
- **Single Unified Dynamic Island Lifelines Drawer, Slash Commands, Gemini Directives & In-App About Release Highlights (`src/views/spatial_workspace/`, `src/views/settings.rs`, `src/app.rs`)**:
  - Added the **`Evacuation & Lifelines:`** sub-pill group in `GIS & Site` (`Evac Route`, `Mode: Pedestrian/Responder/Both`, `Evac 3D`, `Evac .ifcx`), inline Active Strip KPIs + `Evac UI` chip, widening exclusive `Phase 77 Evacuation & Emergency Lifelines` drawer with pure-vector lifeline network mini-map & ranked egress/responder route cards, `/evac`, `/lifelines`, `/safezone`, `/evac-ifcx` commands, and `[[RUN_EVACUATION_ROUTING]]` / `[[OPEN_EVAC_DRAWER]]` Gemini directives—preserving `hud_rects.len() == 1` across `1280px`/`768px`/`390px`.
  - Upgraded **Settings → About EigenGraph (`src/views/settings.rs`)** with a structured **What's New & Release Highlights** card listing version updates (`v0.7.7` `LATEST` through `v0.7.0`) directly inside the app, and updated `docs/IFCX Earth.md` Mermaid diagram to Pure WebGPU (`egui-wgpu` / `wgpu` WGSL).
- **Verification**:
  - Verified clean native test suite (`cargo test --lib` — all 274 unit tests passing with 0 warnings, including `phase77_evacuation_astar_avoids_atc20_red_debris_and_flood_blockage`, `phase77_evacuation_bridge_seismic_and_liquefaction_compromise`, real Metal GPU `test_phase77_webgpu_evacuation_corridors_debris_cordons_and_real_gpu_render`, responsive Dynamic Island `1280px`/`768px`/`390px` zero-overflow test `test_phase77_evacuation_lifelines_slash_commands_and_zero_hud_overflow`, and `test_phase77_about_eigengraph_release_highlights_render_cleanly`), `cargo check --bin eigengraph --target wasm32-unknown-unknown`, `cargo build --bin eigengraph --target wasm32-unknown-unknown --release`, zero WebGL/`glow`/`glutin` crates, and zero external raster tokens.

---

## [v0.7.6] - 2026-11-23 — Live SHM Digital Twin, Modal Fingerprint Identification & Automated Post-Earthquake ATC-20 Placard Triage

### Added & Changed
- **Live Structural Health Monitoring (SHM) Digital Twin & Modal Fingerprint Engine (`src/core/shm_twin.rs`, `src/core/ifcx.rs`, `src/core/vector_dossier.rs`)**:
  - Coupled live/streamed CSV & JSON triaxial MEMS accelerometer, interstory inclinometer, and base fiber-Bragg strain telemetry (`parse_shm_telemetry_log`, `looks_like_shm_telemetry_payload`, `sample_shm_telemetry_csv`) to the active 3D BIM 6-DOF FEM stiffness/mass model (`FemSolver`, `ModalEngine::analyze_for_earth_3d`, `AriEngine::evaluate_redundancy_fast`) and condensed MDOF generalized eigensolver for large IFC frames.
  - Computes baseline vs. observed natural frequencies ($f_1..f_3$, frequency shift $\Delta f_1/f_1$), Modal Assurance Criterion ($\text{MAC}_1..\text{MAC}_3$), 64-bin Welch-style baseline vs. observed Power Spectral Density (PSD), per-story stiffness retention & anomaly Z-scores, and residual system redundancy ($\text{ARI}_{res}$).
  - Implements calibrated fault-injection and post-quake scenarios (`NominalIntact`, `SoftStoryFirstFloor`, `ColumnLossFault`, `SoilLiquefactionShift`, `SeismicDamageFromReplay`, `CustomTelemetryStream`), automated 6-rule ATC-20 / ASCE 41 / FEMA P-58 safety posting (`INSPECTED (GREEN)`, `RESTRICTED USE (YELLOW)`, `UNSAFE (RED)`), district-wide `WorldSpatialIndex` triage (`Green`/`Yellow`/`Red` counts), pure-vector A3 SVG dossier telemetry integration (`VectorDossierInput::shm_report`), and non-destructive IFCX overlay composition (`eigengraph::analysis::shm_digital_twin`, `eigengraph::analysis::atc20_placard`, `IfcSensor`).
- **Pure WebGPU (`wgpu` + WGSL) 3D SHM Beacons, Story Stiffness Heatmap & Rooftop ATC-20 Shields (`src/views/webgpu_earth/`, `src/views/universal_canvas/`)**:
  - Added `EarthBimLens::ShmDigitalTwin` encoding per-story residual stiffness retention directly onto 3D BIM structural members (`ActiveBimGpuInput::shm_story_retention`) plus `build_rtc_shm_triage_mesh` (`ShmTriageGpuInput`, `material_kind = 8.0`) rendering BIM-anchored ENU octahedral sensor beacons, glowing rooftop ATC-20 placard shields & perimeter collars, and nearby district ATC-20 building crowns inside the hardware 24-bit `Depth24PlusStencil8` offscreen WebGPU pass (`EARTH_WGSL` + `COMPOSITE_WGSL`, 0% WebGL, 0% external raster images) with full CPU vector fallback.
- **Unified Single-Capsule Dynamic Island SHM Drawer, Slash Commands & Gemini Directives (`src/views/spatial_workspace/`, `src/app.rs`)**:
  - Added `SpatialLens::ShmDigitalTwin`, Dynamic Island `SHM` chip & status strip, exclusive 2-tab SHM Digital Twin drawer (`Live Sensors & Modal Shift` with pure-vector Welch PSD & per-story stiffness retention charts + `ATC-20 Placard Triage` with 6-rule checklist & Green/Yellow/Red district counts), idempotent `open_shm_drawer()`, `/shm`, `/sensors`, `/placard`, `/shm-fault`, `/shm-ifcx` commands, `.csv`/`.json` telemetry drop/picker ingestion, and Gemini `[[OPEN_SHM_TWIN]]`, `[[INJECT_SHM_FAULT:...]]`, `[[RUN_ATC20_TRIAGE]]` directives.
- **Verification**:
  - Verified clean native test suite (`cargo test --lib` — all 269 unit tests passing with 0 warnings, including `phase76_shm_digital_twin_frequency_shift_mac_and_atc20_placard_escalation`, `phase76_shm_telemetry_csv_and_json_parser`, real Metal GPU `test_phase76_webgpu_shm_sensor_beacons_atc20_placard_and_real_gpu_render`, and responsive Dynamic Island `1280px`/`768px`/`390px` zero-overflow test `test_phase76_shm_digital_twin_atc20_slash_commands_and_zero_hud_overflow`), `wasm32-unknown-unknown` check & release build, zero WebGL/glow/glutin crates, and zero external raster tokens.

## [v0.7.5] - 2026-11-23 — 100% Pure WebGPU (WGSL) Renderer, PEER `.at2`/`.csv` Tri-Directional Coupling & Real-Time FEMA P-58 Fragility

### Added & Changed
- **100% Pure WebGPU (`wgpu` + WGSL) 3D Vector Earth Engine — 0% WebGL / 0% GLSL / 0% `glow` (`Cargo.toml`, `src/main.rs`, `src/app.rs`, `src/views/webgpu_earth/`, `src/views/universal_canvas/`)**:
  - Replaced `eframe`'s `glow` backend with `wgpu_no_default_features`, explicit `egui-wgpu 0.36`, and `wgpu 30.0` (`metal` / `vulkan` / `dx12` on Native; strictly `Backends::BROWSER_WEBGPU` on `wasm32-unknown-unknown` with zero `webgl`, `gles`, `glow`, or `glutin` crates).
  - Replaced `webgl_earth/` GLSL ES shaders with [`WebGpuEarthResources`](src/views/webgpu_earth/mod.rs), [`EARTH_WGSL`](src/views/webgpu_earth/mod.rs), and [`COMPOSITE_WGSL`](src/views/webgpu_earth/mod.rs) rendering dedicated offscreen `Depth24PlusStencil8` Planetary Globe (`Pass 1`) and Floating-Origin RTC Local Site (`Pass 2`) passes composited into a zero-depth (`depth_buffer = 0`) `egui_render` pass (ensuring strict W3C WebGPU `stencilReadOnly: false` and WGSL reserved-keyword compliance across browsers), supporting 8 reusable vertex/index buffer slots (`planet`, `site`, `bim`, `hinges`, `subsurface`, `portfolio`, `hazard`, `fragility_loss`), backed by pure-CPU vector fallback for offline headless CI environments.
- **Custom PEER NGA `.at2` / `.csv` Ingestion, Tri-Directional (`1D X` / `2D XY` / `3D XYZ`) Coupling & 5% Response Spectrum (`src/core/time_history.rs`, `src/core/ground_motion_replay.rs`, `index.html`)**:
  - Added [`parse_peer_at2_accelerogram`](src/core/time_history.rs), [`parse_accelerogram_csv`](src/core/time_history.rs), [`parse_custom_accelerogram`](src/core/time_history.rs), [`sample_peer_at2_text`](src/core/time_history.rs), [`TimeHistoryEngine::evaluate_with_series`](src/core/time_history.rs), and [`compute_elastic_response_spectrum_5pct`](src/core/time_history.rs) with SNI 1726 / ASCE 7-22 auto `Match Sa(T1)` amplitude scaling.
  - Added [`TriDirectionalMode`](src/core/ground_motion_replay.rs) (`UniaxialX`, `BiaxialXY`, `TriDirectionalXYZ`) driving orthogonal $Y$ sway, vertical seismic $a_z$ heave, and $1 \pm 0.28\,a_z$ column axial force modulation on dynamic ASCE 41-17 plastic hinge DCRs across both Native Rust threads and the inline Browser Blob WebWorker (`EigenGraphWorkerBridge` in `index.html`), plus 3D XYZ mesh sway in [`build_rtc_active_bim_fem_mesh`](src/views/webgpu_earth/mesh_builders.rs).
- **Real-Time BIM + NL-THA Coupled FEMA P-58 Fragility, Story-Loss Halos & Non-Destructive `.ifcx` Overlay (`src/core/fema_p58.rs`, `src/core/ifcx.rs`, `src/core/vector_dossier.rs`, `src/views/webgpu_earth/mesh_builders.rs`)**:
  - Added [`FemaP58Engine::evaluate_from_replay_demands`](src/core/fema_p58.rs) (`ReplayFemaP58Synthesis`, `StoryFragilityLoss`, `ReplayFragilityCurvePoint`) synthesizing lognormal collapse/damage fragility curves, story-level repair cost (`USD`), REDi resilience tier, downtime (`days`), and repair embodied carbon (`kgCO2e`) directly from live BIM member counts and coupled tri-directional NL-THA interstory drifts.
  - Added 3D translucent per-story FEMA P-58 loss halo ribbons (`build_rtc_fragility_loss_mesh` at `material_kind = 7.0`, backed by `paint_cpu_fragility_loss_fallback`), non-destructive `.ifcx` overlay composition (`eigengraph::analysis::fema_p58_fragility` via `IfcxStage::compose_with_fragility_loss_overlay`), and extended SVG telemetry inside [`build_pure_vector_engineering_dossier_svg`](src/core/vector_dossier.rs).
- **Dynamic Island Spectrum & Fragility Studio Tab & Slash Commands (`src/views/spatial_workspace/`, `src/app.rs`)**:
  - Added the **`Spectrum & Fragility`** drawer sub-tab with 3 pure-vector `egui::Painter` charts (5% Response Spectrum $S_a(T)$ vs. SNI 1726 Design Spectrum with $T_1$ marker, FEMA P-58 lognormal fragility exceedance curves $P(\text{DS}\mid S_a)$, and per-story Repair Loss bar chart), `.at2`/`.csv` upload picker & file drop handling, `Tri-Dir`, `Match Sa(T1)`, `Fragility 3D`, and `Fragility .ifcx` pills, `/at2`, `/tridir`, `/match-sa`, `/fragility`, and `/fragility-ifcx` slash commands, and `[[TOGGLE_TRIDIR]]` / `[[MATCH_SA_SPECTRUM]]` / `[[OPEN_FRAGILITY]]` Gemini directives — preserving `hud_rects.len() == 1` across `1280px`, `768px`, and `390px` viewports.

---

## [v0.7.4] - 2026-11-22 — Real-Time WebWorker / Async Multi-Thread `StructGNN-CRC` & Live 60 FPS Earthquake Ground-Motion Replay

### Added & Changed
- **BIM & SSI-Coupled NL-THA, ASCE 41-17 Dynamic Plastic Hinges & Async `StructGNN-CRC` Kernel (`src/core/ground_motion_replay.rs`, `src/core/ifcx.rs`, `src/core/mod.rs`, `src/core/vector_dossier.rs`)**:
  - Added `run_ground_motion_replay_for_bim` (`GroundMotionReplayConfig`, `GroundMotionReplayReport`, `GroundMotionReplayFrame`, `PlasticHingeJointSnapshot`, `AsyncCrcReplayTelemetry`), coupling `BimProject`, 6-DOF `FemSolver`, `ModalEngine`, and `SubsurfaceSsiAnalysisReport` ($\tilde{T}_1$ period lengthening) with HHT-$\alpha$ nonlinear time-history integration (`Northridge 1994`, `Kobe 1995`, `El Centro 1940`, `Chi-Chi 1999`, `Sumatra 2004`; Bouc-Wen, Takeda Pinching, Bilinear) and Two-Stage `ARI + StructGNN-CRC` conformal risk bounds.
  - Added cross-platform non-blocking background execution via `AsyncReplayJobManager` (`std::thread::spawn` OS worker thread on Native; zero-header inline Blob WebWorker `window.EigenGraphWorkerBridge` in `index.html` + `src/core/web_bridge.rs` with 4-stage cooperative time-sliced Rust fallback on `wasm32`).
  - Added non-destructive `.ifcx` overlay composition (`eigengraph::analysis::time_history_replay` via `IfcxStage::compose_with_time_history_replay_overlay`), `.eigen.json` archive persistence (`UnifiedWorkspaceArchive::ground_motion_replay`), and NL-THA hinge telemetry inside [`build_pure_vector_engineering_dossier_svg`](src/core/vector_dossier.rs).
- **WebGL2 60 FPS Story-Sway Streaming & 3D Pulsing Plastic Hinge Beacons (`src/views/webgl_earth/`, `src/views/universal_canvas/`)**:
  - Added `EarthBimLens::TimeHistoryReplay` and `hinge_vao/vbo/ibo` + `build_rtc_plastic_hinge_mesh` (`PlasticHingeGpuInput`) rendering analytical GLSL pulsing octahedral ASCE 41-17 plastic hinge beacons (`IO` blue, `LS` amber, `CP` crimson, `Mechanism` pulsing magenta at `material_kind >= 5.5`) and a dynamic seismic ground-pulse footprint ring synced at 60 FPS via `GroundMotionReplayReport::sample_interpolated` (backed by `paint_cpu_plastic_hinges_fallback`).
- **Dynamic Island Replay Studio, Pure-Vector Time-History/Hysteresis Charts & Slash Commands (`src/views/spatial_workspace/`, `src/app.rs`)**:
  - Added `SpatialLens::TimeHistoryReplay` (`EQ Replay`), the **`Ground Motion & Async CRC:`** sub-pill group inside `View & Lens`, live inline worker progress & `Play/Pause` / `Peak t*` / drift telemetry strip, the widening exclusive `Live Earthquake Replay & Async StructGNN-CRC` drawer featuring 3 pure-vector `egui::Painter` charts (Accelerogram $a_g(t)$, Roof Drift $\theta(t)$ vs. 2.0% ASCE 7-22 limit, and $V_b - u$ Hysteresis Loop) + critical hinge pills, and `/replay`, `/record`, `/hinges`, and `/replay-ifcx` commands—preserving `hud_rects.len() == 1` across `1280px`, `768px`, and `390px` viewports.

---

## [v0.7.3] - 2026-11-22 — Autonomous Portfolio-Scale `ARI` Retrofit Optimization Across Multi-Building Districts

### Added & Changed
- **Portfolio-Scale Multi-Building `ARI` Retrofit & Cost/Carbon Pareto Kernel (`src/core/portfolio_retrofit.rs`, `src/core/ifcx.rs`, `src/core/mod.rs`, `src/core/vector_dossier.rs`)**:
  - Implemented `optimize_district_portfolio_retrofit` (`PortfolioOptimizationObjective`: `MaxAriPerDollar`, `BalancedCostCarbon`, `MinEmbodiedCarbon`, `MaxDistrictResilience`, `PortfolioRetrofitConfig`, `PortfolioBuildingDecision`, `PortfolioParetoPoint`, `DistrictPortfolioRetrofitReport`).
  - Evaluates four strengthening strategies (`AutoBalanced`, `BrbBracingOnly`, `RcJacketingOnly`, `ShearWallCore`) across multi-building district inventories (`WorldSpatialIndex` or active-project contextual district), sweeps 12 scalarized budget/carbon combinations + Full District Shield ceiling, prunes strictly dominated solutions into a non-dominated Cost vs. Embodied Carbon vs. District ARI Pareto frontier, emits non-destructive `.ifcx` overlays (`eigengraph::portfolio::retrofit_plan` composable via `IfcxStage::compose_with_portfolio_retrofit_overlay`), and surfaces active portfolio metrics inside [`build_pure_vector_engineering_dossier_svg`](src/core/vector_dossier.rs).
- **WebGL2 3D District Retrofit Crowns & CPU Projection Fallback (`src/views/webgl_earth/`, `src/views/universal_canvas/`)**:
  - Added `portfolio_vao/vbo/ibo` and `build_rtc_portfolio_retrofit_mesh` (`PortfolioGpuOverlayInput`) rendering translucent strengthening envelopes + glowing rooftop parity crowns across district buildings colored emerald (`AutoBalanced`/`BRB`), cyan (`RC Jacketing`), amber (`ShearWallCore`), or crimson (deferred critical parcels), backed by `paint_cpu_portfolio_retrofit_fallback` and persisted in `.eigen.json` (`UnifiedWorkspaceArchive::portfolio_retrofit`).
- **Dynamic Island Pareto Frontier Drawer, Interactive Vector Chart & Slash Commands (`src/views/spatial_workspace/`, `src/app.rs`)**:
  - Added the **`District Portfolio:`** sub-pill bar inside the `BIM & Story` tab (`Portfolio Pareto`, `Obj: <short>`, `Cap: $<k>`, `Portfolio .ifcx`), the widening `District Portfolio ARI Pareto Optimizer` drawer with budget/carbon steppers (`-$50k / +$50k`, `-25t / +25t`), 100% pure-vector Pareto scatter chart (`egui::Painter`), selectable frontier pills (`F1..Fk`), ranked per-building cards with 1-click `Fly` earth camera focus, inline active-strip status badge, and `/portfolio`, `/pareto`, `/budget`, and `/portfolio-ifcx` commands—preserving `hud_rects.len() == 1` across `1280px`, `768px`, and `390px` viewports.

---

## [v0.7.2] - 2026-11-22 — Multi-Layer IFCX Visual Diffing & Pure-Vector Engineering Dossier Exporter

### Added & Changed
- **Multi-Layer Semantic & Geometric IFCX Visual Diff Engine (`src/core/ifcx.rs`, `src/core/mod.rs`)**:
  - Added `IfcxStage::compute_visual_diff`, `IfcxStage::compose_with_diff_manifest` (`eigengraph::ifcx::diff_manifest`), `IfcxDocument::build_layered_snapshot_for_workspace`, `IfcxDiffLayerFilter` (`All`, `ChangedOnly`, `AddedOnly`, `ModifiedOnly`, `DeletedOnly`), `IfcxVisualDiffEntry`, and `IfcxVisualDiffReport`.
  - Classifies node deltas across semantic layers (`BIM Core`, `Subsurface SSI`, `Retrofit Delta`, `CRC Cascade`, `District Hazard`, `City-Builder`, `ARI`, `IFCX Diff`), identifies exact changed attribute keys, extracts BIM element IDs for 3D highlighting, and preserves deleted node 3D AABB bounding boxes from `usd::usdgeom::mesh` for ghost rendering.
- **Publication-Grade 100% Pure-Vector Engineering Dossier Exporter (`src/core/vector_dossier.rs`, `src/core/mod.rs`)**:
  - Implemented `build_pure_vector_engineering_dossier_svg` (`VectorDossierInput`, `VectorDossierExport`) producing archival A3 landscape (`1600 × 1131`) pure-vector SVG dossiers with strict XML escaping, zero `<image>` or raster tags, and embedded 64-character SHA-256 verification seals (`Sha256Hasher`).
  - Synthesizes six synchronized panels: (1) Orthographic Structural Framing Plan with grid bubbles, foundations, North arrow & scale bar; (2) Storey Elevation & Subsurface Borehole Stratigraphy with phreatic GWT line and pile embedment; (3) ARI & LRFD DCR% governing horizontal bar chart; (4) Coupled Multi-Physics Telemetry Scorecard; (5) Multi-Layer IFCX Visual Diff Manifest or OpenBIM Element Schedule; and (6) ISO Title Block & Cryptographic Seal.
- **WebGL2 & CPU 3D Visual Diff Overlay, Dynamic Island Inspector & Slash Commands (`src/views/webgl_earth/`, `src/views/universal_canvas/`, `src/views/spatial_workspace/`, `src/app.rs`)**:
  - Extended `ActiveBimGpuInput` and `build_rtc_active_bim_fem_mesh` to color Added members emerald green, Modified members amber gold, mute unchanged baseline geometry, and emit translucent crimson AABB ghost prisms for deleted `.ifcx` nodes inside Pass 2 WebGL2 rendering (backed by `paint_cpu_ifcx_diff_ghosts_fallback` when GPU is inactive).
  - Integrated the `IFCX Diff & Dossier:` sub-pill group inside `CAD & Export`, the widening interactive Multi-Layer IFCX Visual Diff Inspector drawer (with click-to-highlight BIM focus), inline active-strip status badge, and `/snapshot`, `/diff`, `/diff-ifcx`, and `/dossier` slash commands—preserving `hud_rects.len() == 1` across `1280px`, `768px`, and `390px` viewports.

---

## [v0.7.1] - 2026-11-22 — 3D Subsurface Geotechnical Stratigraphy, Coupled 6-DOF Winkler SSI & Modular View Architecture

### Added & Changed
- **Modular Spatial View Architecture & Repository Hygiene (`src/views/{webgl_earth,universal_canvas,spatial_workspace}/`)**:
  - Decomposed the monolithic view modules (`27,984` combined lines) into clean, single-responsibility directories:
    - `src/views/webgl_earth/` (`mod.rs`, `mesh_builders.rs`, `tests.rs`)
    - `src/views/universal_canvas/` (`mod.rs`, `types.rs`, `cad_ops.rs`, `interaction.rs`, `render_layers.rs`, `toolbars.rs`, `tests.rs`)
    - `src/views/spatial_workspace/` (`mod.rs`, `types.rs`, `commands.rs`, `smart_popup.rs`, `drawers.rs`, `island_ui.rs`, `tests.rs`)
  - Removed untracked filesystem artifact `src/.DS_Store`.
- **Coupled 6-DOF Elastic Winkler SSI, Borehole Stratigraphy & Seed–Idriss Liquefaction (`src/core/model.rs`, `src/core/solver.rs`, `src/core/modal.rs`, `src/core/geotech.rs`, `src/core/bim.rs`, `src/core/ifcx.rs`)**:
  - Extended `Node3D` with `spring_stiffness: [f64; 6]` (`with_springs`, `has_springs`) and assembled diagonal Winkler spring stiffnesses into `k_global[(base_dof + d, base_dof + d)]` inside `FemSolver::solve`.
  - Updated `ModalEngine::synthesize_continuum_modes` with bounded Veletsos–Meek soil-structure interaction period lengthening and compliant base slip when spring-supported foundation nodes are active.
  - Added 4 multi-horizon borehole stratigraphy archetypes (`BoreholePreset`: `AlluvialSoftClay`, `CoastalLiquefiableSand`, `StiffVolcanicAlluvium`, `DenseGravelBedrock`), harmonic-mean $V_{s30}$ site classification, Seed–Idriss cyclic stress ratio liquefaction screening ($FS_L$, Liquefaction Potential Index, $p$-$y$ spring degradation), per-footing 6-DOF Winkler spring synthesis (`GeotechEngine::compute_coupled_footing_winkler_springs`), `BimProject::to_structural_model_with_site_loads_and_ssi`, and `evaluate_coupled_subsurface_ssi_for_bim`.
  - Added non-destructive OpenBIM `.ifcx` subsurface stratigraphy and SSI spring composition (`eigengraph::geotech::stratigraphy`, `eigengraph::geotech::ssi_springs`, `IfcxStage::compose_with_subsurface_ssi_overlay`) plus lossless `.eigen.json` workspace persistence (`UnifiedWorkspaceArchive::subsurface_ssi`).
- **WebGL2 3D Subsurface Cutaway, Phreatic Table & Dynamic Pile Depth (`src/views/webgl_earth/`, `src/views/universal_canvas/`)**:
  - Extended `ActiveBimGpuInput` with `subsurface_pile_depth_m` so subsurface foundation pile shafts beneath `BimFooting` caps dynamically extend into the governing competent bearing stratum with end-bearing tip collars.
  - Added dedicated `subsurface_vao/vbo/ibo` GPU upload & blended `Pass 2` rendering (`build_rtc_subsurface_ssi_mesh`) featuring procedural GLSL sedimentary bedding striations (`kind >= 3.5 && kind < 4.5`), liquefaction hazard warning highlight, borehole BH-01 casing + horizon collars, and animated procedural groundwater table ripples (`kind >= 4.5`), backed by a pure-vector CPU projection fallback (`paint_cpu_subsurface_ssi_fallback`).
- **Dynamic Island SSI Controls, GWT Steppers & Slash Commands (`src/views/spatial_workspace/`, `src/app.rs`)**:
  - Added the **`SSI & Soil:`** sub-pill bar inside the `GIS & Site` tab (`Winkler SSI`, `Soil: <archetype>`, `Liquefy`, `X-Ray Ground`, `SSI .ifcx`), compact inline `SSI` telemetry (`SiteClass`, `Vs30`, lengthened period $\tilde{T}$, $L_{\text{pile}}$, $FS_L$, $\delta_{\max}$) + interactive `GWT -0.5m / +0.5m` steppers in the active strip, and `/ssi`, `/borehole`, `/liquefaction`, `/subsurface`, `/ssi-ifcx` slash commands—preserving `hud_rects.len() == 1` with zero horizontal overflow across `1280px`, `768px`, and `390px` viewports.

---

## [v0.7.0] - 2026-11-22 — Two-Stage `ARI + StructGNN-CRC` Conformal Screening & 3D Progressive Collapse Cascade

### Added & Changed
- **Two-Stage Pairwise `ARI + StructGNN-CRC` Conformal Screening & Cascade Kernel (`src/core/cascade.rs`, `src/core/mod.rs`, `src/core/ifcx.rs`)**:
  - Implemented `run_two_stage_crc_and_cascade_for_bim`, evaluating Stage 1 analytical three-channel `ARI` ($w_k=0.25, w_c=0.45, w_d=0.30$) with SVD spectral kinematic guarding to prune provably safe disruption scenarios while forwarding 100.0% of critical scenarios to Stage 2 physics-informed `StructGNN-CRC` conformal risk calibration ($\alpha = 0.05$, finite-sample conformal upper bounds, and Green AI compute/$\text{CO}_2$ savings telemetry).
  - Coupled `CascadingSimulator::simulate_disruption` (UFC 4-023-03 / ASCE 7-22 Alternate Path DAF) to BIM element chronology (`step_failed_bim_elements`, `all_collapsed_bim_elements`, PVI, Robustness Index $R_{\text{sys}}$, residual ARI), emitting non-destructive OpenBIM `.ifcx` overlays (`eigengraph::analysis::crc_cascade` + `eigengraph::ari`) composable via `IfcxStage::compose_with_crc_cascade_overlay`.
- **WebGL2 3D Animated Progressive Collapse Domino Visualization (`src/views/webgl_earth.rs`, `src/views/universal_canvas.rs`)**:
  - Extended `ActiveBimGpuInput` and `build_rtc_active_bim_fem_mesh` to highlight cumulatively failed members up to the active cascade step as translucent crimson-orange domino-collapse ghosts `[0.98, 0.22, 0.18, 0.36]` with progressive gravity sag inside the 24-bit Z-buffered WebGL2 RTC pass.
- **Dynamic Island CRC Screening Studio, Step Stepper & Slash Commands (`src/views/spatial_workspace.rs`, `src/app.rs`)**:
  - Added the `CRC & Cascade:` pill bar inside the Dynamic Island `View & Lens` tab (`CRC + Cascade`, `DAF 1.20x/1.50x/2.00x`, step `S1..S4` buttons, `CRC .ifcx`), an inline `CRC` telemetry strip with interactive `◀ Step` / `Step ▶` chronology controls in the active strip, and `/cascade`, `/crc`, and `/cascade-ifcx` slash commands—strictly preserving a single unified Dynamic Island capsule (`hud_rects.len() == 1`) across `1280px`, `768px`, and `390px` viewports.

---

## [v0.6.9] - 2026-11-21 — Automated Structural Retrofit & Non-Destructive `.ifcx` Strengthening Engine

### Added & Changed
- **Automated Structural Retrofit Synthesis Kernel (`src/core/retrofit.rs`, `src/core/mod.rs`)**:
  - Added `synthesize_structural_retrofit` with four selectable strategies (`RetrofitStrategy`: `AutoBalanced`, `BrbBracingOnly`, `RcJacketingOnly`, `ShearWallCore`) driving site-coupled 6-DOF FEM + `ARI` bottleneck identification, RC column/beam jacketing (`+120 mm` columns, `+60×120 mm` beams, pad footing enlargement), 3D Buckling-Restrained Brace (`BRB`) bay injection, and RC Structural Shear Wall core infill with Pareto efficiency, cost (`USD`), and embodied carbon (`kgCO2e`) telemetry.
  - Added non-destructive IFCX Retrofit Delta layer generation (`eigengraph::bim::retrofit_delta` + refreshed `eigengraph::ari`) and `IfcxStage::compose_with_retrofit_delta` in `src/core/ifcx.rs` so retrofit deltas compose cleanly atop existing building `.ifcx` layers without mutating baseline geometry.
- **WebGL2 3D Inclined BRB Strut & Retrofit Highlighting (`src/views/webgl_earth.rs`, `src/views/universal_canvas.rs`)**:
  - Added `push_inclined_3d_strut_enu` inside the shared 24-bit Z-buffered WebGL2 RTC pass (plus CPU fallback rendering) to render inclined Buckling-Restrained Braces (`BRB`) in high-contrast amber-gold and jacketed columns/beams/shear walls in seafoam-teal.
- **Dynamic Island Retrofit Studio, Before/After Comparison & Delta `.ifcx` Export (`src/views/spatial_workspace.rs`, `src/app.rs`)**:
  - Added the `Retrofit:` sub-pill bar inside the Dynamic Island `BIM & Story` tab (`Mode`, `Auto-Retrofit`, `+ BRB`, `+ Jacket`, `View: Before/After`, `Delta .ifcx`), an active retrofit telemetry strip (`ARI`, `DCR%`, cost delta), and `/retrofit`, `/brb`, `/jacket`, `/retrofit-ifcx`, and `/before-after` slash commands—preserving strictly one Dynamic Island capsule (`hud_rects.len() == 1`) with zero overflow across `1280px`, `768px`, and `390px`.

---

## [v0.6.8] - 2026-11-21 — District-Scale Multi-Hazard GPU Simulation & Streaming AI Real-Building-to-IFCX Frame Inference

### Added & Changed
- **District-Scale Multi-Hazard Simulation Kernel (`src/core/gis/district_hazard.rs`, `src/views/webgl_earth.rs`, `src/views/universal_canvas.rs`)**:
  - Added pure-Rust district multi-hazard physics evaluation (`DistrictHazardConfig`, `DistrictMultiHazardReport`, `evaluate_seismic_wave_displacement_m`, `evaluate_district_flood`, `evaluate_district_multi_hazard`) covering SNI 1726 / ASCE 7 traveling seismic waves, phase-lag pounding amplification across adjacent buildings, urban Venturi wind channeling streamlines, 3D flood plane vs. `IfcSite` TIN inundation & building freeboard analysis, and composite Resilience scoring (`0–100`).
  - Added dedicated WebGL2 GPU multi-hazard pipeline (`hazard_vao` / `hazard_vbo` / `hazard_ibo`, `build_rtc_district_hazard_mesh`) rendering expanding seismic wave rings, pounding corridors/pylons, animated Venturi wind chevrons, and an analytical wave-rippled 3D flood surface with shoreline foam edges in the shared 24-bit Z-buffered RTC pass (with pure-vector CPU fallback and `.eigen.json` + `.ifcx` `eigengraph::hazard::district` persistence).
- **Streaming AI Real-Building-to-IFCX Frame Inference & Instant 6-DOF ARI Triage (`src/core/ifcx.rs`, `src/app.rs`)**:
  - Implemented `IfcxDocument::infer_structural_frame_for_bim`, `IfcxDocument::ingest_ai_real_building_with_frame_inference`, and `IfcxDocument::sample_ai_massing_tower_capture_ifcx`, automatically synthesizing editable multi-storey 3D columns, orthogonal beams, slabs, and footings from exterior AI massing `.ifcx` scans (or partial frames) and immediately executing 6-DOF FEM + fast ARI redundancy screening with embedded `eigengraph::ari` telemetry.
- **Dynamic Island Multi-Hazard & AI Scan Controls (`src/views/spatial_workspace.rs`, `src/app.rs`)**:
  - Integrated the `Multi-Hazard:` pill group (`Seismic`, `Pounding`, `Venturi`, `Flood 3D` with `-0.5m / +0.5m` elevation steppers, and `AI Scan -> IFCX`) inside the Dynamic Island `GIS & Site` studio tab, an inline `Resilience` telemetry badge inside the active strip, and `/seismic`, `/wind`, `/flood`, `/hazard`, `/ai-capture` slash commands—preserving strictly one Dynamic Island frame (`hud_rects.len() == 1`) with zero detached pop-ups across `1280px`, `768px`, and `390px`.

---

## [v0.6.7] - 2026-11-21 — IFCX City-Builder Authoring, Unified WebGL2 GPU BIM/FEM/Modal/N-1 Fusion & 100% Unified Dynamic Island

### Added & Changed
- **Pure-Rust IFCX City-Builder Engine (`src/core/gis/city_builder.rs`, `src/core/ifcx.rs`, `src/views/universal_canvas.rs`)**:
  - Implemented interactive pure-vector urban infrastructure authoring directly on IFCX Earth: 2-click **`IfcRoad`** corridors (asphalt carriageway, sidewalks, dashed centerline), 2-click elevated **`IfcBridge`** decks with concrete piers, 1-click **`IfcSpatialZone`** parcels (Commercial, Residential, Green Park, Transit Plaza, Structural Site) with optional context massing towers and deterministic instanced pure-vector 3D trees, automatic **Road/Parcel Setback Snapping** for BIM placement, and **Auto Cut/Fill Pad Grading (`IfcSite` TIN)** computing balanced cut/fill earthwork volumes (`m³`) with 5 m batter slopes.
  - Added lossless persistence in `.eigen.json` archives (`UnifiedWorkspaceArchive::city_scene`) and native IFCX (IFC 5) node composition/round-trip via `IfcxStage::compose_earth_with_site_and_city`, `IfcxCityScene::to_ifcx_nodes`, and `IfcxCityScene::from_ifcx_document`.
  - Added `/road`, `/bridge`, `/zone`, and `/gradepad` slash commands plus the `IFCX City` sub-pill bar inside the Dynamic Island `GIS & Site` studio tab.
- **Unified WebGL2 GPU BIM/FEM/Modal/N-1 Fusion (`src/views/webgl_earth.rs`, `src/views/universal_canvas.rs`)**:
  - Upgraded the shared 24-bit hardware Z-buffered WebGL2 RTC Pass 2 with a dedicated `bim_vao` / `bim_vbo` / `bim_ibo` pipeline (`ActiveBimGpuInput`, `build_rtc_active_bim_fem_mesh`) rendering active 3D BIM structures (`IfcColumn`, `IfcBeam`, `IfcWall`, `IfcSlab`, and subsurface 3D `IfcFooting` pile caps + 4 deep pile shafts), DCR%/ARI/Moment heatmaps, 60 FPS GPU-animated Deformed Shape and Modal Eigenmodes (`Mode 1–3`), crimson translucent `N-1` disruption ghost, and authored IFCX City-Builder roads, bridges, zones, and stylized 3D greenery.
- **100% Unified Dynamically Widening Dynamic Island & Zero Detached Pop-Ups (`src/views/spatial_workspace.rs`, `src/app.rs`, `src/views/settings.rs`)**:
  - Eliminated all detached `egui::Window` and `egui::Area` pop-ups in Spatial Mode: **Settings & About**, **Smart Element Inspector**, **Vault Startup Connection**, **Unified Workspace Import**, **CAD Shortcuts / Quick-Jump (`Ctrl/Cmd+K`)**, and **all 15 Engineering Module Sheets (`/vault`..`/report`)** now render seamlessly inside the single bottom-center Liquid Glass Dynamic Island (`SpatialIslandHost`), automatically widening up to `1040 px` on desktop with zero horizontal glitch across Desktop (`1280 px`), Tablet (`768 px`), and Mobile (`390 px`).
  - Renamed `docs/Earth Vector.md` to [`docs/IFCX Earth.md`](IFCX%20Earth.md) and simplified Settings → About EigenGraph to display concise semantic versioning (`v0.6.7`) without internal phase labels.

---

## [v0.6.6] - 2026-11-21 — Phase 66: 100% Pure-Rust IFCX (IFC 5 JSON ECS) Engine, Living `earth_globe.ifcx` WebGL2 Pipeline, Multi-Layer Non-Destructive Composition & Complete Retirement of Legacy STEP IFC

### Added & Changed
- **100% Pure-Rust IFCX (buildingSMART IFC 5 JSON ECS) Core Engine (`src/core/ifcx.rs`, `src/core/mod.rs`)**:
  - Built a clean, zero-extra-crate IFCX JSON ECS document and composition model (`IfcxDocument`, `IfcxHeader`, `IfcxImport`, `IfcxNode`, `IfcxStage`, `UsdGeomMesh`, `IfcxGeoWgs84`, `IfcxAriOverlay`) supporting standard `bsi::ifc::class`, `bsi::ifc::prop`, `usd::usdgeom::mesh`, `usd::xformop::transform`, and EigenGraph extension namespaces (`eigengraph::geo::wgs84`, `eigengraph::earth::globe`, `eigengraph::bim::project`, `eigengraph::fem::*`, `eigengraph::ari`).
  - Added **Non-Destructive Multi-Layer Composition (`IfcxStage::compose`)**, allowing base `earth_globe.ifcx`, future AI real-world building capture `.ifcx` layers, user continuation edit deltas, and 6-DOF FEM/ARI overlays to stack seamlessly without mutating earlier layers.
  - Added lossless `BimProject ↔ .ifcx` serialization AND automatic reconstruction of editable `BimProject` / 6-DOF `StructuralModel` elements directly from external or AI-authored `bsi::ifc::class` + `usd::usdgeom::mesh` layers (`sample_ai_real_building_capture_ifcx`), plus `IfcSite` `usd::usdgeom::mesh` → `TinSurfaceMesh` extraction.
- **100% IFCX-Driven 3D Earth Globe on WebGL2 (`src/views/webgl_earth.rs`, `src/core/ifcx.rs`)**:
  - Implemented `IfcxStage::build_earth_globe_layer(theme)` modeling the entire 3D Earth Globe (64×32 spherical ocean dome `/earth/globe/ocean`, subdivided continents & Indonesian archipelago `/earth/globe/landmasses/*`, mountain ridges `/earth/globe/ridges/*`, and major rivers `/earth/globe/rivers/*`) as native `IfcxNode`s carrying `usd::usdgeom::mesh`.
  - Wired `build_planetary_vector_globe_mesh(theme)` directly through `build_gpu_mesh_from_ifcx_earth_layer(&earth_ifcx)` for 1:1 `usd::usdgeom::mesh` → WebGL2 VBO/IBO rendering with **0% raster pixels**.
- **Complete Retirement of Legacy STEP IFC (`IFC2x3` / `IFC4` / `IFC4.3`)**:
  - Deleted `src/core/ifc.rs` (~5,650 lines) and `src/views/industrialized/ifc_inspector.rs`, removing all `ISO-10303-21` STEP parsers and writers across `src/core/bim.rs`, `src/core/interop.rs` (`IfcxExporter`, `IfcxImporter`, `IfcxSamExporter`), `src/core/gis/crs_projection.rs`, `src/core/vault.rs`, `index.html`, `src/app.rs`, and all views.
  - Upgraded Vault recursive discovery (native + browser `index.html`), Dynamic Island `IFCX` / `Earth .ifcx` buttons, `/ifcx` & `/earth-ifcx` slash commands, and **OpenBIM IFCX (IFC 5) Studio** (`src/views/industrialized/openbim_studio.rs`) to 100% `.ifcx`.

---

## [v0.6.5] - 2026-11-20 — Phase 65: Native WebGL2 (`egui_glow`) 3D Vector Earth Renderer, 24-Bit Hardware Z-Buffer, `f64 → f32` RTC Floating Origin, Procedural Day/Dusk/Night Shaders & 0% Raster Pixels

### Added & Changed
- **Native WebGL2 / OpenGL (`egui_glow`) 3D Pure-Vector Earth Engine (`src/views/webgl_earth.rs`, `src/main.rs`, `src/app.rs`, `src/views/universal_canvas.rs`)**:
  - Built a zero-add-on hardware-accelerated 3D renderer directly on `eframe`'s built-in `glow` WebGL2 / OpenGL 3.3 Core context with a requested **24-bit hardware Z-buffer** (`depth_buffer = 24`) across both desktop and WebAssembly.
  - Implemented exact double-precision **`f64 → f32` Floating-Origin Relative-to-Center (RTC)** projection (`RtcCameraUniforms::from_globe_xform`) matching `GlobeScreenTransform::project_lat_lon_elev` to sub-pixel precision (`< 0.05 px`) from orbital altitude down to millimeter street scale.
  - Added dual-pass depth-cleared GPU rendering: **Pass 1** draws a cached 64×32 spherical ocean dome, recursively subdivided 3D extruded continents & Indonesian archipelago (with coastal cliff bevels), and 3D ridge/river ribbons; **Pass 2** draws the local ENU RTC scene containing 3D `IfcSite` TIN topographic surfaces (with SNI 8460 `> 30°` steep-slope hazard facets), buildable parcel pads, and extruded OpenBIM IFC Vault & vector context buildings.
  - Authored 100% analytical GLSL shaders (**0% raster textures / 0% image samplers**) providing animated ocean micro-ripples, Blinn-Phong solar specular glints, Rayleigh atmospheric Fresnel limb glow, building-base Ambient Occlusion (`0.56 → 1.0`), procedural floor-band glass reflections, warm/cyan illuminated night windows, and exponential atmospheric horizon fog, with automatic headless/CPU fallback.
  - Eliminated the remaining raw-pixel PPM screenshot branch in `src/app.rs` so `EIGENGRAPH_SCREENSHOT_PATH` exports strictly 100% pure-vector SVG (**0% raster pixels anywhere in `src/`**).
- **Dynamic Island Day / Dusk / Night Solar Lighting & GPU Toggle (`src/core/gis/earth_globe.rs`, `src/views/spatial_workspace.rs`)**:
  - Added `GlobeCamera::{sun_time_of_day, set_local_sun_hour, lighting_preset_label}` plus 1-click `Sun: Day / Dusk / Night` and `GPU 3D` controls inside the Dynamic Island `GIS & Site` tab, along with `/day`, `/dusk`, `/night`, and `/gpu` slash commands.

---

## [v0.6.4] - 2026-11-20 — Phase 64: 100% Pure-Rust Vector Earth & OpenBIM IFC 4.3 Site TIN, Zero External Raster/OSM/DEM Dependencies & Minimalist Loading Splash

### Added & Changed
- **100% Pure-Rust Vector Earth & Complete Raster / External Map Removal (`Cargo.toml`, `src/core/gis/world_vectors.rs`, `src/core/gis/map_widget.rs`, `src/core/gis/earth_globe.rs`, `src/core/gis/vector_layers.rs`, `src/core/gis/dem_stream.rs`, `src/views/build/viewport_3d.rs`)**:
  - Removed the direct `image` crate (`png`, `jpeg`) from `Cargo.toml`, leaving EigenGraph with a lean 4-crate core (`eframe`/`glow`, `egui`, `serde`, `serde_json`).
  - Retired all external raster basemaps (`EsriWorldImagery`, `OpenStreetMap`, `OpenTopoMap`, `CartoDbDarkMatter`), `WorldTileCache` HTTP fetchers/decoders, live OSM Overpass API streaming (`overpass-api.de`), AWS Terrarium RGB PNG tile fetching, and desktop PNG `image::save_buffer` dependency (replaced by pure-vector SVG / P6 PPM capture).
  - Introduced `VectorEarthTheme` (`CoastalBlueprint` default, `CityDaylight`, `NightTwin`, `Topographic`) with `serde` aliases preserving seamless deserialization of legacy `.eigen.json` archives.
  - Added `src/core/gis/world_vectors.rs` with higher-clarity embedded pure-Rust Natural Earth continents, an extra-detailed Indonesian archipelago (Sumatra, Java, Madura, Bangka, Belitung, Kalimantan/Borneo, authentic 4-peninsula Sulawesi, Bali, Nusa Tenggara, Maluku, Papua), coastal shelf halos, topographic mountain ridge spines, major hydrological rivers, and a buildable city-builder parcel/avenue + adaptive metric grid (`1 m – 150 m`) at site scale.
- **OpenBIM IFC 4.3 `IfcSite` Pure-Vector TIN Extraction (`src/core/ifc.rs`, `src/core/gis/tin_surface.rs`, `src/core/gis/dem_stream.rs`, `src/app.rs`)**:
  - Added `TinSurfaceMesh::from_explicit_triangles`, `build_tin_from_3d_triangles`, and `IfcModel::extract_site_terrain_tin()` parsing `IFCSITE` / `IFCGEOGRAPHICELEMENT` `IFCTRIANGULATEDFACESET` + `IFCCARTESIANPOINTLIST3D` meshes directly into 3D terrain contours with SNI 8460 steep-slope hazard metrics on Earth Vector.
- **Dynamic Island Vector Theme Controls, Auto-Synced Phase Version & Minimalist Loading Screen (`src/views/spatial_workspace.rs`, `src/views/universal_canvas.rs`, `src/views/research.rs`, `src/views/settings.rs`, `index.html`)**:
  - Updated Dynamic Island `GIS & Site` tab to cycle Pure-Rust `VectorEarthTheme` presets (`Theme: Blueprint / Daylight / Night Twin / Topo Vec`) and display `Topo IFC` status, removing the legacy `OSM Vec` streaming button.
  - Derived the About panel Phase number dynamically from `CARGO_PKG_VERSION` in `src/views/settings.rs` so semantic version and phase number never desync.
  - Simplified the initial web loading screen in `index.html` cleanly to `EigenGraph` with Coastal Marine Teal styling and no subtitle/tagline.

---

## [v0.6.3] - 2026-11-19 — Phase 63: True 6-DOF Site-Coupled FEM on Earth 3D, O(1) Cached BIM-FEM Lookup, Live Deformed & Animated Modal Eigenmodes, Interactive N-1 Disruption & Dissertation README

### Added & Changed
- **O(1) Cached BIM-to-FEM Lookup & Frame Render Acceleration (`src/views/universal_canvas.rs`, `src/views/spatial_workspace.rs`)**:
  - Added `EarthStructuralRenderCache` (`bim_to_fem`, `fem_to_bim`, `fem_to_member_idx`) keyed by `BimProject::content_revision_hash`, eliminating all per-frame `to_structural_model_with_map()` rebuilds across 2D/3D lens rendering, force diagrams, `structural_health_summary_cached`, and Smart Element Pop-Up queries ($O(E^3) \to O(E)$ per frame).
- **True 6-DOF Site-Coupled FEM & Realistic RC/Steel Section Mechanics (`src/core/model.rs`, `src/core/bim.rs`, `src/core/modal.rs`, `src/app.rs`)**:
  - Added `Material::reinforced_concrete_fc30()`, `Material::is_steel_profile()`, `CrossSection::rectangular_rc()` (with ACI 318 / SNI 2847 effective cracked stiffness modifiers `0.70 Ig` columns / `0.35 Ig` beams), `BimSlab::net_area_m2()`, `SiteClass::from_soil_label()`, and `BimProject::to_structural_model_with_site_loads()` coupling member self-weight, floor slab tributary gravity loads, and SNI 1726:2019 / ASCE 7-22 ELF height-distributed seismic (`Cs * W`, `Cvx`) + site wind shear directly to the Earth 3D coordinate.
  - Upgraded `EigenGraphApp::sync_bim_to_fem()` to extract exact 6-DOF `FemSolver::solve` axial forces (`N`), bending moments (`My`, `Mz`), shear forces (`Vy`), `P-M-V` DCR interactions, nodal displacements, inter-story drift ratio, and LRFD governing load combination envelopes rather than heuristic moment/shear proxies.
- **Live 3D Deformed Shape, Animated Modal Eigenmodes & Interactive N-1 Disruption on Earth 3D (`src/core/modal.rs`, `src/core/ari.rs`, `src/views/universal_canvas.rs`, `src/views/spatial_workspace.rs`, `src/app.rs`)**:
  - Added `ModalEngine::analyze_for_earth_3d` (full 6-DOF inverse-power eigenproblem with seamless analytical continuum fallback for large IFC towers) and `AriEngine::simulate_single_member_removal` (`N1SimulationReport` with SVD spectral kinematic mechanism detection).
  - Added `EarthBimLens::{DeformedShape, ModalVibration}` and `SpatialLens::{DeformedShape, ModalVibration}` (`Deform` & `Modal` pills in Dynamic Island `View & Lens`, amplification scale slider `1x–150x`, `M1/M2/M3` mode switcher, `Play/Pause`, live `Δmax / Drift% / T / f / Mx%` apex badges, and undeformed reference ghost wireframes).
  - Upgraded interactive **`Simulate N-1`** across Columns, Beams, and Structural Shear Walls inside the Smart Element Pop-Up and Dynamic Island status strip (`Restore`, crimson dashed removed-member ghost, post-disruption DCR% heatmap, newly critical load-path redistribution highlight, and `/deform`, `/modal`, `/n1`, `/restore` slash commands + Gemini directives `[[LENS_DEFORM]]`, `[[LENS_MODAL:...]]`, `[[SIMULATE_N1:...]]`, `[[RESTORE_N1]]`).
- **Dissertation Research Overview (`README.md`)**:
  - Updated repository `README.md` with a concise, publication-grade English summary of Harids Irawan's 2026 Doctoral Dissertation on the Adjusted Redundancy Index (ARI) and how EigenGraph implements the framework interactively in Rust + WebAssembly.

---

## [v0.6.2] - 2026-11-18 — Phase 62: Coastal Marine Teal Frosted Glass Palette, Unified Dynamic Island Active Lens & Manual Tool Strip, 1-Click Story Cloning, Subsurface 3D Pile Caps & Full Smart Pop-Up Engineering Diagrams

### Added & Changed
- **Coastal Marine Teal Palette & Higher-Opacity Frosted Liquid Glass (`src/theme.rs`, `src/views/spatial_workspace.rs`)**:
  - Updated `MacTheme::for_mode` (`ProDark` and `EngineeringLight`) and `apply_to_ctx` to the four-tier Coastal Marine Teal engineering palette (`#0B1427` Deep Abyssal Navy, `#2B4963` Ocean Steel Blue, `#5B92A5` Coastal Cyan-Teal, `#D0EBE1` Seafoam Mint).
  - Increased Dynamic Island frosted glass density (`glass_capsule_frame` alpha `222` in dark mode / `228` in light mode, `glass_subpill_frame` frosted marine fill) alongside matching Coastal Teal prompt composer styling.
- **Unified Active Lens & Manual Tool Controls Inside Dynamic Island (`src/views/spatial_workspace.rs`)**:
  - Removed the separate floating top-center pill (`antigravity_active_lens_pill`) and integrated active structural lens badges, 4D Erection Day slider, precision 3D column/beam/wall/footing numeric placement (`W / D / X / Y / L / ∠`), 2D drafting inputs, geodesic measure summary, and reset control directly into a Liquid Glass sub-pill (`render_active_lens_and_manual_tool_strip`) inside the single Dynamic Island.
  - Added a Utility Bar `Pin` toggle (`mobile_deck_pinned`) so the Segmented Studio Deck can remain open during continuous Earth 3D modeling, plus `Alt+1..4` keyboard tab shortcuts.
- **1-Click Multi-Story Cloning, Subsurface 3D Pile Caps & Complete 2D Pop-Up Engineering Diagrams (`src/views/spatial_workspace.rs`, `src/views/universal_canvas.rs`)**:
  - Added `clone_active_story_upward` (`Clone ↑` / `/clonestory`) to duplicate columns, beams, walls, and slabs upward (`+3500 mm`), and `auto_generate_missing_footings` (`+ Footings` / `/footings`) inside `BIM & Story`.
  - Upgraded `render_earth_3d_bim_buildings` section `6A` to extrude 3D subsurface pile caps (`z_bot .. z_top`) with four deep foundation pile shafts beneath each footing.
  - Added 2D engineering previews (`render_wall_sbe_section_preview`, `render_footing_punching_and_pile_preview`, `render_slab_twoway_preview`) and 1-click `auto_size_selected_element` inside the Smart Element Pop-Up.

---

## [v0.6.1] - 2026-11-18 — Phase 61: Liquid Glass UI System (Frosted Translucency & Specular Rim), 4-Tab Segmented Dynamic Island Studio Deck, Exclusive Drawer Policy & Grouped Quick-Draw Strip

### Added & Changed
- **Liquid Glass UI System (`src/theme.rs`, `src/views/spatial_workspace.rs`)**:
  - Added `MacTheme::glass_capsule_frame`, `MacTheme::glass_subpill_frame`, `MacTheme::glass_chip_style`, and `MacTheme::paint_glass_specular_sheen` across both `ProDark` (frosted obsidian glass with ice-cyan rim) and `EngineeringLight` (frosted crystal daylight glass), featuring translucent backdrops (`alpha < 200`), soft ambient drop shadows, recessed glass sub-containers, and refractive top specular border highlights.
  - Upgraded `floating_pill_frame`, `floating_island_expanded_frame`, `antigravity_glass_frame`, Dynamic Island trace chips, and the prompt composer to render with unified Liquid Glass translucency.
- **4-Tab Segmented Dynamic Island Studio Deck (`src/views/spatial_workspace.rs`)**:
  - Added `DynamicIslandStudioTab` (`ViewAndLens`, `BimAndStory`, `GisAndSite`, `CadAndExport`) replacing the 23+ multi-row wrapped button list with a compact Telemetry + Glass Utility Row, a 4-tab segmented glass switcher, and grouped frosted sub-pill capsules (`Cam`, `Lens`, `Floor`, `Section`, `Snap`, `Map`, `Site`, `Tour`, `2D & Earth`, `Export`).
- **Exclusive Drawer Policy & Grouped Glass Quick-Draw Strip (`src/views/spatial_workspace.rs`)**:
  - Added `SpatialWorkspaceState::toggle_exclusive_drawer` enforcing mutual exclusion across `"vault"`, `"context"`, `"history"`, and `"api_key"` drawers so stacked popovers never pile up inside the Dynamic Island.
  - Balanced Resting Dock Row 1 (`Vault` / `Context` left-aligned, `Model` / `Mode` / `History` / `Collapse` right-aligned on desktop, wrapped cleanly on mobile) and grouped Resting Row 2 inside a single recessed glass sub-pill using compact `SpatialManualTool::short_label()` buttons separated by structural category dividers.

---

## [v0.6.0] - 2026-11-18 — Phase 60: Reactive Content-Revision BIM Sync, Sparse 6-DOF Sherman-Morrison ARI Acceleration, Directional Earth 3D Sun Shading, 3D Force Diagrams, Interactive Section Cut & Smart Pop-Up 2D Rebar Section Inspector

### Added & Changed
- **Reactive Content-Revision BIM Synchronization (`src/core/bim.rs`, `src/app.rs`)**:
  - Added `BimProject::content_revision_hash` (deterministic 64-bit FNV-1a signature covering levels, coordinates, cross-section dimensions, openings, and topology) and monotonic `BimCommandBus.revision` tracking across `execute`, `undo`, `redo`, and natural-language synthesis commands.
  - Replaced count-only `last_bim_sig` tuple comparison in `EigenGraphApp` (`src/app.rs`) with `last_bim_hash` so in-place element property mutations (`ResizeColumn`, `ResizeRun`, `ResizeWall`, `ResizeFooting`, `MoveElement`, `AddOpening`) trigger reactive `parametric_view` <-> `build_view`, FEM, and `WorldSpatialIndex` synchronization without redundant clones.
- **Single-SVD Kinematics & Sparse 6-DOF Sherman-Morrison ARI Acceleration (`src/core/ari.rs`, `src/app.rs`)**:
  - Eliminated duplicate `Matrix::svd()` execution inside `AriEngine::verify_kinematics` and replaced dense `N×N` matrix-vector multiplication in `AriEngine::evaluate_redundancy_fast` with a sparse active 6-DOF column accumulation (`O(6·N)` influence vectors).
  - Populated analytical member bending moment (`moment_my_knm`) and shear (`shear_vy_kn`) fields during `EigenGraphApp::sync_bim_to_fem` so Earth 3D force lenses display active internal force values.
- **Earth 3D Directional Sun Shading, Extruded 3D Beam Prisms, 3D Force Diagrams & Interactive Section Cut (`src/views/universal_canvas.rs`)**:
  - Added `UniversalCanvasState::directional_face_shade` to illuminate 3D columns, walls, beams, and LOD 1/2 neighbor massing against an SE solar azimuth (`0.82` top cap, `0.64` sunlit face, `0.46` neutral face, `0.30` shadow face).
  - Upgraded 3D `BimRun` rendering on Earth 3D to extrude full `width_mm × depth_mm` beam prisms at ground scale (`zoom >= 16.5`) and paint parabolic 3D bending moment ribbons (`M=...kNm`) and double-curvature column moment/shear fins when `EarthBimLens::MomentStress` is active.
  - Added `EarthBimAuthorConfig::{section_cut_active, section_cut_elev_m}` slicing slabs, walls, columns, and beams cleanly against an interactive translucent horizontal `SECTION CUT Z = ...m` plane directly on Earth 3D.
- **Live Lens Colorbar Legend, `Sec Cut` Studio Controls & 2D RC Cross-Section Preview (`src/views/spatial_workspace.rs`)**:
  - Added `/section` (`/cut`) slash command and Dynamic Island `Sec Cut` toggle + `Z: ...m` elevation control inside the unified Earth 3D Studio Bar.
  - Added `render_active_lens_colorbar_strip` inside Dynamic Island displaying live threshold stops (`DCR%`, `ARI`, `Force Diagrams`, `4D Erection`) whenever a non-clean structural lens is active.
  - Added `render_rc_cross_section_preview` inside the Smart Element Pop-Up for Columns and Beams, rendering a scaled 2D concrete cross-section, stirrup hoop, longitudinal rebar cage dots, and LRFD DCR% / ARI target progress gauges.

---

## [v0.5.9] - 2026-11-18 — Phase 59: Streaming OSM Overpass & GeoJSON Urban Vectors, Live Terrarium DEM Topography, Inter-Building Seismic Pounding/Wind/Collapse Coupling & Gemini Batch Directives

### Added & Changed
- **Streaming OpenStreetMap Overpass & Pure-Rust GeoJSON Urban Vectors (`src/core/gis/vector_layers.rs`, `src/core/gis/earth_globe.rs`, `src/core/vault.rs`, `index.html`, `src/app.rs`)**:
  - Created `UrbanVectorLayerCache`, `UrbanVectorFeature`, `UrbanVectorKind` (`RoadMajor`, `RoadMinor`, `RiverWaterway`, `ParcelBoundary`, `ContextBuilding`), `parse_geojson_features`, `parse_overpass_json`, and `snap_lat_lon_to_vector_edge`.
  - Added async Overpass road/waterway/building fetching across Web WASM (`web_sys`) and Native `curl`, `.geojson` Vault/local import with centroid camera flight, `paint_urban_vector_features` on Earth 3D (`OSM Vec ON` toggle), and automatic vector road/parcel OSNAP + `Align [A]` azimuth matching in `"Place on Earth"` and `"Move Pin"` workflows.
- **Live Terrarium RGB DEM Elevation Tiles & `.xyz`/`.pts`/`.csv` Earth 3D Survey TIN (`src/core/gis/dem_stream.rs`, `src/views/universal_canvas.rs`, `src/app.rs`)**:
  - Created `DemTileCache`, `decode_terrarium_rgb`, `decode_terrarium_png_bytes`, `build_site_tin`, and `parse_survey_xyz_to_tin` decoding AWS/Mapzen Terrarium elevation PNGs into Delaunay-triangulated `TinSurfaceMesh` surfaces.
  - Upgraded `UniversalCanvasState::ensure_site_tin_generated` and `render_world_canvas` to auto-upgrade local TIN contours (`Topo DEM ON`) when live Terrarium DEM tiles finish downloading, and routed `.xyz`/`.pts`/`.csv` survey imports straight onto Earth 3D.
- **Multi-Building Inter-Structure Coupled Hazard Analysis (`src/core/gis/neighborhood_physics.rs`, `src/views/universal_canvas.rs`, `src/views/spatial_workspace.rs`)**:
  - Added `evaluate_neighborhood_coupling`, `polygon_min_distance_m`, `NeighborhoodAuditReport`, `NeighborPoundingContact`, and `PoundingSeverity` evaluating true rotated polygon edge clear gaps within `220 m` against SNI 1726 / ASCE 7 inelastic seismic separation (`delta_MT`), calibrating urban `ExposureCategory` (`B/C/D`), flagging narrow Venturi wind corridors, and detecting falling debris proximity around low-ARI buildings.
  - Rendered live seismic pounding gap lines (`Gap X.Xm < Y.Ym [POUNDING]`), Tight Buffer / Venturi indicators, and `FALL ZONE` markers in Earth 3D (`paint_neighborhood_hazards`) plus live `Nb:k Gap ... Exp` status badges in Dynamic Island.
- **Batch City Pinning UI, Direct `Move Pin` & Expanded Gemini Tool Directives (`src/views/spatial_workspace.rs`)**:
  - Added Vault `Batch Pin` bar (`Keyword` + city selector + `Assign City` invoking `WorldSpatialIndex::relocate_city_batch`), Studio Bar `Move Pin` reposition trigger, and five new Gemini action directives (`[[BATCH_PIN_CITY:...]]`, `[[PIN_ACTIVE:...]]`, `[[AUDIT_NEIGHBORHOOD]]`, `[[TOGGLE_TOPO]]`, `[[TOGGLE_VECTOR]]`) alongside offline `"audit pounding"` / `"pure vector"` commands.

---

## [v0.5.8] - 2026-11-18 — Phase 58: Georeferenced IFC4 Writeback, Crisp Full-Rust Vector Site/Cadastre Overlay, 3D TIN Terrain Contours & Planetary Portfolio Triage

### Added & Changed
- **Standard OpenBIM IFC4 Georeferenced Writeback & `TrueNorth` Decoding (`src/core/bim.rs`, `src/core/ifc.rs`, `src/app.rs`)**:
  - Upgraded `BimProject::export_ifc4_spatial_georeferenced` with `decimal_deg_to_ifc_dms`, emitting complete `IFCSITE` (`RefLatitude`, `RefLongitude`, `RefElevation`), `IFCPOSTALADDRESS`, `IFCGEOMETRICREPRESENTATIONCONTEXT` (`TrueNorth`), `IFCPROJECTEDCRS` (auto-detected WGS84/UTM EPSG), and `IFCMAPCONVERSION` while preserving `.MILLI.,.METRE.` structural unit invariance before projected CRS units.
  - Added `IfcModel::site_heading_deg` to decode `IFCMAPCONVERSION` `(XAxisAbscissa, XAxisOrdinate)` and `TrueNorth` orientation vectors on round-trip imports, and wired `export_ifc4` in `src/app.rs` to embed active Earth coordinates, site MSL elevation, heading azimuth, and city hints.
- **Crisp Full-Rust Vector Basemap & Zero-Blur Metric Site Cadastre (`src/core/gis/map_widget.rs`, `src/core/gis/earth_globe.rs`, `src/views/spatial_workspace.rs`)**:
  - Added `SlippyMapState::vector_site_overlay`, `visual_layer_label`, and `cycle_basemap_visual_mode` (`Sat + Vec` ➔ `Pure Vector` ➔ `OSM + Vec` ➔ `Dark + Vec` ➔ `Satellite`).
  - Added `PlanetaryWorldState::paint_vector_urban_and_cadastral_layer` to project crisp full-Rust regional city hubs/corridors (`GLOBAL_CITY_CATALOG`), adaptive metric cadastral grids (`150m` / `50m` / `20m` / `5m` / `2m`), pure vector neighborhood street blocks, range rings, and North/East axes on the spherical Earth tangent so zooming to 1:10 structural scale remains sharp without raster blur.
- **3D `TinSurfaceMesh` Topographic Contour & Steep-Slope Hazard Drape (`src/core/gis/earth_globe.rs`, `src/views/universal_canvas.rs`, `src/views/spatial_workspace.rs`)**:
  - Added `PlanetaryWorldState::paint_site_tin_contours_and_hazards`, `UniversalCanvasState::ensure_site_tin_generated`, and `local_site_relief_m`, projecting `ContourPolyline` elevations and SNI 8460:2017 `> 30°` steep-slope hazard facets directly onto Earth 3D while coupling active LOD 3 BIM elements, neighbor massing, and `"Place on Earth"` cursor ghosts seamlessly to local terrain relief without floating artifacts.
  - Populated `WorldBuildingProxy.elev_m` from `earth_world.effective_elevation_m(lat, lon)` during Vault sync and site anchoring.
- **Planetary Portfolio Triage HUD, Quick Heading Rotation, Hover Telemetry & `@World Portfolio` AI (`src/core/gis/world_index.rs`, `src/views/universal_canvas.rs`, `src/views/spatial_workspace.rs`, `src/app.rs`)**:
  - Added `WorldPortfolioFilter` (`All`, `UnlocatedStaging`, `CriticalRisk`, `VerifiedOrPinned`), `WorldPortfolioSummary`, `filtered_indices`, `next_building_matching`, `portfolio_summary`, `update_heading`, and `relocate_city_batch` in `WorldSpatialIndex`.
  - Added cyan hover highlight + live neighbor building telemetry tooltip (`Name • City/Source • Floors • Max DCR% • Min ARI`) and `R`/`Shift+R` or `-15°`/`+15°` Dynamic Island heading controls, `Crit • Fly` and `Next Unloc` camera fly-to tour buttons, Vault triage filter pills (`Show: All / Unlocated / Critical / Located` up to 80 matches), `/portfolio` slash command, and `@World Portfolio` context attachment in `build_enriched_context_payload`.

---

## [v0.5.7] - 2026-11-18 — Phase 57: Planetary Digital Twin `WorldSpatialIndex` (10,000+ Simultaneous Geo-BIM Projects), 4-Tier HLOD Rendering & Smart Unlocated `.ifc` Placement

### Added & Changed
- **Planetary Digital Twin Spatial Registry (`src/core/gis/world_index.rs`, `src/core/gis/mod.rs`, `src/core/vault.rs`, `index.html`)**:
  - Created `WorldSpatialIndex` and lightweight `WorldBuildingProxy` (~300 bytes/building) backed by `0.05° × 0.05°` spatial hash buckets (`O(visible_cells)` viewport queries scaling smoothly to `10,000+` indexed projects) and persisted to `_eigengraph_world_index.json` across both Web WASM and Native Desktop Vaults.
  - Added `InternalVault::sync_world_spatial_index_with_vault` and head-only O(1) coordinate inspection (`IFCSITE`, `IFCMAPCONVERSION` UTM EPSG, `IFCPOSTALADDRESS`, Vault path/filename city hints, and `.eigen.json` `world_origin_lat_lon`) so connecting any Vault indexes every project onto the Earth globe without loading heavy geometries upfront.
- **Smart Placement Waterfall, `IFCPOSTALADDRESS` Decoder & Anti-Overlap Staging Campus (`src/core/ifc.rs`, `src/core/gis/map_widget.rs`, `src/core/gis/world_index.rs`)**:
  - Shared `GLOBAL_CITY_CATALOG` and added `SlippyMapState::resolve_city_hint_in_text`, `IfcModel::extract_postal_address`, `resolve_location_or_city`, `bounding_footprint_and_height_m`, and `parse_to_bim_project_with_geo`.
  - Unlocated imports without GPS coordinates or city cues are placed cleanly into non-overlapping `48 m` pitch grid parcels inside the dedicated **Staging Campus** (`GeoPlacementSource::StagingCampusAuto`) rather than stacking at `(0°, 0°)` in the Atlantic Ocean.
- **Multi-Building Earth 3D HLOD Renderer, Interactive `"Place on Earth"` Mode & Click-to-Hydrate (`src/views/universal_canvas.rs`, `src/views/spatial_workspace.rs`, `src/app.rs`)**:
  - Implemented `paint_planetary_world_buildings` and `pick_world_building_or_cluster_at_screen`: **LOD 0** (`zoom < 8.5`) renders regional project cluster beacons (click to fly & zoom in), **LOD 1/2** (`zoom >= 8.5`) renders up to 450 simultaneous visible extruded 3D neighbor buildings colored by active Structural Lens (`Clean`, `DCR%`, `ARI`) right alongside the **LOD 3** live-editable active BIM model (`project_active_bim_mm` preserving heading alignment).
  - Clicking any neighbor 3D massing building on Earth seamlessly hydrates that project as the active editable `BimProject` without leaving the globe view.
  - Added interactive **`Place on Earth`** mode (`placing_unlocated_rel_path`, `Q`/`E` or `-15°`/`+15°` azimuth rotation, cursor-tracked 3D ghost footprint, 1-click permanent pin to `_eigengraph_world_index.json`), `[GPS / City / Pin / Stage]` badges + `Place` buttons in the Vault Drawer, and `World: N Bldgs` + `M Unlocated • Place` controls in the Dynamic Island.

---

## [v0.5.6] - 2026-11-18 — Phase 56: Sharp HiDPI 3D Earth Tile LOD & LRU Cache, Unlimited Lazy Vault Streaming, OpenBIM BREP/Voids/`IFCMAPCONVERSION` & Earth 3D `Slab`/`Door`/`Window`/`Isolate`

### Added & Changed
- **Sharp Pixel-Calibrated 3D Earth Imagery & LRU Tile Cache (`src/core/gis/map_widget.rs`, `src/core/gis/earth_globe.rs`)**:
  - Replaced flat 2D zoom-floor tile selection in `paint_spherical_raster_tiles` with `SlippyMapState::resolved_3d_tile_zoom` and `collect_globe_site_tile_quads`, calibrating tile resolution directly against 3D orbital camera distance (`d_surf / f_px`) and physical HiDPI pixel density (`pixels_per_point`) plus Mercator-interpolated globe quad UVs and 5-level ancestor fallback so satellite imagery remains sharp while zooming in.
  - Raised orbital tile ceiling to Z5 for regional globe clarity, increased visible tile budget to 120 center-prioritized quads, added gentle building-scale overzoom softening past provider max zoom, and upgraded `WorldTileCache` from full-flush (`240`) eviction to an access-tick LRU cache (`MAX_CACHED_TILES = 640`, parallel `inflight = 20`).
- **Removed 64 MB Browser Vault Cap with Lazy Handle Indexing & Chunked Binary Streaming (`index.html`, `src/core/web_bridge.rs`, `src/core/vault.rs`, `src/app.rs`)**:
  - Removed all `64 * 1024 * 1024` browser size rejections across directory scanning (`scanDirectoryIntoCache`, `ingestDirectoryFileList`), `openFilePicker`, and drag-and-drop.
  - Files larger than 4 MB are indexed lazily via lightweight `lazyFiles` file handles reading only a 128 KB head slice for `[IFC]` metadata during Vault scans, then streamed asynchronously on demand in 8 MB binary `Uint8Array` chunks (`startFileStream`, `poll_file_stream_event`) directly into Rust WASM memory without triggering browser single-string limits.
  - Upgraded Native desktop `InternalVault::list_personal_vault_projects_at` and `read_vault_context_snippet` to bounded `BufReader` streaming scans (`64 KB` chunks) so multi-hundred-megabyte local `.ifc` files index with constant RAM.
- **Memory-Compact `StepParser` & Expanded OpenBIM BREP / Door-Window / UTM Geo-Referencing (`src/core/ifc.rs`)**:
  - Eliminated full-file `.to_ascii_uppercase()` and whole-buffer comment copies in `StepParser::parse_step` (`find_ascii_tag_ignore_case`, inline per-statement comment cleanup) to reduce peak heap allocation on large STEP models.
  - Added geometry extraction for `IFCFACETEDBREP`, `IFCSHELLBASEDSURFACEMODEL`, `IFCFACEBASEDSURFACEMODEL`, `IFCCLOSEDSHELL`, `IFCOPENSHELL`, `IFCFACE`, `IFCFACEOUTERBOUND`, `IFCPOLYLOOP`, `IFCSWEPTDISKSOLID`, and structural steel profiles (`IFCISHAPEPROFILEDEF` / `L` / `T` / `U` / `C`).
  - Added automatic extraction of hosted door/window voids (`IFCRELVOIDSELEMENT` + `IFCRELFILLSELEMENT` with proximity fallback) into `BimWall.openings`, plus automatic UTM/EPSG decoding (`IFCMAPCONVERSION` + `IFCPROJECTEDCRS`) in `IfcModel::site_lat_lon`.
- **Direct Earth 3D `Slab`, `Door`, `Window`, Live Azimuth HUD, `Isolate Story` & `Anchor Here` (`src/views/universal_canvas.rs`, `src/views/spatial_workspace.rs`)**:
  - Added `EarthBimTool::{Slab, Door, Window}` and `SpatialManualTool::{Slab, Door, Window}` with 2-corner elevated slab ghosts, wall-projected door/window opening ghosts, and live length + azimuth (`@ deg`) drag callouts directly on Earth 3D.
  - Added `Isolate` active Story visibility/picking isolation (`earth_bim_author.isolate_active_story`) and 1-click `Anchor Here` model site relocation inside the unified Dynamic Island Earth 3D Studio Bar.

---

## [v0.5.5] - 2026-11-18 — Phase 55: Vault Recursive OpenBIM IFC Reader, Zero Built-In Demo Files & Unified Earth 3D BIM/CAD Canvas (`BIM 3D` & `Plan 2D` Removed)

### Added & Changed
- **Fixed End-to-End `.ifc` File Reading Inside Obsidian Vault (`index.html`, `src/core/vault.rs`, `src/core/ifc.rs`, `src/views/spatial_workspace.rs`, `src/app.rs`)**:
  - Replaced hardcoded 9-folder shallow scanning in `index.html` (`scanDirectoryIntoCache`) and Native `InternalVault` (`list_personal_vault_projects_at`, `list_vault_context_files`) with **recursive subfolder scanning** (`depth <= 6`), case-insensitive `.ifc` / `.IFC` recognition across any Vault directory, and an expanded 64 MB import limit.
  - Added `.ifc` project metadata extraction (`extractProjectMeta` in `index.html` and `list_personal_vault_projects_at` in `src/core/vault.rs`) so OpenBIM `.ifc` models appear immediately as loadable projects (`[IFC]`) inside the Vault drawer.
  - Upgraded `StepParser` and `IfcModel` (`src/core/ifc.rs`) with UTF-8 BOM stripping, case-insensitive `HEADER`/`DATA`/`ENDSEC` parsing, quote-aware STEP statement splitting, accurate `LENGTHUNIT` detection (`IFCSIUNIT` / `IFCCONVERSIONBASEDUNIT`), rotated cumulative `IFCLOCALPLACEMENT` basis transforms, `IFCMAPPEDITEM` / `IFCBOOLEANCLIPPINGRESULT` / `IFCEXTRUDEDAREASOLID` / `IFCINDEXEDPOLYCURVE` geometry extraction, direct `IFCBUILDINGSTOREY` fallback discovery, `IFCSITE` geographic `RefLatitude` / `RefLongitude` decoding (`site_lat_lon`), and analytical `IfcImporter` fallback (`parse_to_bim_project_with_fallback`).
  - Wired Vault project and file clicks (`open_vault_project_entry` in `src/app.rs` and `render_vault_workspace_bar` in `src/views/spatial_workspace.rs`) to convert `.ifc` files directly into editable `BimProject` + FEM models positioned cleanly onto the Earth 3D surface.
- **Complete Removal of Built-In Demo & Sample Files (`index.html`, `src/core/vault.rs`, `src/core/bim.rs`, `src/core/ifc.rs`, `src/views/build/sidebar.rs`, `src/views/spatial_workspace.rs`, `src/app.rs`)**:
  - Removed automatic generation of `KnowledgeBase/Welcome.md`, `_VAULT_NOTICE.txt`, and `README_DO_NOT_DELETE.txt` from Vault initialization on both Browser (FS Access / IndexedDB) and Native desktop targets.
  - Removed `/sample` slash commands, `"Load BIMCraft Sample"` buttons, runtime `load_sample_building` actions, and legacy demo LOD strings (`Concept_Massing.ifc`, `Schematic_Frame.ifc`, `Detailed_Frame_Rebar.ifc`, `demo_nvw_dir`, `evaluate_nvw_multi_lod_convergence`). Gated test-only fixture helpers cleanly behind `#[cfg(test)]`.
- **Migrated All BIM/CAD Tools Directly to Earth 3D & Removed `BIM 3D` and `Plan 2D` Workspaces (`src/views/universal_canvas.rs`, `src/views/spatial_workspace.rs`, `src/app.rs`, `docs/UI_ARCHITECTURE.md`)**:
  - Added `EarthBimTool`, `EarthBimLens`, and direct 3D BIM placement (`Column`, `Beam`, `Wall`, `Footing` with magnetic OSNAP/grid snap, Ortho lock, and undoable `BimCommand` emission via `pending_earth_bim_commands`) plus full 3D extruded BIM + CSG door/window opening rendering, 3D surface grid fallback, structural lenses (`Clean`, `DCR%`, `ARI`, `Moment`, `4D`), live 3D wireframe ghost previews, and height-aware 3D BIM picking directly on the Earth 3D globe.
  - Migrated camera presets (`Iso 42°`, `Top 0°`, `Elev 64°`), Story controls (`Story`, `+ Story`, `+ Slab`), `Ortho`, `Grid`, `Promote -> BIM`, and extended drafting brushes directly into **Earth 3D**, removing the separate `BIM 3D` and `Plan 2D` workspace modes (`SpatialCanvasMode::EarthGlobe` unified canvas).

---

## [v0.5.4] - 2026-11-18 — Phase 54: Essential Restructured Dynamic Island, Structural Health Triage, Enriched Gemini BIM IDs, Wall Openings, 2D Slab Picking & Vault Multi-Folder Notes

### Added & Changed
- **Essential, User-Friendly Restructured Dynamic Island (`src/views/spatial_workspace.rs`, `docs/UI_ARCHITECTURE.md`)**:
  - Simplified the Resting Dock Row 1 so when an Obsidian Vault is connected only `Vault: <name>` appears (moving `Switch` inside the Vault drawer), reducing idle capsule width and visual noise.
  - Reorganized the expanded Hover Extension Deck into four clean, mode-aware layers:
    1. **Structural Health HUD** (when BIM/FEM elements exist): live `C / B • Max DCR % • Min ARI • Crit` metrics with 1-click **`Inspect Worst`** bottleneck focus and **`Auto-Repair`**.
    2. **Core Quick Controls**: `Undo`, `Redo`, `View (Earth 3D / BIM 3D / Plan 2D)`, `Fit`, `Export`, `IFC4`, `Audit .md`, `API Key`, `Settings`, and a collapsible **`More Tools ▼/▲`** toggle (`hover_more_tools_open`).
    3. **Context-Aware Mode Studio Bar**: adapts cleanly to `BIM 3D` (`Iso`, `Top`, `Front`, `Story`, `+ Story`, `+ Slab`, `Clean / DCR% / ARI / Moment / 4D`), `Plan 2D` (`Ortho`, `Grid`, `Freehand`, `Circle`, `Dim`, `Note`, `BoxSel`, `Erase`), or `Earth 3D` (`Map BG`, `Grid`, `Uplift`, `Carve`, `Seawall`).
    4. **Extended Drawer (`More Tools`)**: keeps 11 secondary 2D CAD / Earth / Export utilities tucked behind an opt-in expander for a cleaner everyday workflow.
- **Structural Health Triage & Live Cursor Telemetry (`src/views/spatial_workspace.rs`)**:
  - Added `structural_health_summary` to rank the worst `utilization` / critical `StructuralMember` dynamically and resolve `Inspect Worst` directly to the governing `Column` or `Beam`.
  - Added live cursor world coordinates `@ (x.xx, y.yy) m` (`hover_3d_ground_snap_mm`) and geographic coordinates `@ lat°, lon°` (`cursor_lat_lon`) inside the floating Active Tool Pill.
- **Enriched Gemini AI Payload & Story/Slab Directives (`src/views/spatial_workspace.rs`)**:
  - Added `format_critical_bim_context` to inject exact top-6 critical `Column #id (WxD mm)` and `Beam #id (bxh mm)` identifiers, `DCR%`, `ARI`, and slab counts into `build_enriched_context_payload` (`BimGeometry` / `FemRedundancy`) and the Spatial Gemini system prompt.
  - Added `[[ADD_STORY]]` / `[[ADD_LEVEL]]` and `[[ADD_SLAB]]` directive parsing and undoable proposal execution via `PlannedProposalAction::{AddStory, AddSlab}`.
- **`Wall` Opening Authoring & 2D Plan `Slab` Picking (`src/views/spatial_workspace.rs`, `src/views/universal_canvas.rs`)**:
  - Added 1-click **`+ Door (900x2100)`** (`OpeningKind::SingleDoor`) and **`+ Window (1800x1400)`** (`OpeningKind::CasementWindow`, sill `900 mm`) CSG controls (`BimCommand::AddOpening`) inside the `Wall` Smart Pop-Up Properties tab.
  - Added Stage 5 polygon point-in-polygon hit detection (`BimElementKind::Slab`) inside `UniversalCanvasState::pick_bim_element_at_screen` for 2D Plan selection.
- **Vault Multi-Folder Note Target, `Audit .md` Dossier & `IFC4` Export (`src/core/vault.rs`, `src/views/spatial_workspace.rs`, `src/app.rs`)**:
  - Added `list_vault_subfolders`, `save_markdown_note_in_folder`, `save_markdown_note_in_folder_at`, and `build_engineering_audit_markdown` in `InternalVault`.
  - Added target subfolder selection (`vault_note_folder`) in the Vault `+ Note (.md)` composer plus direct **`Audit .md`** Vault archiving and **`IFC4`** spatial `.ifc` export actions (`SpatialHudActions`).

---

## [v0.5.3] - 2026-11-18 — Phase 53: Earth Site Inside Dynamic Island, Pure Earth Corners, LIFO Undo/Redo, Vault Organizer & Story/Slab Studio

### Added & Changed
- **Unified Earth Site Location Strip Inside Dynamic Island & Watermark-Free Earth Corners (`src/views/spatial_workspace.rs`, `src/core/gis/earth_globe.rs`, `src/core/gis/map_widget.rs`, `docs/UI_ARCHITECTURE.md`)**:
  - Moved `EarthSite` telemetry (`Ground Elevation`, `Seismic Hazard Ss/S1`, `Design Wind Speed`, `Flood Risk Index`, `Soil Class`) and quick site actions (`Anchor Site Here`, `Anchor & Build Here`, `Build 3x2 Portal`, `Load BIMCraft Sample`, `Focus 3D BIM`, `Sync Site Seismic`) directly into the single growing Dynamic Island (`render_earth_site_inspector_strip`), eliminating the separate top-right popup box when clicking Earth locations.
  - Removed the bottom-right `EigenEarth 3D • Tiles © Esri World Imagery` attribution micro-label across both 3D Earth Globe and 2D Slippy Map viewports so all four canvas corners remain completely unobstructed.
- **Keyboard `Cmd/Ctrl+Z` & `Cmd/Ctrl+Shift+Z / Y` + Chronological LIFO Undo/Redo (`src/app.rs`, `src/views/spatial_workspace.rs`)**:
  - Wired global Spatial Mode `Cmd/Ctrl+Z` (Undo) and `Cmd/Ctrl+Shift+Z` / `Cmd/Ctrl+Y` (Redo) shortcuts when keyboard focus is outside text inputs.
  - Added `SpatialUndoDomain` chronological LIFO history (`observe_undo_stacks`, `pop_undo_domain`, `pop_redo_domain`) so Undo/Redo always reverses the most recent BIM 3D or 2D CAD action across domains accurately.
- **Obsidian-Style Vault Subfolder & File Management (`src/core/vault.rs`, `src/views/spatial_workspace.rs`)**:
  - Expanded `InternalVault` directory scanning to discover custom user subfolders alongside structured folders on Native & WASM IndexedDB, and added `create_vault_subfolder`, `rename_vault_file`, and `delete_vault_context_file`.
  - Added Vault search filter, `+ Folder` creator, inline `Ren` / `Del` actions, and `+ Insert Vault Context` backlink helper inside the Dynamic Island Vault drawer.
- **Active Story Selector, `Slab` Authoring/Inspection & 3D Camera Presets (`src/core/bim.rs`, `src/views/build/viewport_3d.rs`, `src/views/spatial_workspace.rs`)**:
  - Added `Story` floor selector, `+ Story` (`AddLevel +3.5m`), and `+ Slab` (`AddSlab`) controls inside the Active Tool Pill and Dynamic Island Hover Extension Strip, plus `Iso`, `Top`, and `Front` 3D camera presets.
  - Added `BimElementKind::Slab` 3D ray picking and `SmartSelectionTarget::Slab(id)` inspector (`Level Elevation`, `Thickness`, `Footprint Area`, `Embodied Carbon`, and undoable delete).
- **Offline `EigenAI Pro` Imperative Routing & Live `Geodesic Measure` Readout (`src/views/universal_canvas.rs`, `src/views/spatial_workspace.rs`)**:
  - Added `geodesic_measure_summary` live distance (`m`/`km`) and polygon area (`m²`/`ha`) display inside the Active Tool Pill, plus offline imperative routing (`open <sheet>`, `add story`, `add slab`, `iso/top/front view`, `focus 3d`, `undo/redo`).

---

## [v0.5.2] - 2026-11-18 — Phase 52: Unified Growing Dynamic Island, Mobile Expander, Esc Orbit Reset, Precision 2D CAD & Gemini 2.5 Pro Sheets

### Added & Changed
- **Unified Single Growing Dynamic Island & Mobile Touch Expander (`src/views/spatial_workspace.rs`, `docs/UI_ARCHITECTURE.md`)**:
  - Consolidated the resting 3-row dock, hover extension deck (`Undo / Redo`, `View`, `API Key`, `Settings`, `Grid`, `Map BG`, `Ortho`, structural lenses, and `More Draw`), and interactive drawers (`Vault`, `@ Context`, `/ Slash`, `History`, `Chat`) into **one single continuous outer `antigravity_glass_frame`** separated cleanly by hairline dividers so hovering expands the capsule itself rather than stacking two boxes.
  - Added a mobile/touch `Deck` toggle (`mobile_deck_pinned`) on viewports `< 640px` so touchscreen users can expand and collapse Dynamic Island without pointer hover.
- **Deterministic `Esc` Priority & Orbit Fallback (`src/app.rs`, `src/views/spatial_workspace.rs`)**:
  - Updated Spatial Mode `Esc` handling to dismiss `api_key_popover_open` and reset active manual BIM authoring, 2D CAD drawing, and `Geodesic Measure` tools back to `Orbit / SelectPan` (`has_active_manual_tool` / `reset_manual_tools_to_orbit`).
- **Upgraded `SketchEntity` Smart Pop-Up & Precision 2D Drafting Controls (`src/views/universal_canvas.rs`, `src/views/spatial_workspace.rs`)**:
  - Upgraded `SmartSelectionTarget::SketchEntity(id)` with computed geometry metrics (`Length`, `Area`, `Radius`), stroke width and RGB color presets (`update_entity_style`), `Duplicate (+500mm)`, and `Delete Entity (Undoable)`.
  - Added parametric numeric drafting inputs (`L / Angle` for `Line`, `W / H` for `Rectangle`, `R` for `Circle`, and `Clear` for `Geodesic Measure`) inside the top Active Tool Pill.
- **3D Grid & Earth Map Backdrop Toggles + `EarthSite` Focus 3D BIM (`src/views/build/mod.rs`, `src/views/build/viewport_3d.rs`)**:
  - Added `Grid` (`show_grid`) and `Map BG` (`show_3d_map_backdrop`) toggles to the Dynamic Island expansion strip and added `Focus 3D BIM` on `EarthSite` Smart Pop-Ups when a BIM model is present.
- **Gemini 2.5 Pro 2400-Token Budget, Native Timeout & `[[OPEN_SHEET:...]]` (`src/core/web_bridge.rs`, `src/views/spatial_workspace.rs`)**:
  - Added `build_gemini_generate_content_payload_for_model` raising `maxOutputTokens` to `2400` for Gemini Pro models (`1400` otherwise) plus a `35s` `--max-time` guard on native `curl` calls.
  - Added `GeminiDirective::OpenSheet(NavigationPillar)` parsed from `[[OPEN_SHEET:...]]` tags and routed through `PlannedProposalAction::OpenSheet`.

---

## [v0.5.1] - 2026-11-18 — Phase 51: Screenshot-Matched 3-Row Dynamic Island, Hover Extended Draw & Undo Deck, 3D BIM-on-Globe & Gemini 2.5 Pro

### Added & Changed
- **Dynamic Island Resting Layout & Hover Extension Deck (`src/views/spatial_workspace.rs`, `src/app.rs`, `docs/UI_ARCHITECTURE.md`)**:
  - Updated the initial resting Dynamic Island to display the clean 3-row floating translucent capsule (`Vault / Switch Vault / + Add Context / Model / Mode / Chat / History`, `Draw: Orbit Column Beam Wall Footing Line Rect Measure Terraform`, and the Composer bar).
  - Moving the cursor over Dynamic Island smoothly expands it upward to reveal the **Hover Extension Deck**: **Undo / Redo**, Canvas View switcher (`Earth 3D / BIM 3D / Plan 2D`), `API Key`, `Settings`, Structural Lenses (`Clean`, `DCR%`, `ARI`, `Moment`, `4D`), `Ortho`, `Fit`, `Export`, and **Extended Drawing Tools** (`Draw`, `Circle`, `Dim`, `Note`, `BoxSel`, `Erase`, `Uplift`, `Carve`, `Seawall`, `Bridge`, `CleanGrid`).
- **Streamlined Settings Menu (`src/views/settings.rs`)**:
  - Removed the `Future Roadmap` tab and legacy lock-queue UI from `Settings` so the menu opens straight into clean `Workspace Settings` and `About EigenGraph` tabs.
- **3D BIM Silhouette Over Google Earth Globe (`src/views/universal_canvas.rs`)**:
  - Projected 3D column heights and floor beams onto `GlobeScreenTransform::project_lat_lon_elev` when `globe_mode` and `ground_origin_anchored` are enabled.
- **Real `Gemini 2.5 Pro` Support, Cancel Thinking & Obsidian Note Upgrades (`src/views/spatial_workspace.rs`)**:
  - Updated `AgentModelChoice` to expose genuine `gemini-2.5-flash` and `gemini-2.5-pro` REST models, added a **Cancel** control on in-flight Gemini requests, added **Save Note** buttons on AI replies, and added inline **Edit / Save** support for Obsidian `KnowledgeBase/*.md` files.
- **Precision Footing/Beam/Wall Placement & Undoable Element Delete (`src/views/spatial_workspace.rs`)**:
  - Added `@(X,Y)` coordinate placement for `Footing`, polar `Length / Angle` span commit for `Beam` and `Wall`, and undoable `BimCommand::DeleteElement` buttons inside Element Smart Pop-Ups.

---

## [v0.5.0] - 2026-11-18 — Phase 50: Pure Spatial Corners, Dynamic Island Settings/View Switcher, Multi-Turn Gemini AI & Live 3D Ghost Preview

### Added & Changed
- **Pure Top-Left Spatial Canvas & Dynamic Island View/Settings Controls (`src/views/spatial_workspace.rs`, `docs/UI_ARCHITECTURE.md`)**:
  - Removed the persistent top-left capsule (`EigenGraph | Earth 3D | /`) so all four canvas corners stay completely unobstructed in idle Spatial Mode.
  - Added **Canvas View switcher (`Earth 3D` / `BIM 3D` / `Plan 2D`)** and a direct **Settings (`AppIcon::SettingsGear`)** button inside the hover-expanded Dynamic Island header, alongside mobile-clamped chat/drawer heights (`< 640px`).
- **Multi-Turn Gemini AI Conversation, Extended Directives & Opt-In Device Key Security (`src/core/web_bridge.rs`, `src/views/spatial_workspace.rs`, `src/views/settings.rs`, `src/app.rs`, `index.html`)**:
  - Upgraded `gemini_send_conversation` (`build_gemini_generate_content_payload`) to transmit recent multi-turn conversation history (`user`/`model` roles) across follow-up engineering queries.
  - Added extended structured directives (`[[RESIZE_COL:id,w,d]]`, `[[RESIZE_BEAM:id,b,h]]`, `[[ADD_COL:x,y,w,d]]`, `[[APPLY_SITE_SEISMIC]]`) routed cleanly through `Planning` interactive confirmation cards or `Fast` execution.
  - Added an **opt-in `"Remember key on this device"`** toggle synced between the Dynamic Island Key popover and Settings (`localStorage` on Web / isolated device config on Native; never serialized into `.eigen` exports).
- **Obsidian Vault Markdown Notes & Firefox Empty-Folder Fix (`index.html`, `src/core/vault.rs`, `src/views/spatial_workspace.rs`)**:
  - Fixed Mozilla Firefox / Safari macOS empty-folder selection in `<input webkitdirectory>` by keeping the native picker overlay open with inline Vault initialization when a selected folder returns `0` files.
  - Added an Obsidian-style **`+ Note (.md)`** creator and inline Markdown previewer in the Dynamic Island Vault drawer for `KnowledgeBase/*.md` engineering design notes.
- **Live 3D Wireframe Ghost Preview & Precision Placement (`src/views/build/viewport_3d.rs`, `src/views/spatial_workspace.rs`)**:
  - Added live scaled 3D wireframe footprint extrusion previews for `Column`, `Footing`, `Beam`, and `Wall` tools matching the active precision dimensions before canvas click, plus direct `@(X, Y)` coordinate placement in the active tool pill and site seismic/wind hazard display on Footing Smart Pop-Ups.

---

## [v0.4.9] - 2026-11-18 — Phase 49: Live Gemini API Dynamic Island, Planning Proposals & Cross-Browser Obsidian Vault

### Added & Changed
- **Cross-Browser Obsidian-Style Vault (Mozilla Firefox / Safari macOS Fix) (`index.html`, `src/core/vault.rs`, `src/core/web_bridge.rs`)**:
  - Added `<input type="file" webkitdirectory directory multiple>` paired with a guaranteed DOM user-activation overlay bar (`#eg_firefox_folder_overlay`) so Mozilla Firefox and Safari users on macOS can open real Finder folders into IndexedDB seamlessly without relying exclusively on Chromium's `window.showDirectoryPicker`.
  - Simplified the Vault layout to an Obsidian-style two-action model (**Open / Add Folder** and **Create Vault**) with automatic structured subfolders (`Projects/`, `KnowledgeBase/`, `Exports/`, `AI_Context/`) and starter documentation (`KnowledgeBase/Welcome.md`, `_VAULT_NOTICE.txt`), plus one-click `.eigen-vault.json` bundle export and drag/drop restore.
- **Deduplicated Unified Vault UI (`src/ui_kit.rs`, `src/views/settings.rs`, `src/app.rs`, `src/views/spatial_workspace.rs`)**:
  - Consolidated legacy Vault UI blocks from the Startup Modal, Settings Vault Card, and Dynamic Island Vault Drawer into a single shared helper (`ui_kit::render_obsidian_vault_panel`), eliminating duplicate platform-specific setup code across the codebase.
- **Live Async Gemini REST Engine & Quick Dynamic Island Key Setup (`src/core/web_bridge.rs`, `src/views/spatial_workspace.rs`, `src/app.rs`)**:
  - Wired `AgentModelChoice::Gemini25Flash` / `GeminiLive` to a non-blocking cross-platform Gemini `generateContent` REST client (`web_sys::Request` via `wasm_bindgen_futures::spawn_local` on WebAssembly; `curl` worker thread on native), bidirectionally synchronized with `Settings` and equipped with an inline Key Setup popover inside Dynamic Island, thinking indicator, automatic offline `EigenAI Pro` fallback, and structured action directive parsing (`[[FLY:...]]`, `[[BIM:...]]`, `[[REPAIR]]`, `[[ARI_AUDIT]]`).
- **Planning Mode Interactive Proposal Review Cards (`src/views/spatial_workspace.rs`)**:
  - Distinguished `Planning` vs `Fast` modes: `Planning` queues interactive `PlannedAgentProposal` cards with **Apply Changes** (transactional `BimCommand`) and **Reject** controls inside Dynamic Island before mutating BIM or Earth models.
- **Precision Manual Authoring & `"Anchor & Build Here"` (`src/views/build/mod.rs`, `src/views/build/viewport_3d.rs`, `src/views/spatial_workspace.rs`, `src/app.rs`)**:
  - Added precision width/depth/thickness/size dimension controls directly inside the active tool HUD pill for `Column`, `Beam`, `Wall`, and `Footing` authoring, plus an **"Anchor & Build Here"** button on clicked Earth Site Smart Pop-Ups to bind the BIM origin directly to any Earth coordinate and jump straight into 3D structural drafting.
- **Dynamic Island AI Session Persistence (`src/core/vault.rs`, `src/models.rs`, `src/views/spatial_workspace.rs`)**:
  - Automatically saves and restores Dynamic Island chat history and archived threads inside `Vault/AI_Context/dynamic_island_sessions.json`.

---

## [v0.4.8] - 2026-11-18 — Phase 48: True Full-Canvas Architecture Lock & Hover-Expandable Floating Dynamic Island

### Added & Changed
- **Removed Docked Right Side Panel — Back to 100% Unobstructed Earth & BIM Canvas (`src/app.rs`, `src/views/spatial_workspace.rs`)**:
  - Removed the docked right-hand sidebar and top-right launcher chrome from Spatial Mode so the 3D Google Earth / BIM viewport occupies 100% of the viewport permanently.
- **Hover-Expandable Floating Dynamic Island (`src/views/spatial_workspace.rs`)**:
  - Upgraded `render_dynamic_island` into an animated hover-responsive capsule (`animate_bool` with hysteresis grace zone) that remains a slim bottom pill when pointer is on the canvas, and automatically expands smoothly upward on hover (or tap/Cmd+K/focus) to surface:
    1. **`+ Add Folder (Vault)` & Vault Explorer Drawer** (OS folder picker / Web File System Access & IndexedDB binding, save-to-Vault, and project file `@` attachment).
    2. **`+ Add Context` (`@`)** searchable picker & removable context chips (`@Selected`, `@Earth`, `@BIM`, `@FEM/ARI`, `@4D/5D Cost`, `@Vault`, and local disk files).
    3. **AI Model & Planning Mode Selector** (`EigenAI Pro`, `Gemini 2.5 Flash`, `Gemini Live Stream` + `Planning` / `Fast` + floating chat thread & conversation history).
    4. **Direct Manual Drawing Commands (`SpatialManualTool`)**: One-click `Orbit`, `Column`, `Beam`, `Wall`, `Footing`, `Line`, `Rect`, `Measure`, and `Terraform` actions that switch tools immediately and fold away popovers as the cursor moves back onto the canvas to draw.
- **Architectural Direction Specification (`docs/UI_ARCHITECTURE.md`)**:
  - Codified the spatial UI contract (100% canvas, single hover Dynamic Island, click-to-inspect Smart Pop-Up, on-demand overlays) to keep future phases aligned.

---

## [v0.4.7] - 2026-11-18 — Phase 47: Google Antigravity AI Assistant Panel UI (`Add Folder -> Vault` & `Add Context`) + Earth Zoom Sensitivity Calibration

### Added & Changed
- **Google Antigravity-Style AI Assistant Side Panel (`src/views/spatial_workspace.rs`, `src/app.rs`)**:
  - Redesigned the spatial AI assistant into a collapsible right-hand **Antigravity Agent Side Panel** on desktop/tablet (`>= 760px`) and adaptive overlay sheet on narrow mobile (`< 760px`), retaining the slim bottom command launcher & top-right toggle capsule when collapsed so the Earth & BIM viewport remains 100% unobstructed on demand.
  - Built an authentic Antigravity composer and turn UX: top session header (`+` New Chat, History thread archive switcher, Classic mode switcher, Collapse toggle), Planning/Fast mode switch (`AgentExecutionMode`), Engine Model selector (`EigenAI Pro • FEM+ARI`, `Gemini 2.5 Flash`, `Gemini Live Stream`), multi-line Enter-to-send / Shift+Enter composer, starter empty-state hero cards, and turn-level `@Context` chips + Thought/Execution step trace pills.
- **Direct `+ Add Folder` Engineering Vault Binding & Vault Explorer (`src/views/spatial_workspace.rs`, `src/core/vault.rs`, `src/core/web_bridge.rs`, `index.html`, `src/app.rs`)**:
  - Embedded a live **Vault Workspace Header** directly inside the AI Assistant panel with a one-click **`+ Add Folder`** action invoking the OS directory picker (`pick_folder_native` + `InternalVault::connect_existing_vault`) on desktop or File System Access (`window.showDirectoryPicker`) / Browser IndexedDB on WebAssembly.
  - Added an inline collapsible **Vault Files Explorer** listing `.eigen` projects and `.json/.md/.txt/.csv/.ifc` Vault documents (`InternalVault::list_vault_context_files`) for 1-click canvas loading, direct save-to-Vault, or `@` context attachment.
- **Interactive `+ Add Context` (`@`) Mention System (`src/views/spatial_workspace.rs`, `src/app.rs`)**:
  - Added searchable `+ Add Context` picker (triggered from button, typing `@`, or `/context`) supporting live workspace domains (`@Selected`, `@Earth Site`, `@BIM Model`, `@FEM & ARI`, `@4D/5D Cost`, `@Vault Folder`), individual Vault files, and local disk file attachments (`trigger_file_picker` -> `LocalFile`), rendered as dismissible context chips above the composer and injected into agent reasoning.

### Fixed
- **3D Earth Globe Zoom & Drag Sensitivity Spike (`src/core/gis/earth_globe.rs`, `src/views/universal_canvas.rs`, `src/views/build/viewport_3d.rs`)**:
  - Replaced the horizon-limb square-root approximation in `GlobeScreenTransform::deg_per_pixel()` with exact tangent-plane perspective scaling `(d_surf / f_px) * (180 / pi)` plus tilt foreshortening compensation (`deg_per_pixel_y()`), eliminating the 25x–340x pan oversensitivity bug when zooming into city and site scales.
  - Added zoom-tapered wheel/pinch zoom (`zoom_delta()` support), two-pass exact ray-sphere cursor anchoring (`apply_globe_zoom_at_screen`) for both zoom-in and zoom-out, and automatic suppression of inertial coasting above street/site zoom (`zoom >= 11.0`).

---

## [v0.4.6] - 2026-11-18 — Phase 46: Antigravity Spatial Canvas Mode, Unified Slash Command Palette (`/`) & Smart Context Pop-Up Inspector

### Added & Changed
- **Zero-Chrome Full-Viewport Spatial Workspace (`src/views/spatial_workspace.rs`, `src/app.rs`, `src/views/universal_canvas.rs`, `src/views/build/viewport_3d.rs`)**:
  - Introduced `SpatialWorkspaceState` (`spatial_mode_enabled: true` default on startup) rendering an unobstructed, edge-to-edge full-viewport **3D Google Earth Globe**, **2D Ground Plan**, or **3D Structural BIM** canvas (`UniversalCanvasState::show_spatial_fullscreen`, `BuildView::show_spatial_fullscreen`) with live canvas interaction unlocked immediately and a clean `/classic` fallback (with `"Antigravity Spatial Mode"` return toggle in the classic sidebar).
  - Eliminated permanent left sidebars, below-viewport toolbars, and startup blocking modals from the spatial canvas, replacing them with a minimal frosted top-left capsule (`EigenGraph` + mode switcher + `/` launcher), contextual top-center active lens/tool pill, and on-demand translucent overlay sheets for all 15 engineering modules.
- **Unified Antigravity AI Assistant & `/` Command Palette (`src/views/spatial_workspace.rs`, `src/app.rs`)**:
  - Unified `Cmd/Ctrl+K` command focus, slash command autocomplete (`/earth`, `/3d`, `/2d`, `/sample`, `/portal`, `/lens dcr|ari|moment|axial|4d`, `/repair`, `/svd`, `/vault`, `/analysis`, `/schedule`, `/cost`, `/sustainability`, `/facility`, `/safety`, `/construction`, `/automation`, `/prediction`, `/report`, `/settings`, `/classic`), `@Element` context mentions, geodetic city fly-to navigation, and natural-language BIM synthesis with execution trace chips.
- **Smart Element Pop-Up Inspector & Transactional BIM Resize (`src/core/bim.rs`, `src/views/universal_canvas.rs`, `src/views/build/viewport_3d.rs`)**:
  - Added deterministic BIM-to-FEM element mapping (`BimProject::to_structural_model_with_map`, `fem_id_for_bim_element`, `bim_ref_for_fem_id`) and live FEM utilization/ARI fusion inside `BuildView::build_model_geometry`.
  - Added screen-space BIM picking on both the Earth/2D canvas (`pick_bim_element_at_screen`) and 3D BIM viewport (`Column`, `Beam/Run`, `Wall`, `Footing`, `SketchEntity`, and open `EarthSite` coordinates) triggering a frosted, responsive **Smart Element Pop-Up** (`Props` with transactional `ResizeColumn`/`ResizeRun`/`ResizeFooting`/`ResizeWall` undoable edits, `Calc` with live `DCR%`, `ARI`, `Pu`, `P-M-V`, `SVD margin` & `Simulate N-1`, `5D/6D` volume/cost/carbon, and `Ask AI` contextual actions).

---

## [v0.4.5] - 2026-11-15 — Phase 45: External Below-Toolbar Detailing & Structural Sub-Menus, Earth-Coupled Lifecycle Ops & Cross-Pillar Bridge

### Added & Changed
- **External Below-Toolbar Sub-Menus in Drafting & Geometry (`src/views/parametric/`, `src/views/build/`)**:
  - Restructured **Drafting** so the upper 2D canvas remains strictly for interactive CAD/BIM authoring (`Floor Plan`, `Section Cut`, `Sheet 2D`, `Dynamo Graph`, plus `Rebar [RF]` tool), while moving **Rebar BBS** and **Elevations & MEP Riser** outside below the toolbar alongside the new **MEP Engineering Sizing** studio inside an expanded-by-default collapsible panel.
  - Restructured **Geometry** by moving 3D structural diagram overlays (`NFD`, `SFD`, `BMD`, `Heat`), FEA/N-1 screening controls, and structural badges out of the upper 3D viewport toolbar into a dedicated below-toolbar **Structural Analysis** sub-menu panel (`3D Diagrams & Heatmap`, `FEA Solver & N-1`, `Critical Check & -> Analysis`) without merging the `Geometry` and `Analysis` pillars.
- **Four Lifecycle Execution & Engineering Additions (`src/core/lifecycle_ops.rs`, `src/views/planning.rs`, `src/views/lean.rs`, `src/views/parametric/detailing_2d.rs`)**:
  - Added interactive **MEP Engineering Sizing** in `Drafting` (HVAC CFM/TR & GI duct velocity/friction, Plumbing WSFU/DN/pump head, and 3-phase IEC kVA/breaker/Cu feeder sizing with 1-click BIM area sync and live BIM pipe/cable-tray run creation).
  - Added **Procurement, Contracts, IPC Claims & VO** (`Budgeting`), **Site Daily Diary & Heavy Fleet Log** (`Scheduling`), and **Field QA/QC Cylinder Lab, ITP Hold Points, NCR Punch List & MEP T&C** (`Construction`), all persisted cleanly in `UnifiedWorkspaceArchive`.
- **Earth-to-Site Environmental Coupling, Cross-Pillar Bridge & Width Parity (`src/core/lifecycle_ops.rs`, `src/views/analyze/`, `src/views/universal_canvas.rs`, `src/ui_kit.rs`, `src/app.rs`)**:
  - Coupled live Earth Globe coordinates and terraforming defenses (`compute_site_environmental_coupling`) to seismic/wind hazard screening (`Analysis`), rain/wind downtime (`Scheduling`), remote logistics factors (`Budgeting`), and geotechnical/concrete QA/QC alerts (`Construction`).
  - Added bidirectional **Geometry ↔ Analysis ↔ Drafting** jump actions, updated the Analysis header `"Vault"` quick-link label, hardened `ui_kit::responsive_grid_n` / `ui_kit::stat_card` against column rounding overflow across `390px / 700px / 1000px` viewports, and verified 198 passing unit tests with zero warnings.

---

## [v0.4.4] - 2026-11-15 — Phase 44: Streamlined Sidebar Module Nomenclature

### Changed
- **Standardized Concise English Sidebar Names (`src/models.rs`, `src/app.rs`, `src/views/my_project.rs`, `src/views/parametric/inspector.rs`, `AGENTS.md`, `README.md`)**:
  - Updated `NavigationPillar::clean_name` (and corresponding titles/navigation labels) across the 15 sidebar modules to crisp single-word English engineering workflow names:
    - `My Library` ➔ `Vault` (`icon`: `"VLT"`)
    - `AI Agent` ➔ `Agent`
    - `Research` ➔ `Planning`
    - `Parametric` ➔ `Drafting`
    - `Time & Scheduling` ➔ `Scheduling`
    - `Cost & Budgeting` ➔ `Budgeting`
    - `Sustainability & Energy` ➔ `Sustainability`
    - `Facility Management` ➔ `Facility`
    - `Safety & Health` ➔ `Safety`
    - `Lean Construction` ➔ `Construction`
    - `Industrialized & Automation` ➔ `Automation`
    - Retained `Geometry`, `Analysis`, `Prediction`, and `Report`.
  - Updated cross-navigation buttons (`"Open 2D Drafting Canvas"`, `"Budgeting (5D BoQ)"`, `"Planning TIN terrain"`) and added unit test coverage verifying all 15 sidebar labels.

---

## [v0.4.3] - 2026-11-15 — Phase 43: Interactive 3D Google Earth Globe Canvas, Planetary Terraforming & Megaproject Sandbox Game

### Added & Changed
- **Default 3D Spherical Earth Engine (`src/core/gis/earth_globe.rs`, `src/core/gis/map_widget.rs`, `src/core/gis/mod.rs`)**:
  - Added a perspective 3D WGS84 spherical Earth viewport (`globe_mode: true` default on startup, toggleable back to `2D Map` via toolbar button or `G` shortcut) featuring a deterministic starfield backdrop, multi-ring Rayleigh atmosphere limb glow, optional solar terminator day/night hemisphere shading, tilted horizon camera (`0°..65°` tilt & `0°..360°` heading, `[` / `]` keys or `Alt+Drag`), smooth spherical orbit with angular momentum inertia, auto-spin, and animated Google Earth Fly-To camera swoops on `"World"`, `"Go"`, `"Ground 1:200"`, and Mission changes.
  - Wrapped live satellite/map raster tiles (`EsriWorldImagery` default) and `WORLD_LANDMASSES` continental polygons onto spherical triangles (`ear_clip_polygon` reuse + `collect_globe_tile_quads`) with `f64` ray-sphere pointer picking (`GlobeScreenTransform::screen_to_lat_lon`).
- **Combined Planetary Terraforming & Megaproject Game Loop (`src/core/gis/earth_globe.rs`, `src/views/universal_canvas.rs`, `src/icons.rs`, `src/app.rs`)**:
  - Added terrain/climate sculpting brushes (`Uplift`, `Carve`, `Reclaim`, `Forest`, `Solar`, `Lake`, `Seawall` — keyboard shortcuts `1..7`, configurable `S`/`M`/`L` brush radii), geodesic megastructures (`Mega-Bridge`, `Mega-Tower`, `Clean Grid` — shortcuts `8..9`), coastal inundation feedback (`Sea Level -50..+50 m`), live planetary telemetry (`Year`, `CO2 ppm`, `Temp ΔT`, `Habitability 0-100`, `Flooded Coast`, `Clean GW`, `Budget $B`), Earth Undo/Redo/Reset, Play/Pause simulation ticks (`+1 Yr`), and four playable missions (`Freeplay Earth`, `Coast +3m Defense`, `Green Nusantara`, `Sahara Solar Oasis`).
  - Integrated external Earth Sandbox dock below the canvas toolbar matching full canvas width (`390px` Mobile, `700px` Tablet, `1000px` Desktop), keeping the 3D Earth viewport clean (Freeze pill only inside the canvas) with coordinate/vitals telemetry bar directly below the viewport, full archive persistence (`UnifiedWorkspaceArchive` v1 SHA-256), and Great-Circle geodesic CAD/BIM projection onto the curved sphere.

---

## [v0.4.2] - 2026-11-14 — Phase 42: Live BIM-FEA Solvers, CAD OSNAP & Marquee Promotion, Reactive 4D/5D/9D Sync, Closed-Loop AI Repair & Lean Width Fix

### Added & Changed
- **Lean Construction Canvas Width Parity & Live BIM Rebar BBS (`src/views/lean.rs`, `src/core/cso.rs`, `src/views/parametric/mod.rs`)**:
  - Fixed horizontal width overflow on `"Cutting Optimization Parameters"` and `"Optimized Steel Bar Cutting Patterns"` by constraining all card containers to canvas width (`ui.set_width` / `ui.set_max_width`), refactoring parameter controls into `ui_kit::responsive_grid_n` with clamped slider/combo widths, wrapping wide tables in horizontal `ScrollArea`, adding `CuttingStockOptimizer::extract_bbs_from_bim_rebar` + CSV downloads, and expanding `test_below_canvas_module_matches_canvas_width_parity` to assert width parity across all 6 `LeanSubTab` views and `PlanningView` at Mobile (`390px`), Tablet (`700px`), and Desktop (`1000px`).
- **Live `BimProject` FEA Coupling & 3D/2D Structural Heatmaps (`src/views/analyze/`, `src/views/build/viewport_3d.rs`, `src/views/parametric/`, `src/core/bim.rs`)**:
  - Connected `AnalyzeView` (`N-2` Woodbury perturbation, cascading collapse, pushover, modal dynamics, geotech SSI, and P-M-V interaction KPIs) directly to active `BimProject::to_structural_model()` with automatic BIM-signature invalidation and Warren Truss fallback when fewer than 2 elements exist.
  - Scaled `BimProject::to_structural_model()` beam and column `CrossSection` stiffness directly from BIM element dimensions (`width_mm`, `depth_mm`) and added interactive 3D heatmap cycle (`Heat: ARI / DCR% / ±Force / Critical`) in `Build` plus `ARI Heat` 2D floor plan overlays in `Parametric`.
- **Precision CAD OSNAP, Marquee Selection & BIM Promotion (`src/views/universal_canvas.rs`, `src/app.rs`)**:
  - Added Object Snap (`OSNAP` `F4` toggle + reticle indicators for `END`, `MID`, `PERP`, and `INT` across sketch entities and BIM walls/beams/columns/grids), Window (left-to-right enclosed) & Crossing (right-to-left intersecting) `BoxSel` (`V`) multi-entity selection across Move/Copy/Offset/Mirror/Rotate/Delete, `GRID` and `ARRAY` generators, and `PROMOTE` (`To BIM`) converting 2D sketch lines and rectangles into native 3D BIM walls, beams, columns, and slabs.
- **Reactive 4D/5D Scheduling & Closed-Loop EigenAI Auto-Repair + Installable Web PWA (`src/views/planning.rs`, `src/views/ai_assistant.rs`, `src/app.rs`, `manifest.webmanifest`, `sw.js`, `index.html`)**:
  - Added reactive `PlanningView::sync_from_bim` & `compute_takeoff_with_bim` updating 4D stages, CSI WBS cost tables, concrete volumes, and rebar quantities whenever the active BIM model changes.
  - Implemented deterministic transactional `BimCommandBus::repair_critical_members` with Undo/Redo support (`repair critical members` prompt & 1-click Copilot `"Auto-Repair ARI"` button) verifying before/after Min ARI & Max DCR deltas via `AriEngine`.
  - Added PWA web app manifest (`manifest.webmanifest`) and WASM-safe offline shell service worker (`sw.js`) wired via Trunk copy links in `index.html`.

---

## [v0.4.1] - 2026-11-14 — Phase 41: Canvas Width Parity, Precision CAD Tools & Full 74/74 Roadmap Unlock

### Added & Changed
- **Below-Canvas Width Parity & Zero Compiler Warnings (`src/app.rs`, `src/ui_kit.rs`, all 12 pillar views, `src/core/gis/map_widget.rs`)**:
  - Unified central workspace column width (`ui.set_width` / `ui.set_max_width`), removed redundant outer horizontal margins across all 12 below-canvas views, aligned docked inspectors and subtab bars directly with the drawing canvas width across Mobile, Tablet, and Desktop breakpoints, and added unit test coverage (`test_below_canvas_module_matches_canvas_width_parity`, `test_world_tile_cache_decode_and_ready_state`) leaving zero warnings across targets.
- **Outside-Viewport CAD Precision Controls & Global Quick-Jump (`src/views/universal_canvas.rs`, `src/views/parametric/`, `src/views/build/viewport_3d.rs`, `src/app.rs`)**:
  - Kept drawing viewports completely uncluttered while expanding bottom toolbars with configurable numeric `Step (mm)`, `Copy/Duplicate`, `Rotate 90°`, `@dx,dy` relative and `@dist<deg` polar CLI expressions, and a `? Shortcuts` / `Ctrl/Cmd+K` / `F1` global CAD shortcut reference and module quick-jump modal.
- **Complete Phase 35 Engineering Capability Suite Unlocked (74/74 Active, 0 Locked across `src/features.rs`)**:
  - `AI-05` (`src/core/parametric.rs`, `src/views/ai_firm.rs`): NSGA-II multi-objective structural Pareto frontier solver (weight, cost, embodied CO2e, ARI) with interactive scatter frontier and one-click `"Apply Selected -> BIM"`.
  - `SIM-08` (`src/views/analyze/extended_mechanics.rs`, `src/views/analyze/mod.rs`): AISC Design Guide 11 floor footfall vibration and EN 1993-1-9 / AISC 360 bilinear S-N Miner cumulative fatigue solver with interactive S-N plot.
  - `3D-06` (`src/views/build/bottom_deck.rs`, `src/views/build/mod.rs`): Point cloud as-built deviation auditor with ACI 117 column plumbness, ASTM E1155 FF/FL calculation, XYZ cloud ingestion, and deviation CSV export.
  - `5D-04` (`src/views/planning.rs`): Normalized bid-leveling tender matrix with front-loading outlier detection, composite deck VE swap, ARI guardrail check, CSV and award memo export.
  - `6D-04` (`src/views/sustainability.rs`): ISO 20887 / EN 15978 Module D circular material passport and MCI calculator tied to live BIM quantities and steel production routes with JSON passport export.
  - `7D-04` (`src/views/facility.rs`): Interactive UAV photogrammetry crack & spalling inspector against ACI 224R limits, CSV ingestion, clickable orthomosaic defect pins, and CMMS work order dispatch.
  - `8D-04` (`src/views/safety.rs`): Digital Permit-to-Work (PTW) workflow with automated crane wind-speed lockdown interlock (`>= 55 km/h`), confined-space gas test gates, and NFPA 101 evacuation drill logger.
  - `9D-04` (`src/views/lean.rs`): BIM-pinned RFI & submittal SLA countdown tracker coupled directly to Lean Last Planner System constraint clearing and CSV export.
  - `10D-05` (`src/views/industrialized/mod.rs`, `src/views/industrialized/automation_slots.rs`): Parametric 3D concrete printing (3DCP) perimeter slicer with thermal cold-joint open-time window validation and `.gcode` toolpath export.
  - `PRED-03` & `PRED-04` (`src/views/prediction.rs`): Fick's 2nd Law `erfc()` chloride ingress & carbonation depassivation service-life curve solver + ATC-20 post-earthquake Green/Yellow/Red wing placard triage coupled to live PGA and 7D SHM strain.
  - `PUB-05` (`src/views/results.rs`): Pure-Rust FIPS 180-4 SHA-256 As-Built handover completeness auditor and tamper-evident custody manifest JSON packager.

## [v0.4.0] - 2026-11-14 — Phase 40: Clean Viewports, Aligned Coordinate Bar, Full CAD Shortcuts & Complete Phase 34 Capability Suite

### Added & Changed
- **Clean Uncluttered Viewports, Aligned Coordinate Bar & Docked Inspector Architecture (`src/views/universal_canvas.rs`, `src/views/parametric/`, `src/views/build/viewport_3d.rs`)**:
  - Removed extra HUD text and floating inspector overlays from inside all three drawing canvases (**Universal Earth Canvas**, **Parametric 2D Drafting**, and **Geometry 3D Earth BIM**), keeping only the geometry/map and the top-left Freeze pill inside each viewport.
  - Standardized the vertical canvas hierarchy across all canvases: **Viewport -> Coordinate & Telemetry Bar -> Notifications -> Rich Bottom Toolbar -> Docked Properties/Inspector Panel**.
- **Full CAD Keyboard Shortcuts & Rich Bottom Modify Toolbars (`src/core/bim.rs`, `src/views/universal_canvas.rs`, `src/views/parametric/`, `src/views/build/viewport_3d.rs`)**:
  - Added guarded CAD shortcut dispatch (`!ctx.egui_wants_keyboard_input()`): `Space` (Freeze toggle), `Esc`, `Del`/`Backspace`, `Ctrl/Cmd+Z` (Undo), `Ctrl/Cmd+Y` or `Ctrl/Cmd+Shift+Z` (Redo), `F8` (Ortho), `F3` (Snap), `Z` (Fit Model), plus drafting/modify hotkeys (`W`/`B`/`C`/`F`/`L`/`R`/`D`/`M`/`O`/`X`).
  - Enriched bottom toolbars with **Redo**, **Ortho**, **Move +1m**, **Offset Wall**, **Mirror**, **Delete**, and **Auto Rooms**, and extended `BimCommandBus` + `BimCommand::MirrorElements` across walls, structural runs, and columns.
- **Completed & Unlocked All 10 Remaining Phase 34 Engineering Modules (`src/features.rs`: 62 Active / 12 Locked)**:
  - **PERT 3-Point & Monte Carlo Schedule Risk (`4D-03`: `src/views/planning.rs`)**: Latin Hypercube Sampling (LHS) 1,000+ trial simulation outputting P50/P80/P95 completion dates, histogram/S-curve canvas, sensitivity drivers, and CSV export.
  - **Daily Site Crew Histogram & Resource Leveling (`4D-04`: `src/views/planning.rs`)**: Float-constrained crew peak smoothing for rebar, formwork, and concrete trades with live daily peak stacked bars and CSV export.
  - **Earned Value Management & Progress Claim S-Curve (`5D-03`: `src/views/planning.rs`)**: Live `PV`/`EV`/`AC`, `CPI`/`SPI`, `EAC`/`VAC`, retention/advance-payment net claim certificates, and CSV export.
  - **SNI 6389 Solar OTTV & Facade Daylight (`6D-03`: `src/views/sustainability.rs`)**: N/E/S/W facade wall & glazing OTTV (`W/m²`), solar flux compass, `sDA %`, cooling load savings, and CSV audit export from live `BimProject` walls/openings.
  - **Live WebSocket/MQTT IoT Sensor Stream Ingestion (`7D-02`: `src/core/web_bridge.rs`, `src/views/facility.rs`)**: Cross-platform `WebSocket` SHM stream client + JSON/CSV telemetry packet parser updating strain/frequency sensors, sparklines, and CSV archives.
  - **MEP Riser Valve Isolation Tree & Space Utilization (`7D-03`: `src/views/facility.rs`, `src/app.rs`)**: Interactive shutoff valve blast-radius analysis and Gross-to-Net space efficiency driven by live `BimProject` slabs and rooms.
  - **ACI 347 Slab Formwork Shoring & Reshoring (`8D-03`: `src/views/safety.rs`)**: ACI 209 concrete maturity vs `70% f'c` strip threshold, multi-level shore load transfer, Ring-Lock prop capacity, Euler buckling FS, and CSV export.
  - **Zone Takt-Time Cadence & Ready-Mix Dispatch (`9D-03`: `src/views/lean.rs`)**: BIM concrete volume pour batching, mixer truck headway intervals, and 90-min ASTM C94 slump cold-joint monitoring.
  - **Precast Trailer Routing Envelope & Grouted Splice Tolerance (`10D-04`: `src/views/industrialized/`)**: GVW axle limits, highway portal clearances, and PCI MNL-135 laser-tracker splice delta verification across `BimProject` runs/columns.
  - **Live FEA & SHM Stress Anomaly Forecasting (`PRED-02`: `src/views/prediction.rs`, `src/app.rs`)**: Fuses active FEM axial forces, BIM element density, and 7D SHM strain/frequency trends into live $\beta$, stiffness ratio, RUL, and vulnerability rankings.
- **Version Bump**: Incremented crate version sequentially from `0.3.9` to `0.4.0` in `Cargo.toml`, `README.md`, `src/views/settings.rs`, and `docs/CHANGELOG.md`.

---

## [v0.3.9] - 2026-11-14 — Phase 39: Viewport-First Canvas Layout, Top-Left Floating Freeze Toggle, Auto-Fit Camera & 8 Phase 34 Engineering Modules

### Added & Changed
- **Viewport-First Canvas Layout & Top-Left Floating Freeze Toggle (`src/views/universal_canvas.rs`, `src/views/parametric/`, `src/views/build/viewport_3d.rs`)**:
  - Inverted the canvas stack order across all three interactive drawing viewports (**Universal Earth Canvas**, **Parametric 2D Drafting**, and **Geometry 3D Earth BIM**) so the main drawing viewport renders **first at the top**, with toolbars, CAD ribbons, telemetry strips, and inspector drawers cleanly docked **below**.
  - Removed the Freeze button from all canvas toolbars and introduced an interactive top-left floating pill (**`Frozen • Unfreeze`** / **`Live • Freeze`**) inside each viewport using shared `UniversalCanvasState::{floating_freeze_pill_rect, interact_floating_freeze_pill, paint_floating_freeze_pill}` helpers with `sidebar_toggle_inset_px` clearance and zero click-through into pan, zoom, orbit, or drawing gestures.
- **Auto-Fit Camera, `Fit Model` Controls & Direct Sheet Vector Exports (`src/core/bim.rs`, `src/views/universal_canvas.rs`, `src/views/parametric/ribbon.rs`, `src/app.rs`)**:
  - Added `BimProject::plan_extents_mm`, `UniversalCanvasState::fit_world_to_bim_extents`, `ParametricView::fit_view_to_project`, and `BuildView::fit_view_to_project`, automatically fitting the active camera when opening Vault projects, converting IFC models to editable `BimProject`, or instantiating structural templates.
  - Added direct **PDF**, **DXF**, **SVG**, and **All Pack** vector export buttons inside the Parametric Sheet A101 ribbon bar (`SheetExportFormat`) and added shared `crate::core::web_bridge::save_text_file` for seamless browser downloads on WebAssembly and Vault `Exports/` output natively.
- **Activated 8 Additional Phase 34 Engineering Modules (`src/features.rs`: 52 Active / 22 Locked)**:
  - **Automated Multi-Code Compliance Auditor (`AI-04`: `src/views/ai_firm.rs`)**: Evaluates live `BimProject` and FEM `StructuralMember[]` compliance against SNI 1726/2847/1729 and ACI/AISC clauses (`drift`, `axial utilization`, `ARI redundancy`, `confinement hoops`, `column-footing continuity`) with Markdown report export.
  - **Retaining Wall & Bishop Simplified Slope Stability (`SIM-07`: `src/views/analyze/extended_mechanics.rs`, `src/views/analyze/mod.rs`)**: Computes Rankine `Ka`, Mononobe-Okabe dynamic `Kae`, overturning/sliding factors of safety with shear-key passive resistance, toe bearing pressure, and iterative Bishop Simplified static/seismic circular slip stability.
  - **Geotech Borehole Vs30 & Hydrology IDF/Rational Runoff (`1D-05`, `1D-06`: `src/views/research.rs`)**: Interactive borehole stratigraphy (`BH-01`, `BH-02`, `CPT-04`) with editable SPT `N60` layers, `Vs30` seismic site classification, Seed-Idriss liquefaction screening, CSV export, plus Mononobe IDF curves, Rational peak runoff (`Q = 0.278 C i A`), and minimum flood-safe finished floor elevation (`FFE`).
  - **Automated N/E/S/W Orthographic Elevations & Vertical MEP Riser Schedule (`2D-06`: `src/views/parametric/detailing_2d.rs`)**: Projects North/East/South/West orthographic facades and datum levels from live `BimProject` elements with SVG export and storey-scaled HVAC/CHW/Fire Standpipe riser schedules.
  - **3D Tower Crane Perimeter & Clearance Radar (`8D-02`: `src/views/safety.rs`, `src/app.rs`)**: Evaluates tower crane jib sweep, mast height vs live building roof elevation, and horizontal buffer clearance on an interactive plan radar.
  - **PBG/SIMBG & IBC HTML Calculation Book Composer (`PUB-04`: `src/views/results.rs`)**: Generates jurisdiction-aware HTML calculation books directly from live `BimProject` quantities, concrete/rebar totals, and FEM member utilization envelopes.
  - **ISO 19650 CDE Stateful Container Workflow (`LIB-04`: `src/views/my_project.rs`)**: Interactive `WIP -> Shared -> Published -> Archive` container promotion, filtering, package addition, and `.json` transmittal manifest export.
- **Version Bump**: Incremented crate version sequentially from `0.3.8` to `0.3.9` in `Cargo.toml`, `README.md`, `src/views/settings.rs`, and `docs/CHANGELOG.md`.

---

## [v0.3.8] - 2026-11-14 — Phase 38: Rounded Drawing Canvas Chrome, Parametric Width Overflow Fix, Phase 33 Unlocks, Vector DED Downloads & IFC-to-BimProject

### Added & Changed
- **Rounded Canvas Chrome & Responsive Parametric Overflow Fix (`src/ui_kit.rs`, `src/icons.rs`, `src/views/universal_canvas.rs`, `src/views/parametric/`, `src/views/build/`)**:
  - Updated `CornerRadius::same(12)` outer canvas frames, `CornerRadius::same(8)` inner top toolbars and bottom footers, and added viewport border spandrel painting (`UniversalCanvasState::paint_rounded_viewport_border`) so drawing canvases have rounded corners matching their sub-tab controls.
  - Resolved `egui 0.36.2` `horizontal_wrapped` pre-wrap overflow (`available_size_before_wrap().x`) via `ui_kit::wrap_before` / `clamped_row_width` and bounded Frame inner widths across Desktop (`1000px`), Tablet (`700px`), and Mobile (`390px`) with zero horizontal clipping.
- **Activated All 5 Remaining Phase 33 Modules (`src/features.rs`)**:
  - **Multi-Typology Project Templates (`LIB-05`: `src/views/my_project.rs`, `src/app.rs`)**: Added on-demand structural templates (`Steel Bridge Viaduct`, `Dual-System RC Tower`, `Post-Tensioned Box Girder Flyover`, `Precast Industrial Logistics Hub`) generating live `BimProject`, analytical FEM members, and Earth sync strictly on user selection (startup workspace remains blank).
  - **Automated RC Rebar BBS Drafter (`2D-05`: `src/views/parametric/detailing_2d.rs`, `src/views/parametric/mod.rs`)**: Connected live `BimProject` concrete column/beam/footing selection, `"Auto-Arm All RC Elements"` rebar synthesis, scaled section/elevation rendering, confinement zones (`Lo`), and live ISO 3766 Bar Bending Schedule cut tables.
  - **Federated 3D Discipline Isolation, 3-Axis Section Box & 4D Erection Highlight (`3D-05`: `src/views/build/mod.rs`, `src/views/build/sidebar.rs`, `src/views/build/viewport_3d.rs`, `src/app.rs`)**: Implemented live `ARC`/`STR`/`MEP`/`GEO` visibility filtering, full 3-axis `(X, Y, Elev Z)` Section Box triangle & wireframe clipping, footing 3D mesh rendering, and live 4D Erection Stage viewport coloring synchronized with `Time & Scheduling`.
  - **Bridge Moving Load & Influence Line Analyzer (`SIM-06`: `src/views/analyze/extended_mechanics.rs`, `src/views/analyze/mod.rs`)**: Implemented closed-form 1-span simple and 2-span continuous influence-line and moving-truck solver (`AASHTO HL-93` and `SNI 1725:2016 BGT/BTR`), dynamic impact allowance (`IM`), interactive axle stepping, and live `+Mmax` / `-Mpier` / `Vmax` plotting.
  - **Live BIM Rebar BBS to 1D Cutting Stock Sync (`9D-02`: `src/core/cso.rs`, `src/views/lean.rs`, `src/app.rs`)**: Added `CuttingStockOptimizer::extract_items_from_bim_rebar` and live source toggle in `Lean Construction` to optimize active `BimProject` rebar bar marks (`D10–D32`) into 12 m commercial stock cutting patterns.
- **Real Vector DED Downloads & IFC-to-Editable `BimProject` Converter (`src/core/bim.rs`, `src/views/results.rs`, `src/core/ifc.rs`, `src/views/industrialized/`)**:
  - Added `BimProject::export_sheet_dxf` (ASCII DXF `AC1015` with organized CAD layers `S-GRID`, `S-WALL`, `S-COLS`, `S-BEAMS`, `S-SLAB`, `S-ANNO-DIMS`) and wired PDF (ISO A1), DXF, and SVG exports in `Report -> Drawing Sheets` to trigger browser downloads on WebAssembly or write to the Vault `Exports/` directory natively.
  - Implemented `IfcModel::to_bim_project` and `"Convert IFC -> Editable BimProject"` in OpenBIM IFC Studio to convert parsed IFC2x3/IFC4 elements into editable native BIM objects across Geometry, Parametric, and Analysis.
- **Version Bump**: Incremented crate version sequentially from `0.3.7` to `0.3.8` in `Cargo.toml`, `README.md`, `src/views/settings.rs`, and `docs/CHANGELOG.md`.

---

## [v0.3.7] - 2026-11-14 — Phase 37: Full 1-File Workspace Save/Load, 3D Earth BIM Authoring, Reactive BIM-to-FEM & Clash Sync, Browser File Drop & Text-to-BIM

### Added & Changed
- **Full 1-File Workspace Archive & Auto-Save Sync (`LIB-03`: `index.html`, `src/core/web_bridge.rs`, `src/core/vault.rs`, `src/views/my_project.rs`, `src/app.rs`)**:
  - Upgraded Personal Vault save/load in `My Library` to store and restore complete `UnifiedWorkspaceArchive` `.eigen` files (all 15-module `UniversalCanvasState` drawings, `BimProject`, `StructuralMember[]`, `ParametricVariable[]`, Earth map origin/camera/zoom, and `WorkspaceCanvasSettings`) via File System Access API, IndexedDB, and native files.
  - Added browser IndexedDB + localStorage + native disk auto-save hydration and throttled background snapshot persistence (`autosave_workspace_json`, `load_autosaved_workspace_json`).
- **Interactive 3D Earth Ground BIM Authoring, Location Search & WGS84 Measurement (`1D-04`, `2D-04`: `src/core/gis/map_widget.rs`, `src/views/universal_canvas.rs`, `src/views/parametric/canvas_2d.rs`, `src/views/build/mod.rs`, `src/views/build/viewport_3d.rs`, `src/views/research.rs`)**:
  - Added `Ground3DAuthorTool` (`Orbit`, `+Col`, `+Wall`, `+Beam`, `+Foot`) inside `Geometry` with active datum plane raycasting, magnetic 450mm structural node / 500mm grid snapping, cyan targeting reticle, and orange 2-click rubber-band preview.
  - Added offline global city / `"lat, lon"` location search and geodesic Distance (`m`/`km`) & Area (`m^2`/`ha`) measurement tools across Universal Canvas, Parametric 2D, and Geometry 3D Earth viewports.
  - Synchronized Earth camera coordinates, zoom levels, and basemap tile sources bidirectionally between `Research` and all ground drawing canvases, plus `.csv`/`.xyz` survey point cloud TIN ingestion.
- **Reactive BIM-to-FEM/ARI Sync & Real `Aabb3D` Spatial Clash Engine (`SIM-05`, `3D-04`: `src/core/csg.rs`, `src/views/build/clash_bcf.rs`, `src/views/analyze/header.rs`, `src/views/analyze/mod.rs`)**:
  - Wired automatic bidirectional 2D `<->` 3D `BimProject` synchronization and live `BimProject -> StructuralMember[]` + `AriEngine::evaluate_redundancy` updates alongside the `Compile & Solve Live BIM -> FEM` trigger in `Analysis`.
  - Replaced clash placeholder actions with real 3D bounding-box interference computation (`Aabb3D::overlap_with_tolerance`) across active walls, columns, beams, MEP runs, and footings, mapped accurately to 3D wireframe markers.
- **Browser Local File Picker & Global Drag-and-Drop Importer (`10D-03`: `index.html`, `src/core/web_bridge.rs`, `src/views/industrialized/openbim_studio.rs`, `src/app.rs`)**:
  - Added HTML5 file input & global `dragover`/`drop` listeners plus native OS file dialogs for importing `.ifc` OpenBIM models into OpenBIM Studio, `.eigen`/`.json` archives into the active workspace, and `.csv`/`.xyz` survey clouds into Research TIN.
- **Text-to-BIM Command Synthesizer & Live Multi-Pillar QTO/LCA/DED Sync (`AI-03`, `4D-02`, `5D-02`, `6D-02`, `PUB-03`: `src/core/bim.rs`, `src/views/ai_assistant.rs`, `src/views/ai_firm.rs`, `src/views/planning.rs`, `src/views/sustainability.rs`, `src/views/results.rs`)**:
  - Implemented deterministic `BimCommandBus::execute_natural_language` (`portal 3x2 @6m 2floors`, `box 8x6`, `grid 3x2 @5m`, `wall`, `col`, `beam`, `footing`, `level`, `rebar`, `clear`) wired into `BIM Cmd:`, Dynamic Island AI Copilot, and AI Firm.
  - Connected `Time & Scheduling`, `Cost & Budgeting`, `Sustainability & Energy`, and `Report` drawing sheets directly to live active `BimProject` quantities, rebar BBS, A1-A5 CO2e footprints, and framing plan / schedule projections with zero synthetic demo fallbacks.
- **Version Bump**: Incremented crate version sequentially from `0.3.6` to `0.3.7` in `Cargo.toml`, `README.md`, `src/views/settings.rs`, and `docs/CHANGELOG.md`.

---

## [v0.3.6] - 2026-11-14 — Phase 36: Personal Vault Onboarding, Web FS/IndexedDB Bridge, Top-Toolbar Inspectors & Geometry 3D Earth Map

### Added & Changed
- **Startup Personal Vault Onboarding Pop-Up (`src/app.rs`, `src/core/vault.rs`, `src/core/web_bridge.rs`, `index.html`)**:
  - Displayed a modal prompt on launch whenever no personal Vault is connected (`!vault_config.has_connected_vault() && !vault_config.guest_explore_mode`) with three clear choices: **Connect Existing Vault**, **Create New Vault**, and **Explore Workspace First (Guest Mode)**.
  - Added browser persistence in `index.html` (`window.EigenGraphVaultBridge`) and `src/core/web_bridge.rs` (`wasm_bindgen`) combining the HTML5 **File System Access API** (`showDirectoryPicker`, `readwrite` handles persisted in IndexedDB) with an automatic **IndexedDB** virtual Vault fallback for Safari/Firefox/restricted contexts, plus live project index scanning (`Projects/`, `.eigen`, `.json`) and synchronous `localStorage` snapshot caching.
  - Added native desktop folder-picker support (`pick_folder_native` via macOS/Linux/Windows OS dialogs) and clean Vault lifecycle methods (`connect_existing_vault`, `create_new_vault`, `disconnect_vault`, `enter_guest_explore_mode`, `list_personal_vault_projects`, `load_personal_vault_project_model`).
- **Settings-Consolidated Vault Management & Focused `My Library` (`src/views/settings.rs`, `src/views/my_project.rs`)**:
  - Consolidated all Vault path configuration, Browse Folder, Connect Existing, Create New Vault, Browser Local Folder / IndexedDB connection controls, and Disconnect actions inside **Settings → Workspace & Units** (`render_vault_settings_card`), widening the workspace canvas height slider to `0.45..=1.15` (`0.82` default).
  - Refocused `My Library` to display Vault connection status (with one-click link to Settings) and index/open/save `.eigen` / `.eigen.json` projects stored inside the connected personal Vault.
- **Sidebar Cleanup (`src/app.rs`)**:
  - Removed numeric feature count badges (`{active}/{total}`) from sidebar navigation module rows for a cleaner engineering workspace.
- **Parametric & Geometry Top-Toolbar Dockable Inspectors & Taller Canvas (`src/views/parametric/`, `src/views/build/`, `src/views/universal_canvas.rs`)**:
  - Removed floating HUD overlays from inside the Parametric 2D and Geometry 3D canvases and organized **Levels** (`+ Lvl`), **Properties**, **Project Browser**, **CAD / BIM Command Line**, **Scale**, **Detail (LOD)**, visual toggles, and **Data Deck** neatly inside multi-row collapsible Top Toolbars inside each canvas container.
  - Raised `UniversalCanvasState` default `canvas_height_ratio` to `0.82` (`380px/540px .. 960px` clamp) for generous drawing space under richer top toolbars.
- **Geometry 3D Earth World Map Fix (`src/views/build/viewport_3d.rs`, `src/core/gis/map_widget.rs`)**:
  - Fixed 3D camera depth sign (`depth = -(dy * sin_p + z1 * cos_p)`) and added near-plane frustum clipping (`near_clip_cam_poly`, `near_clip_segment`, `near_clip_uv_poly`) so horizon sky, ocean fills, ear-clipped vector `WORLD_LANDMASSES` continents & coastlines across `[-360°, 0°, +360°]`, 3D lat/lon graticules, and `4x4`-subdivided live Web Mercator raster tiles (`TileGeoQuad`) render directly on the `y = 0.0` ground plane in both `Top` plan and 3D oblique/perspective views with coupled globe pan and scroll-wheel zoom.
- **Version Bump**: Incremented crate version sequentially from `0.3.5` to `0.3.6` in `Cargo.toml`, `README.md`, `src/views/settings.rs`, and `docs/CHANGELOG.md`.

---

## [v0.3.5] - 2026-11-14 — Phase 35: Default-Frozen World Map Ground Canvas & Zero-Demo Blank Workspace

### Added & Changed
- **Default-Frozen Canvas Across All Viewports (`src/ui_kit.rs`, `src/views/settings.rs`, `src/views/universal_canvas.rs`, `src/views/parametric/`, `src/views/build/`)**:
  - Enabled canvas freeze by default (`is_frozen: true`, `freeze_by_default: true`, `is_canvas_frozen` defaulting to `true`) across Universal Canvas, Parametric 2D, Geometry 3D, and Research GIS viewports so vertical page scrolling glides smoothly until the user explicitly clicks **Unfreeze**.
  - Enforced freeze guards on zoom, pan, 3D orbit, node dragging, sketch drawing, and BIM element placement (`render_with_freeze`, `canvas_2d.rs`, `viewport_3d.rs`, `universal_canvas.rs`).
- **World Map Ground Canvas (`src/core/gis/map_widget.rs`, `src/views/universal_canvas.rs`, `src/views/parametric/`, `src/views/build/`)**:
  - Upgraded `SlippyMapState` to launch at a global World Map overview (`center: (15.0, 15.0)`, `zoom: 1.85`) featuring an ear-clipped offline vector world basemap (`triangulate_polygon_2d` with `-360°/0°/+360°` wrapping), live async OSM / Esri Satellite / OpenTopoMap / CartoDB tile streaming (`WorldTileCache` on both native and `wasm32`), metric ground surveying grids (`zoom >= 11.5`), and bidirectional `world_mm <-> lat_lon <-> screen` geodetic transforms.
  - Integrated shared Earth basemap switching (`OSM`, `Satellite`, `Topo`, `Dark`, `Offline Vector`), `World`, `Ground 1:200`, and `Set Origin` toolbar controls (`render_world_map_toolbar_controls`) across Universal Canvas, Parametric 2D floor plan/drafting, and Geometry 3D viewport (with a 3D Earth Ground Terrain Plane at `y = 0.0` and cardinal North/East markers).
- **Zero-Demo Blank Workspace (`src/core/vault.rs`, `src/core/bim.rs`, `src/models.rs`, `src/views/`)**:
  - Cleared all starter demo structures, hardcoded site pins/presets, sample IFC buttons, demo node graphs, and seeded Vault datasets (`BimProject::empty()`, `VisualNodeGraph::empty()`, `InternalVault` blank defaults) so every module opens on a clean empty state ready for user authoring, with isolated temporary directories for Vault unit tests.
  - Added defensive empty-state UI panels and bounds checks in `my_project.rs`, `ai_assistant.rs`, `research.rs`, `planning.rs`, `lean.rs`, `industrialized/`, and `results.rs`.
- **Version Bump**: Incremented crate version sequentially from `0.3.4` to `0.3.5` in `Cargo.toml`, `README.md`, `src/views/settings.rs`, and `docs/CHANGELOG.md`.

---

## [v0.3.4] - 2026-11-14 — Phase 34: Universal Canvas Parity & Floating In-Canvas HUD Panels for Parametric and Geometry

### Added & Changed
- **Shared Universal Canvas UI & Ink Sketch Primitives (`src/views/universal_canvas.rs`)**:
  - Extracted and exposed shared viewport helpers on `UniversalCanvasState`: `canvas_bg`, `preferred_canvas_height`, `floating_panel_frame`, `render_toast_bar`, `render_freeze_button`, `paint_frozen_badge`, `render_sketch_tools_bar`, `render_color_swatches`, `handle_world_sketch_interaction`, `paint_live_preview_world`, `paint_entities_world`, and `render_canvas_sync_controls`.
  - Refactored Universal Canvas toolbar, viewport interactions, and floating inspector to call these shared helpers with zero duplicated UI/drawing logic.
- **Parametric 2D Studio Aligned to Universal Canvas (`src/views/parametric/`)**:
  - Replaced external docked sidebars and fixed bottom CAD Command Line box with full-width Universal Canvas chrome, shared toast notifications, unified canvas height calculation, edge-to-edge drawing viewport, and a Universal-style bottom telemetry status strip.
  - Added translucent floating HUD panels inside the drawing canvas for **Project & Storey Levels**, **Properties / Driving Parameters / Canvas Sync**, and **CAD Command Line (`CLI`)**, with `last_floating_rects` pointer/zoom/pan exclusion and responsive stacking below the footer on viewports `< 720px`.
  - Retained all Parametric domain capabilities (BIMCraft wall/beam/column/door/window/rebar tools, Object Snaps `SE..SG`, ORTHO, Live Section Cut, Sheet A101 composer, Dynamo Visual Node Graph, Rebar BBS, Elevations/MEP, Component Database, and `Save 1-File` / `Import` / `PDF/SVG/IFC4`). Added an interactive **Sketch** mode toggle inside the canvas for synced world-coordinate vector annotations.
- **Geometry 3D BIM Aligned to Universal Canvas (`src/views/build/`)**:
  - Replaced the fixed external sidebar split and always-open stacked toolbars with Universal-Canvas-style HUD chrome (Row 1 quick controls + collapsible 12-discipline `BIM Tools` ribbon + optional ground-plane `Sketch` strip), full-bleed 3D canvas (`preferred_canvas_height`), and a compact bottom viewport control/telemetry footer.
  - Floated **Project & Model Tree**, **Properties / Clash Matrix / Model Audit / BCF Issues / Geometry Wizards / Modify / Layers / Canvas Sync**, and the **Data Deck** (`QTO`, `4D`, `Clashes`, `BIM Console`, `LiDAR Point Cloud`) inside the 3D viewport (`last_floating_rects` orbit/pan/zoom/click guard, XYZ triad & HUD label clearance, and clean mobile stacking `< 720px`).
  - Added 3D ground-plane inverse projection (`screen_to_ground_mm`) and `y = 0.02m` synced vector ink overlay across all 17 structural archetypes, `CSG B-Rep`/`Solid`/`Wireframe`/`NFD`/`SFD`/`BMD`, ViewCube presets, Freeze Canvas guard, and `Save 1-File` / `Import`.
- **Version Bump**: Incremented crate version sequentially from `0.3.3` to `0.3.4` in `Cargo.toml`, `README.md`, and `docs/CHANGELOG.md`.

---

## [v0.3.3] - 2026-11-14 — Phase 33: Single-Canvas Parametric/Geometry Views & Vector Icon Overhaul

### Added & Changed
- **Single Unified Canvas in Parametric & Geometry (`src/views/parametric/`, `src/views/build/`)**:
  - Consolidated `ParametricDED` and `GeometryAssembly` to render a single synchronized workspace canvas each, eliminating duplicate canvas panes while retaining `Freeze Canvas` / `Frozen (Scroll Page)`, `Save 1-File` / `Import` (`.eigen.json`), and shared BIM synchronization.
  - Respects `sidebar_toggle_inset_px` clearance so floating sidebar controls never collide with module action ribbons.
- **Painted Vector Icon Overhaul (`src/icons.rs`, `src/ui_kit.rs`, `src/app.rs`, `src/views/`)**:
  - Replaced raw Unicode emojis, colored circles, pictographs, and bitmap glyph workarounds across sidebar items, subtab bars, tool ribbons, cards, badges, inspectors, and canvas overlays with geometric `egui::Painter` icons (`crate::icons::{self, AppIcon}`).
  - Expanded `prefix_map` and `strip_pictographs` in `src/icons.rs` to map all MEP/infrastructure/schedule/cost/sustainability ribbon tools cleanly while preserving engineering and mathematical typography (`Δ`, `σ`, `ε`, `μ`, `λ`, `θ`, `φ`, `·`, `±`, `°`, `≥`, `≤`, subscripts/superscripts).
- **Version Bump**: Incremented crate version from `0.3.2` to `0.3.3` in `Cargo.toml` and `README.md`.

---

## [v0.3.2] - 2026-11-14 — Phase 32: Canvas-First Unified Workspace & Settings Consolidation

### Added & Changed
- **Top Toolbar Removed (`src/app.rs`)**:
  - Removed the `CentralPanel` top header banner, active-module title bar, status/roadmap badges, and `WORKFLOW:` shortcut ribbon so every module opens directly onto the workspace.
  - Added a floating top-left `☰` button when the sidebar is collapsed or closed so users can reopen the navigation drawer effortlessly.
- **Consolidated Workspace Settings & Future Roadmap (`src/views/settings.rs`, `src/theme.rs`)**:
  - Merged Workspace Settings and Future Roadmap (`SettingsSubTab::WorkspaceSettings`, `SettingsSubTab::FutureRoadmap`, `SettingsSubTab::About`) inside the single `⚙️ Settings` dialog (`Cmd+,` or sidebar footer), keeping existing Phase 32 locked feature slots frozen until UI stabilization is complete.
  - Added `ThemeMode::ProDark` / `ThemeMode::EngineeringLight` theme switching, Floating AI Copilot visibility toggle (`src/views/ai_assistant.rs`), unified canvas defaults (height ratio, Freeze by Default, Grid/Snap/Spacing, BIM underlay, Domain telemetry HUD, Floating Inspector, and Sync All 15 Modules), alongside Engineering Units, Design Standards, Solver Safeguards, and single-file sync actions.
- **One Synchronized Canvas-First Drawing Workspace Across All 15 Modules (`src/views/universal_canvas.rs`, `src/ui_kit.rs`, `src/app.rs`)**:
  - Implemented `UniversalCanvasState` rendered at the top of every `NavigationPillar` module inside a single vertical `ScrollArea`, with an interactive 8-tool CAD/sketch toolbar, synchronized multi-layer BIM underlay, domain telemetry overlays, floating collapsible inspector, and `"⬇ <Module> Workbench"` jump button.
  - Added the **`❄️ Frozen (Scroll Page)` / `🔓 Freeze Canvas`** guard (`ui_kit::set_canvas_frozen` / `is_canvas_frozen`) shared across the unified canvas and existing domain viewports (`viewport_3d.rs`, `canvas_2d.rs`, `dynamo_studio.rs`, `map_widget.rs`) so vertical scrolling glides cleanly past the canvas without unintended zoom or pan.
  - Removed conflicting outer full-page vertical scroll containers across module workbenches (`my_project.rs`, `ai_firm.rs`, `research.rs`, `analyze/mod.rs`, `planning.rs`, `sustainability.rs`, `facility.rs`, `safety.rs`, `lean.rs`, `industrialized/mod.rs`, `prediction.rs`, `results.rs`, `build/mod.rs`, `parametric/mod.rs`).
- **Unified Single-File `.eigen.json` Sync (`UnifiedWorkspaceArchive`)**:
  - Sealed BIM entities, `StructuralMember`s, `ParametricVariable`s, all 15-module canvas drawings, and `WorkspaceCanvasSettings` into a single SHA-256 verified `.eigen.json` archive (with optional SVG export and explicit per-module split export when needed).

---

## [v0.3.1] - 2026-11-13 — Phase 31: Full-Suite 15-Pillar Workspace Layout & 74-Capability Unlock Architecture

### Added
- **Expanded Centralized Feature Registry (`src/features.rs`)**:
  - Expanded `FeatureId` and `FeatureRegistry` from 43 to **74 tracked engineering capabilities** (**28 Active + 46 Locked preview slots**) distributed across all **15 Navigation Pillars** and organized cleanly into target unlock milestones (**Phase 32**: 6 slots, **Phase 33**: 10 slots, **Phase 34**: 18 slots, **Phase 35**: 12 slots).
  - Added `FeatureRegistry::locked_by_phase_count()`, `distinct_target_phases()`, `export_unlock_roadmap_json()`, and updated unit tests verifying full 15-pillar coverage and JSON/Markdown roadmap serialization.
- **Frozen Full-Suite Locked Feature Preview Slots Across All 15 Domains (`src/views/`)**:
  - **1. My Library (`my_project.rs`)**: Added `CdeIso19650DocumentHub` (`LIB-04`) WIP/Shared/Published container studio & `MultiTypologyProjectTemplates` (`LIB-05`) quick project seed launcher.
  - **2. AI Agent (`ai_firm.rs`)**: Added `AutomatedCodeComplianceAuditor` (`AI-04`) clause-by-clause sweep panel & `ParetoMultiObjectiveOptimizer` (`AI-05`) 5D Capex vs. Carbon vs. ARI scatter envelope.
  - **3. Research & 1D GIS (`research.rs`)**: Added `GeotechBoreholeStratigraphy` (`1D-05`) SPT N60 / Vs30 boring log viewer & `HydrologyIdfFloodplain` (`1D-06`) 100-year IDF runoff & FFE datum dashboard.
  - **4. Parametric & 2D Studio (`parametric/detailing_2d.rs`)**: Added `AutomatedRcRebarBbsDrafter` (`2D-05`) ACI 318 seismic confinement elevation & shape-code BBS preview, plus `BuildingElevationsMepRiser` (`2D-06`).
  - **5. Geometry & 3D BIM (`build/sidebar.rs`, `build/bottom_deck.rs`)**: Added `FederatedLayersAxisSlicer` (`3D-05`) discipline layer & X/Y/Z section box controls and `PointCloudAsBuiltDeviation` (`3D-06`) E57/LAS deviation inspector.
  - **6. Analysis & Multi-Hazard Simulation (`analyze/extended_mechanics.rs`)**: Added `BridgeMovingLoadInfluence` (`SIM-06`), `RetainingWallSlopeStability` (`SIM-07`), and `FloorVibrationSteelFatigue` (`SIM-08`).
  - **7 & 8. Time 4D & Cost 5D (`planning.rs`, `app.rs`)**: Separated 4D Scheduling tabs (4 tabs) from 5D Budgeting tabs (6 tabs) with one-click cross-pillar switching, and added `MonteCarloScheduleRiskPert` (`4D-03`), `ResourceLevelingCrewHistogram` (`4D-04`), `EarnedValueEvmProgressClaim` (`5D-03`), and `ValueEngineeringTenderMatrix` (`5D-04`).
  - **9. Sustainability 6D (`sustainability.rs`)**: Added `SolarOttvThermalDaylight` (`6D-03`) N/E/S/W facade compass + SNI 6389 OTTV grid and `CircularMaterialPassportDfd` (`6D-04`).
  - **10. Facility Management 7D (`facility.rs`)**: Added `MepIsolationSpaceUtilization` (`7D-03`) riser isolation matrix and `DroneDefectCrackMapper` (`7D-04`) UAV crack overlay & ACI 224R ledger.
  - **11. Safety & Health 8D (`safety.rs`)**: Added `ScaffoldingFormworkReshoring` (`8D-03`) ACI 347 shoring load transfer and `PermitToWorkEvacuationDrill` (`8D-04`).
  - **12. Lean Construction 9D (`lean.rs`)**: Added `TaktTimeConcretePourDispatch` (`9D-03`) and `RfiSubmittalSlaTracker` (`9D-04`).
  - **13. Industrialized & 10D OpenBIM (`industrialized/automation_slots.rs`)**: Added `PrecastTrailerJointTolerance` (`10D-04`) and `Concrete3DPrintingGcodeToolpath` (`10D-05`) 3DCP contour preview.
  - **14. Prediction & AI Aging (`prediction.rs`)**: Added `ChlorideCorrosionDurability` (`PRED-03`) Fick's 2nd Law diffusion plotter and `PostEarthquakeAtc20Tagging` (`PRED-04`) wing placard triage matrix.
  - **15. Report & Publishing (`results.rs`)**: Added `RegulatoryCalcBookPbgComposer` (`PUB-04`) SIMBG/PBG/IBC cover & PE stamp preview and `AsBuiltHandoverDossierPackager` (`PUB-05`) SHA-256 package verifier.
- **Roadmap Dashboard & Navigation Telemetry (`src/views/settings.rs`, `src/app.rs`)**:
  - Added per-pillar capability counters (`Active/Total`) in the sidebar navigation list, active+locked counts in the workspace header pill, Phase 32–35 filter chips in Settings -> Feature Registry, Phase 32/33 batch queue triggers, and structured `EigenGraph_Unlock_Roadmap.json` export.

---

## [v0.3.0] - 2026-11-13 — Phase 30: Frozen Responsive 15-Pillar Master Workspace Architecture & Centralized Feature Unlock Registry

### Added
- **Centralized Feature Gate & Unlock Roadmap Registry (`src/features.rs`, `src/lib.rs`, `src/app.rs`, `src/views/settings.rs`)**:
  - Added `FeatureId` (44 capability identifiers), `FeatureStatus` (`Active` / `Locked { target_phase }`), and `FeatureRegistry` covering every active capability and upcoming Phase 31–33 slot across all 15 engineering navigation pillars.
  - Upgraded **Settings Modal (`src/views/settings.rs`)** into a 3-tab hub featuring a live **Feature Registry & Unlock Roadmap** dashboard (`All`, `Locked Only`, `Prioritized`, `Active Only`, pillar readiness cards with one-click domain jump, batch Phase 31 prioritization, per-feature priority queueing, and `EigenGraph_Unlock_Backlog.md` export).
  - Added a clickable header pill (`🔓 Active/Total • 📋 Roadmap`) in `src/app.rs` opening the Feature Registry directly from any workspace screen.
- **Shared Responsive UI Primitive Kit (`src/ui_kit.rs`)**:
  - Replaced rigid multi-column layouts across all 15 views with shared viewport-aware primitives (`responsive_grid_n`, `responsive_two_columns`, `responsive_two_panes`, `split_workspace`, `split_workspace_panes`, `subtab_bar`, `stat_card`, `feature_status_badge`, `locked_feature_slot`, `feature_slot_card`).
- **Inline Locked Feature Slots Across All 15 Engineering Domains**:
  - Wired standardized locked preview slots (`BrowserIndexedDbPersistence`, `LiveGeminiToolOrchestrator`, `LiveRasterMapTileFetcher`, `ParametricBidirectionalSync`, `LiveBvhGeometricClashSolver`, `LiveBimToFemAutoSync`, `BimDriven4DCriticalPathSync`, `LiveBimQtoBoqSync`, `BimMaterialLcaAutoSync`, `LiveIotTelemetryIngestion`, `SitePerimeter3DCraneCollision`, `LiveRebarBbsCuttingSync`, `WasmLocalIfcFileDropPicker`, `LiveShmAnomalyForecasting`, and `AutoProjectedBimDedSheets`) inline within their destination view layouts so future logic unlocks require zero layout restructuring.
- **Modular View Architecture Cleanup (`src/views/`)**:
  - Split oversized monolithic views into clean submodule directories: `src/views/analyze/` (`mod.rs`, `header.rs`, `core_fea.rs`, `seismic_dynamic.rs`, `member_design.rs`, `extreme_hazards.rs`), `src/views/build/` (`mod.rs`, `ribbon.rs`, `sidebar.rs`, `clash_bcf.rs`, `bottom_deck.rs`, `viewport_3d.rs`), `src/views/parametric/` (`mod.rs`, `ribbon.rs`, `inspector.rs`, `canvas_2d.rs`, `dynamo_studio.rs`), and `src/views/industrialized/` (`mod.rs`, `openbim_studio.rs`, `ifc_inspector.rs`, `dfma_robotics.rs`, `lifecycle_10d.rs`).

### Fixed
- **Viewport-Safe Grids, Scrollable Matrix Tables & Clamped Canvas Inputs Across All Views**:
  - Eliminated remaining `ui.columns(...)` calls across views in favor of `ui_kit` adaptive cards and panes, wrapped wide member/QTO/DED matrices in horizontal `ScrollArea` containers, prevented title-block/schematic overlaps on narrow viewports in `src/views/results.rs`, removed dead helper helpers, and clamped unrestricted `TextEdit` / `ComboBox` widths across mobile, tablet, and desktop breakpoints.

---

## [v0.2.9] - 2026-11-12 — Phase 29: Stateful 3D Clash & BCF 2.1 Coordination Hub, Autonomous AI Copilot Studio, Parametric Algorithmic Dynamo Preview & Lean/DfMA Supply Chain Trackers

### Added
- **Multi-Disciplinary Clash Detection & BCF 2.1 Coordination Hub (`src/views/build.rs`, `src/models.rs`)**:
  - Added stateful clash models (`ClashDetectionItem`, `ClashSeverity`, `ClashStatus`) and BCF 2.1 issue records (`BcfTopicRecord`, `BcfComment`, `BcfPriority`, `BcfTopicStatus`) with deterministic tolerance filtering (`is_triggered_at_tolerance`) and volumetric clash estimation (`clash_volume_m3`).
  - Upgraded the left Clash Manager tab, Bottom Deck Clash Manager, and 3D Viewport with tolerance-driven clash solvers, discipline/severity filters, clickable status workflows (`Active -> In Review -> Resolved`), `👁️ Focus 3D` / `💬 Log BCF` actions, camera-viewpoint-capturing BCF issue creation, comment threads, viewpoint restoration (`📷 Restore Viewpoint`), and `BCF 2.1 XML` export via `DiskExporter`.
  - Projected 3D wireframe clash bounding boxes, center halo markers, and selected highlight rings directly into the 3D orbit canvas with a viewport `⚔️ Clashes` overlay toggle.
- **Autonomous AI Civil Engineering Copilot Studio (`src/views/ai_firm.rs`, `src/models.rs`)**:
  - Added `AiFirmSubTab::CopilotStudio` with interactive engineering parameter sliders, deterministic structural calculation solvers, full variable substitution breakdowns, and one-click `.md` Calculation Memo downloads:
    - **ACI 318-19 Chapter 18 / Eurocode 2 Shear Wall Designer** (`solve_aci318_shear_wall`): Aspect coefficient $\alpha_c$, web shear ratio $\rho_t$, $\phi V_n$, bar curtain selection, and special boundary element compressive stress check ($0.2 f'_c$).
    - **ASCE 7-22 Chapter 27 MWFRS Wind Load Solver** (`solve_asce7_wind`): Velocity pressure coefficient $K_z$, velocity pressure $q_z$, windward/leeward net facade design pressure $p_{net}$, and curtain-wall DCR check.
    - **ISO 14040 / EN 15978 A1–A3 Embodied Carbon Minimizer** (`solve_iso14040_carbon`): SCM slag/fly-ash concrete blend, EAF recycled steel fraction, and mass-timber hybrid deck optimization.
  - Added `"📢 Push Summary to Firm Board"` integration and responsive wrapping/stacking across all `AI Firm` sub-tabs.
- **Parametric Dynamo / Grasshopper Algorithmic Studio (`src/views/parametric.rs`, `src/models.rs`)**:
  - Added `ParametricGeneratorPreset` (`DiagridTower`, `GeodesicDome`, `VoronoiCanopy`) paired with 4 live geometric parameter sliders and dynamic `VisualNodeGraph::from_preset(...)` rebuilding.
  - Added an orbitable **Real-Time 3D Wireframe Mesh Preview** alongside the interactive draggable Dynamo node canvas, plus a real `"⚡ Bake to BIM Scene"` executor (`BimCommand::AddColumn` & `AddBeamRun` via `BimCommandBus`) with full Undo support and live ARI evaluation.
- **Lean Last Planner System (LPS) & Modular Prefab Supply Chain Tracker (`src/views/lean.rs`, `src/views/industrialized.rs`, `src/models.rs`)**:
  - Upgraded **Lean Construction (`lean.rs`)**: Interactive 6-week Make-Ready lookahead & Weekly Work Plan board (`LpsLookaheadTask`), constraint clearing, live Percent Plan Complete (PPC %) header indicator, painted Weekly PPC Trend chart vs. 80% reliability benchmark, dynamic Variance Root-Cause Pareto (`compute_variance_pareto`), responsive card grids, and Indonesian Rupiah (`Rp`) currency formatting fix.
  - Upgraded **10D Modular DfMA (`industrialized.rs`)**: 6-stage prefabricated supply chain pipeline (`PrefabSupplyStage`, `PrefabModuleUnit`), simulated QR/RFID Scanner & Gate Check-In Console, crane hoist Safe Working Load (`SWL %`) utilization gauges, stage advancement workflows, responsive mobile/tablet card & pane stacking, and browser-safe `wasm32` guards on local IFC file reads.
- **Automated Unit Verification (`src/models.rs`)**:
  - Added `mod phase29_tests` covering clash tolerance filtering & BCF 2.1 XML export, deterministic AI Copilot calculators (shear wall, wind, carbon), live PPC & variance Pareto aggregation, and parametric preset / crane SWL bounds.

### Fixed
- **Planning 5D WBS Sub-Tab Navigation Regression (`src/app.rs`)**: Preserved `PlanningSubTab::WbsHierarchy` alongside `QuantityTakeoff5D` and `EarnedValueEvm` when activating `NavigationPillar::CostBudgeting`.
- **Responsive Wrapping Across Engineering Workbenches (`src/views/build.rs`, `src/views/ai_firm.rs`, `src/views/lean.rs`, `src/views/industrialized.rs`, `src/views/parametric.rs`)**: Replaced fixed horizontal toolbars and unstacked split containers with `horizontal_wrapped` controls and viewport-width-aware vertical stacking below tablet breakpoints.

---

## [v0.2.8] - 2026-11-12 — Phase 28: 4D-7D BIM Superstation (4D Synchro Simulation, 5D Dynamic WBS & Multi-Currency Explorer, 6D ISO 14040 Whole-Life Carbon Assessment & 7D COBie 3.0 Digital Twin Telemetry)

### Added
- **4D Synchro Construction Simulation & Staged Erection Studio (`src/views/planning.rs`, `PlanningSubTab::Schedule4d`, `ConstructionSimulationPhase`)**:
  - Interactive 4D timeline simulation player with Play/Pause toggles, speed multipliers (1x, 2x, 5x), Day scrubber slider (Day 1 to Day 360), and calendar date conversion.
  - Active construction phase indicator linking WBS codes, planned vs. actual progress %, daily manpower demands, active cranes/equipment, and cumulative concrete pour volume ($m^3$).
  - 2D Staged Building Erection Elevation Canvas:
    - Dynamic physical simulation of a 15-storey structure: deep bored piling, raft slab and basement walls, columns and primary girders, composite floor slabs, and unitized curtain wall glass panels reacting to current timeline day.
    - Animated tower crane at the current roof elevation with realistic mast, jib, trolley, and hook geometry.
  - Critical Path Method (CPM) zero-float activity tracking and S-Curve cashflow progress projection.
- **5D Automated Quantity Takeoff (QTO) & Dynamic WBS Explorer (`src/views/planning.rs`, `PlanningSubTab::WbsHierarchy`, `WbsCostItem`, `CurrencyUnit`)**:
  - Multi-Currency Dynamic Switcher with live conversion across Indonesian Rupiah (`IDR / Rp`), US Dollars (`USD / $`), Euros (`EUR / €`), and Singapore Dollars (`SGD / S$`).
  - Hierarchical MasterFormat & UniFormat WBS Explorer with division filtering pills (`02 Substructure`, `03 Concrete`, `05 Structural Metals`, `08 Openings & Glazing`, `23 Mechanical`).
  - Interactive itemized cost breakdown with unit rates, total prices, contingency reserves, statutory PBG tax estimation, and physical completion progress bars.
- **6D Whole Building Life Cycle Carbon Assessment & Green Building Scorecard (`src/views/sustainability.rs`, `LcaStageEmission`, `GreenBuildingCredit`)**:
  - Full EN 15978 / ISO 14040 cradle-to-grave WBLCA breakdown across stages:
    - $A1–A3$ Product Manufacturing (Raw materials & steel smelting)
    - $A4–A5$ Transport & Construction Process
    - $B1–B7$ 50-Year Operational Energy & Building Use
    - $C1–C4$ Deconstruction & End-of-Life Waste Processing
    - Module $D$ Beyond Lifecycle Circular Reuse & Scrap Recycling Offset
  - Benchmark tracking against RIBA 2030 Climate Challenge and carbon intensity ($kg\text{ CO}_2e / m^2$).
  - Multi-Standard Green Building Certification Engine with real-time rating status for **GREENSHIP (GBCI Platinum: 86 Pts)**, **LEED v4.1 (BD+C Platinum: 84 Pts)**, and **BREEAM International (Outstanding: 88.4%)**.
- **7D Digital Twin Asset Registry & COBie 3.0 Inspector (`src/views/facility.rs`, `ShmSensorTelemetry`, `CobieAssetRecord`)**:
  - Live IoT Structural Health Monitoring (SHM) telemetry with multi-sensor sparkline history graphs:
    - Fiber-Optic Strain Gauges ($\mu\varepsilon$) with elastic limit guards.
    - Triaxial Accelerometers ($Hz$) for natural modal frequency resonance tracking.
    - Laser displacement crack meters ($mm$) and electrolytic tiltmeters ($^\circ$).
  - Full buildingSMART COBie 3.0 / 2.4 Spreadsheet Data Inspector with subtabs (`Facility`, `Floor`, `Space`, `Component`, `Type`, `Document`), search filter, condition indices, and one-click COBie workbook export.
  - Computerized Maintenance Management (CMMS) dispatch panel with automated work order generation and inspector routing.

---

## [v0.2.7] - 2026-11-12 — Phase 27: All-Inclusive World-Class Master BIM Superstation (2D Drawing Sheets & DED Engine, Visual Dynamo/Grasshopper Node Graph Studio, 10D BIM Lifecycle Master Hub & Global Family Catalog)

### Added
- **Interactive 2D Drawing Sheets & DED Production Engine (`src/views/results.rs`, `ResultsSubTab::DrawingSheets`, `DrawingSheetItem`)**:
  - Full-featured ISO architectural & structural sheet layout workstation:
    - Standard paper sizes: ISO A0 (1189×841 mm), ISO A1 (841×594 mm), ISO A2 (594×420 mm), ISO A3 (420×297 mm), and ANSI Arch D (36"×24").
    - Professional engineering title block: Project metadata ("Menara Sudirman Structural Complex"), Client attribution, Sheet titles, Sheet numbers (`S-101`, `S-201`, `A-101`, `M-301`), Drawing scale (`1:100`), Revision markers (`REV-0`, `REV-B`), North Arrow compass gizmo, and graphic scale bar.
    - Verified Professional Engineer (PE) Digital Seal stamp with circular golden certification boundary (`PE #49120-ST`).
    - Multi-viewport layout engine:
      - Viewport 1 (Main Framing Plan): Structural grids A–D and 1–4, grid callout bubbles, column placements with crosshatching, primary double-line girders (`W14x90 [G1]`), and automatic dimension chains with tick marks.
      - Viewport 2 (Schedule Table): Real-time column & footing schedules with marks (`C1`, `C2`, `F1`), dimensions, rebar arrangements, and concrete strengths.
      - Viewport 3 (Connection Detail): 1:10 scale moment connection callout with column/beam profiles, flange continuity plates, and 4-bolt shear tabs.
    - One-click production exports: Vector PDF (ISO A1, 300 DPI), AutoCAD 2024 DXF with layered geometry (`S-GRID`, `S-COLS`, `S-BEAMS`, `S-ANNO-DIMS`), and SVG vector graphics.
- **Visual Dynamo / Grasshopper Computational Node Graph Studio (`src/views/parametric.rs`, `DraftingViewMode::VisualNodeGraphDynamo`, `VisualNodeGraph`)**:
  - Visual node-based computational programming canvas built alongside the 2D CAD studio:
    - Infinite dark slate canvas with interactive pan, smooth zoom scaling, and subtle coordinate dot lattice.
    - Cubic Bézier wire connectors linking output sockets to input sockets with smooth gradients and green pulsing data-flow packet indicators.
    - Four core computational node categories (`VisualNodeCategory`):
      - **Input Nodes**: Parameter sliders (Span length, bay width, storey height, loads).
      - **Math & Logic Nodes**: Procedural formula evaluators, trigonometry functions, ratio calculators ($H = L / 8$).
      - **3D Solid Generators**: Parametric space truss generators, box meshes, beam grids, curtain wall mullion arrays.
      - **BIM Scene Bakers**: Direct scene synchronization baking procedural computational elements into the live BIM model.
    - Real-time "Run Graph" execution button with instant feedback toast logging element generation count and compute latency.
    - Procedural node insertion tools and pre-configured algorithmic templates.
- **10D BIM Multi-Discipline Lifecycle Master Hub (`src/views/industrialized.rs`, `IndustrializedSubTab::Lifecycle10DHub`)**:
  - Unified Integrated Project Delivery (IPD) command dashboard encompassing all 10 engineering lifecycle dimensions:
    - **1D Scope**: Project Charter, specifications, and baseline tracking.
    - **2D Working Drawings**: DED drawing sheets, schedules, and code annotations.
    - **3D Spatial**: Coordinated CSG B-Rep solid geometry and parametric elements.
    - **4D Time & Scheduling**: Synchro-style 180-day construction timeline ($SPI = 1.04$).
    - **5D Cost & Earned Value (EVM)**: Live Earned Value Management metrics calculating Planned Value ($PV$), Earned Value ($EV$), Actual Cost ($AC$), Cost Variance ($CV = +\$295,000$), Schedule Variance ($SV = +\$290,000$), $CPI = 1.061$, and $SPI = 1.059$.
    - **6D Sustainability & LCA**: Cradle-to-gate embodied carbon tracking ($-28.4\%\text{ CO}_2\text{e}$) and LEED Platinum 84-point scorecard.
    - **7D Digital Twin & IoT Telemetry**: Real-time sensor stream readouts for strain gauges ($\mu\epsilon$), accelerometers ($f_1 = 1.42\text{ Hz}$), tiltmeters, and thermocouples.
    - **8D Site Safety & Logistics**: Dynamic tower crane hook radius (48m / 55m jib envelope), Safe Working Load (SWL 70%), and perimeter slab-edge fall arrest net detection.
    - **9D Lean Construction**: Last Planner System (LPS) Kanban board with live status pills (Done, In Progress, Committed, Backlog) tracking Percent Plan Complete ($PPC = 88\%$).
    - **10D Industrialized DfMA**: Off-site prefabrication modularity metrics ($82.5\%$ factory pre-assembly) and highway transport module clearance validation.
- **Global BIM Component Family Catalog & Parameter Inspector (`src/views/my_project.rs`, `BimFamilyItem`, `LibraryViewMode`)**:
  - Top library mode switcher between "Project Portfolios & Vault" and "Global BIM Families & Parameter Inspector (Revit RFA / IFC Style)".
  - Searchable multi-discipline catalog of parametric component families categorized by MasterFormat 2024 and UniFormat II.
  - Multi-discipline families pre-loaded: AISC W14x90 Steel Girder, Cast-in-Place RC 600x600 Column, Unitized Curtain Wall Facade, VAV Rooftop AHU Package, PCI Type IV 30m Prestressed I-Girder, Precast Stormwater Box Culvert.
  - Deep parameter inspector panel exposing Type Parameters, Instance Parameters, and buildingSMART IFC Property Sets (`Pset_BeamCommon`, `Pset_StructuralAnalysis`, `Pset_EnvironmentalMetrics`).
  - One-click "Insert into Active 3D Scene", "Duplicate Type", and "Export IFC Spec" action controls.

---

## [v0.2.6] - 2026-11-12 — Phase 26: Master World-Class BIM Suite Overhaul (Architecture, Structure, MEP, Civil, 4D/5D, Solibri Audit & BCF 3.0)

### Added
- **Master Multi-Discipline BIM Ribbon Toolbar (`src/views/build.rs`, `BimRibbonTab`)**:
  - Two-tier responsive engineering ribbon with horizontal fluid scrolling for phone, tablet, and desktop viewports:
    - **🏛️ Architecture (ARCH)**: Compound layered walls (`BimWall`), parametric curtain walls, hosted single & double doors (`BimOpening`), casement & ribbon windows, architectural columns, floor slabs, straight-skeleton hip/gable roofs, circulation stairs & safety railings, room polygon boundary tags (`BimRoom`), shaft voids, structural grid axes (`BimGrid`), and level elevation datums (`BimLevel`).
    - **🏗️ Structure (STRUCT)**: Primary girders, secondary joists, 3D space trusses (MERO octet), chevron lateral braces, isolated spread footings, strip footings, raft mat foundations, bored piles & pile caps, ductile RC shear core walls, 3D parametric rebar cages with stirrup ties, post-tensioned parabolic tendons, steel base plates with anchor bolts, moment connections, and analytical boundary restraints (Fixed, Pinned, Roller).
    - **⚡ MEP Systems (MEP / Fire)**: Rectangular supply & return air ducts, ceiling diffusers, rooftop air handling units (AHU), variable air volume (VAV) boxes, domestic water piping, sanitary DWV wastewater stacks, water pressure booster pumps, electrical cable ladder trays, branch circuit conduits, main switchboards (MSB), 600x600 LED troffers, automatic pendant fire sprinklers, and wet fire standpipes.
    - **🌍 Civil & Infrastructure (CIVIL)**: 3D horizontal road alignment splines, profile cross-section corridors, digital elevation model (DEM) TIN terrain surfaces, cut & fill volumetric grading meshes, prestressed segmental concrete box girders, bridge pier caps & columns, abutments, and stormwater box culverts.
    - **🔬 FEA Analysis & Simulation (SIM)**: Dead & live gravity load applications, ASCE 7-22 wind pressure distributions, SNI 1726 seismic response spectra, ISO 834 fire curves, UFC 3-340 blast dynamics, ASCE LRFD load combinations, linear static space frame solver, second-order P-Delta solver, Lanczos modal eigenvalue solver, non-linear pushover capacity spectrum analysis, progressive collapse N-1 disruption solver, Von Mises stress contours, 3D normal force diagrams (NFD), shear force diagrams (SFD), and bending moment diagrams (BMD).
    - **⏱️ 4D Time & Scheduling (4D BIM)**: Real-time staged construction phase playback, 1-to-180 day scrubber timeline, active phase status banners, critical path method (CPM) Gantt schedule view, and task-to-spatial object automatic WBS linkers.
    - **💰 5D Cost & Budgeting (5D BIM)**: Dynamic Quantity Take-Off (QTO), unit-rate Bill of Quantities (BoQ / RAB) ledger, 3D financial cost heatmap, S-curve expenditure forecasting, and multi-currency exchange support (USD, EUR, IDR).
    - **🌱 6D Sustainability & LCA (6D BIM)**: Cradle-to-gate (A1–A3) embodied carbon calculators, operational energy use intensity (EUI), 365-day solar heliodon sun-path dome, cast shadow perimeter analysis, and LEED v4.1 credit scorecards.
    - **🏢 7D Digital Twin & FM (7D BIM)**: COBie equipment asset tags, real-time IoT accelerometer & strain gauge telemetry streaming, preventive maintenance work orders, and filter lifecycle trackers.
    - **🛡️ Coordination & Clash Detection (NAV / Solibri)**: Spatial collision interference detector, hard clash vs soft clearance identification, automated building quality audits, and BCF 3.0 issue topic generation.
    - **🌐 Collaborate & OpenBIM (IFC / Speckle)**: ISO 10303-21 STEP physical file import/export, buildingSMART certified IFC4 Reference View, ifcJSON-4 serializers, Speckle stream cloud synchronization, Wavefront OBJ export, and AutoCAD 3D DXF export.
    - **📑 Documentation & Working Drawings (DED)**: Standard A0/A1/A2/A3 drawing sheet generators, drag-and-drop viewport placements, title block metadata stamps, smart associative dimensions, and bar bending schedules (BBS).
- **Comprehensive Multi-Tab BIM Inspector & Coordination Dock (`SidebarTab`)**:
  - Added new dedicated activity bar tabs:
    - **⚔️ Spatial Clash Matrix (`SidebarTab::ClashMatrix`)**: Hard collision and clearance violation inspector with tolerance sliders, severity badges, and one-click 3D viewport isolation.
    - **🛡️ Solibri-Style Model Quality & Code Audit (`SidebarTab::ModelAudit`)**: Automated rule-based building compliance checker computing global BIM Health Score (98.4%) covering room enclosure, column continuity, egress headroom, fire rating integrity, and slenderness limits.
    - **💬 BCF 3.0 Collaboration Issues (`SidebarTab::BcfIssues`)**: Standardized issue topic cards with priority tags, assignees, due dates, status markers, and camera viewpoint restoration in 3D.
  - Enhanced **Properties Inspector (`SidebarTab::Properties`)** with deep buildingSMART IFC Common Property Sets (`Pset_BeamCommon`, `Pset_ColumnCommon`, `Pset_StructuralAnalysis`, `Pset_EnvironmentalMetrics`).
  - Enhanced **Project Browser (`SidebarTab::ProjectBrowser`)** with two-tier Views Hierarchy (Floor plans with section box height coupling, 3D perspectives, cardinal elevations, schedules, sheets) and buildingSMART Spatial Breakdown Structure (`IfcProject` ➔ `IfcSite` ➔ `IfcBuilding` ➔ `IfcBuildingStorey`) with element visibility toggles.
- **3D Interactive BIM Viewport Overlays & Navigational Gizmos**:
  - **3D Level Elevation Datums**: Horizontal datum planes with circular blue elevation heads and level tags (Level 0 GF, Level 1, Level 2, Level 3 Roof).
  - **3D Structural Grid Network**: Grid axes 1–4 and A–D rendered on the foundation plane with numbered circular bubbles.
  - **Interactive 3D Section Box**: Cyan bounding box cage with 12 wireframe clipping edges and multi-axis sliders for real-time room/storey cutaways.
  - **ViewCube & Compass Navigation Gizmo**: Corner orientation gizmo for snapping camera to Top, Front, Right, Back, Left, and Isometric views.
  - **Revit-Style Viewport Status Bar**: Scale selector (1:50, 1:100, 1:200), Level of Development selector (LOD 100 to 400), Sun/Shadow toggle, Section Box toggle, Datums toggle, and loaded elements counter.
- **Expandable Bottom BIM Data Deck (`BottomDeckTab`)**:
  - **Live Schedules & BoQ (QTO)**: Interactive spreadsheet table with search filtering, category selectors, element quantities, unit rates, costs, and CSV export.
  - **4D Construction Timeline**: Play/pause/step simulation bar with day scrubber and 5 phased construction milestone badges.
  - **Clash & Coordination Quick Deck**: Mini collision cards with one-click 3D camera isolation.
  - **BIM Automation Terminal**: Interactive command line interface with instant feedback and command macros.

---

## [v0.2.0] - 2026-11-08 — Phase 20: OpenBIM IFC Spatial Clash Detection, Model Diff, IDS Validation & Multi-Format Exporter

### Added
- **OpenBIM IFC Spatial Clash Detection Engine (`src/core/ifc.rs`)**:
  - **3D Axis-Aligned Bounding Box (AABB) Collision Solver (`intersects`, `intersection_volume`, `distance_to`, `overlap_ratio`)**:
    - High-performance spatial intersection calculations with configurable tolerance ($\Delta_{\text{tol}} \ge 0.0$ mm).
    - True 3D volumetric interference evaluation ($V_{\text{intersect}} = \Delta x \times \Delta y \times \Delta z$).
    - Overlap ratio metric relative to minimum participating element bounding volume.
    - Proximity clearance separation distance calculation across all three spatial axes.
  - **Multi-Tier Clash Classification (`IfcClashSeverity`, `IfcClashItem`, `IfcClashReport`)**:
    - `Duplicate`: Coincident identical centroids and dimensions within spatial tolerance threshold.
    - `HardClash`: Direct physical volumetric interpenetration between distinct structural components.
    - `ClearanceViolation`: Proximity clearance breach when distance between elements falls below clearance buffer.
    - Detailed reporting with element step IDs, names, classes, overlap volumes, clearance distances, and 3D clash midpoint coordinates.
- **BIM Differential & Revision Tracking Engine (`diff`, `IfcDiffKind`, `IfcElementDiff`, `IfcModelDiff`)**:
  - Bi-model comparison between baseline and revised models with element tracking via 22-char GlobalId GUID and Step ID.
  - Categorization of changes into `Added`, `Deleted`, `Modified`, and `Unchanged`.
  - Detailed delta audit tracking attribute edits (name, description, object type), storey transfers, material changes, 3D translation vectors $[dX, dY, dZ]$, and volume differences ($\Delta V$).
  - Revision cryptographic fingerprinting using FIPS 180-4 SHA-256 for model provenance.
- **buildingSMART Information Delivery Specification (IDS) Validation Engine (`validate_ids`, `IfcIdsReport`, `IfcIdsRuleCheck`)**:
  - Automated rule-based compliance evaluation against buildingSMART OpenBIM standards:
    - Element naming non-empty check.
    - Standard 22-character Base64 alphanumeric IFC GlobalId validation.
    - Material association requirement verification.
    - Spatial storey containment check.
    - Positive bounding box extents and volume validation.
  - Granular compliance scoring with pass/fail counts and itemized non-compliance details.
- **Multi-Format OpenBIM Exporters & Interoperability**:
  - **buildingSMART BCF (BIM Collaboration Format) 2.1 XML Generator (`export_bcf_xml`)**:
    - Automatically converts detected spatial clashes into standardized BCF topics with unique UUIDs.
    - Computes 3D camera viewpoints and target vectors pointing directly at collision midpoints.
    - Generates ISO compliant XML topic and viewpoint structures ready for BIM coordinators.
  - **buildingSMART ifcJSON-4 Serializer (`to_ifc_json`)**:
    - Serializes complete in-memory IFC graph into standardized JSON notation.
    - Exports schema version, project metadata, products, types, bounding extents, centroids, and properties.
  - **Live Analytical FEM Synchronization (`to_structural_model`)**:
    - Direct transformation from BIM geometrical representation into discrete finite element nodes and frame elements.
- **OpenBIM Studio Interactive Clash, Diff & IDS Workbench (`src/views/industrialized.rs`)**:
  - Added 4th inspector tab: `⚔️ Clash, Diff & IDS` with sub-navigation:
    - **⚔️ Spatial Clash Matrix**: Tolerance sliders, clearance buffer controls, execution button, severity summary pill badges, and detailed clash item tables.
    - **🔀 BIM Differential**: Model comparison summary, change counters (Added, Modified, Deleted, Unchanged), and delta inspection table with translation and volumetric differences.
    - **📋 IDS & BCF Collaboration**: Rule compliance scorecard (Pass/Total, Compliance %), detailed rule audit table, and one-click BCF XML topic export.
  - Added bottom toolbar action buttons:
    - `📋 Export ifcJSON-4 (.json)`: Instant JSON export of the current model.
    - `📬 Export BCF Topics (.xml)`: Instant BCF topic package generation from active clashes.
- **Comprehensive Unit Testing Suite**:
  - 5 rigorous new unit tests (`test_ifc_spatial_clash_detection_hard_and_clearance`, `test_ifc_model_diff_added_deleted_modified`, `test_ifc_ids_specification_validation`, `test_ifc_bcf_topic_generation`, `test_ifc_json_serializer`), expanding test suite to **107/107 tests (100% pass)**.

---

## [v0.1.9] - 2026-11-08 — Phase 19: OpenBIM IFC Geometric Topology, Swept Solid Extrusion & Element Synthesis Engine

### Added
- **OpenBIM IFC Geometric Topology, Swept Solid Extrusion & Element Synthesis Engine (`src/core/ifc.rs`)**:
  - **In-Place Swept Solid Extrusion Mutator (`modify_element_extrusion`)**:
    - Direct parameter mutation of `IfcExtrudedAreaSolid.Depth` (parameter 3) across structural framing entities (`IfcColumn`, `IfcBeam`, `IfcMember`).
    - Recalculates in-memory wireframe segments, 3D Axis-Aligned Bounding Box (AABB), and centroid coordinates while preserving local coordinate placement.
    - Synchronizes STEP parameter arrays directly for instant export without loss of topological accuracy.
  - **3D Cartesian Spatial Translation Mutator (`modify_element_placement`)**:
    - Discovers and shifts underlying `IfcCartesianPoint` coordinates associated with `IfcLocalPlacement` and `IfcAxis2Placement3D`.
    - Applies 3D displacement vectors $[dX, dY, dZ]$ across all wireframe vertices, spatial extents, and centroid positions.
  - **2D Parametric Cross-Section Resizer (`modify_element_profile`)**:
    - In-place mutation of `IfcRectangleProfileDef` dimensions (`XDim`, `YDim`) with real-time bounding box expansion/contraction.
  - **Complete Structural Element Synthesizer (`create_structural_element`, `IfcElementCreationSpec`)**:
    - Synthesizes valid buildingSMART IFC4 / IFC2x3 compliant entities into the STEP graph:
      1. Generates 22-character cryptographic IFC GlobalId (GUID).
      2. Creates `IfcCartesianPoint` coordinates and `IfcDirection` vectors.
      3. Builds `IfcAxis2Placement3D` and `IfcLocalPlacement` hierarchy.
      4. Synthesizes `IfcRectangleProfileDef` and `IfcExtrudedAreaSolid` representation items.
      5. Generates `IfcShapeRepresentation` (SweptSolid) and `IfcProductDefinitionShape`.
      6. Instantiates physical structural product (`IfcColumn`, `IfcBeam`, `IfcMember`).
      7. Establishes relational associations: `IfcRelContainedInSpatialStructure` and `IfcRelAssociatesMaterial`.
    - Computes analytical wireframe, bounding box, quantities takeoff (`Length`, `GrossVolume`), and updates schema conformance audits.
  - **Safe Element Deletion & Restoration Engine (`delete_structural_element`, `restore_structural_element`)**:
    - Safely excises structural elements and cleans up spatial containment, material association, and property set references.
    - Preserves deleted entity states and spatial links for zero-loss bidirectional transaction rollback.
  - **Expanded Transactional Undo/Redo Engine (`IfcEditCommand`, `IfcEditSession`)**:
    - Added first-class geometric command variants: `ModifyExtrusionDepth`, `TranslateElement`, `ModifyProfileDimensions`, `CreateElement`, `DeleteElementById`, and `RestoreElement`.
    - Full bidirectional inversion (`cmd.inverse()`) and human-readable engineering action descriptions.
  - **Comprehensive Unit Testing Suite**:
    - 5 rigorous new geometric & synthesis unit tests (`test_ifc_modify_element_extrusion_depth`, `test_ifc_modify_element_placement_translation`, `test_ifc_modify_element_profile_dimensions`, `test_ifc_create_and_delete_structural_element`, `test_ifc_geometric_transaction_undo_redo`), bringing test suite to **102/102 tests (100% pass)**.
- **OpenBIM Studio Interactive 3D Geometry Workbench (`src/views/industrialized.rs`)**:
  - Unified **3D Geometry & Bounding Box** interactive panel with live transaction stack (`↩ Undo`, `↷ Redo`).
  - **Swept Solid Extrusion Depth Controller**: Real-time slider and depth value mutator for element length/height.
  - **3D Cartesian Translation Controls**: Independent $[dX, dY, dZ]$ input controls for spatial relocation.
  - **Parametric Profile Resizer**: Independent Width $X$ and Depth $Y$ drag inputs for cross-sectional geometry updates.
  - **Safe Element Deletion**: One-click deletion button with full undo/redo transaction safety.
  - **Physical Structural Element Synthesis Form**:
    - Interactive dialog supporting `IfcColumn`, `IfcBeam`, and `IfcMember` instantiation.
    - Parametric length, profile dimensions, material designation, and target storey binding.
    - One-click synthesis directly into the live IFC model graph and spatial hierarchy.

---

## [v0.1.8] - 2026-11-08 — Phase 18: OpenBIM IFC Interactive Editing & Property/Metadata Mutation Engine

### Added
- **OpenBIM IFC Interactive Editing & Property/Metadata Mutation Engine (`src/core/ifc.rs`)**:
  - **Entity Identity & Classification Mutation**:
    - Real-time in-place editing of fundamental IFC product identity attributes: `Name`, `Description`, `ObjectType`, and `PredefinedType`.
    - Bi-directional synchronization: updates in-memory `IfcElementSummary` and synchronizes underlying ISO 10303-21 `StepEntity` parameter arrays.
  - **Dynamic Property Set (Pset) Management**:
    - Direct property key-value insertion, modification, and deletion within existing or custom property sets.
    - Full support for adding and deleting entire `IfcPropertySet` containers (`IfcPropertySingleValue`).
  - **Material Reassignment Engine**:
    - Dynamic reassignment of structural element materials (`IfcMaterial`).
    - Automatically updates or creates `IFCMATERIAL` entities and maintains `IFCRELASSOCIATESMATERIAL` relationships in the underlying STEP entity model.
  - **Spatial Storey Relocation Solver**:
    - Dynamic relocation of BIM elements across building storeys (`IfcBuildingStorey`).
    - Rebalances hierarchical containment within `IfcSpatialNode` and synchronizes `IFCRELCONTAINEDINSPATIALSTRUCTURE` spatial assignment links.
  - **Quantities Takeoff (Qto) Mutator**:
    - Updates custom dimensional parameters, volumes, and geometric takeoff attributes on elements.
  - **ISO 10303-21 STEP Physical File Serializer (`StepModel::to_step_string()`)**:
    - Full ISO 10303-21 STEP serializer capable of formatting modified header metadata, entity statements (`#id = TYPE(params);`), and complete STEP physical files ready for export and sharing with Revit, ArchiCAD, and Tekla.
  - **Transactional Command & Undo/Redo Session Engine (`IfcEditCommand`, `IfcEditSession`)**:
    - Command pattern implementation with bidirectional inversion (`inverse()`) for all mutation operations.
    - Full unlimited Undo/Redo stack with history cap, dirty state detection, and friendly engineering operation descriptions.
  - **Automatic Health Audit Recomputation (`recompute_health_audit()`)**:
    - Re-evaluates schema conformance, GUID uniqueness, dangling pointer checks, and storey containment metrics following every mutation.
  - **Unit Testing Suite**:
    - 5 comprehensive new unit tests (`test_ifc_update_element_attributes`, `test_ifc_property_set_mutation_and_deletion`, `test_ifc_material_reassignment`, `test_ifc_storey_reassignment`, `test_ifc_transaction_undo_redo_rollback`), expanding the verified suite to **97/97 tests (100% pass)**.
- **OpenBIM Studio Interactive UI (`src/views/industrialized.rs`)**:
  - Dedicated **Interactive Edit Mode** toggle (`✏️ Edit Entity` / `👁️ View Mode`) in the Property Inspector.
  - Transaction control bar featuring `↶ Undo` and `↷ Redo` buttons with action descriptions and `● MODIFIED` dirty state indicator.
  - Inline attribute modification form (Name, Description, ObjectType).
  - Material reassignment input bar with one-click application.
  - One-click building storey reassignment buttons.
  - Interactive Property Set manager with individual property deletion (`✕`), property addition, and entire Pset deletion (`🗑️ Delete Pset`).
  - Export mutated STEP physical file button directly from the inspector workbench.

---

## [v0.1.7] - 2026-11-07 — Phase 17: OpenBIM IFC Fundamental Reader, Spatial Hierarchy & Inspection Engine (ISO 10303-21 / ISO 16739)

### Added
- **OpenBIM Industry Foundation Classes (IFC) Core Engine (`src/core/ifc.rs`)**:
  - Full compliance with **ISO 10303-21:2016 (STEP Physical File format / SPF)**, **ISO 16739-1:2024 / buildingSMART IFC4.3 Add2**, **ISO 16739-1:2018 / IFC4 Reference View**, and **ISO 16739:2013 / IFC2x3 Coordination View 2.0**.
  - **Robust STEP ISO-10303-21 Tokenizer & Lexer**:
    - Complete multi-line STEP syntax parser handling block comments `/* ... */`, string escaping `''`, enum literals `.ENUM.`, entity references `#id`, and nested parameter lists `((...),(...))`.
    - Handles all standard line endings (`\r\n`, `\n`, `\r`) without data corruption.
  - **Spatial Hierarchy Decomposition Engine**:
    - Automatic spatial tree reconstruction: `IfcProject` ➔ `IfcSite` ➔ `IfcBuilding` ➔ `IfcBuildingStorey` ➔ `IfcSpace` / `IfcProduct`.
    - Resolves `IfcRelAggregates` and `IfcRelContainedInSpatialStructure` to map every building element to its host storey and elevation.
  - **BIM Metadata & Property Sets (Psets) Extractor**:
    - Extracts `GlobalId` (22-character GUID), `Name`, `Description`, `ObjectType`, and `PredefinedType`.
    - Resolves `IfcRelDefinesByProperties` linking elements to `IfcPropertySet` (`IfcPropertySingleValue`) and `IfcElementQuantity` (Qto: GrossVolume, NetVolume, Length, Width, Height).
  - **Material Association Extractor**:
    - Resolves `IfcRelAssociatesMaterial` for single `IfcMaterial`, layered `IfcMaterialLayerSet`, and profiled `IfcMaterialProfileSet`.
  - **Geometric Placement & 3D Bounding Box Solver**:
    - Recursively resolves `IfcLocalPlacement` matrices up to the world coordinate origin.
    - Evaluates swept solid bodies (`IfcExtrudedAreaSolid`), profile definitions (`IfcRectangleProfileDef`, `IfcIShapeProfileDef`), and 3D axis polylines (`IfcPolyline`).
    - Computes 3D Bounding Box $[X_{\min}, X_{\max}] \times [Y_{\min}, Y_{\max}] \times [Z_{\min}, Z_{\max}]$, centroid, dimensions, and wireframe visualization lines.
  - **IFC Model Health & Conformance Quality Assurance Audit**:
    - Automated model checking verifying schema conformance, duplicate `GlobalId` collisions, orphaned/uncontained products, and dangling pointer references.
    - Computes overall model Conformance Score (%) and actionable check reports.
  - **Bi-directional Bridge to StructuralModel**:
    - Direct converter `to_structural_model()` mapping IFC beams, columns, and members into analytical frame elements with node snapping and ground fixities for live SVD & ARI analysis.
  - **Embedded Reference Models**:
    - Built-in reference models: `sample_villa_ifc4()`, `sample_portal_frame_ifc4()`, and `sample_diagrid_tower_ifc2x3()`.
  - **Unit Testing Suite**: 6 verified test cases (`test_step_tokenizer_and_syntax_parser`, `test_ifc_spatial_hierarchy_decomposition`, `test_ifc_property_set_and_material_extraction`, `test_ifc_bounding_box_and_geometry_extractor`, `test_ifc_model_health_and_conformance_audit`, `test_ifc_to_structural_model_conversion`), expanding verified suite to **92/92 tests (100%)**.
- **Industrialized Construction Studio (`src/views/industrialized.rs`)**:
  - Added dedicated `"🌐 OpenBIM IFC Reader & Inspector"` workbench.
  - 4 Executive KPI cards: Schema Specification, Total STEP Entities, Contained BIM Products, Conformance Health Score.
  - Model loader toolbar with one-click presets (Sample Villa, Steel Portal Frame, Diagrid Skyscraper), Paste STEP SPF code, and Local File Path reader.
  - Interactive two-pane interface:
    - Left Pane: Collapsible Spatial Hierarchy Tree with element filter search.
    - Right Pane: Multi-tab Inspector featuring Entity Property Inspector, Conformance Health Audit, and 3D Bounding Box & Coordinates.
  - Action buttons to sync parsed IFC model directly to the 3D viewport and analytical solver.
- **3D Modeling & Geometry Viewport (`src/views/build.rs`)**:
  - Added archetype `ModelArchetype::OpenBimIfcModel3D` ("🌐 OpenBIM Duplex Villa (IFC4)").
  - Generates 3D coordinates and wireframe frames directly from parsed IFC STEP geometry.

---

## [v0.1.6] - 2026-11-07 — Phase 16: Structural Fire Engineering & Coupled Thermo-Mechanical Response Engine (AISC 360-16 / EN 1993-1-2)

### Added
- **Structural Fire Engineering & Coupled Thermo-Mechanical Engine (`src/core/fire.rs`)**:
  - Full compliance with **AISC 360-16 Appendix 4 (Structural Design for Fire Conditions)**, **Eurocode 1 (EN 1991-1-2)**, **Eurocode 2 (EN 1992-1-2)**, **Eurocode 3 (EN 1993-1-2)**, **ASTM E119 / UL 263**, **ISO 834-1**, and **ACI 216.1-14 / TMS 0216**.
  - **Standard & Parametric Design Fire Curves**:
    - **ISO 834-1 / EN 1991-1-2**: $T_g(t) = 20 + 345 \log_{10}(8t + 1)$ ($t$ in min, $T_g$ in $^\circ\text{C}$).
    - **ASTM E119 / UL 263**: Closed-form approximation modeling furnace heating.
    - **Eurocode Hydrocarbon (HC)**: Rapid rise curve modeling fuel spills reaching $1100^\circ\text{C}$ within 30 minutes.
    - **External Exposure & Parametric Natural Fire Curves**: Natural fire load decay modeling.
  - **Transient Cross-Section Heat Conduction**:
    - Unprotected structural members with combined convection ($h_c = 25\text{ W/m}^2\text{K}$) and Stefan-Boltzmann radiation ($\epsilon_{\text{res}} = 0.70, \sigma = 5.67 \times 10^{-8}\text{ W/m}^2\text{K}^4$).
    - Passive fire protection modeling for Spray-Applied Fire Resistive Material (SFRM / Gypsum), Thin-Film Intumescent Coatings, Board Encasement, and Solid Concrete Encasement.
    - Sizing tool for required insulation coating thickness $d_p$ (mm) to achieve target Fire Resistance Rating (FRR).
    - Section factor computation ($A_m / V$ in $\text{m}^{-1}$) for 3-sided beam and 4-sided column exposures.
  - **High-Temperature Material Constitutive Degradation**:
    - Structural steel yield strength retention factor $k_y(T) = f_{y,T} / f_y$ and elastic modulus factor $k_E(T) = E_T / E$ per AISC 360-16 Table A-4.2.1 and Eurocode 3 §3.2.
    - Concrete compressive strength degradation $k_c(T) = f_{c,T}' / f_c'$ for Siliceous vs Calcareous aggregates per Eurocode 2 §3.2.2.
    - Structural steel nonlinear thermal expansion strain: $\epsilon_{th}(T)$ modeling phase transformation plateaus.
    - Thermal restraint axial force generation: $P_{th} = \alpha_{\text{restr}} \cdot k_E(T) E A \cdot \epsilon_{th}$ accounting for multi-bay cold boundary continuity.
  - **Fire Endurance Rating (FRR) & Critical Temperature Evaluation**:
    - Automated evaluation of achieved fire rating period (e.g., R60, R90, R120, R180) tracking plastic capacity reduction $M_{n,T}(t) = Z_x f_{y,T}$ and column elevated buckling.
    - Identification of critical steel core runaway temperature $T_{\text{crit}} \approx 500^\circ\text{C} \sim 550^\circ\text{C}$.
  - **3D Fire Compartment Structural Frame Archetype (`generate_fire_compartment_archetype`)**:
    - Synthesizes an 18-node, 21-element structural steel frame isolating localized corner fire compartments with intumescent-coated W18x50 beams and W14x90 columns.
  - **Automated Calculation Dossier Generator (`generate_markdown_dossier`)**:
    - Professional calculation report detailing furnace exposure curves, member heat conduction, material degradation factors, and regulatory compliance matrix.
  - **Unit Testing Suite**: 4 verified test cases (`test_fire_gas_temperature_curves`, `test_high_temperature_material_degradation`, `test_structural_fire_assessment_pipeline`, `test_fire_compartment_archetype_generation`), expanding verified suite to **86/86 tests (100%)**.
- **Deep Analysis Studio (`src/views/analyze.rs`)**:
  - Added subtab `AnalyzeSubTab::StructuralFireEngineering` ("🔥 Structural Fire (AISC/EC3)").
  - 4 Executive KPI cards: Fire Exposure & Gas Temp ($T_g, T_s, A_m/V$), Fire Resistance Rating ($R_{\min}$ achieved vs target), Degraded Elevated Capacity ($D/C$ ratio, cold vs hot capacity), and Passive Insulation Sizing ($d_p$ applied vs required).
  - Interactive parameter controls: Fire curve combo, duration slider, target FRR slider, thermal restraint combo, section geometry dimensions (depth, width, web/flange thk, cover), passive protection systems, and material strengths.
  - 2D Vector CAD Canvas: Left side Gas Temp $T_g(t)$ vs Member Core Temp $T_s(t)$ with $T_{\text{crit}}$ threshold line; Right side elevated moment capacity $M_{n,T}(t)$ degradation curve with demand line and failure marker.
  - Complete AISC 360-16 & Eurocode 1/2/3 compliance audit matrix.
- **3D Modeling & CAD Viewport (`src/views/build.rs`)**:
  - Added `ModelArchetype::FireCompartmentFrame3D` ("🔥 Fire Compartment Steel Frame (AISC/EC3)").
  - Integrated into model selectors and dedicated camera preset (yaw 0.58, pitch 0.32, zoom 0.95).
  - 3D rendering of structural frame highlighting fire zone elements in orange/red with cold frame boundary members.
- **Results & Engineering Dossier View (`src/views/results.rs`)**:
  - Added action button `"🔥 Structural Fire Dossier (.md)"` saving `EigenGraph_Structural_Fire_AISC360_Dossier.md`.

## [v0.1.5] - 2026-11-07 — Phase 15: Blast Resistant Design & Explosive Impulse Dynamics Engine (UFC 3-340-02 / ASCE 59-11)

### Added
- **Blast Resistant Design & Explosive Dynamics Core Engine (`src/core/blast.rs`)**:
  - Full compliance with **DoD UFC 3-340-02 (Structures to Resist the Effects of Accidental Explosions)**, **ASCE 59-11 (Blast Protection of Buildings)**, **USACE PDC-TR-06-08 (SDOF Structural Response Limits)**, **GSA PBS-P100 / ISC Physical Security Standards**, and **ACI 318-19 / AISC 360-16**.
  - **Kingery-Bulmash Empirical Blast Wave Characterization**:
    - TNT equivalence conversion across high explosives (TNT: 1.00, ANFO: 0.82, Composition C-4: 1.30, PETN: 1.27, Commercial Dynamite: 0.92).
    - Surface burst ground reflection enhancement ($\alpha = 1.80$) and free-air spherical burst modeling.
    - Scaled distance formulation: $Z = \frac{R}{W_{\text{effective}}^{1/3}}$ ($\text{m/kg}^{1/3}$).
    - High-order Kingery-Bulmash polynomials for peak incident overpressure $P_{so}$ (kPa) and normally reflected overpressure $P_r$:
      $$P_r = 2 P_{so} \left(\frac{7 P_0 + 4 P_{so}}{7 P_0 + P_{so}}\right)$$
    - Shock front velocity $U_s$, arrival time $t_a$, positive phase duration $t_d$, and reflected specific impulse $i_r$.
    - Modified Friedlander waveform decay calibration with numerical Newton-Raphson solver for $b$:
      $$P(t) = P_r \left(1 - \frac{t}{t_d}\right) e^{-b \cdot t / t_d}$$
    - Target clearing relief effects on finite facade panels: clearing time $t_c = \frac{3 S}{C_r}$ reducing effective impulse.
  - **Single-Degree-of-Freedom (SDOF) Dynamic Transformation (Biggs Method)**:
    - Load-mass transformation factors $K_M, K_L, K_{LM}$ for simply supported, fixed-fixed, propped cantilever, and cantilever boundary conditions.
    - Dynamic Increase Factors (DIF) for high strain rates: $\text{DIF}_c = 1.25$ for concrete, $\text{DIF}_y = 1.20$ with $\text{SIF} = 1.10$ for steel reinforcement and structural steel.
    - Cracked section stiffness $k_E$ and dynamic ultimate plastic resistance $R_u$ derived from yield line and collapse mechanisms.
    - Response regime classification: Impulsive ($t_d / T_n < 0.10$), Dynamic ($0.10 \le t_d / T_n \le 2.0$), and Quasi-Static ($t_d / T_n > 2.0$).
  - **Central Difference Elastoplastic Numerical Time-History Integration**:
    - Step-by-step integration of $M_e \ddot{y} + C \dot{y} + R(y) = F_e(t)$ tracking displacement $y(t)$, velocity $\dot{y}(t)$, dynamic resistance $R(t)$, and support reaction forces $V(t)$.
    - Dynamic ductility ratio $\mu = \frac{y_{\max}}{y_e}$ and support rotation angle $\theta = \arctan\left(\frac{y_{\max}}{L/2}\right)$ (degrees).
    - Permanent plastic offset $y_{\text{perm}}$ and dynamic direct shear capacity checks ($V_u \le \phi V_{c,\text{dyn}}$).
  - **UFC 3-340-02 / PDC-TR-06-08 Damage Classification**:
    - Rigorous categorization into **B1: Superficial** ($\mu \le 1.0, \theta \le 0.5^\circ$), **B2: Low Damage** ($\mu \le 3.0, \theta \le 1.0^\circ$), **B3: Medium Damage** ($\mu \le 6.0, \theta \le 2.0^\circ$), **B4: High Damage** ($\mu \le 10.0, \theta \le 6.0^\circ$), and **B5: Hazardous Failure**.
  - **Pressure-Impulse (P-I) Iso-Damage Contours**:
    - Asymptotic analytical generation of P-I curves across impulsive and quasi-static regimes for all UFC damage tiers.
  - **3D High-Security Protective Blast Bunker Archetype (`generate_blast_bunker_archetype`)**:
    - Synthesizes a reinforced command bunker with 450mm shear walls, heavy roof diaphragm girders, and perimeter blast deflector revetments at standoff distance.
  - **Automated Calculation Dossier Generator (`generate_markdown_dossier`)**:
    - Markdown calculation report with Kingery-Bulmash parameters, SDOF dynamics, damage state audit, and regulatory compliance tables.
  - **Unit Testing Suite**: 4 verified test cases (`test_kingery_bulmash_blast_wave_parameters`, `test_sdof_system_and_plastic_resistance`, `test_blast_assessment_pipeline`, `test_blast_bunker_archetype_generation`), expanding verified suite to **82/82 tests (100%)**.
- **Deep Analysis Studio (`src/views/analyze.rs`)**:
  - Added subtab `AnalyzeSubTab::BlastResistantDesign` ("💣 Blast & Explosive Dynamics (UFC/ASCE)").
  - 4 Executive KPI cards: Threat Intensity ($W, R, Z, P_{so}$), Reflected Shock & Impulse ($P_r, t_d, i_r, U_s$), Dynamic SDOF Demands ($\mu, y_{\max}, y_e, \theta$), and UFC Damage Tier (B1-B5).
  - Interactive parameter controls: Charge mass, explosive type, burst type, standoff distance, component archetype, support condition, geometry dimensions, concrete $f_c'$, steel $f_y$, rebar ratio, and target damage level.
  - 2D Vector CAD Canvas: Left side Friedlander blast pressure waveform $P(t)$ with shaded impulse; Right side dynamic SDOF displacement history $y(t)$ with elastic yield limit $y_e$ and peak deflection marker.
  - Complete UFC 3-340-02 & ASCE 59-11 compliance audit matrix.
- **3D Modeling & CAD Viewport (`src/views/build.rs`)**:
  - Added `ModelArchetype::BlastResistantBunker3D` ("🛡️ Blast Protective Bunker (UFC 3-340-02)").
  - Integrated into model selectors and dedicated camera preset (yaw 0.68, pitch 0.36, zoom 1.05).
  - 3D rendering of blast bunker frame, roof diaphragm, and perimeter standoff deflector revetment.
- **Results & Engineering Dossier View (`src/views/results.rs`)**:
  - Added action button `"💣 Blast Dynamics Dossier (.md)"` saving `EigenGraph_Blast_Dynamics_UFC340_Dossier.md`.

## [v0.1.4] - 2026-11-07 — Phase 14: FEMA P-58 Seismic Performance Assessment & Probabilistic Loss Engine (FEMA P-58 / REDi)

### Added
- **FEMA P-58 Next-Generation Seismic Performance & Probabilistic Loss Core Engine (`src/core/fema_p58.rs`)**:
  - Full compliance with **FEMA P-58-1 / ATC-58 (Seismic Performance Assessment of Buildings)**, **Arup REDi™ Rating System**, **ASCE 7-22 / ASCE 41-17**, and **ISO 14040/14044 & EN 15978 (Embodied Carbon CO2e)**.
  - **Component Vulnerability & Lognormal Fragility Functions**:
    - Rigorous lognormal fragility evaluation: $P(DS \ge ds | EDP) = \Phi\left(\frac{\ln(EDP/\theta)}{\beta}\right)$ with median demand capacity $\theta$ and composite dispersion $\beta$.
    - Standard FEMA P-58 component library covering drift-sensitive structural frames (RC special moment joints), drift-sensitive non-structural enclosures (drywall partitions, structural silicone glazed curtain walls), acceleration-sensitive MEP systems (suspended acoustic ceiling grids, seismically braced chilled water piping), and building contents.
  - **Sequential Damage State & Consequence Integration**:
    - Exact damage state probability partitioning: $P(DS = i) = P(DS \ge ds_i) - P(DS \ge ds_{i+1})$.
    - Consequence calculation for Direct Repair Costs ($ USD), Repair Labor (Person-Days), and Embodied Carbon ($kg\text{ CO}_2e$).
  - **Downtime & Business Interruption (BI) Timeline (REDi™ Methodology)**:
    - Critical-path labor synthesis modeling parallel vs serial labor allocation per story:
      $$T_{\text{downtime}} = \max\left(\frac{\text{Labor}}{\text{Workers}_{\text{story}}}\right) \cdot 1.35 + T_{\text{permitting/inspection}}$$
    - Business interruption financial exposure: $\text{Loss}_{\text{BI}} = T_{\text{downtime}} \cdot \text{Revenue}_{\text{daily}}$.
  - **Residual Drift Demolition & Global Collapse Risk (§7.3)**:
    - Demolition probability due to excessive residual drift ($RDR > 0.010\text{ rad}$) per Ramirez & Miranda.
    - Global dynamic collapse fragility under Maximum Considered Earthquake (MCE).
  - **REDi™ Resilience Tier Classification**:
    - Automatic classification into **REDi™ Platinum** ($\le 7$ days downtime, $\le 5\%$ loss), **REDi™ Gold** ($\le 30$ days, $\le 10\%$ loss), **REDi™ Silver** ($\le 60$ days, $\le 20\%$ loss), or **Baseline Code**.
  - **10-Story FEMA P-58 Hospital & Resilience Archetype Generator (`generate_fema_resilience_archetype`)**:
    - Synthesizes a 10-story medical center (132 nodes, 280 frame members, perimeter curtain wall ties).
  - **Markdown Calculation Dossier Generator (`generate_markdown_dossier`)**:
    - Exports comprehensive calculation report detailing REDi compliance, story-by-story loss breakdowns, labor Gantt paths, and carbon footprint.
  - **Unit Testing Suite**: 4 verified test cases (`test_normal_cdf_approximation`, `test_fragility_evaluation`, `test_fema_p58_loss_evaluation`, `test_fema_resilience_archetype`).
- **Deep Analysis Studio (`src/views/analyze.rs`)**:
  - Added subtab `AnalyzeSubTab::FemaP58LossAssessment` ("🏛️ FEMA P-58 Loss & REDi").
  - 4 KPI real-time telemetry cards (Direct Repair Loss, Recovery Downtime, Embodied Carbon, REDi Rating Tier).
  - Multi-parameter interactive controls: Asset replacement value, floor area, story count, story height, site PGA, spectral acceleration $S_a(T_1)$, daily revenue, target REDi tier, and labor limits.
  - 2D Vector CAD canvas: Component fragility curves plot ($P(DS \ge ds | EDP)$ vs EDP) and story repair cost breakdown & labor days horizontal bar chart.
  - Complete FEMA P-58 and REDi performance compliance audit table.
- **3D Modeling & CAD Viewport (`src/views/build.rs`)**:
  - Added `ModelArchetype::FemaP58HospitalArchetype` ("🏥 FEMA P-58 Hospital (10-Story)").
  - Integrated into both model dropdown menus and camera presets (yaw 0.62, pitch 0.34, zoom 0.94).
  - 3D viewport rendering of 10-story hospital frame with highlighted structural elements and perimeter facade ties.
- **Results & Engineering Dossier View (`src/views/results.rs`)**:
  - Added button `"🏛️ FEMA P-58 Dossier (.md)"` saving `EigenGraph_FEMA_P58_Seismic_Loss_Dossier.md`.

---

## [v0.1.3] - 2026-11-07 — Phase 13: Nonlinear Dynamic Direct Time-History Analysis (NL-THA) Engine (ASCE 7-22 / SNI 1726:2019)

### Added
- **Nonlinear Dynamic Direct Time-History Analysis (NL-THA) Core Engine (`src/core/time_history.rs`)**:
  - Full compliance with **ASCE 7-22 Chapter 16 (Nonlinear Response History Analysis)**, **SNI 1726:2019 Pasal 11 (Prosedur Riwayat Respon Non-Linier)**, **NIST GCR 17-917-46 / ATC-114**, and **PEER/TBI Guidelines (2017)**.
  - **Ground Motion Suite & Stochastic Kanai-Tajimi Scaling (§16.2)**:
    - Built-in canonical earthquake records: 1994 Northridge (Sylmar Station, PGA 0.84g), 1995 Kobe (Takatori Station, PGA 0.67g), 1940 El Centro (Array #9, PGA 0.35g), 1999 Chi-Chi Taiwan (TCU068, PGA 0.51g), and 2004 Sumatra Mega-thrust Interface (PGA 0.42g).
    - Synthetic non-stationary acceleration wave generation using Gamma-envelope modulated filtered stochastic processes.
    - Amplitude scale factor $SF$ per ASCE 7-22 §16.2.3 over period range $[0.2 T_1, 1.5 T_1]$.
  - **Hilber-Hughes-Taylor ($\text{HHT}-\alpha$) Implicit Numerical Solver**:
    - Unconditionally stable integration scheme with numerical dissipation controlled by parameter $\alpha \in [-1/3, 0]$ (nominal $\alpha = -0.10$, $\beta = \frac{(1-\alpha)^2}{4} = 0.3025$, $\gamma = \frac{1 - 2\alpha}{2} = 0.60$).
    - Eliminates spurious high-frequency mode chatter while preserving accurate low-frequency structural dynamic response.
  - **Bouc-Wen Differential Hysteresis Restoring Force Model**:
    - Smooth inelastic transitions governed by:
      $$\dot{z} = \dot{u} \left[ A - (\beta_w \operatorname{sgn}(\dot{u}) |z|^n + \gamma_w |z|^n) \right]$$
    - Tangent stiffness matrix Newton-Raphson nonlinear equilibrium solver with convergence tolerance $\epsilon_r \le 10^{-4}$.
  - **Instantaneous Dynamic Energy Balance Integration (ATC-114)**:
    - Simultaneous time integration of Kinetic ($E_K$), Viscous Damping ($E_D$), Elastic Strain ($E_S$), and Inelastic Hysteretic ($E_H$) energy:
      $$E_I(t) = E_K(t) + E_D(t) + E_S(t) + E_H(t)$$
    - Continuous tracking of instantaneous energy balance residual error:
      $$\epsilon_E(t) = \frac{|E_I(t) - (E_K + E_D + E_S + E_H)|}{\max(E_I(t), 1.0)} \le 2.5\%$$
      strictly satisfying NIST GCR 17-917-46 numerical stability bounds.
  - **Multi-Story Dynamic Response Profile Envelopes (§16.4)**:
    - Story-by-story peak lateral displacement, inter-story drift ratio $\theta_i$, story shear $V_{\text{story}}$, and overturning moment $M_{\text{OT}}$ with higher-mode whiplash amplification.
    - Mean inter-story drift check $\theta_{\max} \le 0.020$ per ASCE 7-22 §16.4.1.
    - Base shear lower bound verification $V_b \ge 0.85 V_{\text{ELF}}$ per ASCE 7-22 §16.4.2.
  - **16-Story NL-THA Test Tower Archetype Generator (`generate_nl_tha_tower_archetype`)**:
    - Synthesizes a 60m 16-story tall building (204 nodes, 432 frame members, 8 inelastic hysteretic link elements across lower stories).
  - **Markdown Calculation Dossier Generator (`generate_markdown_dossier`)**:
    - Exports comprehensive professional calculation dossier with code compliance audit matrix, multi-story drift tables, and energy conservation ledger.
  - **Unit Test Suite**: 4 verified test cases (`test_ground_motion_generation`, `test_nonlinear_time_history_evaluation`, `test_energy_balance_conservation`, `test_nl_tha_tower_archetype_generation`).
- **Deep Analysis Studio (`src/views/analyze.rs`)**:
  - Added subtab `AnalyzeSubTab::TimeHistoryAnalysis` ("🌊 NL-THA Time-History").
  - 4 KPI real-time telemetry cards (Peak Roof Disp & Drift, Peak Base Shear, Inelastic Energy Dissipation, Energy Balance Error).
  - Multi-parameter interactive controls: Ground motion record selection, scale factor, time step $\Delta t$, duration, tower geometry, seismic weight, period $T_1$, Rayleigh damping $\xi$, yield coefficient $C_y$, and strain hardening $\alpha_p$.
  - 2D Vector CAD canvas rendering dynamic response traces ($a_g(t)$, $u_{\text{roof}}(t)$) and height vs inter-story drift ratio envelope profile with 2.0% ASCE 7-22 limit line.
  - Complete ASCE 7-22 Chapter 16 and SNI 1726:2019 Pasal 11 regulatory compliance audit table.
- **3D Modeling & CAD Viewport (`src/views/build.rs`)**:
  - Added `ModelArchetype::TimeHistoryTower3D` ("🌊 NL-THA Tower (16-Story)").
  - Integrated into both model dropdown menus and camera presets (yaw 0.55, pitch 0.30, zoom 0.88).
  - 3D viewport rendering of 16-story tower frame with highlighted Bouc-Wen inelastic yielding links.
- **Results & Engineering Dossier View (`src/views/results.rs`)**:
  - Added button `"🌊 NL-THA Dossier (.md)"` saving `EigenGraph_NL_THA_Time_History_Dossier.md`.

---

## [v0.1.2] - 2026-11-07 — Phase 12: Seismic Base Isolation & Energy Dissipation Engine (ASCE 7-22 Ch 17 & 18 / SNI 1726:2019 Pasal 12 & 13)

### Added
- **Seismic Base Isolation & Supplemental Energy Dissipation Core Engine (`src/core/isolation.rs`)**:
  - Full compliance with **ASCE 7-22 Chapter 17 (Seismic Design of Seismically Isolated Structures)**, **ASCE 7-22 Chapter 18 (Seismic Design of Structures with Damping Systems)**, **SNI 1726:2019 Pasal 12 & 13**, and **FEMA P-1051 Chapter 12**.
  - **Lead-Rubber Bearings (LRB) Bilinear Hysteretic Formulation (§17.5)**:
    - Characteristic yield strength: $Q_d = \sigma_{pb} \cdot A_{pb}$ where $\sigma_{pb} = 10.2\text{ MPa}$ shear yield stress of high-purity lead.
    - Post-yield stiffness: $k_d = \frac{G \cdot A_{bonded}}{T_r}$ where $T_r = n_{layers} \cdot t_{layer}$ total bonded rubber thickness.
    - Elastic initial stiffness: $k_u = 10 \cdot k_d$ with yield displacement $D_y = \frac{Q_d}{k_u - k_d}$.
    - Primary shape factor $S_1 = \frac{D_o - d_{pb}}{4 t_r}$ and secondary shape factor $S_2 = \frac{D_o}{T_r}$.
    - Compression modulus $E_c = 6 G S_1^2$ and effective compression modulus $E_c' = \frac{E_c K_{bulk}}{E_c + K_{bulk}}$ ($K_{bulk} \approx 2000\text{ MPa}$).
    - Haringx critical buckling load at zero displacement: $P_{cr0} = \sqrt{\frac{1}{3} P_E P_S}$.
    - Reduced critical buckling capacity at design displacement $D_M$: $P_{cr}(D_M) = P_{cr0} \cdot \left(1 - \frac{D_M}{D_o}\right)$ with safety factor $SF \ge 2.0$.
  - **Friction Pendulum System (FPS) Formulation (§17.5)**:
    - Spherical concave surface kinematics with effective pendulum radius $R_{eff} = R - h_{slider}$.
    - Velocity-dependent sliding friction $\mu = f_{\max} - (f_{\max} - f_{\min}) e^{-a \dot{u}}$.
    - Restoring pendulum stiffness $k_r = \frac{W}{R_{eff}}$ and post-sliding stiffness $K_{eff} = \frac{W}{R_{eff}} + \frac{\mu W}{D}$.
    - Pendulum natural isolation period: $T_M = 2\pi \sqrt{\frac{R_{eff}}{g (1 + \mu \frac{R_{eff}}{D_M})}}$.
  - **Fluid Viscous Dampers (FVD) Supplementary Damping (§18.2 - §18.4)**:
    - Constitutive power law: $F_D = C \cdot \operatorname{sgn}(\dot{u}) |\dot{u}|^\alpha$ with velocity exponent $0.30 \le \alpha \le 1.0$.
    - Energy dissipated per cycle: $E_D = 4 \lambda_m C (\omega D)^\alpha D$ where $\lambda_m = \frac{\sqrt{\pi} \Gamma(1 + \alpha/2)}{\Gamma(1.5 + \alpha/2)}$.
    - Supplemental viscous damping ratio: $\beta_V = \frac{\sum E_{D,j}}{4 \pi E_S}$ where $E_S = \frac{1}{2} M \omega^2 D^2$.
    - Total combined damping: $\beta_{total} = \beta_{inherent} + \beta_V$ with damping coefficient $B_M$ (ASCE 7-22 Table 17.5-1).
  - **MCE_R Iterative Convergence & Accidental Torsion Amplification**:
    - Newton-Raphson / secant iterative convergence for maximum displacement $D_M = \frac{g S_{M1} T_M}{4 \pi^2 B_M}$.
    - Total maximum lateral displacement including accidental torsion per ASCE 7-22 Eq. 17.5-3:
      $$D_{TM} = D_M \left[ 1 + y \left(\frac{12 e}{b^2 + d^2}\right) \right]$$
    - Minimum required seismic moat clear gap: $\delta_{\text{moat}} \ge 1.10 D_{TM}$.
  - **Superstructure Base Shear Reduction (§17.5.4)**:
    - Superstructure factored design base shear: $V_s = \frac{K_M D_M}{R_I}$ (where $R_I \approx 1.5 - 2.0$), yielding over 60-70% base shear reduction compared to conventional fixed-base design.
  - **3D Base-Isolated Hospital Model Archetype Generator (`generate_base_isolated_hospital_archetype`)**:
    - Synthesizes an 8-story essential facility (120 nodes, 12 base isolator elements, spatial frame grid 24m x 16m x 28.8m).
  - **Markdown Calculation Dossier Generator (`generate_markdown_dossier`)**:
    - Exports comprehensive design verification report with KaTeX mathematical formulas, code citations, and limit state verification matrix.
- **Deep Analysis Studio (`src/views/analyze.rs`)**:
  - Added subtab `AnalyzeSubTab::BaseIsolationDesign` ("🛡️ Base Isolation & Dampers").
  - 4 Executive KPI cards: Effective Period $T_M$, Total Displacement $D_{TM}$, System Damping $\beta_{eff}$, and Base Shear Reduction vs Fixed Base.
  - Parameter Studio with interactive controls for isolator technology (LRB, FPS, FVD), seismic demands ($W, S_{M1}, S_{MS}, T_1, R_I$), plan dimensions, and device properties.
  - **2D Vector CAD Blueprint & Dynamic Hysteresis Canvas**:
    - Device cross-section details: LRB steel laminates, rubber layers, and central lead plug; FPS concave dish and articulated slider puck; FVD cylinder, piston rod, and clevis joints.
    - Live force-displacement ($F$ vs $D$) hysteretic dissipation loop with shaded energy area $E_D$ and backbone yield limits.
  - ASCE 7-22 / SNI 1726:2019 regulatory compliance audit table with 6 pass/fail limit checks.
- **3D Modeling & Geometry Studio (`src/views/build.rs`)**:
  - Added `ModelArchetype::BaseIsolatedHospital3D` ("🛡️ Base-Isolated Hospital (8-Story)").
  - Integrated into 3D turntable viewport, camera presets, and element generator.
- **Results Studio (`src/views/results.rs`)**:
  - Added export action `"🛡️ Base Isolation Dossier (.md)"` generating `EigenGraph_Seismic_Base_Isolation_Damper_Dossier.md`.

---

## [v0.1.1] - 2026-11-07 — Phase 11: Special Structural Concrete Shear Walls & Diagonally Reinforced Coupling Beams Engine (ACI 318-19 / SNI 2847:2019)

### Added
- **RC Special Structural Shear Walls & Coupling Beams Engine (`src/core/shear_wall.rs`)**:
  - Full compliance with **ACI 318-19 Chapter 18 (Section 18.10)**, **SNI 2847:2019 Pasal 18.10**, and **NIST GCR 11-917-11 / NEHRP Seismic Design Brief No. 6**.
  - **In-Plane Nominal Shear Strength ($V_n$) (§18.10.4)**:
    - Aspect ratio factor $\alpha_c$ calculation:
      $$\alpha_c = \begin{cases} 0.25, & \frac{h_w}{l_w} \le 1.5 \\ 0.25 - 0.16\left(\frac{h_w}{l_w} - 1.5\right), & 1.5 < \frac{h_w}{l_w} < 2.0 \\ 0.17, & \frac{h_w}{l_w} \ge 2.0 \end{cases}$$
    - Nominal in-plane shear strength: $V_n = A_{cv} \left( \alpha_c \lambda \sqrt{f'_c} + \rho_t f_y \right) \le 0.83 A_{cv} \sqrt{f'_c}$ (with $\phi = 0.75$).
    - Automated enforcement of double curtain web reinforcement when $V_u > 0.17 A_{cv} \lambda \sqrt{f'_c}$ or $h_w / l_w \ge 2.0$.
  - **Dual Boundary Element Trigger Analysis (§18.10.6)**:
    - **Displacement-Based Trigger (§18.10.6.2)**: Evaluates $c \ge \frac{l_w}{600 (\delta_u / h_w)}$ with mandatory minimum design drift ratio $\delta_u / h_w \ge 0.005$.
    - **Stress-Based Trigger (§18.10.6.3)**: Normal compressive stress check $\sigma_{\text{comp}} = \frac{P_u}{A_g} + \frac{M_u (l_w/2)}{I_g} \ge 0.20 f'_c$.
  - **Special Boundary Element (SBE) Geometric & Confinement Detailing**:
    - Horizontal boundary extension length: $b_E \ge \max\left(c - 0.1 l_w, \; \frac{c}{2}\right)$.
    - Out-of-plane lateral buckling thickness: $b \ge \max\left(t_w, \; \frac{h_u}{16}\right)$.
    - Transverse confinement reinforcement ratio per Table 18.10.6.4(f):
      $$\frac{A_{sh}}{s \cdot b_c} \ge \max\left( 0.3 \left(\frac{A_g}{A_{ch}} - 1\right) \frac{f'_c}{f_{yt}}, \; 0.09 \frac{f'_c}{f_{yt}} \right)$$
    - Maximum vertical tie pitch: $s_{\max} = \min\left( \frac{b}{3}, \; 6 d_{b,\text{long}}, \; 150\text{ mm} \right)$.
  - **Diagonally Reinforced Coupling Beams (§18.10.7)**:
    - Classification across aspect ratios: Diagonally Reinforced ($l_n / h < 2.0$ and $V_u \ge 0.33 \lambda \sqrt{f'_c} b_w d$), Conventional Flexural ($l_n / h \ge 4.0$), and Transition ($2.0 \le l_n / h < 4.0$).
    - Diagonal bar inclination angle: $\alpha = \arctan\left(\frac{h - 2 d'}{l_n}\right)$.
    - Nominal shear strength: $V_n = 2 A_{vd} f_y \sin\alpha \le 0.83 \sqrt{f'_c} b_w d$.
    - Confinement hoop cages around individual diagonal bar groups: $A_{sh} \ge 0.09 s b_c \frac{f'_c}{f_{yt}}$.
  - **Wall Pier Axial-Flexural Capacity**:
    - Sliced Whitney stress block ($a = \beta_1 c$) with boundary rebar couple and axial force $P_u$ for design moment $\phi M_n$.
  - **Coupled Core Tower 3D Archetype Generator (`generate_coupled_core_archetype`)**:
    - Synthesizes 12-story 3D structural model with two C-shaped wall piers, central door openings, and diagonally reinforced coupling beams.
  - **Engineering Markdown Dossier Generator (`generate_markdown_dossier`)**:
    - Generates complete calculation report with KaTeX mathematical formulas, code citations, and limit state verification matrix.
- **Deep Analysis Studio (`src/views/analyze.rs`)**:
  - Added subtab `AnalyzeSubTab::ShearWallDesign` ("🏢 RC Shear Walls & Coupling Beams (ACI 318 / SNI 2847)").
  - 4 Executive metric cards: Overall Compliance & Governing DCR, Boundary Element (SBE) Trigger, In-Plane Web Shear $\phi V_n$, and Coupling Beam $\phi V_n$.
  - Parameter Studio with interactive controls for wall geometry, material strengths, applied demands, and coupling beam parameters.
  - 2D Vector CAD Canvas displaying wall plan section with SBE boundary zones, confining tie cages, longitudinal rebar dots, double curtain web mesh, neutral axis indicator, and coupling beam elevation with diagonal X-reinforcement.
  - Comprehensive ACI 318-19 / SNI 2847:2019 regulatory compliance audit table.
- **CAD Viewport Modeling Studio (`src/views/build.rs`)**:
  - Added `ModelArchetype::CoupledShearWallCore3D` ("🏢 Coupled Shear Wall Core (12-Story)").
  - 3D Viewport renders 12-story coupled shear wall tower with vertical wall piers, floor spandrels, and central coupling beams.
- **Results View Disk Exporters (`src/views/results.rs`)**:
  - Added export action `🏢 RC Shear Wall Dossier (.md)` generating `EigenGraph_RC_Shear_Wall_Coupling_Beam_Dossier.md`.

---

## [v0.1.0] - 2026-11-07 — Phase 10: Prestressed & Post-Tensioned Concrete Engine (ACI 318-19 / SNI 2847:2019)

### Added
- **Prestressed & Post-Tensioned Computational Engine (`src/core/prestressed_concrete.rs`)**:
  - Full compliance with **ACI 318-19 Chapter 24**, **SNI 2847:2019 Pasal 24**, **AASHTO LRFD Section 5**, and **PCI Design Handbook (8th Edition)**.
  - **Parametric Tendon Profiling**:
    - Parabolic draped continuous profile with midspan and end eccentricities: $e(x) = e_{mid} - 4(e_{mid} - e_{end})(x/L - 0.5)^2$.
    - Harped 2-point depressed profile with adjustable hold-down stations.
    - Straight eccentric profile with constant eccentricity.
    - Equivalent upward balancing load calculations: $w_{bal} = \frac{8 P_{eff} (e_{mid} - e_{end})}{L^2}$.
  - **Prestress Losses Engine**:
    - **Immediate Losses**:
      - Curvature & wobble friction loss: $\Delta f_{pF}(x) = f_{pj} [1 - \exp(-(\mu \alpha + K x))]$.
      - Anchorage seating draw-in slip: $\Delta f_{pA} = \frac{\Delta_{anc} E_p}{L_{set}}$.
      - Concrete elastic shortening: $\Delta f_{pES} = \frac{N-1}{2N} \frac{E_p}{E_{ci}} f_{cgp}$ (post-tensioned) or $\frac{E_p}{E_{ci}} f_{cgp}$ (pre-tensioned).
    - **Long-Term Time-Dependent Losses**:
      - Concrete creep loss: $\Delta f_{pCR} = K_{cr} \frac{E_p}{E_c} (f_{cgp} - f_{cds})$.
      - Concrete shrinkage loss: $\Delta f_{pSH} = 8.2 \times 10^{-6} K_{sh} E_p (1 - 0.06 V/S)(100 - RH)$.
      - Steel strand relaxation: $\Delta f_{pRE} = [K_{re} - J(\Delta f_{pSH} + \Delta f_{pCR} + \Delta f_{pES})] C$.
      - Total effective prestress: $P_{eff} = A_{ps} f_{se}$.
  - **Concrete Fiber Stresses & Serviceability Verification**:
    - Initial transfer stage stresses ($\sigma_{top,i}, \sigma_{bot,i}$) vs allowable compression ($0.60 f'_{ci}$) and tension ($0.25 \sqrt{f'_{ci}}$).
    - Service limit state stresses ($\sigma_{top,s}, \sigma_{bot,s}$) vs sustained compression ($0.45 f'_c$) and tensile limits.
    - ACI 318-19 Table 24.5.2.1 Classification: Class U (Uncracked), Class T (Transition), Class C (Cracked).
    - Cracking moment: $M_{cr} = S_b [f_r + P_{eff}/A + P_{eff} e / S_b]$.
  - **Ultimate Flexural & Shear Capacities**:
    - Prestressing steel stress $f_{ps}$ at nominal flexural strength per ACI 318-19 Eq. 20.3.2.3.1.
    - Equivalent rectangular Whitney compression block depth $a$ and neutral axis $c$.
    - Flexural capacity $\phi M_n$ and minimum flexure requirement ($\phi M_n \ge 1.2 M_{cr}$).
    - Concrete shear resistance: flexure-shear cracking $V_{ci}$ and web-shear cracking $V_{cw}$, with stirrup reinforcement capacity $V_s$ and design strength $\phi V_n$.
  - **Camber & Deflection Analytics**:
    - Upward prestress camber $\Delta_{p,i}$, self-weight downward deflection $\Delta_{sw}$, net transfer camber, and long-term camber via PCI Martin Multipliers.
  - **Bridge Archetype Generator (`generate_bridge_archetype_elements`)**:
    - Generates complete 3D structural model with precast AASHTO girders, transverse RC diaphragms, and 3D parabolic tendon runs.
  - **Markdown Design Dossier Generator (`generate_markdown_dossier`)**:
    - Formats comprehensive engineering calculation reports with KaTeX math, tables, and regulatory compliance status.
- **Deep Analysis Studio (`src/views/analyze.rs`)**:
  - Added `AnalyzeSubTab::PrestressedDesign` ("🪢 PT Concrete (ACI 318)").
  - 4 Metric cards: Overall Compliance & Governing DCR, Effective Prestress & Total Losses, Flexural Strength $\phi M_n$, and Service Class & Camber.
  - Real-time 2D Vector Canvas rendering girder elevation, neutral axis, and parabolic tendon trajectory with anchor plates.
  - Prestress losses breakdown, fiber stress checks table, and code compliance audit.
- **CAD Viewport Modeling Studio (`src/views/build.rs`)**:
  - Added `ModelArchetype::PrestressedGirderBridge3D` ("🌉 Prestressed Bridge (30m PT Girder)").
  - 3D Viewport renders precast I-girders, transverse diaphragms, and 3D internal parabolic prestressing cables.
- **Results View Disk Exporters (`src/views/results.rs`)**:
  - Added export action `🪢 Prestressed PT Dossier (.md)` generating `EigenGraph_Prestressed_Concrete_Dossier.md`.

---

## [v0.0.9] - 2026-11-06 — Phase 9: Modeling & Advanced Computational Geometry Engine

### Added
- **Green's Theorem Arbitrary Cross-Section Property Integrator (`src/core/geometry_engine.rs`)**:
  - Exact boundary line integrals for arbitrary 2D closed planar polygons (solid, hollow, asymmetric):
    - Area: $A = \frac{1}{2} \sum (x_i y_{i+1} - x_{i+1} y_i)$
    - Centroids: $\bar{x} = \frac{1}{6A} \sum (x_i + x_{i+1}) (x_i y_{i+1} - x_{i+1} y_i), \quad \bar{y} = \frac{1}{6A} \sum (y_i + y_{i+1}) (x_i y_{i+1} - x_{i+1} y_i)$
    - Moments of Inertia: $I_{xx0} = \frac{1}{12} \sum (y_i^2 + y_i y_{i+1} + y_{i+1}^2) (x_i y_{i+1} - x_{i+1} y_i), \quad I_{yy0} = \frac{1}{12} \sum (x_i^2 + x_i x_{i+1} + x_{i+1}^2) (x_i y_{i+1} - x_{i+1} y_i)$
    - Product of Inertia: $I_{xy0} = \frac{1}{24} \sum (x_i y_{i+1} + 2 x_i y_i + 2 x_{i+1} y_{i+1} + x_{i+1} y_i) (x_i y_{i+1} - x_{i+1} y_i)$
    - Parallel axis theorem centroidal transfer: $I_{xx} = I_{xx0} - A \bar{y}^2, \quad I_{yy} = I_{yy0} - A \bar{x}^2, \quad I_{xy} = I_{xy0} - A \bar{x} \bar{y}$
    - Principal Moments of Inertia ($I_1, I_2$) and Principal Orientation Angle $\theta_p$:
      $$\theta_p = \frac{1}{2} \operatorname{atan2}(-2 I_{xy}, \; I_{xx} - I_{yy})$$
    - Radii of gyration ($r_x, r_y$), elastic section moduli ($S_x, S_y$), sliced numerical plastic section moduli ($Z_x, Z_y$), polar moment ($J$), and Saint-Venant torsional constant ($J_t$).
  - Standard parametric polygon generators for Wide-Flange (I-Shape), Channel (UNP), Angle (L-Shape), and T-Shape profiles.
- **Parametric Spatial Structure Generator Wizard (`ParametricSpatialWizard`)**:
  - **3D Double-Layer Space Truss (MERO Octet Lattice)**: Parametric orthogonal two-way top/bottom chord grid with diagonal pyramidal web bracing and perimeter support restraints.
  - **3D Geodesic Lattice Dome (Schwedler Dome)**: Spherical geometry subdivision generating hoop rings, meridional ribs, and diagonal triangulating ties with crown apex convergence.
  - **Hyperbolic Paraboloid Ruled Shell (Hypar Saddle / Inverted Umbrella)**: Doubly-curved ruled surface generation ($z = 4c \cdot \xi \cdot \eta$) with orthogonal straight-line structural framing and 4-node quad shell panel meshing.
  - **Multi-Story Building Frame with Core Walls**: Parametric multi-story 3D building tower with columns, floor beams, and central concrete shear wall shell panels.
- **Topological Mesh Operations & Cleaners (`MeshTopologyEngine`)**:
  - Distance-based node consolidation: merges duplicate vertices within $\varepsilon_{\text{tol}}$ tolerance and remaps 1D beam and 2D shell element connectivity.
  - Certified Wavefront 3D OBJ mesh exporter (`export_to_obj`) and AutoCAD 3D DXF exporter (`export_to_dxf_3d`).
  - Automated computational geometry markdown dossier generator (`generate_markdown_dossier`).
- **Interactive 3D Viewport Modeling Studio in Build View (`src/views/build.rs`)**:
  - Added `SidebarTab::Geometry` ("📐", "Geometry & Wizard") to the CAD activity bar.
  - Integrated Parametric Generator Wizard with interactive sliders for span dimensions, divisions, radius, rings, and stories.
  - Integrated Green's Theorem Section Integrator Studio with 2D vector cross-section canvas preview, centroid crosshair reticle, and live structural section properties table.
  - Added 4 new spatial archetypes to 3D Viewport Top Ribbon and camera presets.
- **Results View Disk Exporters (`src/views/results.rs`)**:
  - Added export action `📐 Spatial Geometry Dossier (.md)` generating `EigenGraph_Computational_Geometry_Dossier.md`.
  - Added export action `🧊 Wavefront 3D (.obj)` generating `EigenGraph_Spatial_Truss.obj`.

---

## [v0.0.8] - 2026-11-06 — Phase 8: Composite Steel-Concrete Beam & Slab Design (AISC 360-16 / SNI 1729:2020)

### Added
- **AISC 360-16 Chapter I & SNI 1729:2020 Pasal I Composite Beam Design Engine (`src/core/composite.rs`)**:
  - **Headed Shear Stud Nominal Strength ($Q_n$)**:
    $$Q_n = \min\left(0.5 A_{sa} \sqrt{f'_c E_c}, \; R_g R_p A_{sa} F_u\right)$$
    Accounting for deck geometry reduction factors $R_g$ and $R_p$ across perpendicular and parallel ribs per AISC Eq. I8-1.
  - **Effective Slab Flange Width ($b_{\text{eff}}$)**:
    $$b_{\text{eff}} = \min\left(\frac{L}{4}, \; S\right)$$
    Per AISC 360-16 Section I3.1.1 for interior beams with span $L$ and beam center-to-center spacing $S$.
  - **Plastic Neutral Axis (PNA) Tracking & Plastic Moment Strength ($M_n$)**:
    - Complete plastic stress distribution analysis across concrete compression zone $C_c = 0.85 f'_c b_{\text{eff}} a$, shear stud force $\sum Q_n$, and steel tensile/compressive zones.
    - Automated detection and equilibrium calculation across 3 distinct cases:
      - **Case 1 (PNA in concrete slab)**: $a \le t_c$, entire steel section in pure tension.
      - **Case 2 (PNA in top steel flange)**: Concrete in compression, portion of top flange in compression, rest in tension.
      - **Case 3 (PNA in steel web)**: Concrete and top flange in compression, web depth in tension/compression equilibrium.
    - Design flexural capacity $\phi M_n$ with LRFD resistance factor $\phi_b = 0.90$.
  - **Degree of Composite Action Check**:
    $$\text{Composite Action} = \frac{\sum Q_n}{C_{\text{max}}} \times 100\% \ge 25\%$$
    Enforces AISC 360-16 minimum threshold of 25% composite interaction.
  - **Unshored Construction Stage Wet Concrete Stability**:
    - Evaluates wet concrete dead load and construction live load prior to concrete curing.
    - Verifies bare steel section flexural resistance $\phi M_n \ge M_{u,\text{const}}$ to prevent lateral-torsional buckling or plastic failure during pouring.
  - **Lower-Bound Effective Moment of Inertia ($I_{\text{eff}}$) & Serviceability Deflections**:
    $$I_{\text{eff}} = I_s + \sqrt{\frac{\sum Q_n}{C_{\text{max}}}} \left(I_{\text{tr}} - I_s\right)$$
    - Live load deflection check: $\Delta_{\text{LL}} \le L/360$.
    - Long-term creep deflection check (accounting for sustained slab dead load): $\Delta_{\text{total}} \le L/240$.
- **Interactive AISC Composite Beam Studio in Analyze View (`src/views/analyze.rs`)**:
  - Added new sub-tab `AnalyzeSubTab::CompositeDesign` (`🥞 AISC Composite`).
  - 4 Executive Metric Cards: Design Capacity ($\phi M_n$), DCR Flexure ratio, Composite Action percentage, and Live Load Deflection ($\Delta_{\text{LL}}$ vs. $L/360$).
  - Control Toolbar: Interactive configuration for span length $L$, beam spacing $S$, wide-flange steel dimensions ($d, b_f, t_f, t_w, F_y$), concrete slab thickness $t_c$, deck rib height $h_r$, $f'_c$, shear stud diameter/quantity, unshored construction toggle, and applied moment/live loads.
  - Dual Vector Visualizer:
    1. *Left*: 2D CAD cross-section detailing showing hatched concrete slab, trapezoidal metal deck ribs, headed shear studs, W-beam profile, and colored dashed line tracking the exact PNA elevation.
    2. *Right*: Plastic Stress Distribution block diagram and Deflection Gauge comparing $\Delta_{\text{LL}}$ against $L/360$.
  - Comprehensive AISC limit states verification table auditing flexure, shear stud capacity, minimum composite action, unshored construction stage, and serviceability creep deflection.
- **AISC 360-16 Composite Beam Markdown Dossier Export (`generate_markdown_dossier`)**:
  - Added one-click export button `🥞 AISC Composite Dossier (.md)` in Results View generating `AISC360_Composite_Beam_Audit.md`.

---

## [v0.0.7] - 2026-11-06 — Phase 7: Wind Engineering & Computational Aero-Dynamics per ASCE 7-22 / SNI 1727:2020

### Added
- **ASCE 7-22 & SNI 1727:2020 Computational Wind Engineering Engine (`src/core/wind.rs`)**:
  - **Exposure Categories & Terrain Profiles**: Implemented Exposure B (urban/suburban), Exposure C (open terrain), and Exposure D (unobstructed coastal) with terrain power-law constants ($\alpha$, $z_g$, $c_{\text{turb}}$) per Table 26.11-1.
  - **Velocity Pressure Exposure Coefficient ($K_z$) & Mean Roof Pressure ($q_h$)**:
    $$K_z = 2.01 \left( \frac{\max(z, 4.5)}{z_g} \right)^{2/\alpha}, \quad q_z = 0.613 K_z K_{zt} K_d K_e V^2 \; (\text{Pa})$$
    Formulated velocity pressure profiles factoring ground elevation $K_e$, wind directionality $K_d = 0.85$, and topographic factor $K_{zt}$.
  - **Dynamic Gust Effect Factor ($G_f$) for Flexible Structures**:
    - Formulated background factor $Q$ and resonant factor $R$ accounting for turbulent integral length scale $L_{\bar{z}}$, damping $\beta$, and aerodynamic admittance $R_h, R_b$.
    - Unified rigid ($G = 0.85$ for $f_1 \ge 1\text{ Hz}$) and flexible structure formulation ($f_1 < 1\text{ Hz}$) per ASCE 7-22 Section 26.11.
  - **Directional MWFRS Design Lateral Pressures & Story Shear Envelopes**:
    - Windward pressure: $p_{\text{windward}} = q_z G C_p$ ($C_p = 0.80$).
    - Leeward pressure: $p_{\text{leeward}} = q_h G C_p$ ($C_p = -0.50$ to $-0.30$ based on $L/B$).
    - Internal pressure variations with $GC_{pi} = \pm 0.18$ (Enclosed) and $\pm 0.55$ (Partially Enclosed).
    - Multi-story tributary shear aggregation $V_w(z) = \sum p_{\text{net}} A_{\text{trib}}$ and base overturning moment $M_{\text{OTM}} = \sum F_i z_i$.
  - **Dynamic Occupant Comfort & Vortex Shedding Acceleration (ISO 10137 / ASCE 7-22 CC)**:
    - Peak along-wind dynamic acceleration: $a_{\text{along}} = g \cdot \frac{3 \sigma_x \cdot (2 \ln(3600 f_1))^{1/2}}{M_{\text{gen}}}$ (milli-g).
    - Cross-wind vortex shedding acceleration incorporating reduced velocity $V_r = \frac{V}{f_1 B}$.
    - Resultant acceleration vs. standard occupant comfort limit ($20\text{ mg}$ for 10-year MRI wind per ISO 10137).
  - **Lateral Governing Demand Comparison**: Automated comparison of total wind base shear $V_w$ against seismic base shear $V_s$ to identify governing lateral resistance mechanism.
- **Interactive ASCE 7 Wind Engineering Dashboard in Analyze View (`src/views/analyze.rs`)**:
  - Added new sub-tab `AnalyzeSubTab::WindEngineering` (`🌪️ ASCE 7 Wind`).
  - 4 Executive Metric Cards: Basic Wind Speed ($V$), Mean Roof Pressure ($q_h$), Wind Base Shear ($V_w$ and $M_{\text{OTM}}$), and Occupant Comfort Acceleration ($a_{\text{res}}$ vs. ISO 10137 limit).
  - Control Toolbar: Real-time adjustments for wind speed (m/s), exposure category, building enclosure, building dimensions ($H \times B \times L$), number of stories, and fundamental period $T_1$.
  - Dual Vector Visualizer:
    1. *Left*: Elevation Velocity Pressure Profile $q_z(z)$ with CAD building silhouette and windward pressure arrows scaled by height.
    2. *Right*: Occupant Acceleration Bar Chart (Along-wind, Cross-wind, Resultant vs ISO 10137 limit) and Wind ($V_w$) vs. Seismic ($V_s$) base shear envelope comparison.
  - Story-by-story wind force schedule table displaying $K_z$, $q_z$, windward/leeward pressures, tributary story forces, and cumulative shear $V_x(z)$.
- **Official Wind Engineering Dossier Export (`generate_markdown_dossier`)**:
  - Added one-click export button `🌪️ ASCE 7 Wind Dossier (.md)` in Results View generating `ASCE7_Wind_Engineering_Dossier.md`.

---

## [v0.0.6] - 2026-11-06 — Phase 6: Steel Connection Design & AISC 360-16 / SNI 1729:2020 Limit States Engine

### Added
- **AISC 360-16 & SNI 1729:2020 Steel Connection Limit States Engine (`src/core/connection.rs`)**:
  - **Bolt Group Shear Rupture**: Formulated nominal bolt shear capacities ($F_{nv} A_b$) for ASTM A325-N/X, A490-N/X, and ISO Class 8.8 / 10.9 fasteners per AISC 360-16 Table J3.2.
  - **Bolt Bearing and Tearout**: Evaluated clear distance $l_c$ across edge and interior pitch spaces, calculating governing bearing resistance $R_n = \min(1.2 l_c t F_u, 2.4 d_b t F_u)$ per Section J3.10.
  - **Block Shear Rupture (AISC 360 Section J4.3 / SNI 1729 Section J4.3)**:
    $$R_n = \min \left( 0.60 F_u A_{nv} + U_{bs} F_u A_{nt}, \; 0.60 F_y A_{gv} + U_{bs} F_u A_{nt} \right) \quad (\phi = 0.75, \; U_{bs} = 1.0)$$
  - **Plate Gross Shear Yielding & Net Shear Rupture**: Sized connection plates for shear yield ($0.60 F_y A_g$) and net shear fracture ($0.60 F_u A_{nv}$).
  - **Double Fillet Weld Shear Resistance**: Formulated E70XX/E80XX weld metal shear capacity across effective throat $t_e = 0.707 w$ ($R_n = 0.60 F_{EXX} A_{we}$).
- **AISC 358-16 / SNI 7860:2020 4E Extended End-Plate Moment Connection (`evaluate_extended_end_plate`)**:
  - Implemented yield-line mechanism parameter $Y_p$ for 4E unstiffened extended end-plates:
    $$Y_p = \frac{b_p}{2} \left[ h_1 \left(\frac{1}{p_{fi}} + \frac{1}{s}\right) + h_0 \left(\frac{1}{p_{fo}}\right) \right] + \frac{2}{g} \left[ h_1 (p_{fi} + s) + h_0 p_{fo} \right]$$
  - Flexural design moment capacity: $\phi M_n = \phi_b F_{yp} t_p^2 Y_p$ ($\phi_b = 0.90$).
  - Evaluated bolt tension demands in tension flange group and gravity shear in compression zone bolts.
- **Column Panel Zone Shear & Web Stiffener Audit (AISC 360 Section J10)**:
  - Formulated column panel zone shear strength:
    $$R_n = 0.60 F_y d_c t_w \left[ 1 + \frac{3 b_{cf} t_{cf}^2}{d_b d_c t_w} \right] \quad (\phi = 0.90)$$
  - Automated calculation of required column web doubler plate thickness ($t_{\text{doubler}} = \frac{V_{pz} - \phi R_n}{0.60 \phi F_y d_c}$).
  - Evaluated Column Web Local Yielding ($\phi R_n = 1.0 F_{yw} t_w (5k + l_b)$) and Web Local Crippling, automatically assessing transverse continuity plate requirements.
- **Interactive Steel Connection CAD Blueprint & DCR Dashboard in Analyze View (`src/views/analyze.rs`)**:
  - Added new sub-tab `AnalyzeSubTab::SteelConnection` (`🔩 Steel Connections`).
  - Integrated 4 executive summary cards: Governing DCR, Critical Limit State, Fastener Configuration, and Panel Zone Audit.
  - Controls toolbar for connection typology, bolt grades, bolt diameter, plate thickness, and factored forces ($V_u, M_u$).
  - Dual Vector Visualizer:
    1. *Left*: 2D Elevation Blueprint showing column profile, beam flanges/web, end-plate/shear tab, tension/compression bolts, and weld beads.
    2. *Right*: Limit States DCR Utilization horizontal bar chart with color-coded utilization thresholds.
  - Detailed Limit States Verification Table displaying nominal capacity, $\phi$, design capacity, and safety status.
- **Official Steel Connection Dossier Export (`generate_markdown_dossier`)**:
  - Added one-click export button `🔩 AISC 360 Connection Dossier (.md)` in Results View generating `AISC360_Steel_Connection_Audit.md`.

---

## [v0.0.5] - 2026-11-06 — Phase 5: Geotechnical Engineering, Deep Foundations & Soil-Structure Interaction (SSI)

### Added
- **Winkler Subgrade Reaction & 6-DOF Foundation Spring Matrix (`WinklerSpringMatrix`, `SoilLayer`, `SoilType`)**:
  - Implemented the Bowles / Vesic elastic subgrade reaction formulation in `src/core/geotech.rs` for spread and mat foundations.
  - Formulated equivalent 6-DOF foundation stiffness matrix:
    - Translational vertical stiffness: $K_z = k_s \cdot B \cdot L$ (kN/m).
    - Translational horizontal shear stiffness: $K_x = K_y = 0.82 \cdot K_z$ (kN/m).
    - Rocking rotational stiffness about primary axes: $K_{\theta x} = k_s \cdot \frac{B \cdot L^3}{12}$, $K_{\theta y} = k_s \cdot \frac{L \cdot B^3}{12}$ (kNm/rad).
    - Torsional rotational stiffness: $K_{\theta z} = 0.65 \cdot k_s \cdot (I_x + I_y)$ (kNm/rad).
  - Built stratigraphy models for 7 standard soil layers: Dense Sand, Medium Dense Sand, Loose Sand, Stiff Cohesive Clay, Medium Stiff Clay, Soft Clay, and Competent Bedrock ($\gamma, c_u, \phi, k_s, E_s, \nu$).
- **Deep Foundation Pile Group Converse-Labarre Efficiency & Biaxial Distribution (`evaluate_pile_group`, `PileElement`, `PileGroupReport`)**:
  - Implemented the Converse-Labarre pile group efficiency formulation:
    $$E_g = 1 - \theta \cdot \frac{(n_x - 1)n_y + (n_y - 1)n_x}{90 \cdot n_x \cdot n_y}, \quad \text{where } \theta = \arctan(d / s)$$
  - Formulated single pile ultimate compressive and uplift capacities ($q_{\text{end}} + q_{\text{skin}}$) per Meyerhof / Tomlinson standards.
  - Evaluated rigorous 2D grid biaxial eccentric load distribution:
    $$P_i = \frac{P_u}{N} \pm \frac{M_{uy} \cdot x_i}{\sum x^2} \pm \frac{M_{ux} \cdot y_i}{\sum y^2}$$
  - Computed lateral subgrade resistance and lateral pile head deflection $\delta_{\text{lat}}$ under tributary horizontal shear.
- **Two-Way Concrete Punching Shear Audit per SNI 2847:2019 / ACI 318-19 Section 22.6 (`audit_punching_shear`, `PunchingShearAudit`)**:
  - Established critical shear perimeter $b_o = 2(c_1 + d) + 2(c_2 + d)$ at $d/2$ from column perimeter.
  - Evaluated governing nominal concrete shear capacity per SNI 2847:2019 Eq. 22.6.5.2:
    $$V_c = \min \left\{ 0.33 \sqrt{f'_c}, \; 0.17 \left(1 + \frac{2}{\beta}\right) \sqrt{f'_c}, \; 0.083 \left(2 + \frac{\alpha_s d}{b_o}\right) \sqrt{f'_c} \right\} \cdot b_o d$$
  - Factored punching shear stress with direct shear and unbalanced eccentric moment transfer:
    $$\nu_u = \frac{V_u}{b_o d} + \frac{\gamma_v M_{unb} c}{J_c}$$
  - Automated safety verdict, demand-capacity ratio ($DCR_{\text{punch}}$), and prescriptive shear stud reinforcement advisories.
- **Veletsos & Meek Dynamic Soil-Structure Interaction (SSI) Modal Period Lengthening (`evaluate_ssi_modal_shift`, `SsiModalShiftReport`)**:
  - Formulated Veletsos & Meek dynamic SSI period lengthening:
    $$\left(\frac{\tilde{T}}{T}\right)^2 = 1 + \frac{K_{\text{fixed}}}{K_h} + \frac{K_{\text{fixed}} h^2}{K_r}$$
  - Evaluated ASCE 7-22 Chapter 19 foundation radiation and hysteretic damping $\beta_{\text{ssi}}$.
  - Derived design base shear reduction allowance $(1 / (\tilde{T}/T)^{0.85})$ and lateral drift amplification.
- **Interactive Geotechnical & SSI Dashboard in Analyze View (`src/views/analyze.rs`)**:
  - Added new sub-tab `AnalyzeSubTab::GeotechSsi` (`🌱 Geotech & SSI`).
  - Integrated 4 executive metric cards: `SUBGRADE MODULUS (ks)`, `CONVERSE-LABARRE (Eg)`, `PUNCHING SHEAR (SNI 22.6)`, and `SSI DYNAMIC SHIFT (T̃/T)`.
  - Added interactive dual visualizer:
    1. 2D Pile Group Plan Layout with cap geometry, column base, and individual pile axial load status colors.
    2. Critical Punching Shear Perimeter $b_o$ with column cross-section, $d/2$ reticles, and stress callouts.
  - Added 6-DOF Winkler Spring Matrix summary and individual pile biaxial load/deflection schedule table.
- **Exportable Geotechnical & SSI Calculation Dossier (`generate_markdown_dossier`)**:
  - Produces publication-ready Markdown calculation sheets with LaTeX equations, spring matrices, pile schedules, and SNI 2847 verification tables.
  - Added one-click export button `🌱 Geotech & SSI Dossier (.md)` in Results View (`src/views/results.rs`).

---

## [v0.0.4] - 2026-11-06 — Phase 4: Advanced Seismic & Pushover Analysis (ASCE 41-17 / ATC-40)

### Added
- **Capacity Spectrum Method Engine (`PushoverEngine`, `CapacitySpectrum`, `InelasticDemandSpectrum`)**:
  - Implemented the complete ATC-40 / ASCE 41-17 Capacity Spectrum Method in `src/core/pushover.rs`.
  - Formulated conversion of Base Shear vs Roof Displacement $(V_b, D_{\text{roof}})$ into Acceleration-Displacement Response Spectrum ($ADRS$) format $(S_a, S_d)$ using modal participation factor $\Gamma_1$ and modal mass coefficient $\alpha_1$:
    $$S_d = \frac{D_{\text{roof}}}{\Gamma_1 \cdot \phi_{\text{roof}, 1}}, \quad S_a = \frac{V_b / W}{\alpha_1}$$
  - Synthesized 5% damped elastic design response spectrum per SNI 1726:2019 / ASCE 7-22 ($S_s, S_1, F_a, F_v, S_{DS}, S_{D1}, T_0, T_s$).
  - Derived equivalent hysteretic viscous damping $\beta_{\text{eff}} = \beta_0 + \kappa \cdot \frac{2}{\pi} \frac{A_y D_p - D_y A_p}{A_p D_p}$ and spectral damping reduction factors $SR_A$ and $SR_V$.
  - Implemented ATC-40 Procedure A iterative solver converging to the **Performance Point** $(S_d^*, S_a^*)$, target displacement $D_t$, and target base shear $V_t$.
- **Performance-Based Earthquake Engineering (PBEE) Classification (`SeismicPerformanceLevel`)**:
  - Automated structural audit against ASCE 41-17 Table 9-6 / FEMA 356 performance levels:
    - `ImmediateOccupancy` (IO): Minor micro-yielding, no residual drift, structure safe for immediate post-earthquake occupancy.
    - `LifeSafety` (LS): Controlled inelastic plastification, wide collapse margin, main structural framing stable under Design Basis Earthquake (DBE).
    - `CollapsePrevention` (CP): Severe structural damage, minimal residual margin, prevents global collapse under Maximum Considered Earthquake (MCE).
    - `CollapseExceeded`: Target displacement exceeds ultimate capacity; structure requires retrofitting or shear wall stiffening.
  - Comprehensive plastic hinge distribution tracking at the Performance Point across Elastic, IO, LS, CP, and Mechanism states.
- **Configurable Lateral Load Patterns (`LateralLoadPattern`)**:
  - Added support for `FirstModeModal` (proportional to fundamental mode shape), `UniformMass` (proportional to floor mass acceleration), and `InvertedTriangular` (ASCE 7 $k$-exponent height distribution).
- **Interactive Dual Vector Visualizer in Analyze View (`src/views/analyze.rs`)**:
  - Integrated side-by-side interactive vector plots:
    1. Base Shear vs Roof Drift capacity curve with target displacement $D_t$ reticle indicator.
    2. ADRS Capacity-Demand Spectrum showing Elastic Demand (red dashed), Inelastic Reduced Demand (amber), Capacity Spectrum (emerald green), and intersecting Performance Point $P^*(S_d^*, S_a^*)$.
  - Added live toolbar controls for Lateral Load Pattern, Soil Site Class (SB, SC, SD, SE), and spectral parameters $S_s, S_1$.
- **Official Exportable ASCE 41 Pushover Calculation Dossier**:
  - Added `generate_markdown_dossier` producing publication-ready Markdown calculation sheets with LaTeX equations, performance metrics, and hinge distribution matrices.
  - Added one-click export button `📉 ASCE 41 Pushover Dossier (.md)` in Results View (`src/views/results.rs`).

---

## [v0.0.3] - 2026-11-06 — Phase 3: Core Non-Linear & Geometry Upgrade (Shell FEA, P-Delta & IFC4 SAM)

### Added
- **2D Mindlin-Reissner Flat Shell / Plate Finite Elements (`ShellElement4N`)**:
  - Implemented 4-node isoparametric quadrilateral flat shell elements in `src/core/model.rs` for reinforced concrete shear walls (*dinding geser*) and floor diaphragms.
  - Formulated combined membrane stiffness ($u, v$ in-plane behavior) and Mindlin-Reissner plate bending ($w, \theta_x, \theta_y$ with transverse shear deformation) plus drilling degree of freedom $\theta_z$, providing 6 degrees of freedom per node (24 DOFs per quad element).
  - Evaluated stiffness and internal stresses using $2 \times 2$ Gauss-Legendre numerical quadrature.
  - Added geometric attribute helpers for shear wall classification (`as_shear_wall`) and exact shell surface area integration.
  - Integrated `pub shells: Vec<ShellElement4N>` into `StructuralModel`.
- **Second-Order Geometric Non-Linearity $P-\Delta$ & $P-\delta$ Solver (`SecondOrderStabilitySolver`)**:
  - Implemented geometric stiffness matrix $\mathbf{K}_g(\mathbf{P})$ in `src/core/solver.rs` accounting for axial load softening/stiffening effects.
  - Formulated tangent stiffness matrix $\mathbf{K}_t = \mathbf{K}_e - \mathbf{K}_g(\mathbf{P})$.
  - Evaluated Euler elastic critical buckling load $P_{\text{cr}} = \frac{\pi^2 E I}{(K L)^2}$ for slender compression columns.
  - Evaluated AISC 360-16 / 360-22 $B_1$ curvature amplification factor:
    $$B_1 = \frac{C_m}{1 - P_u / P_{e1}} \ge 1.0$$
  - Evaluated ASCE 7-22 Section 12.8.7 story drift stability coefficient:
    $$\theta = \frac{P_x \Delta I_e}{V_x h_{sx} C_d} \le \theta_{\max} = \frac{0.50}{\beta C_d} \le 0.25$$
  - Added automated stability classification (`StableLinear`, `PDeltaAmplified`, `CriticalBucklingRisk`, `DynamicPDeltaInstability`).
- **OpenBIM Industry Foundation Classes (IFC4 / IFC4.3) Structural Analysis Model Exporter (`IfcSamExporter`)**:
  - Implemented ISO 16739-1 compliant `.ifc` step-physical text exporter in `src/core/interop.rs`.
  - Serializes `IFCSTRUCTURALANALYSISMODEL`, `IFCSTRUCTURALCURVEMEMBER` (beams and columns with coordinate axes), `IFCSTRUCTURALSURFACEMEMBER` (4-node shear walls and slabs), `IFCSTRUCTURALPOINTCONNECTION` (nodes and boundary conditions), and `IFCMATERIAL` (structural concrete and structural steel).
  - Validated compatibility with Autodesk Revit Structure, Tekla Structures, ArchiCAD, and BlenderBIM.
- **UI Integration in Results View (`src/views/results.rs`)**:
  - Added export trigger button `🏛️ IFC4 SAM (.ifc)` alongside ETABS and SIMBG exports.

---

## [v0.0.2] - 2026-11-06 — Phase 2: Quick Wins (ETABS Interop, PBG/SIMBG & Rebar BBS)

### Added
- **CSI ETABS `.e2k` Native Importer & Exporter (`EtabsE2kExporter`, `EtabsE2kImporter`)**:
  - Implemented complete bidirectional exchange in `src/core/interop.rs` for CSI ETABS text definition files (`.e2k` / `.$et`).
  - Added parser and serializer blocks for `PROGRAM INFORMATION`, `STORIES`, `GRIDS`, `POINT COORDINATES`, `FRAME SECTIONS`, `LINE CONNECTIVITY` (`LINE OBJECTS`), and point/line structural loads.
  - Enables zero-loss structural migration between CSI ETABS v18–v21 and EigenGraph.
- **Indonesian Municipal PBG/SIMBG Technical Calculation Dossier Generator (`PbgReportGenerator`, `PbgProjectMetadata`)**:
  - Implemented automated structural calculation report generator in `src/core/interop.rs` tailored for the Indonesian Ministry of Public Works and Public Housing (PUPR) SIMBG portal under Government Regulation PP No. 16 Tahun 2021.
  - Encoded regulatory compliance audits:
    - **SNI 1726:2019** (Earthquake Resistant Building Design): Inelastic drift limit $\Delta_a = 0.020 h_{sx} / \rho$, P-Delta stability coefficients, modal mass participation ratio $\ge 90\%$.
    - **SNI 2847:2019** (Structural Concrete Requirements): Strength reduction factors ($\phi = 0.90$ flexure, $\phi = 0.75$ shear/torsion, $\phi = 0.65$ tied axial compression), and Strong-Column Weak-Beam flexural capacity ratio $\sum M_{nc} / \sum M_{nb} \ge 1.20$.
    - **SNI 1727:2020** (Minimum Design Loads for Buildings).
  - Generates comprehensive technical dossiers formatted in publication-ready Markdown/PDF with engineering stamp seals, SKA/SKK Utama verification, and project registration metadata.
- **Automated Bar Bending Schedule (BBS) & Rebar Detailing (`RebarBbsDetailer`, `RebarBbsSchedule`)**:
  - Implemented automated rebar cutting schedule and detailing engine in `src/core/interop.rs` in accordance with SNI 2847:2019 Pasal 25.3 / ACI 318-19 Chapter 25.
  - Standardized deformed rebar grades (BJTS 420B: D10, D13, D16, D19, D22, D25) with exact unit weights per meter ($w = 0.006165 \times d_b^2 \text{ kg/m}$).
  - Automatic calculation of development length ($l_d$), seismic standard hooks ($135^\circ$ with $6d_b \ge 75\text{ mm}$ extension), lap splice lengths ($1.3 l_d$ Class B), and total rebar tonnage including scrap allowance.
  - Produces tabular CSV output for procurement, cost estimation (BoQ), and fabrication shops.
- **UI Action Triggers in Results View (`src/views/results.rs`)**:
  - Added dedicated one-click export buttons:
    - `📄 SIMBG Dossier (.md)`
    - `📊 Bar Schedule (.csv)`
    - `🔄 Export ETABS (.e2k)`

---

## [v0.0.1] - 2026-11-06 — Phase 1: Structural Mechanics & Non-Linear Core Engine

### Added
- **Non-Linear Sherman-Morrison & Woodbury Plastic Redistribution Engine (`src/core/nonlinear.rs`)**:
  - Rank-1 matrix perturbation solver computing exact redistribution vector $\Delta \mathbf{N}$ without full stiffness inversion $\mathcal{O}(N^3) \to \mathcal{O}(N^2)$.
  - Redundancy Reserve Ratio ($RRR(\lambda)$) tracking progressive plastic hinge formation.
- **3D Biaxial P-M-M Concrete Interaction Surface (`src/core/concrete.rs`)**:
  - Bresler reciprocal load method and PCA load contour formulation per SNI 2847:2019 and ACI 318-19.
  - Capacity ratio checks across axial-flexural limit states.
- **CQC and SRSS Modal Dynamic Response Combination (`src/core/modal.rs`)**:
  - Complete Quadratic Combination with Der Kiureghian cross-modal correlation coefficients $\rho_{ij}$ accounting for closely spaced modal frequencies.
  - 85% static base shear minimum scaling per SNI 1726:2019 Pasal 7.9.4.1.
- **High-Performance Linear Equation Solvers**:
  - Sparse Cholesky $\mathbf{L}\mathbf{L}^T$ and Preconditioned Conjugate Gradient (PCG) in Compressed Sparse Row (CSR) format.
- **Vector Blueprint Exporter**:
  - Direct CAD-to-Vector generator exporting architectural and structural sheets to SVG and vector PDF.
