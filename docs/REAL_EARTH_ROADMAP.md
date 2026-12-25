# EigenGraph Real Earth & End-to-End Engineering Roadmap (`v1.0.5`)

This roadmap transitions EigenGraph from a stylized vector globe with overlaid 2D drafting grids into a **production-usable Hybrid Real Earth 3D BIM & Structural Engineering Workstation**.

---

## Core Architectural Direction

1. **Hybrid Real Earth 3D Viewport (Zero API Key Required)**:
   - Live-streamed **Satellite**, **Hybrid (Satellite + Street Labels)**, **Street Map**, and **Topographic Relief** Web Mercator tiles rendered directly inside Pure WebGPU (`wgpu` + WGSL) via a bounded `256×256×96` `Texture2DArray` LRU atlas (`~24 MiB` VRAM).
   - Zero extra image-decoding crates in WebAssembly: tile decoding executes natively in the browser via `createImageBitmap` + offscreen `<canvas>` inside `index.html` (`EigenGraphTileBridge`), keeping WASM safely below the `25 MiB` Cloudflare Workers ceiling.
   - **Pure Vector Offline Fallback**: Users working offline or requesting stylized vector cartography can switch immediately to `PureVectorOffline`.
   - **0% Raster Engineering Deliverables**: All exported A3 construction drawings (`S-200`–`S-205`), calculation sheets (`S-100`–`S-122`), and V&V certificates (`S-099`) remain 100% pure-vector SVG/HTML5 documents sealed with SHA-256 hashes.
2. **Site-First 3D Workflow (No Floating 2D Grid Over Earth)**:
   - Exploring zoomed-in Earth shows real satellite/map imagery, real elevation terrain, and real existing buildings/roads — never a fake 9 km flat apron, fake 6×6 parcel blocks, or an intrusive 2D CAD grid.
   - The 2D CAD drafting grid appears **only** in flat 2D view or when a project site is explicitly anchored and a 2D drafting tool is active (clamped tightly to `±24 m` around the site origin).
   - Full 2D floor plans, elevations, and sections belong in dedicated 2D documentation views separated from free 3D Earth exploration.

---

## 10-Update Progression (`v1.0.4` → `v1.0.5`)

