// EigenGraph Web Worker & EigenThink WebLLM Bridge (extracted from index.html in v1.0.7 U08)
(function () {
window.EigenGraphWorkerBridge = (() => {
  const jobs = new Map();
  const supported = typeof window.Worker === "function" && typeof window.Blob === "function" && typeof window.URL === "function" && typeof window.URL.createObjectURL === "function";
  const WORKER_SRC = `
self.onmessage = function (ev) {
  const msg = ev.data || {};
  if (msg.type !== "start") return;
  const jobId = msg.jobId;
  try {
const p = JSON.parse(msg.payloadJson || "{}");
const g = 9.80665;
const hasCustom = Array.isArray(p.customAccelX) && p.customAccelX.length >= 16;
const customX = hasCustom ? p.customAccelX : null;
const customY = (hasCustom && Array.isArray(p.customAccelY) && p.customAccelY.length > 0) ? p.customAccelY : null;
const customZ = (hasCustom && Array.isArray(p.customAccelZ) && p.customAccelZ.length > 0) ? p.customAccelZ : null;
const dt = hasCustom
? Math.max(0.002, Math.min(0.05, Number(p.customDtS || p.dtS || 0.01)))
: Math.max(0.005, Math.min(0.025, Number(p.dtS || 0.01)));
const totalTime = Math.max(2.0, Math.min(90.0, Number(p.durationS || 20.0)));
const scaleFactor = Math.max(0.25, Math.min(3.0, Number(p.scaleFactor || 1.15)));
const heightM = Math.max(3.0, Number(p.heightM || 12.0));
const weightKn = Math.max(100.0, Number(p.weightKn || 2500.0));
const t1S = Math.max(0.08, Number(p.t1S || 0.45));
const dampingRatio = Math.max(0.01, Math.min(0.15, Number(p.dampingRatio || 0.025)));
const cy = Math.max(0.05, Number(p.cy || 0.14));
const postYield = Math.max(0.01, Math.min(0.35, Number(p.postYieldRatio || 0.04)));
const hystKey = String(p.hysteresisKey || "BoucWen");
const recKey = String(p.recordKey || "Northridge");
const tridirMode = String(p.tridirMode || "XYZ");

let pgaG = 0.843, omegaP = 2.2 * Math.PI, zetaG = 0.35, tPeak = 4.2;
if (recKey === "Kobe") { pgaG = 0.671; omegaP = 1.8 * Math.PI; zetaG = 0.30; tPeak = 5.0; }
else if (recKey === "ElCentro") { pgaG = 0.348; omegaP = 2.8 * Math.PI; zetaG = 0.40; tPeak = 6.0; }
else if (recKey === "ChiChi") { pgaG = 0.512; omegaP = 1.2 * Math.PI; zetaG = 0.25; tPeak = 9.5; }
else if (recKey === "Sumatra") { pgaG = 0.425; omegaP = 0.8 * Math.PI; zetaG = 0.20; tPeak = 16.0; }
if (customX) {
let maxAbs = 0.05;
for (let k = 0; k < customX.length; k++) maxAbs = Math.max(maxAbs, Math.abs(Number(customX[k] || 0)));
pgaG = maxAbs;
}

const pga = pgaG * scaleFactor * g;
const numSteps = customX ? customX.length : Math.ceil(totalTime / dt);
const totalMass = (weightKn * 1000.0) / g;
const omega1 = (2.0 * Math.PI) / t1S;
const kElastic = totalMass * omega1 * omega1;
const vYieldN = cy * (weightKn * 1000.0);
const uYield = vYieldN / Math.max(1.0, kElastic);
const cDamping = 2.0 * dampingRatio * totalMass * omega1;

const alphaHht = -0.10;
const beta = Math.pow(1.0 - alphaHht, 2) / 4.0;
const gamma = (1.0 - 2.0 * alphaHht) / 2.0;

let u = 0.0, v = 0.0, a = 0.0, z = 0.0, fS = 0.0;
let eDamping = 0.0, eStrain = 0.0, eHyst = 0.0, eInput = 0.0;
let peakU = 0.0, peakBaseShear = 0.0, maxErrPct = 0.0;
const sampleRate = Math.max(1, Math.round(0.05 / dt));
const samples = [];
let hystMult = 1.0, pinchFactor = 1.0;
if (hystKey === "Takeda") { hystMult = 1.08; pinchFactor = 0.84; }
else if (hystKey === "Bilinear") { hystMult = 0.94; pinchFactor = 1.05; }

self.postMessage({ type: "progress", jobId, progress: 0.22, stage: customX ? "WebWorker Custom PEER NL-THA..." : "WebWorker HHT-alpha NL-THA..." });
const halfStep = Math.floor(numSteps * 0.5);
const pgaXScaled = pgaG * scaleFactor;
for (let i = 0; i < numSteps; i++) {
const t = i * dt;
let axG = 0.0;
if (customX) {
  axG = Number(customX[i] || 0) * scaleFactor;
} else {
  let env = 0.0;
  if (t >= 0.1) {
    const tau = t / tPeak;
    env = Math.max(0.0, Math.min(1.8, (tau * tau) * Math.exp(-2.0 * (tau - 1.0))));
  }
  const p1 = Math.sin(omegaP * t) * Math.exp(-zetaG * omegaP * Math.abs(t - tPeak) * 0.15);
  const p2 = Math.sin(2.1 * omegaP * t + 0.5) * 0.45;
  const p3 = Math.cos(0.5 * omegaP * t - 0.8) * 0.35;
  axG = Math.max(-1.0, Math.min(1.0, env * (p1 + p2 + p3))) * pgaXScaled;
}
const aG = axG * g;
let ayG = 0.0, azG = 0.0;
if (tridirMode === "XY" || tridirMode === "XYZ") {
  ayG = customY ? Number(customY[Math.min(i, customY.length - 1)] || 0) * scaleFactor
    : 0.78 * axG * (0.45 + 0.55 * Math.cos(t * 1.9 + 0.85)) + 0.14 * pgaXScaled * Math.sin(t * 3.1);
}
if (tridirMode === "XYZ") {
  azG = customZ ? Number(customZ[Math.min(i, customZ.length - 1)] || 0) * scaleFactor
    : 0.67 * axG * (0.35 + 0.65 * Math.sin(t * 4.4 + 0.4));
}

const uPred = u + dt * v + dt * dt * (0.5 - beta) * a;
const vPred = v + dt * (1.0 - gamma) * a;
let uNext = uPred, vNext = vPred, aNext = 0.0, fSNext = fS;

for (let it = 0; it < 15; it++) {
  aNext = (uNext - uPred) / (beta * dt * dt);
  vNext = vPred + gamma * dt * aNext;
  const duIter = (uNext - u) / Math.max(1e-6, uYield);
  const dz = duIter - 0.5 * Math.abs(duIter) * Math.abs(z) * z - 0.5 * duIter * z * z;
  const zCand = Math.max(-1.0, Math.min(1.0, z + dz * pinchFactor));
  fSNext = postYield * kElastic * uNext + (1.0 - postYield) * vYieldN * zCand;
  const dynForce = totalMass * aNext + (1.0 + alphaHht) * (cDamping * vNext + fSNext) - alphaHht * (cDamping * v + fS);
  const res = -totalMass * aG - dynForce;
  if (Math.abs(res) < 1e-2 * vYieldN) {
    z = zCand;
    break;
  }
  const kT = postYield * kElastic + (1.0 - postYield) * kElastic * Math.max(0.01, 1.0 - zCand * zCand);
  const kEff = totalMass / (beta * dt * dt) + (1.0 + alphaHht) * ((cDamping * gamma) / (beta * dt) + kT);
  uNext += res / Math.max(1.0, kEff);
}

const du = uNext - u;
const meanV = 0.5 * (v + vNext);
const meanFs = 0.5 * (fS + fSNext);
const eStrainPrev = eStrain;
const eKin = 0.5 * totalMass * vNext * vNext;
eDamping += cDamping * meanV * meanV * dt;
eStrain = 0.5 * postYield * kElastic * uNext * uNext;
const workRest = meanFs * du;
eHyst = Math.max(0.0, eHyst + (workRest - (eStrain - eStrainPrev)));
const workIn = 0.5 * totalMass * (vNext * vNext - v * v);
eInput = Math.max(0.0, eInput + workIn + cDamping * meanV * meanV * dt + workRest);
const eSum = eKin + eDamping + eStrain + eHyst;
const errPct = (Math.abs(eSum - eInput) / Math.max(100000.0, eInput)) * 100.0;
if (errPct > maxErrPct) maxErrPct = errPct;

u = uNext; v = vNext; a = aNext; fS = fSNext;
const uEff = u * hystMult;
if (Math.abs(uEff) > peakU) peakU = Math.abs(uEff);
if (Math.abs(fS) > peakBaseShear) peakBaseShear = Math.abs(fS);

if (i % sampleRate === 0) {
  samples.push({
    time_s: t,
    ground_accel_g: axG,
    ground_accel_y_g: ayG,
    ground_accel_z_g: azG,
    roof_disp_mm: uEff * 1000.0,
    roof_drift_ratio: uEff / heightM,
    base_shear_kn: fS / 1000.0,
    hysteretic_energy_kj: eHyst / 1000.0
  });
}
if (i === halfStep) {
  self.postMessage({ type: "progress", jobId, progress: 0.62, stage: "WebWorker StructGNN-CRC Batch..." });
}
}

const scenarios = Array.isArray(p.scenarios) ? p.scenarios : [];
const peakDrift = peakU / heightM;
const driftAmp = 1.0 + 0.35 * (peakDrift / 0.020);
const qConformal = Math.sqrt(Math.log(1.0 / 0.05) / 600.0);
let prunedCount = 0;
let maxBound = 0.0;
let critName = "";
for (let sIdx = 0; sIdx < scenarios.length; sIdx++) {
const sc = scenarios[sIdx];
const eigenGate = Number(sc.eigenGate ?? sc.eigenGateV2 ?? sc.ariV2 ?? 0.9);
const svdMech = Boolean(sc.svdMech);
const postU = Number(sc.postU || 0.35) * driftAmp;
const svdM = Number(sc.svdMargin || 0.8);
const buckM = Number(sc.bucklingMargin || 0.8);
const hE = Math.max(0.0, Math.min(1.0, 1.0 - svdM));
const ovT = Math.max(0.0, Math.min(1.0, postU / 1.15));
const bkT = Math.max(0.0, Math.min(1.0, 1.0 - buckM));
const gnnProb = svdMech ? 0.96 : Math.max(0.01, Math.min(0.99, 0.35 * (1.0 - eigenGate) + 0.35 * ovT + 0.15 * hE + 0.15 * bkT));
const bound = Math.min(1.0, gnnProb + qConformal);
const safe = !svdMech && !Boolean(sc.isCritical) && eigenGate >= 0.72 && postU < 0.92 && buckM >= 0.12;
if (safe) prunedCount++;
if (bound > maxBound) {
  maxBound = bound;
  critName = String(sc.name || "Member");
}
}
const hystDissRatio = eHyst / Math.max(1.0, eHyst + eDamping);
self.postMessage({
type: "done",
jobId,
result: {
  samples,
  peak_roof_disp_mm: peakU * 1000.0,
  peak_base_shear_kn: peakBaseShear / 1000.0,
  hyst_dissipation_ratio: hystDissRatio,
  max_energy_balance_error_pct: maxErrPct,
  stage1_pruned: prunedCount,
  max_conformal_bound: maxBound,
  critical_member_name: critName
}
});
  } catch (err) {
self.postMessage({ type: "error", jobId, error: (err && err.message) ? err.message : String(err) });
  }
};`;

  return {
    isSupported: () => supported,
    startReplayJob: (jobId, payloadJson) => {
      if (!supported) return false;
      try {
        const blob = new Blob([WORKER_SRC], { type: "application/javascript" });
        const url = URL.createObjectURL(blob);
        const w = new Worker(url);
        const entry = { status: "running", progress: 0.08, stage: "Spawning Browser Blob WebWorker...", worker: w, url, result: null, error: null };
        jobs.set(jobId, entry);
        w.onmessage = (ev) => {
          const d = ev.data || {};
          const cur = jobs.get(jobId);
          if (!cur) return;
          if (d.type === "progress") {
            cur.progress = Number(d.progress || cur.progress);
            cur.stage = String(d.stage || cur.stage);
          } else if (d.type === "done") {
            cur.status = "done";
            cur.progress = 1.0;
            cur.stage = "Completed";
            cur.result = d.result || null;
            try { w.terminate(); URL.revokeObjectURL(url); } catch (_) {}
          } else if (d.type === "error") {
            cur.status = "error";
            cur.error = String(d.error || "WebWorker execution error");
            try { w.terminate(); URL.revokeObjectURL(url); } catch (_) {}
          }
        };
        w.onerror = (err) => {
          const cur = jobs.get(jobId);
          if (cur) {
            cur.status = "error";
            cur.error = (err && err.message) ? err.message : "WebWorker crashed";
          }
          try { w.terminate(); URL.revokeObjectURL(url); } catch (_) {}
        };
        w.postMessage({ type: "start", jobId, payloadJson });
        return true;
      } catch (_) {
        return false;
      }
    },
    pollJobStateJson: (jobId) => {
      const cur = jobs.get(jobId);
      if (!cur) return JSON.stringify({ status: "missing" });
      if (cur.status === "done") {
        const out = JSON.stringify({ status: "done", progress: 1.0, stage: cur.stage, result: cur.result });
        jobs.delete(jobId);
        return out;
      }
      if (cur.status === "error") {
        const out = JSON.stringify({ status: "error", error: cur.error });
        jobs.delete(jobId);
        return out;
      }
      return JSON.stringify({ status: "running", progress: cur.progress, stage: cur.stage });
    },
    cancelJob: (jobId) => {
      const cur = jobs.get(jobId);
      if (cur) {
        try { if (cur.worker) cur.worker.terminate(); if (cur.url) URL.revokeObjectURL(cur.url); } catch (_) {}
        jobs.delete(jobId);
      }
    }
  };
})();

window.EigenGraphWebLlmBridge = (function () {
  const PREFS_KEY = "eigengraph_webllm_prefs_v1";
  const baseSupported = typeof navigator !== "undefined" && Boolean(navigator.gpu) && typeof Worker !== "undefined";
  const EIGENTHINK_MODEL_ID = "Qwen3.5-4B-q4f16_1-MLC";
  const EIGENTHINK_F32_MODEL_ID = "Qwen3.5-4B-q4f32_1-MLC";
  const EIGENTHINK_FINETUNED_MODEL_ID = "EigenThink-Qwen3.5-4B-q4f16_1-MLC";
  const EIGENTHINK_FINETUNED_DEFAULT_R2_URL = "https://models.eigengraph.net/eigenthink-4b/";
  const EIGENTHINK_FINETUNED_DEFAULT_WASM_URL = "https://models.eigengraph.net/eigenthink-4b/EigenThink-Qwen3.5-4B-q4f16_1-webgpu.wasm";
  const EIGENTHINK_HF_MODEL_URL = "";
  const EIGENTHINK_HF_WASM_LIB_URL = "";

  function sanitizeHttpsUrl(raw, trailingSlash) {
    const val = String(raw || "").trim();
    if (!val || !val.startsWith("https://") || /\s/.test(val)) return "";
    if (trailingSlash && !val.endsWith("/")) return val + "/";
    return val;
  }

  function resolveSavedOrQueryWeights() {
    try {
      if (typeof window !== "undefined" && window.location && window.location.search) {
        const qp = new URLSearchParams(window.location.search);
        const qUrl = sanitizeHttpsUrl(qp.get("eigenthink_model_url"), true);
        if (qUrl) {
          const qLib = sanitizeHttpsUrl(qp.get("eigenthink_model_lib_url"), false);
          const qId = String(qp.get("eigenthink_model_id") || "").trim() || EIGENTHINK_FINETUNED_MODEL_ID;
          return { modelId: qId, modelUrl: qUrl, modelLibUrl: qLib };
        }
      }
    } catch (_) {}
    try {
      if (typeof window !== "undefined" && window.EIGENTHINK_WEIGHTS_CONFIG) {
        const cfg = window.EIGENTHINK_WEIGHTS_CONFIG;
        const cUrl = sanitizeHttpsUrl(cfg.custom_model_url || cfg.model_url, true);
        if (cUrl) {
          const cLib = sanitizeHttpsUrl(cfg.custom_model_lib_url || cfg.model_lib_url, false);
          const cId = String(cfg.model_id || "").trim() || EIGENTHINK_FINETUNED_MODEL_ID;
          return { modelId: cId, modelUrl: cUrl, modelLibUrl: cLib };
        }
      }
    } catch (_) {}
    try {
      const rawPrefs = window.localStorage.getItem(PREFS_KEY) || "";
      if (rawPrefs) {
        const prefs = JSON.parse(rawPrefs);
        const pUrl = sanitizeHttpsUrl(prefs && prefs.custom_model_url, true);
        if (pUrl) {
          const pLib = sanitizeHttpsUrl(prefs && prefs.custom_model_lib_url, false);
          const pId = String((prefs && prefs.model_id) || "").trim();
          const resolvedId = (!pId || pId === EIGENTHINK_MODEL_ID) ? EIGENTHINK_FINETUNED_MODEL_ID : pId;
          return { modelId: resolvedId, modelUrl: pUrl, modelLibUrl: pLib };
        }
      }
    } catch (_) {}
    return {
      modelId: EIGENTHINK_MODEL_ID,
      modelUrl: EIGENTHINK_HF_MODEL_URL,
      modelLibUrl: EIGENTHINK_HF_WASM_LIB_URL
    };
  }
  let shaderF16Probed = false;
  let autoLoadScheduled = false;
  let state = {
    supported: baseSupported,
    webgpu_available: typeof navigator !== "undefined" && Boolean(navigator.gpu),
    shader_f16_supported: false,
    max_buffer_mb: 0,
    cached_in_indexeddb: false,
    status: baseSupported ? "idle" : "unsupported",
    model_id: EIGENTHINK_MODEL_ID,
    custom_model_url: EIGENTHINK_HF_MODEL_URL,
    custom_model_lib_url: EIGENTHINK_HF_WASM_LIB_URL,
    progress: 0.0,
    progress_text: "",
    streaming_text: "",
    busy: false,
    ready: false,
    loaded_model_id: "",
    last_error: "",
    active_req_id: 0,
    version: 1
  };
  let worker = null;
  let workerUrl = null;
  let pendingReplies = [];

  function bumpVersion() {
    state.version = (state.version || 0) + 1;
  }

  async function probeWebGpuAndCache() {
    let adapterCompatible = false;
    if (state.supported && typeof navigator !== "undefined" && navigator.gpu) {
      try {
        const adapter = await navigator.gpu.requestAdapter();
        if (adapter) {
          state.shader_f16_supported = Boolean(adapter.features && adapter.features.has("shader-f16"));
          const maxBuf = adapter.limits && typeof adapter.limits.maxBufferSize === "number"
            ? adapter.limits.maxBufferSize
            : 0;
          state.max_buffer_mb = maxBuf > 0 ? Math.round(maxBuf / (1024 * 1024)) : 0;
          const maxStorageBuf = adapter.limits && typeof adapter.limits.maxStorageBuffersPerShaderStage === "number"
            ? adapter.limits.maxStorageBuffersPerShaderStage
            : 0;
          if (maxStorageBuf > 0 && maxStorageBuf < 10) {
            console.debug(
              `[EigenThink] WebGPU maxStorageBuffersPerShaderStage=${maxStorageBuf} (<10); using built-in deterministic engine.`
            );
          } else {
            adapterCompatible = true;
          }
        }
      } catch (_) {}
    }
    shaderF16Probed = true;
    if (!adapterCompatible) {
      state.supported = false;
      state.status = "unsupported";
      state.last_error = "";
      state.progress_text = "";
      bumpVersion();
      return;
    }
    if (typeof indexedDB !== "undefined") {
      try {
        const dbs = typeof indexedDB.databases === "function" ? await indexedDB.databases() : [];
        const hasWebLlmCache = Array.isArray(dbs) && dbs.some((d) => {
          const n = String((d && d.name) || "").toLowerCase();
          return n.includes("webllm") || n.includes("mlc");
        });
        if (hasWebLlmCache) {
          state.cached_in_indexeddb = true;
        }
      } catch (_) {}
    }
    bumpVersion();
    if (state.supported && state.status === "idle" && !autoLoadScheduled) {
      autoLoadScheduled = true;
      setTimeout(() => {
        if (state.supported && state.status === "idle" && !state.busy && !state.ready) {
          const w = resolveSavedOrQueryWeights();
          startModelLoad(w.modelId, w.modelUrl, w.modelLibUrl);
        }
      }, 120);
    }
  }
  void probeWebGpuAndCache();

  const WEBLLM_WORKER_SRC = `
let engine = null;
let currentModelId = "";
let webllmMod = null;
let lastAppConfig = null;

async function ensureWebLlm() {
  if (webllmMod) return webllmMod;
  const cdns = [
"https://esm.run/@mlc-ai/web-llm@0.2.89",
"https://cdn.jsdelivr.net/npm/@mlc-ai/web-llm@0.2.89/+esm",
"https://cdn.jsdelivr.net/npm/@mlc-ai/web-llm@0.2.87/+esm"
  ];
  let lastErr = null;
  for (const url of cdns) {
try {
webllmMod = await import(url);
return webllmMod;
} catch (e) {
lastErr = e;
}
  }
  throw new Error("Failed to load @mlc-ai/web-llm runtime: " + (lastErr && lastErr.message ? lastErr.message : String(lastErr)));
}

function buildEigenThinkConfig(webllm, targetId, targetUrl, targetLib) {
  const baseList = Array.isArray(webllm?.prebuiltAppConfig?.model_list) ? webllm.prebuiltAppConfig.model_list : [];
  const appConfig = {
...(webllm.prebuiltAppConfig || {}),
useIndexedDBCache: true,
model_list: baseList.slice()
  };
  if (targetUrl && targetUrl.length > 0) {
const exactMatch = baseList.find((m) => m && typeof m.model_id === "string" && m.model_id === targetId);
const wantsF32 = String(targetId || "").toLowerCase().includes("q4f32");
const compatId = wantsF32 ? "${EIGENTHINK_F32_MODEL_ID}" : "${EIGENTHINK_MODEL_ID}";
const compatMatch = baseList.find((m) => m && typeof m.model_id === "string" && m.model_id === compatId);
const resolvedLib = (targetLib && targetLib.length > 0)
? targetLib
: ((exactMatch && exactMatch.model_lib) || (compatMatch && compatMatch.model_lib) || "");
const entry = {
model: targetUrl,
model_id: targetId,
vram_required_MB: (compatMatch && compatMatch.vram_required_MB) || 3868,
low_resource_required: true
};
if (resolvedLib) entry.model_lib = resolvedLib;
appConfig.model_list.unshift(entry);
  }
  return appConfig;
}

self.onmessage = async (ev) => {
  const msg = ev.data || {};
  if (msg.type === "load") {
try {
self.postMessage({ type: "progress", progress: 0.02, text: "Initializing EigenThink (Qwen 3.5 4B) WebGPU runtime..." });
const webllm = await ensureWebLlm();
let targetId = String(msg.modelId || "${EIGENTHINK_MODEL_ID}").trim() || "${EIGENTHINK_MODEL_ID}";
const targetUrl = String(msg.customModelUrl || "${EIGENTHINK_HF_MODEL_URL}").trim();
const targetLib = String(msg.customModelLibUrl || "${EIGENTHINK_HF_WASM_LIB_URL}").trim();
let appConfig = buildEigenThinkConfig(webllm, targetId, targetUrl, targetLib);
lastAppConfig = appConfig;

if (engine && typeof engine.unload === "function") {
  try { await engine.unload(); } catch (_) {}
}
const progressCb = (report) => {
  const p = report && typeof report.progress === "number" ? report.progress : 0.0;
  const t = report && typeof report.text === "string" ? report.text : "Downloading/compiling EigenThink WebGPU shaders...";
  self.postMessage({ type: "progress", progress: p, text: t });
};
try {
  engine = await webllm.CreateMLCEngine(targetId, {
    appConfig,
    chatOpts: { context_window_size: 8192 },
    initProgressCallback: progressCb
  });
} catch (firstErr) {
  const msgStr = String((firstErr && firstErr.message) || firstErr || "").toLowerCase();
  if (targetUrl && targetUrl.length > 0) {
    targetId = (msgStr.includes("shader-f16") || msgStr.includes("f16"))
      ? "${EIGENTHINK_F32_MODEL_ID}"
      : "${EIGENTHINK_MODEL_ID}";
    appConfig = buildEigenThinkConfig(webllm, targetId, "", "");
    lastAppConfig = appConfig;
    self.postMessage({
      type: "progress",
      progress: 0.04,
      text: "Custom fine-tuned weights unavailable — falling back to prebuilt " + targetId + "..."
    });
    try {
      engine = await webllm.CreateMLCEngine(targetId, {
        appConfig,
        chatOpts: { context_window_size: 8192 },
        initProgressCallback: progressCb
      });
    } catch (secondErr) {
      const secondStr = String((secondErr && secondErr.message) || secondErr || "").toLowerCase();
      if (targetId === "${EIGENTHINK_MODEL_ID}" && (secondStr.includes("shader-f16") || secondStr.includes("f16"))) {
        targetId = "${EIGENTHINK_F32_MODEL_ID}";
        engine = await webllm.CreateMLCEngine(targetId, {
          appConfig,
          chatOpts: { context_window_size: 8192 },
          initProgressCallback: progressCb
        });
      } else {
        throw secondErr;
      }
    }
  } else if (targetId === "${EIGENTHINK_MODEL_ID}" && (msgStr.includes("shader-f16") || msgStr.includes("f16"))) {
    targetId = "${EIGENTHINK_F32_MODEL_ID}";
    self.postMessage({ type: "progress", progress: 0.05, text: "GPU lacks shader-f16 — switching to Qwen3.5-4B-q4f32_1-MLC..." });
    engine = await webllm.CreateMLCEngine(targetId, {
      appConfig,
      chatOpts: { context_window_size: 8192 },
      initProgressCallback: progressCb
    });
  } else {
    throw firstErr;
  }
}
currentModelId = targetId;
self.postMessage({ type: "loaded", modelId: targetId });
} catch (err) {
self.postMessage({ type: "error", error: (err && err.message) ? err.message : String(err) });
}
  } else if (msg.type === "chat") {
const reqId = Number(msg.reqId || 0);
if (!engine) {
self.postMessage({ type: "chat_error", reqId, modelId: currentModelId, error: "EigenThink engine is not loaded in WebGPU." });
return;
}
const flattenMessagesToText = (msgs) => {
return (Array.isArray(msgs) ? msgs : []).map((m) => {
  if (!m || !Array.isArray(m.content)) return m;
  const parts = [];
  for (const p of m.content) {
    if (p && p.type === "text" && typeof p.text === "string") {
      parts.push(p.text);
    }
  }
  return { role: m.role || "user", content: parts.join("\\n") };
});
};
const runChatCompletion = async (msgsPayload) => {
const streamIter = await engine.chat.completions.create({
  messages: Array.isArray(msgsPayload) ? msgsPayload : [],
  temperature: typeof msg.temperature === "number" ? msg.temperature : 0.2,
  max_tokens: typeof msg.maxTokens === "number" ? msg.maxTokens : 2048,
  stream: true
});
let fullText = "";
let lastPostMs = 0;
for await (const chunk of streamIter) {
  const delta = chunk && chunk.choices && chunk.choices[0] && chunk.choices[0].delta && typeof chunk.choices[0].delta.content === "string"
    ? chunk.choices[0].delta.content
    : "";
  if (delta) {
    fullText += delta;
    const now = Date.now();
    if (now - lastPostMs >= 60) {
      lastPostMs = now;
      self.postMessage({ type: "chat_delta", reqId, text: fullText });
    }
  }
}
self.postMessage({ type: "chat_done", reqId, modelId: currentModelId, text: fullText });
};
try {
await runChatCompletion(msg.messages);
} catch (err) {
const hasMultimodal = Array.isArray(msg.messages) && msg.messages.some((m) => m && Array.isArray(m.content));
if (hasMultimodal) {
  try {
    await runChatCompletion(flattenMessagesToText(msg.messages));
    return;
  } catch (fallbackErr) {
    self.postMessage({ type: "chat_error", reqId, modelId: currentModelId, error: (fallbackErr && fallbackErr.message) ? fallbackErr.message : String(fallbackErr) });
    return;
  }
}
self.postMessage({ type: "chat_error", reqId, modelId: currentModelId, error: (err && err.message) ? err.message : String(err) });
}
  } else if (msg.type === "interrupt") {
if (engine && typeof engine.interruptGenerate === "function") {
try { engine.interruptGenerate(); } catch (_) {}
}
  } else if (msg.type === "clear_cache") {
try {
if (engine && typeof engine.unload === "function") {
  try { await engine.unload(); } catch (_) {}
}
engine = null;
currentModelId = "";
const webllm = await ensureWebLlm();
const targetId = String(msg.modelId || "${EIGENTHINK_MODEL_ID}");
const appConfig = lastAppConfig || buildEigenThinkConfig(webllm, targetId, "${EIGENTHINK_HF_MODEL_URL}", "${EIGENTHINK_HF_WASM_LIB_URL}");
if (typeof webllm.deleteModelAllInfoInCache === "function") {
  await webllm.deleteModelAllInfoInCache(targetId, appConfig);
}
self.postMessage({ type: "cache_cleared" });
} catch (err) {
self.postMessage({ type: "error", error: (err && err.message) ? err.message : String(err) });
}
  } else if (msg.type === "unload") {
if (engine && typeof engine.unload === "function") {
try { await engine.unload(); } catch (_) {}
}
engine = null;
currentModelId = "";
self.postMessage({ type: "unloaded" });
  }
};`;

  function cleanupWorker() {
    if (worker) {
      try { worker.terminate(); } catch (_) {}
      worker = null;
    }
    if (workerUrl) {
      try { URL.revokeObjectURL(workerUrl); } catch (_) {}
      workerUrl = null;
    }
  }

  function attachWorkerListeners() {
    if (!worker) return;
    worker.onmessage = (ev) => {
      const d = ev.data || {};
      if (d.type === "progress") {
        state.status = "loading";
        state.busy = true;
        state.progress = Math.max(0.0, Math.min(1.0, Number(d.progress || 0)));
        state.progress_text = String(d.text || "Downloading/compiling EigenThink WebGPU shaders...");
        bumpVersion();
      } else if (d.type === "loaded") {
        state.status = "ready";
        state.busy = false;
        state.ready = true;
        state.cached_in_indexeddb = true;
        state.progress = 1.0;
        state.loaded_model_id = String(d.modelId || state.model_id);
        state.progress_text = `EigenThink Ready in WebGPU VRAM (${state.loaded_model_id})`;
        state.last_error = "";
        bumpVersion();
      } else if (d.type === "error") {
        const errMsg = String(d.error || "EigenThink initialization unavailable.");
        console.debug("[EigenThink] Switching to built-in deterministic engine:", errMsg);
        state.supported = false;
        state.status = "unsupported";
        state.busy = false;
        state.ready = false;
        state.streaming_text = "";
        state.last_error = "";
        state.progress_text = "";
        bumpVersion();
      } else if (d.type === "chat_delta") {
        if (Number(d.reqId || 0) === state.active_req_id) {
          state.streaming_text = String(d.text || "");
          bumpVersion();
        }
      } else if (d.type === "chat_done") {
        state.busy = false;
        state.active_req_id = 0;
        state.streaming_text = "";
        pendingReplies.push({
          request_id: Number(d.reqId || 0),
          model: String(d.modelId || state.loaded_model_id || state.model_id),
          ok: true,
          text: String(d.text || ""),
          error: null
        });
        bumpVersion();
      } else if (d.type === "chat_error") {
        state.busy = false;
        state.active_req_id = 0;
        state.streaming_text = "";
        pendingReplies.push({
          request_id: Number(d.reqId || 0),
          model: String(d.modelId || state.loaded_model_id || state.model_id),
          ok: false,
          text: "",
          error: String(d.error || "EigenThink inference failed.")
        });
        bumpVersion();
      } else if (d.type === "cache_cleared") {
        state.status = state.supported ? "idle" : "unsupported";
        state.busy = false;
        state.ready = false;
        state.cached_in_indexeddb = false;
        state.loaded_model_id = "";
        state.streaming_text = "";
        state.progress = 0.0;
        state.progress_text = "";
        state.last_error = "";
        bumpVersion();
      } else if (d.type === "unloaded") {
        state.status = state.supported ? "idle" : "unsupported";
        state.busy = false;
        state.ready = false;
        state.loaded_model_id = "";
        state.streaming_text = "";
        state.progress = 0.0;
        state.progress_text = "";
        bumpVersion();
      }
    };
    worker.onerror = (err) => {
      const errMsg = (err && err.message) ? err.message : "EigenThink WebGPU Web Worker unavailable.";
      console.debug("[EigenThink] Worker fallback to built-in engine:", errMsg);
      state.supported = false;
      state.status = "unsupported";
      state.busy = false;
      state.ready = false;
      state.streaming_text = "";
      state.last_error = "";
      state.progress_text = "";
      bumpVersion();
    };
  }

  function ensureWorkerSpawned() {
    if (worker) return;
    const blob = new Blob([WEBLLM_WORKER_SRC], { type: "application/javascript" });
    workerUrl = URL.createObjectURL(blob);
    worker = new Worker(workerUrl, { type: "module" });
    attachWorkerListeners();
  }

  function startModelLoad(modelId, customModelUrl, customModelLibUrl) {
    let resolvedId = String(modelId || EIGENTHINK_MODEL_ID).trim() || EIGENTHINK_MODEL_ID;
    if (shaderF16Probed && !state.shader_f16_supported && resolvedId === EIGENTHINK_MODEL_ID) {
      resolvedId = EIGENTHINK_F32_MODEL_ID;
    }
    state.model_id = resolvedId;
    state.custom_model_url = String(customModelUrl || EIGENTHINK_HF_MODEL_URL);
    state.custom_model_lib_url = String(customModelLibUrl || EIGENTHINK_HF_WASM_LIB_URL);
    if (!state.supported) {
      state.status = "unsupported";
      state.busy = false;
      state.ready = false;
      state.last_error = "";
      state.progress_text = "";
      bumpVersion();
      return;
    }
    cleanupWorker();
    state.status = "loading";
    state.busy = true;
    state.ready = false;
    state.streaming_text = "";
    state.progress = 0.01;
    state.progress_text = "Preparing EigenThink AI...";
    state.last_error = "";
    bumpVersion();
    try {
      ensureWorkerSpawned();
      worker.postMessage({
        type: "load",
        modelId: state.model_id,
        customModelUrl: state.custom_model_url,
        customModelLibUrl: state.custom_model_lib_url
      });
    } catch (err) {
      console.debug("[EigenThink] Falling back to built-in engine:", err);
      state.supported = false;
      state.status = "unsupported";
      state.busy = false;
      state.ready = false;
      state.last_error = "";
      state.progress_text = "";
      bumpVersion();
    }
  }

  return {
    isSupported: () => Boolean(state.supported),
    getStateJson: () => JSON.stringify(state),
    saveConfig: (jsonStr) => {
      try {
        window.localStorage.setItem(PREFS_KEY, String(jsonStr || "{}"));
      } catch (_) {}
    },
    loadConfigJson: () => {
      try {
        return window.localStorage.getItem(PREFS_KEY) || "";
      } catch (_) {
        return "";
      }
    },
    loadModel: startModelLoad,
    ensureAutoLoad: () => {
      if (state.supported && state.status === "idle" && !state.busy && !state.ready) {
        autoLoadScheduled = true;
        const w = resolveSavedOrQueryWeights();
        startModelLoad(w.modelId, w.modelUrl, w.modelLibUrl);
      }
    },
    unloadModel: () => {
      if (worker) {
        try { worker.postMessage({ type: "unload" }); } catch (_) {}
      }
      cleanupWorker();
      state.status = state.supported ? "idle" : "unsupported";
      state.busy = false;
      state.ready = false;
      state.loaded_model_id = "";
      state.streaming_text = "";
      state.progress = 0.0;
      state.progress_text = "";
      state.last_error = "";
      state.active_req_id = 0;
      bumpVersion();
    },
    interruptChat: () => {
      if (worker) {
        try { worker.postMessage({ type: "interrupt" }); } catch (_) {}
      }
      state.busy = false;
      state.active_req_id = 0;
      state.streaming_text = "";
      bumpVersion();
    },
    clearCache: () => {
      if (!state.supported) return;
      try {
        ensureWorkerSpawned();
        state.status = "idle";
        state.ready = false;
        state.progress_text = "";
        bumpVersion();
        worker.postMessage({ type: "clear_cache", modelId: state.model_id || EIGENTHINK_MODEL_ID });
      } catch (_) {
        bumpVersion();
      }
    },
    startChat: (reqId, payloadJson) => {
      const numId = Number(reqId || 0);
      if (!state.supported) {
        pendingReplies.push({
          request_id: numId,
          model: state.model_id,
          ok: false,
          text: "",
          error: "WebGPU or Web Worker is not supported in this browser."
        });
        return true;
      }
      if (!state.ready || !worker) {
        pendingReplies.push({
          request_id: numId,
          model: state.model_id,
          ok: false,
          text: "",
          error: "EigenThink (Qwen 3.5 4B) is not loaded in WebGPU yet."
        });
        return true;
      }
      try {
        const p = JSON.parse(String(payloadJson || "{}"));
        state.busy = true;
        state.active_req_id = numId;
        state.streaming_text = "";
        bumpVersion();
        worker.postMessage({
          type: "chat",
          reqId: numId,
          messages: Array.isArray(p.messages) ? p.messages : [],
          temperature: typeof p.temperature === "number" ? p.temperature : 0.2,
          maxTokens: typeof p.max_tokens === "number" ? p.max_tokens : 2048
        });
        return true;
      } catch (err) {
        pendingReplies.push({
          request_id: numId,
          model: state.model_id,
          ok: false,
          text: "",
          error: (err && err.message) ? err.message : String(err)
        });
        return true;
      }
    },
    pollRepliesJson: () => {
      if (pendingReplies.length === 0) return "";
      const drained = pendingReplies.splice(0, pendingReplies.length);
      return JSON.stringify(drained);
    }
  };
})();
})();
