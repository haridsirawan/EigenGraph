#!/usr/bin/env bash
set -euo pipefail

MERGED_MODEL_DIR="${1:-${EIGENGRAPH_ML_HOME:-$HOME/ml_runs/eigenthink-4b}/checkpoints/eigenthink-4b-merged}"
OUTPUT_MLC_DIR="${2:-${EIGENGRAPH_ML_HOME:-$HOME/ml_runs/eigenthink-4b}/dist_mlc/EigenThink-Qwen3.5-4B-q4f16_1-MLC}"
R2_BUCKET="${3:-eigengraph-models}"
R2_PREFIX="${4:-eigenthink-4b}"
DO_UPLOAD="${5:-}"

WASM_OUT="${OUTPUT_MLC_DIR}/EigenThink-Qwen3.5-4B-q4f16_1-webgpu.wasm"

echo "==> [1/4] Converting merged Qwen 3.5 4B weights to MLC q4f16_1..."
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
  echo "==> Uploading static EigenThink 4B shards to Cloudflare R2 bucket '${R2_BUCKET}/${R2_PREFIX}'..."
  if command -v wrangler >/dev/null 2>&1; then
    for f in "${OUTPUT_MLC_DIR}"/*; do
      [ -f "${f}" ] || continue
      base="$(basename "${f}")"
      npx wrangler r2 object put "${R2_BUCKET}/${R2_PREFIX}/${base}" \
        --file="${f}" \
        --cache-control="public, max-age=31536000, immutable"
    done
  else
    echo "wrangler CLI not found; upload '${OUTPUT_MLC_DIR}' to s3/r2://${R2_BUCKET}/${R2_PREFIX}/" >&2
    exit 1
  fi
else
  echo "To upload directly to Cloudflare R2 (static model asset host for https://models.eigengraph.net/${R2_PREFIX}/), run:"
  echo "  ./ml/eigenthink/build_mlc_webgpu_4b.sh \"${MERGED_MODEL_DIR}\" \"${OUTPUT_MLC_DIR}\" ${R2_BUCKET} ${R2_PREFIX} --upload"
fi
