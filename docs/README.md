# EigenGraph Documentation Hub

Canonical technical, architectural, security, and user documentation for **EigenGraph (`v1.0.5`)** — the 100% Pure-Rust, 100% Pure WebGPU (`wgpu` + WGSL), 100% Native IFCX (IFC 5 JSON ECS), and 100% Local-First structural and civil BIM platform.

---

## Documentation Directory

### 1. System Architecture, UI & Security
| Document | Scope |
| :--- | :--- |
| [**Architecture Guide (`ARCHITECTURE.md`)**](ARCHITECTURE.md) | Clear separation between **Frontend / Client Presentation** (PWA, `egui` Dynamic Island, WebGPU WGSL), **Local Computational Core** (`src/core/` FEM, EigenGate, EigenFlow, IFCX, DED, V&V), and **Stateless Edge Infrastructure** (Cloudflare Workers, optional R2 weights, external relays). |
| [**Security & Privacy (`SECURITY.md`)**](SECURITY.md) | Zero-trust local-first threat model, SHA-256 provenance chains (`EIGEN-IFCX-COLLAB-1.0`, `S-099`, `S-000`–`S-205`), deterministic 37-tool AI boundaries, CSP/key-handling hygiene, and CI supply-chain / 25 MiB WASM gates. |
| [**Spatial UI Contract (`UI_ARCHITECTURE.md`)**](UI_ARCHITECTURE.md) | Edge-to-edge Living Earth viewport rules, single morphing Liquid Glass Dynamic Island (`Layer 1`–`Layer 5`), 31 Engineering Studio Ribbon Decks, and responsive zero-overflow invariants (`390px` / `768px` / `1280px`). |

### 2. Product Specifications & Roadmaps
| Document | Scope |
| :--- | :--- |
| [**Product Requirements Document (`PRD.md`)**](PRD.md) | Master product specification (`v1.0.5` baseline → `v1.1.0+`), user personas, MoSCoW functional requirements, WASM/performance SLOs, and quality gates. |
| [**Real Earth Roadmap (`REAL_EARTH_ROADMAP.md`)**](REAL_EARTH_ROADMAP.md) | Complete 10-update Hybrid Real Earth 3D BIM & end-to-end engineering progression (`v1.0.4` → `v1.0.5`). |

### 3. Workflows, Verification & AI Training
| Document | Scope |
| :--- | :--- |
| [**User Guide (`USER_GUIDE.md`)**](USER_GUIDE.md) | End-to-end engineering workflows: Living Earth, Fluid BIM authoring, Sparse FEM & EigenGate/EigenFlow audits, DED `S-200`–`S-205`, Open V&V `S-099`, `EigenThink 4B`, and IFCX collaboration. |
| [**OpenSeesPy Verification Fixtures (`../verification/opensees_ref/README.md`)**](../verification/opensees_ref/README.md) | Independent OpenSeesPy reference scripts and `EIGEN-VV-GOLDEN-1.0` fixtures cross-checked by `src/core/vv_suite/`. |
| [**EigenThink 4B ML Pipeline (`../ml/eigenthink/README.md`)**](../ml/eigenthink/README.md) | Dataset generation, 4-bit QLoRA fine-tuning, tool-call evaluation (`37` tools), MLC WebGPU compilation, and optional Cloudflare R2 static shard upload. |
| [**Changelog (`CHANGELOG.md`)**](CHANGELOG.md) | Complete versioned engineering history (`v0.0.1` → `v1.0.5`). |
