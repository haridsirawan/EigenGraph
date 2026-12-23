# EigenGraph Security, Privacy & Integrity Architecture

EigenGraph is designed around **strict local-first data sovereignty** and **deterministic, cryptographically verifiable engineering outputs**.

---

## 1. Data Sovereignty & Privacy Boundaries

| Data / Artifact | Where It Lives | Transmitted to EigenGraph Servers? |
| :--- | :--- | :--- |
| **BIM Models, `.ifcx` Layers & `.eigen.json` Archives** | User device only (RAM, local filesystem, IndexedDB/Vault) | **Never** (0% cloud project storage) |
| **FEM Results, Code Audits & Vector Sheets (`S-000`–`S-205`)** | Generated locally in Rust/WASM & exported directly to user disk | **Never** |
| **User Gemini API Key (Optional Tier-3 AI)** | Local browser/app settings only | Sent **only** directly from client to Google Gemini API when explicitly invoked by the user |
| **`EigenThink (Qwen 3.5 4B)` Weights** | Cached locally in browser IndexedDB | Read-only fetch from `https://models.eigengraph.net/eigenthink-4b/` (or MLC CDN) only when enabled |
| **Optional Geo / SHM / Collab Endpoints** | User-initiated (`Nominatim`/`Open-Meteo`/`Overpass`, custom `ws://`/`wss://` SHM or collab relay) | Only to user-configured or explicitly queried endpoints |

- **Zero Third-Party Analytics**: EigenGraph embeds no ad trackers, telemetry beacons, or hidden background sync calls.
- **No Credential Commits**: API keys, tokens, and local model checkpoints (`ml/**/*.safetensors`, `*.gguf`, `*.bin`, `.venv/`) are excluded via `.gitignore` and never stored in source control.

---

## 2. Cryptographic Integrity & Engineering Provenance

1. **Tamper-Evident Multi-Discipline Checkpoints (`src/core/ifcx_collab.rs`)**:
   - Every engineering checkpoint (`IfcxCheckpointRecord`) computes a deterministic SHA-256 digest chained to its parent checkpoint (`EIGEN-IFCX-COLLAB-1.0`).
   - `.ifcx-bundle.json` team handover packages validate `format_version` and verify full hash-chain integrity before importing or 3-way merging.
2. **Pure-Vector Deliverable Seals (`src/core/vector_dossier/`, `src/core/ded_engine/`)**:
   - Every exported A3 pure-vector sheet (`S-000`–`S-205`) and Unified Multi-Sheet Dossier Binder embeds a deterministic SHA-256 verification seal bound to the underlying structural/IFCX payload.
3. **Open V&V Trust Certificate (`src/core/vv_suite/sheet_s099_cert.rs`)**:
   - Runs canonical closed-form, sparse parity, SNI/ACI/AISC code, EigenGate, and `OpenSeesPy` golden-fixture (`verification/opensees_ref/golden_cases.json`) benchmarks, sealing Sheet `S-099` with a reproducible SHA-256 manifest hash.

---

## 3. AI Execution & Untrusted Input Guardrails

- **Closed Deterministic Tool Boundary (`src/core/agent_tools/`)**:
  - `EigenThink 4B` and optional Gemini function calls cannot execute arbitrary code, shell commands, or raw DOM/filesystem actions.
  - All AI actions pass through **37 typed, schema-validated Rust tools** with explicit parameter bounds and rollback guards (`batch_bim_commands`, `run_what_if_branch`).
- **Untrusted File Parsing Safety**:
  - All imported `.ifcx`, `.eigen.json`, `.ifcx-bundle.json`, PEER `.at2`/`.csv` accelerograms, and reference PNG/JPEG headers are parsed in memory-safe Pure Rust with explicit size/schema validation and zero unsafe C/C++ parser FFI.
- **Zero Unsafe Native Leaks in WASM**:
  - Blocking OS APIs (`std::process::Command`, `std::thread::spawn`, wall-clock `SystemTime`, direct disk writes) are strictly gated behind `#[cfg(not(target_arch = "wasm32"))]` and routed through `src/core/web_bridge.rs`.

---

## 4. Minimal Supply Chain & CI Enforcement

- **Zero-Bloat Attack Surface**:
  - **0% Raster `image` / codec crates** (eliminating C/Rust image decoder CVEs from runtime WASM).
  - **0% WebGL / GLSL / external map tile SDKs**.
  - **0% Legacy STEP `ISO-10303-21` parsers** in active Spatial workflows.
- **Automated CI Gates (`.github/workflows/deploy.yml`)**:
  - PWA manifest, precache asset, and semantic version parity verification.
  - Full `cargo test --lib` suite and `wasm32-unknown-unknown` target check.
  - Cloudflare Workers hard `< 25 MiB` static asset ceiling check on `trunk build --release` output.

---

## 5. Reporting Security Issues

If you discover a vulnerability in EigenGraph's WASM sandbox, IFCX parser/merger, cryptographic checksum verification, or browser bridge (`index.html` / `src/core/web_bridge.rs`), please report it privately via the repository's GitHub Security Advisory channel (`haridsirawan/EigenGraph`) with reproduction steps and affected commit/version before public disclosure.
