#!/usr/bin/env bash
set -euo pipefail

MERGED_MODEL_DIR="${1:-${EIGENGRAPH_ML_HOME:-$HOME/ml_runs/eigenthink-9b}/checkpoints/eigenthink-9b-merged}"
OUTPUT_MLC_DIR="${2:-${EIGENGRAPH_ML_HOME:-$HOME/ml_runs/eigenthink-9b}/dist_mlc/EigenThink-Qwen3.5-9B-q4f16_1-MLC}"
HF_REPO_ID="${3:-haridsirawan/EigenThink}"
DO_UPLOAD="${4:-}"

WASM_OUT="${OUTPUT_MLC_DIR}/EigenThink-Qwen3.5-9B-q4f16_1-webgpu.wasm"

echo "==> [1/4] Converting merged HuggingFace weights to MLC q4f16_1..."
mlc_llm convert_weight \
  "${MERGED_MODEL_DIR}" \
  --quantization q4f16_1 \
  -o "${OUTPUT_MLC_DIR}"

echo "==> [2/4] Generating MLC WebGPU config (conv-template qwen3_5, ctx 8192)..."
mlc_llm gen_config \
  "${MERGED_MODEL_DIR}" \
  --quantization q4f16_1 \
  --conv-template qwen3_5 \
  --context-window-size 8192 \
  -o "${OUTPUT_MLC_DIR}"

echo "==> [3/4] Compiling WebGPU shader library (.wasm)..."
mlc_llm compile \
  "${OUTPUT_MLC_DIR}/mlc-chat-config.json" \
  --device webgpu \
  -o "${WASM_OUT}"

echo "==> [4/4] MLC WebGPU bundle ready at: ${OUTPUT_MLC_DIR}"
echo "    WebGPU .wasm library: ${WASM_OUT}"

if [[ "${DO_UPLOAD}" == "--upload" ]]; then
  echo "==> Uploading bundle to HuggingFace Hub repo: ${HF_REPO_ID}..."
  hf upload "${HF_REPO_ID}" "${OUTPUT_MLC_DIR}" . --repo-type model
else
  echo "To publish to HuggingFace Hub (zero-config target for EigenGraph), run:"
  echo "  hf upload ${HF_REPO_ID} \"${OUTPUT_MLC_DIR}\" . --repo-type model"
fi
