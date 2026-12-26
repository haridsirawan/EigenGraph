# EigenThink — GeoBIM & IFCX Fine-Tuning + MLC WebGPU Pipeline

This directory contains the end-to-end dataset generator, QLoRA fine-tuning script, deterministic tool-call evaluator, and MLC-LLM WebGPU build script for **EigenThink** (`Qwen/Qwen3.5-4B` quantized to `q4f16_1` and hosted as static read-only model shards on **Cloudflare R2** at `https://models.eigengraph.net/eigenthink-4b/`, with zero user project storage in the cloud).

EigenGraph loads prebuilt `Qwen3.5-4B-q4f16_1-MLC` automatically with zero user configuration and supports loading fine-tuned `EigenThink-Qwen3.5-4B-q4f16_1-MLC` static weights from Cloudflare R2 via `/eigenthink weights r2` (or `finetuned`) or `?eigenthink_model_url=https://models.eigengraph.net/eigenthink-4b/` (with automatic prebuilt fallback and IndexedDB caching for 100% local on-device WebGPU inference).

---

## 1. Out-of-Drive Environment Setup (Mandatory)

Store all virtual environments, model weights, datasets, LoRA checkpoints, and compiled MLC shards on local SSD **outside Google Drive** (and outside Git):

```bash
export EIGENGRAPH_ML_HOME="$HOME/ml_runs/eigenthink-4b"
mkdir -p "$EIGENGRAPH_ML_HOME"/{hf_cache,datasets,checkpoints,dist_mlc}
export HF_HOME="$EIGENGRAPH_ML_HOME/hf_cache"
python3 -m venv "$EIGENGRAPH_ML_HOME/.venv"
source "$EIGENGRAPH_ML_HOME/.venv/bin/activate"
pip install -r ml/eigenthink/requirements.txt
```

---

## 2. Generate Bilingual GeoBIM / Tool Dataset (All 46 Registered Tools)

Covers all **46 deterministic Rust GeoBIM/IFCX tools** synced with `src/core/agent_tools/` (including `query_story_drift_irregularity`, `manage_loads_and_grids`, `control_camera_and_sun`, `control_real_earth`, `manage_site_parcel_and_frame`, `control_ortho_2d_view`, `run_site_code_audit`, `export_site_deliverables`, `run_pareto_value_engineering`, `manage_ifcx_collab_and_bcf`, `run_site_drainage_analysis`, and `manage_site_boreholes_and_viewcube`).

```bash
python3 ml/eigenthink/generate_dataset.py \
  --output-dir "$EIGENGRAPH_ML_HOME/datasets" \
  --count 1200 \
  --seed 42
```

---

## 3. Fine-Tune `Qwen/Qwen3.5-4B` with 4-bit QLoRA

```bash
python3 ml/eigenthink/train_eigenthink_4b_qlora.py \
  --base-model Qwen/Qwen3.5-4B \
  --dataset-dir "$EIGENGRAPH_ML_HOME/datasets" \
  --output-dir "$EIGENGRAPH_ML_HOME/checkpoints/eigenthink-4b-lora" \
  --merged-dir "$EIGENGRAPH_ML_HOME/checkpoints/eigenthink-4b-merged" \
  --epochs 3 \
  --merge
```

---

## 4. Evaluate Deterministic Tool-Calling Accuracy

```bash
python3 ml/eigenthink/eval_eigenthink.py \
  --dataset "$EIGENGRAPH_ML_HOME/datasets/eval.jsonl" \
  --model-path "$EIGENGRAPH_ML_HOME/checkpoints/eigenthink-4b-merged"
```

---

## 5. Compile to MLC WebGPU (`q4f16_1`) & Upload to Cloudflare R2 (`eigengraph-models`)

Requires `mlc_llm` and authenticated `wrangler`:

```bash
./ml/eigenthink/build_mlc_webgpu_4b.sh \
  "$EIGENGRAPH_ML_HOME/checkpoints/eigenthink-4b-merged" \
  "$EIGENGRAPH_ML_HOME/dist_mlc/EigenThink-Qwen3.5-4B-q4f16_1-MLC" \
  eigengraph-models \
  eigenthink-4b
```

Pass `--upload` as a 5th flag when ready to push static compiled MLC weights and `EigenThink-Qwen3.5-4B-q4f16_1-webgpu.wasm` directly to Cloudflare R2 (`https://models.eigengraph.net/eigenthink-4b/`).