| Update | Milestone | Key Deliverables |
| :---: | :--- | :--- |
| **1/10** | **Real Earth Tile Streaming & Fake-Grid Retirement** *(Done)* | `earth_tiles.rs` quadtree + LRU `96`-layer atlas, `EigenGraphTileBridge` JS decoder (`Satellite`, `Hybrid`, `StreetMap`, `Topographic`, `PureVectorOffline`), `tile_pass.rs` WebGPU `Texture2DArray` WGSL pipeline, retire 9 km flat apron + fake 6×6/4×4 grids + sliding metric grid, gate 2D CAD grid to anchored 2D drafting, add `Real Earth` ribbon tiles and `/basemap` slash command. |
| **2/10** | **Automatic Real-World 3D DEM Terrain Streaming** *(Done)* | `earth_dem_tiles.rs` global AWS Terrarium RGB tile decoder (`33×33` boundary-aligned grids, `128`-tile LRU cache), `EigenGraphTileBridge` DEM extension, seamless anti-crack downward tile skirts, Pass 1 + Pass 2 relief meshing with `TinSurfaceMesh` override priority, live cursor `EL` + slope readout inside Dynamic Island, `3D DEM` / `Relief` ribbon tiles, and `/dem-3d` (`/dem-3d tin`). |
| **3/10** | **Automatic Real-World 3D OSM Buildings, Roads & Waterways** *(Done)* | `earth_osm_tiles.rs` viewport-driven Overpass `z = 15` tile cache (`32`-tile LRU, debounce & rate limiting, cross-tile `way_id` deduplication, ray-cast building pick & parcel-polygon suppression), `EigenGraphTileBridge` Overpass bbox extension, `osm_mesh.rs` hillside-skirted 3D buildings/roofs/roads/bridges/waterways seated accurately on live 3D DEM + casting 2048px shadows, Dynamic Island `OSM` pill, `3D OSM` ribbon toggle, and `/osm-3d`. |
| **4/10** | **Interactive Site Parcel Selection & Auto-Anchor** *(Done)* | `site_parcel.rs` geodetic parcel builder (`build_site_parcel_from_lat_lon`, `build_rectangular_site_parcel`, `build_parcel_from_osm_building`, inward setback envelope, smoothstep cut/fill pad grading, `NS_EG_SITE_PARCEL` IFCX node), parcel-only OSM demolition clearing & restore, click-to-trace polygon overlay on Real Earth (`ear_clip_polygon`), `Pick Site` / `Set Lot` / `Clear Lot` ribbon tiles, Dynamic Island `Lot` pill, and `/site-parcel` slash command. |
| **5/10** | **Clean Earth Exploration HUD & Navigation Polish** *(Done)* | Smooth shortest-arc heading/tilt camera damping (`reset_north_smooth`, `toggle_nadir_tilt_smooth`, `step_camera_transitions`), terrain-elevation-aware ray unprojection & cursor-anchored zoom, native right/middle-drag tilt/orbit, double-click fly-in, `N`/`U` shortcuts, canvas-native metric Scale Bar + Eye Altitude + interactive Compass Rose + `3D`/`2D` tilt pill, live Dynamic Island coordinate/heading chip, `North`/`Tilt 3D` ribbon tiles, and `/compass`. |
| **6/10** | **Dedicated 2D Plan / Elevation / Section Views** *(Done)* | `ortho_2d_view.rs` pure-vector orthographic 2D workspace (`FloorPlan` per `BimLevel` with level-below underlay, `ElevationSouth/North/East/West`, `SectionX/Y` with poché cuts & depth culling), per-view CAD entity scoping (keeping elevation/section/upper-floor annotations off 3D Real Earth), canvas-native top-right switcher & scale bar, `2D Views` ribbon group, `2D Sheets` tray, Dynamic Island sheet pill, and `/view2d`. |
| **7/10** | **Site-Coupled 3D BIM Authoring & Live Shadows** *(Done)* | SNI 1726:2019 `Fa`/`Fv`/`Sds`/`Sd1`/`SDC` auto-coupling driven by real graded-pad/TIN/DEM elevation, parcel GSB setback snapping & violation guardrails on 3D BIM placement, 1-click `build_site_fitted_bim_project` RC frame generator strictly inside the buildable envelope, Dynamic Island `Sds`/`SDC`, `DCR%`, and `GSB` pills, **`Site Frame`** / **`Live DCR`** / **`Sun Study`** ribbon tiles, and `/site-frame` + `/site-shadow`. |
| **8/10** | **End-to-End Structural Analysis & Code Check Flow** *(Done)* | `site_analysis_flow.rs` 1-click *Site → Frame → Solve → Code Audit → Calculation Trace* pipeline with inline prerequisite badges, editable `StructuralDesignOverrides` (`SDL`, `LL`, `R`, `Ie`, `fc'`, `fy`, `Ig_col`, `Ig_beam`, beam end-pin release), formula-backed SNI 1726/1727/2847 `CalcTraceStep` cards, top critical member envelope rows, embedded Calculation Trace drawer inside the Dynamic Island, **`Solve Audit`** / **`Calc Trace`** ribbon tiles, and `/solve-audit`. |
| **9/10** | **Deliverables, Context Site Plan & Persistence Polish** | Stamp real site coordinates, parcel boundary, North arrow, and neighboring footprint context directly into pure-vector A3 Sheet `S-200`–`S-205` deliverables, with reliable local recovery persistence. |
| **10/10** | **`v1.0.5` Milestone Release & Cloudflare Deployment** | Version bump (`Cargo.toml`, `sw.js`, `llms.txt`, `api/capabilities.json`, `Settings`, `CHANGELOG.md`), full parity verification, push to `origin main`, CI WASM budget check (`< 25 MiB`), and live deploy to `eigengraph.net`. |
