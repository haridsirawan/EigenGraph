# EigenThink — GeoBIM & IFCX Fine-Tuning + MLC WebGPU Pipeline

This directory contains the end-to-end dataset generator, QLoRA fine-tuning script, deterministic tool-call evaluator, and MLC-LLM WebGPU build script for **EigenThink** (`Qwen/Qwen3.5-9B` quantized to `q4f16_1` and hosted on HuggingFace Hub at `https://huggingface.co/haridsirawan/EigenThink`).

EigenGraph loads prebuilt `Qwen3.5-9B-q4f16_1-MLC` automatically with zero user configuration and supports loading your fine-tuned `EigenThink-Qwen3.5-9B-q4f16_1-MLC` bundle from HuggingFace Hub via `/eigenthink weights finetuned` or `?eigenthink_model_url=https://huggingface.co/haridsirawan/EigenThink/resolve/main/` (with automatic prebuilt fallback if offline/404 and IndexedDB caching for 100% local on-device WebGPU inference).

---

## Quickstart: Google Colab / Kaggle One-Click Notebook

If you do not have a local CUDA GPU, upload [`EigenThink_9B_Colab_QLoRA_MLC.ipynb`](EigenThink_9B_Colab_QLoRA_MLC.ipynb) directly to **Google Colab** (A100 40 GB recommended; L4 24 GB supported) or **Kaggle**:

1. Set your `HF_TOKEN` secret in Colab (or sign in interactively when prompted).
2. Run all cells to generate the 34-tool bilingual dataset, train & merge QLoRA on `Qwen/Qwen3.5-9B` (or set `SKIP_FINE_TUNING = True` to immediately compile the base model for smoke testing), compile `q4f16_1` WebGPU shards + `.wasm`, and upload directly to `https://huggingface.co/haridsirawan/EigenThink`.

---

## 1. Out-of-Drive Environment Setup (Mandatory)

Store all virtual environments, HuggingFace caches, datasets, LoRA checkpoints, and compiled MLC shards on local SSD **outside Google Drive** (and outside Git):

```bash
export EIGENGRAPH_ML_HOME="$HOME/ml_runs/eigenthink-9b"
mkdir -p "$EIGENGRAPH_ML_HOME"/{hf_cache,datasets,checkpoints,dist_mlc}
export HF_HOME="$EIGENGRAPH_ML_HOME/hf_cache"
python3 -m venv "$EIGENGRAPH_ML_HOME/.venv"
source "$EIGENGRAPH_ML_HOME/.venv/bin/activate"
pip install -r ml/eigenthink/requirements.txt
```

---

## 2. Generate Bilingual GeoBIM / 34-Tool Dataset

Generates multi-turn supervised fine-tuning pairs (`train.jsonl` and `eval.jsonl`) covering all 34 deterministic Rust tools (`inspect_model`, `run_structural_audit`, `EigenGate`, `EigenFlow`, `Eigen-Fusion`, `batch_bim_commands`, `run_what_if_branch`, `query_force_diagrams`, `manage_3d_measurements`, `IFCXQL`, `IFCX Stack`, `Variant Sets`, `Parametric Sweep`, MEP, Clash, Solar, Daylight, GIS, and CAD/VG layers) in English and Indonesian:

```bash
python3 ml/eigenthink/generate_dataset.py \
  --output-dir "$EIGENGRAPH_ML_HOME/datasets" \
  --count 1200 \
  --seed 42
```

---

## 3. Fine-Tune `Qwen/Qwen3.5-9B` with 4-bit QLoRA

```bash
python3 ml/eigenthink/train_eigenthink_9b_qlora.py \
  --base-model Qwen/Qwen3.5-9B \
  --dataset-dir "$EIGENGRAPH_ML_HOME/datasets" \
  --output-dir "$EIGENGRAPH_ML_HOME/checkpoints/eigenthink-9b-lora" \
  --merged-dir "$EIGENGRAPH_ML_HOME/checkpoints/eigenthink-9b-merged" \
  --epochs 3 \
  --merge
```

---

## 4. Evaluate Deterministic Tool-Calling Accuracy

Validate `<tool_call>` formatting, 34-tool allowlist compliance, `batch_bim_commands`/`run_what_if_branch` envelopes, JSON argument validity, and `<think>` block stripping:

```bash
python3 ml/eigenthink/eval_eigenthink.py \
  --dataset "$EIGENGRAPH_ML_HOME/datasets/eval.jsonl" \
  --model-path "$EIGENGRAPH_ML_HOME/checkpoints/eigenthink-9b-merged"
```

---

## 5. Compile to MLC WebGPU (`q4f16_1`) & Upload to `haridsirawan/EigenThink`

Requires `mlc_llm` and `huggingface_hub` (`hf auth login`):

```bash
./ml/eigenthink/build_mlc_webgpu_9b.sh \
  "$EIGENGRAPH_ML_HOME/checkpoints/eigenthink-9b-merged" \
  "$EIGENGRAPH_ML_HOME/dist_mlc/EigenThink-Qwen3.5-9B-q4f16_1-MLC" \
  haridsirawan/EigenThink
```

Pass `--upload` as a 4th flag when ready to push the compiled MLC weights and `EigenThink-Qwen3.5-9B-q4f16_1-webgpu.wasm` directly to HuggingFace Hub.
