# EigenGraph Monorepo ML Lab — Fine-Tuning Qwen 3.5 for IFCX GeoBIM (`WebLLM` + `WebGPU`)

This directory houses Python dataset recipes, LoRA/QLoRA fine-tuning scripts, and MLC-LLM WebGPU conversion configurations for **Qwen 3.5** models (`Qwen/Qwen3.5-0.8B`, `Qwen/Qwen3.5-2B`, `Qwen/Qwen3.5-4B`) targeting deterministic GeoBIM / IFC 5 (IFCX) tool calling in EigenGraph.

## 1. Out-of-Drive Storage Convention (Mandatory)

To prevent Google Drive sync stalls and keep Git history lightweight, store all virtual environments, HuggingFace caches, raw datasets, LoRA checkpoints, and compiled MLC artifacts on a local SSD directory **outside Google Drive** (and outside Git via `.gitignore`):

```bash
export EIGENGRAPH_ML_HOME="$HOME/ml_runs/eigengraph-qwen35"
mkdir -p "$EIGENGRAPH_ML_HOME"/{hf_cache,datasets,checkpoints,dist_mlc}
python3 -m venv "$EIGENGRAPH_ML_HOME/.venv"
source "$EIGENGRAPH_ML_HOME/.venv/bin/activate"
```

## 2. Fine-Tuning Targets & LoRA Merge

- Recommended WebGPU targets (75% Gated DeltaNet linear attention + 25% Gated Full Attention):
  - `Qwen/Qwen3.5-2B` (`q4f16_1`, ~1.6 GB VRAM — balanced speed & VRAM coexistence with `wgpu`)
  - `Qwen/Qwen3.5-4B` (`q4f16_1`, ~3.0 GB VRAM — higher reasoning accuracy for desktop research)
  - `Qwen/Qwen3.5-0.8B` (`q4f16_1`, ~0.8 GB VRAM — rapid smoke-testing)
- After LoRA / QLoRA training against EigenGraph's exported IFCX & deterministic tool trajectories, merge the LoRA adapter back into full HuggingFace weights under `$EIGENGRAPH_ML_HOME/checkpoints/merged_hf/`.

## 3. MLC-LLM WebGPU Conversion & HuggingFace Hub Upload

Compile quantized WebGPU shards (`q4f16_1`) outside the repository:

```bash
mlc_llm convert_weight \
  "$EIGENGRAPH_ML_HOME/checkpoints/merged_hf" \
  --quantization q4f16_1 \
  -o "$EIGENGRAPH_ML_HOME/dist_mlc/Qwen3.5-2B-GeoBIM-q4f16_1-MLC"

mlc_llm gen_config \
  "$EIGENGRAPH_ML_HOME/checkpoints/merged_hf" \
  --quantization q4f16_1 \
  --conv-template qwen3_5 \
  --context-window-size 8192 \
  -o "$EIGENGRAPH_ML_HOME/dist_mlc/Qwen3.5-2B-GeoBIM-q4f16_1-MLC"

mlc_llm compile \
  "$EIGENGRAPH_ML_HOME/dist_mlc/Qwen3.5-2B-GeoBIM-q4f16_1-MLC/mlc-chat-config.json" \
  --device webgpu \
  -o "$EIGENGRAPH_ML_HOME/dist_mlc/Qwen3.5-2B-GeoBIM-q4f16_1-webgpu.wasm"
```

Upload the compiled folder and `.wasm` library to a HuggingFace Hub repository (never commit `.safetensors`, `.bin`, or `.wasm` to Git).

## 4. Connecting Your Fine-Tuned Model in EigenGraph

1. Open **Settings -> Workspace Settings -> AI COPILOT, AGENT MODE & LOCAL WEBLLM (QWEN 3.5)**.
2. Select **WebLLM Local (Qwen 3.5)** as the active AI reasoning engine.
3. Paste your HuggingFace repository URL into **Custom Fine-Tuned MLC Model URL (HuggingFace)** and (optionally) your compiled `.wasm` library URL into **Custom WebGPU .wasm Lib URL**.
4. Click **Load Model in WebGPU** to initialize the browser WebGPU worker and cache weights in IndexedDB for offline GeoBIM inference.
