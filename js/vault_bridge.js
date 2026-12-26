// EigenGraph Vault, OPFS/IDB Storage & Image Reference Bridge (extracted from index.html in v1.0.7 U08)
(function () {
const STORAGE_KEY = "eigengraph_vault_state_v1";
const AUTOSAVE_KEY = "eigengraph_workspace_autosave_v1";
const RECOVERY_KEY = "eigengraph_recovery_store_v1";
const LOCAL_STORAGE_SAFE_LIMIT = 256 * 1024;
const DB_NAME = "EigenGraphVaultDB";
const DB_VERSION = 1;
let directSaveHandle = null;
let directSaveName = "";
let cachedRecoveryJson = "";
let cachedQuota = {
  backend_label: "OPFS / IndexedDB",
  used_bytes: 0,
  quota_bytes: 0,
  opfs_supported: typeof navigator !== "undefined" && Boolean(navigator.storage && navigator.storage.getDirectory),
  idb_supported: typeof indexedDB !== "undefined",
  fs_access_supported: typeof window.showSaveFilePicker === "function",
  checkpoint_count: 0,
  direct_file_name: null,
  last_error: null
};
async function refreshStorageQuotaAsync() {
  try {
    if (navigator.storage && typeof navigator.storage.estimate === "function") {
      const est = await navigator.storage.estimate();
      cachedQuota.used_bytes = Number(est.usage || 0);
      cachedQuota.quota_bytes = Number(est.quota || 0);
      cachedQuota.last_error = null;
    }
  } catch (err) {
    cachedQuota.last_error = String(err || "Quota estimate unavailable");
  }
}
async function opfsWriteText(filename, content) {
  if (!navigator.storage || typeof navigator.storage.getDirectory !== "function") return false;
  const root = await navigator.storage.getDirectory();
  const dir = await root.getDirectoryHandle("eigengraph_vault", { create: true });
  const fh = await dir.getFileHandle(filename, { create: true });
  const writable = await fh.createWritable();
  await writable.write(String(content || ""));
  await writable.close();
  return true;
}
async function opfsReadText(filename) {
  if (!navigator.storage || typeof navigator.storage.getDirectory !== "function") return "";
  const root = await navigator.storage.getDirectory();
  const dir = await root.getDirectoryHandle("eigengraph_vault", { create: false });
  const fh = await dir.getFileHandle(filename, { create: false });
  const file = await fh.getFile();
  return await file.text();
}
void refreshStorageQuotaAsync();
void opfsReadText("recovery_store.json").then((txt) => {
  if (txt && txt.length > 0) cachedRecoveryJson = txt;
}).catch(() => {});
let cachedAutosaveJson = "";
try {
  cachedAutosaveJson = window.localStorage.getItem(AUTOSAVE_KEY) || "";
} catch (_) {}
let pendingPickedFileJson = "";
let activeFileInput = null;
let activeDirInput = null;
let dirOverlayEl = null;
const VAULT_FOLDERS = [
  "Projects", "KnowledgeBase", "Exports", "AI_Context"
];

let state = {
  connected: false,
  guest_mode: false,
  vault_name: "",
  backend: "none",
  fs_supported: typeof window.showDirectoryPicker === "function",
  needs_permission: false,
  busy: false,
  status_msg: "",
  error_msg: "",
  version: 1,
  projects: []
};

try {
  const cached = window.localStorage.getItem(STORAGE_KEY);
  if (cached) {
    const parsed = JSON.parse(cached);
    if (parsed && typeof parsed === "object") {
      state = Object.assign(state, parsed, {
        fs_supported: typeof window.showDirectoryPicker === "function",
        busy: false,
        version: (parsed.version || 1) + 1
      });
    }
  }
} catch (_) {}

const INLINE_CACHE_LIMIT = 4 * 1024 * 1024;
const STREAM_CHUNK_BYTES = 8 * 1024 * 1024;
const HEAD_SLICE_BYTES = 131072;
const fileCache = new Map();
const lazyFiles = new Map(); // relPath -> { file, handle, size_bytes, updated_at, head_text }
let activeDirHandle = null;
let activeStream = null; // { id, filename, rel_path, mode, file, offset, total_bytes, pendingBuf, pendingLen, eof, fetching }
let nextStreamId = 1;

function advanceActiveStream() {
  if (!activeStream || activeStream.fetching || activeStream.pendingBuf || activeStream.eof_consumed) return;
  if (activeStream.offset >= activeStream.total_bytes) {
    activeStream.pendingBuf = new Uint8Array(0);
    activeStream.pendingLen = 0;
    activeStream.eof = true;
    persistSnapshot();
    return;
  }
  const s = activeStream;
  const end = Math.min(s.offset + STREAM_CHUNK_BYTES, s.total_bytes);
  s.fetching = true;
  s.file.slice(s.offset, end).arrayBuffer().then((buf) => {
    if (!activeStream || activeStream.id !== s.id) return;
    const u8 = new Uint8Array(buf);
    s.pendingBuf = u8;
    s.pendingLen = u8.byteLength;
    s.offset = end;
    s.eof = end >= s.total_bytes;
    s.fetching = false;
    persistSnapshot();
  }).catch((err) => {
    if (!activeStream || activeStream.id !== s.id) return;
    s.fetching = false;
    s.error = (err && err.message) ? err.message : String(err);
    activeStream = null;
    state.error_msg = `Stream read failed: ${s.error}`;
    persistSnapshot();
  });
}

function startFileStream(file, filename, relPath, mode) {
  activeStream = {
    id: nextStreamId++,
    filename: String(filename || (file && file.name) || "model.ifcx"),
    rel_path: String(relPath || ""),
    mode: String(mode || "vault_open"),
    file,
    offset: 0,
    total_bytes: Number(file.size || 0),
    pendingBuf: null,
    pendingLen: 0,
    eof: false,
    eof_consumed: false,
    fetching: false
  };
  state.status_msg = `Streaming '${activeStream.filename}' (${Math.max(1, Math.round(activeStream.total_bytes / (1024 * 1024)))} MB)...`;
  persistSnapshot();
  advanceActiveStream();
}

function openDb() {
  return new Promise((resolve, reject) => {
    if (!("indexedDB" in window)) {
      reject(new Error("IndexedDB unavailable in this browser."));
      return;
    }
    const req = window.indexedDB.open(DB_NAME, DB_VERSION);
    req.onupgradeneeded = () => {
      const db = req.result;
      if (!db.objectStoreNames.contains("handles")) db.createObjectStore("handles");
      if (!db.objectStoreNames.contains("meta")) db.createObjectStore("meta");
      if (!db.objectStoreNames.contains("files")) db.createObjectStore("files", { keyPath: "path" });
    };
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error || new Error("IndexedDB open failed."));
  });
}

async function idbGet(storeName, key) {
  const db = await openDb();
  return new Promise((resolve, reject) => {
    const tx = db.transaction(storeName, "readonly");
    const req = tx.objectStore(storeName).get(key);
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
  });
}

async function idbPut(storeName, value, key) {
  const db = await openDb();
  return new Promise((resolve, reject) => {
    const tx = db.transaction(storeName, "readwrite");
    const store = tx.objectStore(storeName);
    const req = key !== undefined ? store.put(value, key) : store.put(value);
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
  });
}

async function idbDelete(storeName, key) {
  const db = await openDb();
  return new Promise((resolve, reject) => {
    const tx = db.transaction(storeName, "readwrite");
    const req = tx.objectStore(storeName).delete(key);
    req.onsuccess = () => resolve();
    req.onerror = () => reject(req.error);
  });
}

async function idbGetAllFiles() {
  const db = await openDb();
  return new Promise((resolve, reject) => {
    const tx = db.transaction("files", "readonly");
    const req = tx.objectStore("files").getAll();
    req.onsuccess = () => resolve(req.result || []);
    req.onerror = () => reject(req.error);
  });
}

async function idbClearFiles() {
  const db = await openDb();
  return new Promise((resolve, reject) => {
    const tx = db.transaction("files", "readwrite");
    const req = tx.objectStore("files").clear();
    req.onsuccess = () => resolve();
    req.onerror = () => reject(req.error);
  });
}

function persistSnapshot() {
  state.version = (state.version || 0) + 1;
  state.fs_supported = typeof window.showDirectoryPicker === "function";
  try {
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify({
      connected: state.connected,
      guest_mode: state.guest_mode,
      vault_name: state.vault_name,
      backend: state.backend,
      needs_permission: state.needs_permission,
      status_msg: state.status_msg,
      error_msg: state.error_msg,
      version: state.version,
      projects: state.projects
    }));
  } catch (_) {}
}

function extractProjectMeta(relPath, content, modifiedMs) {
  const norm = relPath.replace(/\\/g, "/");
  const base = norm.split("/").pop() || norm;
  const lower = base.toLowerCase();
  const folderPart = norm.includes("/") ? norm.slice(0, norm.lastIndexOf("/")) : "";
  const isProjFolder = norm.startsWith("Projects/");
  const isIfcx = lower.endsWith(".ifcx");
  const isEigenExt = lower.endsWith(".eigen") || lower.endsWith(".eigen.json");
  const isProjJson =
    isProjFolder &&
    lower.endsWith(".json") &&
    base !== "active_live_project.json" &&
    base !== "_eigengraph_world_index.json";
  if (!isIfcx && !isEigenExt && !isProjJson) return null;

  let displayName = base
    .replace(/\.eigen\.json$/i, "")
    .replace(/\.eigen$/i, "")
    .replace(/\.ifcx$/i, "")
    .replace(/\.json$/i, "");
  let nodeCount = 0;
  let memberCount = 0;
  if (isIfcx) {
    try {
      const parsed = JSON.parse(content);
      if (parsed && Array.isArray(parsed.data)) {
        const bldg = parsed.data.find((n) => n && n.attributes && n.attributes["bsi::ifc::class"] && n.attributes["bsi::ifc::class"].code === "IfcBuilding");
        if (bldg && bldg.attributes && bldg.attributes["bsi::ifc::prop"] && bldg.attributes["bsi::ifc::prop"].name) {
          displayName = String(bldg.attributes["bsi::ifc::prop"].name).trim();
        } else if (parsed.header && parsed.header.id) {
          displayName = String(parsed.header.id).trim();
        }
        nodeCount = parsed.data.filter((n) => n && n.attributes && n.attributes["bsi::ifc::class"] && n.attributes["bsi::ifc::class"].code === "IfcBuildingStorey").length;
        const elemClasses = new Set(["IfcWall", "IfcColumn", "IfcBeam", "IfcSlab", "IfcRoof", "IfcFooting", "IfcMember"]);
        memberCount = parsed.data.filter((n) => n && n.attributes && n.attributes["bsi::ifc::class"] && elemClasses.has(n.attributes["bsi::ifc::class"].code)).length;
      }
    } catch (_) {}
    const dt = modifiedMs ? new Date(modifiedMs) : new Date();
    const updatedAt = isNaN(dt.getTime()) ? "Indexed" : dt.toISOString().slice(0, 16).replace("T", " ") + " UTC";
    return {
      name: `${displayName} [IFCX]`,
      filename: base,
      rel_path: norm,
      category: folderPart || "IFCX Layer",
      node_count: nodeCount,
      member_count: memberCount,
      size_bytes: content.length,
      updated_at: updatedAt
    };
  }
  try {
    const parsed = JSON.parse(content);
    if (parsed && typeof parsed === "object" && (parsed.bim_project || typeof parsed.project_name === "string")) {
      if (typeof parsed.project_name === "string" && parsed.project_name.trim()) {
        displayName = parsed.project_name.trim();
      }
      const bim = parsed.bim_project || {};
      const walls = Array.isArray(bim.walls) ? bim.walls.length : 0;
      const cols = Array.isArray(bim.columns) ? bim.columns.length : 0;
      const runs = Array.isArray(bim.runs) ? bim.runs.length : 0;
      const slabs = Array.isArray(bim.slabs) ? bim.slabs.length : 0;
      const footings = Array.isArray(bim.footings) ? bim.footings.length : 0;
      const levels = Array.isArray(bim.levels) ? bim.levels.length : 0;
      const grids = Array.isArray(bim.grid_lines) ? bim.grid_lines.length : 0;
      const extMembers = Array.isArray(parsed.members) ? parsed.members.length : 0;
      const canvasEnts = Array.isArray(parsed.canvas_entities) ? parsed.canvas_entities.length : 0;
      nodeCount = levels + grids + canvasEnts;
      memberCount = walls + cols + runs + slabs + footings + extMembers;
    } else {
      const model = parsed && parsed.model ? parsed.model : parsed;
      if (model && typeof model === "object") {
        if (typeof model.name === "string" && model.name.trim()) displayName = model.name.trim();
        if (Array.isArray(model.nodes)) nodeCount = model.nodes.length;
        else if (model.nodes && typeof model.nodes === "object") nodeCount = Object.keys(model.nodes).length;
        if (Array.isArray(model.elements)) memberCount = model.elements.length;
        else if (Array.isArray(model.members)) memberCount = model.members.length;
        else if (model.elements && typeof model.elements === "object") memberCount = Object.keys(model.elements).length;
        else if (model.members && typeof model.members === "object") memberCount = Object.keys(model.members).length;
      }
    }
  } catch (_) {}

  const dt = modifiedMs ? new Date(modifiedMs) : new Date();
  const updatedAt = isNaN(dt.getTime()) ? "Indexed" : dt.toISOString().slice(0, 16).replace("T", " ") + " UTC";
  return {
    name: displayName,
    filename: base,
    rel_path: norm,
    category: isProjFolder ? "Projects" : "Vault Root",
    node_count: nodeCount,
    member_count: memberCount,
    size_bytes: content.length,
    updated_at: updatedAt
  };
}

function rebuildProjectsFromCache() {
  const list = [];
  for (const [relPath, entry] of fileCache.entries()) {
    const meta = extractProjectMeta(relPath, entry.content, entry.updated_at);
    if (meta) list.push(meta);
  }
  for (const [relPath, lazy] of lazyFiles.entries()) {
    if (fileCache.has(relPath)) continue;
    const meta = extractProjectMeta(relPath, lazy.head_text || "", lazy.updated_at);
    if (meta) {
      meta.size_bytes = lazy.size_bytes || meta.size_bytes;
      list.push(meta);
    }
  }
  list.sort((a, b) => a.name.localeCompare(b.name));
  state.projects = list;
}

async function writeHandleFile(dirHandle, relPath, textContent) {
  const parts = relPath.split("/").filter(Boolean);
  if (parts.length === 0) return;
  let curr = dirHandle;
  for (let i = 0; i < parts.length - 1; i++) {
    curr = await curr.getDirectoryHandle(parts[i], { create: true });
  }
  const fileHandle = await curr.getFileHandle(parts[parts.length - 1], { create: true });
  const writable = await fileHandle.createWritable();
  await writable.write(textContent);
  await writable.close();
}

function hideDirPickerOverlay() {
  if (dirOverlayEl && dirOverlayEl.parentNode) {
    dirOverlayEl.parentNode.removeChild(dirOverlayEl);
  }
  dirOverlayEl = null;
}

async function ingestDirectoryFileList(fileList) {
  if (!fileList || fileList.length === 0) return;
  state.busy = true;
  state.error_msg = "";
  persistSnapshot();
  try {
    await idbClearFiles();
    fileCache.clear();
    lazyFiles.clear();
    let rootFolder = "";
    let importedCount = 0;
    const now = Date.now();
    for (const file of Array.from(fileList)) {
      const rawRel = (file.webkitRelativePath || file.name || "").replace(/\\/g, "/");
      const parts = rawRel.split("/").filter(Boolean);
      if (!rootFolder && parts.length > 1) {
        rootFolder = parts[0];
      }
      const rel = parts.length > 1 ? parts.slice(1).join("/") : rawRel;
      const lower = rel.toLowerCase();
      if (
        !rel ||
        !(
          lower.endsWith(".eigen") ||
          lower.endsWith(".json") ||
          lower.endsWith(".geojson") ||
          lower.endsWith(".md") ||
          lower.endsWith(".txt") ||
          lower.endsWith(".csv") ||
          lower.endsWith(".ifcx") ||
          lower.endsWith(".xyz") ||
          lower.endsWith(".e2k")
        )
      ) {
        continue;
      }
      if (file.size <= INLINE_CACHE_LIMIT) {
        const text = await file.text();
        fileCache.set(rel, { content: text, updated_at: file.lastModified || now });
        await idbPut("files", { path: rel, content: text, updated_at: file.lastModified || now }).catch(() => {});
      } else {
        const headText = await file.slice(0, HEAD_SLICE_BYTES).text().catch(() => "");
        lazyFiles.set(rel, {
          file,
          handle: null,
          size_bytes: file.size,
          updated_at: file.lastModified || now,
          head_text: headText
        });
      }
      importedCount++;
    }
    rebuildProjectsFromCache();
    const finalName = rootFolder || "Local Browser Vault";
    activeDirHandle = null;
    state.connected = true;
    state.guest_mode = false;
    state.backend = "indexeddb";
    state.vault_name = finalName;
    state.needs_permission = false;
    state.status_msg = `Opened local folder '${finalName}' (${importedCount} files, ${state.projects.length} projects).`;
    await idbPut("meta", { connected: true, backend: "indexeddb", vault_name: finalName }, "vault_meta");
  } catch (err) {
    state.error_msg = (err && err.message) ? err.message : String(err);
  } finally {
    state.busy = false;
    hideDirPickerOverlay();
    persistSnapshot();
  }
}

function ensureDirInput() {
  if (activeDirInput) return activeDirInput;
  const inp = document.createElement("input");
  inp.id = "eg_vault_dir_input";
  inp.type = "file";
  inp.setAttribute("webkitdirectory", "");
  inp.setAttribute("directory", "");
  inp.multiple = true;
  inp.style.display = "none";
  document.body.appendChild(inp);
  inp.addEventListener("change", async () => {
    if (inp.files && inp.files.length > 0) {
      hideDirPickerOverlay();
      await ingestDirectoryFileList(inp.files);
    } else {
      showFirefoxFolderOverlay("Empty_Finder_Vault");
      const msgEl = document.getElementById("eg_firefox_overlay_msg");
      if (msgEl) {
        msgEl.textContent = "Empty Finder folder detected (Firefox webkitdirectory ignores empty folders) — create a new Obsidian Vault below or choose a non-empty folder:";
      }
      state.busy = false;
      state.status_msg = "Selected Finder folder appears empty. Name your Vault in the overlay bar or use Create Vault.";
      persistSnapshot();
    }
    inp.value = "";
  });
  inp.addEventListener("cancel", () => {
    hideDirPickerOverlay();
    state.busy = false;
    state.status_msg = "Folder selection cancelled.";
    persistSnapshot();
  });
  activeDirInput = inp;
  return inp;
}

function showFirefoxFolderOverlay(requestedName) {
  ensureDirInput();
  hideDirPickerOverlay();
  const bar = document.createElement("div");
  bar.id = "eg_firefox_folder_overlay";
  bar.style.cssText = [
    "position:fixed",
    "left:50%",
    "bottom:78px",
    "transform:translateX(-50%)",
    "z-index:10002",
    "background:rgba(15,19,28,0.96)",
    "border:1px solid rgba(59,130,246,0.55)",
    "border-radius:14px",
    "padding:10px 14px",
    "display:flex",
    "align-items:center",
    "gap:10px",
    "flex-wrap:wrap",
    "max-width:92vw",
    "box-shadow:0 12px 32px rgba(0,0,0,0.5)",
    "font-family:-apple-system,BlinkMacSystemFont,Segoe UI,sans-serif",
    "font-size:12.5px",
    "color:#e2e8f0"
  ].join(";");

  const text = document.createElement("span");
  text.id = "eg_firefox_overlay_msg";
  text.textContent = "Browser Vault Folder Picker (Firefox / Safari):";
  text.style.fontWeight = "600";

  const label = document.createElement("label");
  label.htmlFor = "eg_vault_dir_input";
  label.textContent = "Choose Folder in Finder…";
  label.style.cssText = [
    "cursor:pointer",
    "background:#2563eb",
    "color:#ffffff",
    "padding:6px 12px",
    "border-radius:8px",
    "font-weight:600"
  ].join(";");

  const nameInput = document.createElement("input");
  nameInput.type = "text";
  nameInput.value = requestedName && requestedName !== "Local Browser Vault" ? requestedName : "EigenGraph_Vault";
  nameInput.placeholder = "Vault Name";
  nameInput.style.cssText = [
    "background:rgba(15,23,42,0.9)",
    "color:#f8fafc",
    "border:1px solid rgba(148,163,184,0.35)",
    "border-radius:8px",
    "padding:5px 8px",
    "font-size:12px",
    "width:140px"
  ].join(";");

  const createBtn = document.createElement("button");
  createBtn.type = "button";
  createBtn.textContent = "Create Obsidian Vault";
  createBtn.style.cssText = [
    "cursor:pointer",
    "background:#16a34a",
    "color:#ffffff",
    "border:none",
    "padding:6px 10px",
    "border-radius:8px",
    "font-size:12px",
    "font-weight:600"
  ].join(";");
  createBtn.onclick = () => {
    hideDirPickerOverlay();
    const nm = (nameInput.value || "EigenGraph_Vault").trim() || "EigenGraph_Vault";
    void createNewVaultAsync(nm, true);
  };

  const idbBtn = document.createElement("button");
  idbBtn.type = "button";
  idbBtn.textContent = "Use Existing Storage";
  idbBtn.style.cssText = [
    "cursor:pointer",
    "background:rgba(148,163,184,0.16)",
    "color:#cbd5e1",
    "border:1px solid rgba(148,163,184,0.3)",
    "padding:6px 10px",
    "border-radius:8px",
    "font-size:12px"
  ].join(";");
  idbBtn.onclick = () => {
    hideDirPickerOverlay();
    void connectIndexedDbVaultAsync(requestedName || "Browser IndexedDB Vault", false);
  };

  const cancelBtn = document.createElement("button");
  cancelBtn.type = "button";
  cancelBtn.textContent = "Cancel";
  cancelBtn.style.cssText = [
    "cursor:pointer",
    "background:transparent",
    "color:#94a3b8",
    "border:none",
    "padding:6px 8px",
    "font-size:12px"
  ].join(";");
  cancelBtn.onclick = () => {
    hideDirPickerOverlay();
    state.busy = false;
    state.status_msg = "Folder selection closed.";
    persistSnapshot();
  };

  bar.appendChild(text);
  bar.appendChild(label);
  bar.appendChild(nameInput);
  bar.appendChild(createBtn);
  bar.appendChild(idbBtn);
  bar.appendChild(cancelBtn);
  document.body.appendChild(bar);
  dirOverlayEl = bar;
}

async function scanDirectoryIntoCache(dirHandle) {
  fileCache.clear();
  lazyFiles.clear();
  const shardDirs = new Set(["Columns", "Beams", "Slabs", "Walls", "Footings", "Rebar"]);
  async function traverse(handle, prefix, depth) {
    if (depth > 6) return;
    try {
      for await (const [name, entry] of handle.entries()) {
        if (!name || name.startsWith(".")) continue;
        const rel = prefix ? `${prefix}/${name}` : name;
        if (entry.kind === "directory") {
          await traverse(entry, rel, depth + 1);
        } else if (entry.kind === "file") {
          const lower = name.toLowerCase();
          if (
            lower.endsWith(".eigen") ||
            lower.endsWith(".json") ||
            lower.endsWith(".geojson") ||
            lower.endsWith(".txt") ||
            lower.endsWith(".md") ||
            lower.endsWith(".csv") ||
            lower.endsWith(".ifcx") ||
            lower.endsWith(".xyz") ||
            lower.endsWith(".e2k")
          ) {
            if (lower.endsWith(".json") && shardDirs.has(prefix) && name !== "active_live_project.json") {
              continue;
            }
            const f = await entry.getFile();
            if (f.size <= INLINE_CACHE_LIMIT) {
              const text = await f.text();
              fileCache.set(rel, { content: text, updated_at: f.lastModified });
              await idbPut("files", { path: rel, content: text, updated_at: f.lastModified }).catch(() => {});
            } else {
              const headText = await f.slice(0, HEAD_SLICE_BYTES).text().catch(() => "");
              lazyFiles.set(rel, {
                file: f,
                handle: entry,
                size_bytes: f.size,
                updated_at: f.lastModified,
                head_text: headText
              });
            }
          }
        }
      }
    } catch (_) {}
  }
  await traverse(dirHandle, "", 0);
  rebuildProjectsFromCache();
}

async function loadIdbFilesIntoCache() {
  fileCache.clear();
  const rows = await idbGetAllFiles();
  for (const row of rows) {
    if (row && row.path && typeof row.content === "string") {
      fileCache.set(row.path, { content: row.content, updated_at: row.updated_at || Date.now() });
    }
  }
  rebuildProjectsFromCache();
}

async function ensureVaultStructureInHandle(dirHandle) {
  for (const f of VAULT_FOLDERS) {
    await dirHandle.getDirectoryHandle(f, { create: true });
  }
}

async function connectExistingVaultAsync() {
  state.busy = true;
  state.error_msg = "";
  persistSnapshot();
  try {
    if (typeof window.showDirectoryPicker === "function") {
      const handle = await window.showDirectoryPicker({ id: "eigengraph-vault", mode: "readwrite" });
      activeDirHandle = handle;
      await idbPut("handles", handle, "active_handle");
      await scanDirectoryIntoCache(handle);
      state.connected = true;
      state.guest_mode = false;
      state.backend = "fs_access";
      state.vault_name = handle.name || "Local Vault Folder";
      state.needs_permission = false;
      state.status_msg = `Connected local Vault folder '${state.vault_name}' (${state.projects.length} projects).`;
      await idbPut("meta", { connected: true, backend: "fs_access", vault_name: state.vault_name }, "vault_meta");
    } else {
      const dirInput = ensureDirInput();
      showFirefoxFolderOverlay("Local Browser Vault");
      state.busy = false;
      state.status_msg = "Select your Finder folder via the picker bar (or click 'Use Browser Storage').";
      persistSnapshot();
      try {
        dirInput.click();
      } catch (_) {}
      return;
    }
  } catch (err) {
    if (err && err.name === "AbortError") {
      state.status_msg = "Folder selection cancelled.";
    } else {
      state.error_msg = (err && err.message) ? err.message : String(err);
    }
  } finally {
    state.busy = false;
    persistSnapshot();
  }
}

async function connectIndexedDbVaultAsync(vaultName, resetEmpty) {
  state.busy = true;
  state.error_msg = "";
  persistSnapshot();
  try {
    const cleanName = String(vaultName || "Browser IndexedDB Vault").trim() || "Browser IndexedDB Vault";
    if (resetEmpty) {
      await idbClearFiles();
      fileCache.clear();
    } else {
      await loadIdbFilesIntoCache();
    }
    rebuildProjectsFromCache();
    activeDirHandle = null;
    state.connected = true;
    state.guest_mode = false;
    state.backend = "indexeddb";
    state.vault_name = cleanName;
    state.needs_permission = false;
    state.status_msg = `Connected Browser Vault '${cleanName}' (${state.projects.length} projects).`;
    await idbPut("meta", { connected: true, backend: "indexeddb", vault_name: cleanName }, "vault_meta");
  } catch (err) {
    state.error_msg = (err && err.message) ? err.message : String(err);
  } finally {
    state.busy = false;
    persistSnapshot();
  }
}

async function createNewVaultAsync(vaultName, forceIndexedDb) {
  state.busy = true;
  state.error_msg = "";
  persistSnapshot();
  const cleanName = String(vaultName || "EigenGraph_Vault").trim() || "EigenGraph_Vault";
  try {
    if (!forceIndexedDb && typeof window.showDirectoryPicker === "function") {
      const handle = await window.showDirectoryPicker({ id: "eigengraph-vault", mode: "readwrite" });
      activeDirHandle = handle;
      await idbPut("handles", handle, "active_handle");
      await ensureVaultStructureInHandle(handle);
      await scanDirectoryIntoCache(handle);
      state.connected = true;
      state.guest_mode = false;
      state.backend = "fs_access";
      state.vault_name = cleanName || handle.name || "EigenGraph Vault";
      state.needs_permission = false;
      state.status_msg = `Created & connected Vault '${state.vault_name}' in local folder '${handle.name}'.`;
      await idbPut("meta", { connected: true, backend: "fs_access", vault_name: state.vault_name }, "vault_meta");
    } else {
      await connectIndexedDbVaultAsync(cleanName, true);
      state.status_msg = `Created Obsidian-style Vault '${cleanName}' (Projects/, KnowledgeBase/, Exports/, AI_Context/).`;
    }
  } catch (err) {
    if (err && err.name === "AbortError") {
      state.status_msg = "Vault folder creation cancelled.";
    } else {
      state.error_msg = (err && err.message) ? err.message : String(err);
    }
  } finally {
    state.busy = false;
    persistSnapshot();
  }
}

async function reconnectPermissionAsync() {
  state.busy = true;
  state.error_msg = "";
  persistSnapshot();
  try {
    const handle = activeDirHandle || (await idbGet("handles", "active_handle"));
    if (!handle) {
      state.needs_permission = false;
      state.connected = false;
      state.error_msg = "Saved folder handle missing. Please select your Vault folder again.";
    } else {
      const perm = await handle.requestPermission({ mode: "readwrite" });
      if (perm === "granted") {
        activeDirHandle = handle;
        await scanDirectoryIntoCache(handle);
        state.needs_permission = false;
        state.connected = true;
        state.status_msg = `Reconnected folder '${state.vault_name}' (${state.projects.length} projects).`;
      } else {
        state.error_msg = "Folder write permission was denied by browser.";
      }
    }
  } catch (err) {
    state.error_msg = (err && err.message) ? err.message : String(err);
  } finally {
    state.busy = false;
    persistSnapshot();
  }
}

async function refreshScanAsync() {
  state.busy = true;
  persistSnapshot();
  try {
    if (state.backend === "fs_access" && activeDirHandle) {
      await scanDirectoryIntoCache(activeDirHandle);
      state.status_msg = `Refreshed Vault index (${state.projects.length} projects).`;
    } else if (state.backend === "indexeddb") {
      await loadIdbFilesIntoCache();
      state.status_msg = `Refreshed IndexedDB Vault (${state.projects.length} projects).`;
    }
  } catch (err) {
    state.error_msg = (err && err.message) ? err.message : String(err);
  } finally {
    state.busy = false;
    persistSnapshot();
  }
}

async function tryImportVaultBundle(filename, text) {
  if (!filename || !filename.toLowerCase().endsWith(".eigen-vault.json")) return false;
  try {
    const bundle = JSON.parse(text);
    if (!bundle || bundle.schema !== "eigengraph-vault-bundle-v1" || !bundle.files || typeof bundle.files !== "object") {
      return false;
    }
    await idbClearFiles();
    fileCache.clear();
    const now = Date.now();
    let count = 0;
    for (const [relPath, content] of Object.entries(bundle.files)) {
      if (typeof content === "string") {
        fileCache.set(relPath, { content, updated_at: now });
        await idbPut("files", { path: relPath, content, updated_at: now }).catch(() => {});
        count++;
      }
    }
    rebuildProjectsFromCache();
    activeDirHandle = null;
    state.connected = true;
    state.guest_mode = false;
    state.backend = "indexeddb";
    state.vault_name = String(bundle.vault_name || "Restored Vault").trim() || "Restored Vault";
    state.needs_permission = false;
    state.status_msg = `Restored Obsidian Vault '${state.vault_name}' (${count} files, ${state.projects.length} projects).`;
    await idbPut("meta", { connected: true, backend: "indexeddb", vault_name: state.vault_name }, "vault_meta");
    persistSnapshot();
    return true;
  } catch (_) {
    return false;
  }
}

async function disconnectVaultAsync() {
  hideDirPickerOverlay();
  activeDirHandle = null;
  activeStream = null;
  fileCache.clear();
  lazyFiles.clear();
  await idbDelete("handles", "active_handle").catch(() => {});
  await idbDelete("meta", "vault_meta").catch(() => {});
  state.connected = false;
  state.guest_mode = false;
  state.vault_name = "";
  state.backend = "none";
  state.needs_permission = false;
  state.error_msg = "";
  state.projects = [];
  state.status_msg = "Vault disconnected from browser session.";
  persistSnapshot();
}

async function hydrateOnStartup() {
  try {
    const autosaveRec = await idbGet("meta", "workspace_autosave");
    if (autosaveRec && typeof autosaveRec.json === "string" && autosaveRec.json.length > 0) {
      cachedAutosaveJson = autosaveRec.json;
      try { window.localStorage.setItem(AUTOSAVE_KEY, autosaveRec.json); } catch (_) {}
      persistSnapshot();
    }
  } catch (_) {}
  try {
    const meta = await idbGet("meta", "vault_meta");
    if (meta && meta.connected) {
      if (meta.backend === "fs_access") {
        const handle = await idbGet("handles", "active_handle");
        if (handle && typeof handle.queryPermission === "function") {
          const perm = await handle.queryPermission({ mode: "readwrite" });
          activeDirHandle = handle;
          state.connected = true;
          state.backend = "fs_access";
          state.vault_name = meta.vault_name || handle.name || "Local Vault Folder";
          if (perm === "granted") {
            await scanDirectoryIntoCache(handle);
            state.needs_permission = false;
            state.status_msg = `Restored local folder '${state.vault_name}'.`;
          } else {
            await loadIdbFilesIntoCache();
            state.needs_permission = true;
            state.status_msg = "Click 'Reconnect Folder' to resume writing to OS directory.";
          }
          persistSnapshot();
          return;
        }
      } else if (meta.backend === "indexeddb") {
        await loadIdbFilesIntoCache();
        state.connected = true;
        state.backend = "indexeddb";
        state.vault_name = meta.vault_name || "Browser IndexedDB Vault";
        state.needs_permission = false;
        state.status_msg = `Restored Browser IndexedDB Vault '${state.vault_name}'.`;
        persistSnapshot();
        return;
      }
    }
  } catch (_) {}
}

window.EigenGraphVaultBridge = {
  getVersion: () => state.version || 1,
  getStateJson: () => JSON.stringify(state),
  connectExistingVault: () => { void connectExistingVaultAsync(); },
  connectIndexedDbVault: (name) => { void connectIndexedDbVaultAsync(name, false); },
  createNewVault: (name, forceIdb) => { void createNewVaultAsync(name, !!forceIdb); },
  downloadVaultBundle: (vaultName) => {
    const clean = String(vaultName || state.vault_name || "EigenGraph_Vault")
      .trim()
      .replace(/[^a-zA-Z0-9._-]+/g, "_");
    const filesObj = {};
    for (const [k, v] of fileCache.entries()) {
      filesObj[k] = v && typeof v.content === "string" ? v.content : "";
    }
    const payload = JSON.stringify(
      {
        schema: "eigengraph-vault-bundle-v1",
        vault_name: state.vault_name || clean,
        exported_at: new Date().toISOString(),
        folders: VAULT_FOLDERS,
        files: filesObj
      },
      null,
      2
    );
    try {
      const blob = new Blob([payload], { type: "application/json" });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = `${clean}.eigen-vault.json`;
      document.body.appendChild(a);
      a.click();
      document.body.removeChild(a);
      setTimeout(() => URL.revokeObjectURL(url), 1000);
      state.status_msg = `Exported Vault backup '${clean}.eigen-vault.json' (${Object.keys(filesObj).length} files).`;
      persistSnapshot();
    } catch (err) {
      state.error_msg = (err && err.message) ? err.message : String(err);
      persistSnapshot();
    }
  },
  reconnectVault: () => { void reconnectPermissionAsync(); },
  refreshVault: () => { void refreshScanAsync(); },
  disconnectVault: () => { void disconnectVaultAsync(); },
  enterGuestMode: () => {
    state.guest_mode = true;
    state.connected = false;
    state.error_msg = "";
    state.status_msg = "Exploring workspace in Guest Session.";
    persistSnapshot();
  },
  readFileSync: (relPath) => {
    const norm = String(relPath || "").replace(/\\/g, "/");
    const hit = fileCache.get(norm);
    return hit ? hit.content : "";
  },
  readFileSnippetSync: (relPath) => {
    const norm = String(relPath || "").replace(/\\/g, "/");
    const hit = fileCache.get(norm);
    if (hit) return hit.content;
    const lazy = lazyFiles.get(norm);
    return lazy && lazy.head_text ? lazy.head_text : "";
  },
  isFileLazy: (relPath) => {
    const norm = String(relPath || "").replace(/\\/g, "/");
    return lazyFiles.has(norm) && !fileCache.has(norm);
  },
  requestFileAsync: (relPath, mode) => {
    const norm = String(relPath || "").replace(/\\/g, "/");
    const lazy = lazyFiles.get(norm);
    if (!lazy) return false;
    const base = norm.split("/").pop() || norm;
    const resolveFile = async () => {
      try {
        const fileObj = (lazy.handle && typeof lazy.handle.getFile === "function")
          ? await lazy.handle.getFile()
          : lazy.file;
        if (!fileObj) {
          state.error_msg = `Lazy Vault handle missing for '${norm}'.`;
          persistSnapshot();
          return;
        }
        startFileStream(fileObj, base, norm, mode || "vault_open");
      } catch (err) {
        state.error_msg = (err && err.message) ? err.message : String(err);
        persistSnapshot();
      }
    };
    void resolveFile();
    return true;
  },
  pollStreamStateJson: () => {
    if (!activeStream) {
      return JSON.stringify({ active: false });
    }
    advanceActiveStream();
    const s = activeStream;
    return JSON.stringify({
      active: true,
      id: s.id,
      ready: !!s.pendingBuf,
      filename: s.filename,
      rel_path: s.rel_path,
      mode: s.mode,
      loaded_bytes: s.offset,
      total_bytes: s.total_bytes,
      eof: !!s.eof
    });
  },
  takeStreamChunkBytes: () => {
    if (!activeStream || !activeStream.pendingBuf) {
      return new Uint8Array(0);
    }
    const chunk = activeStream.pendingBuf;
    const isEof = !!activeStream.eof;
    activeStream.pendingBuf = null;
    activeStream.pendingLen = 0;
    if (isEof) {
      activeStream.eof_consumed = true;
      state.status_msg = `Loaded '${activeStream.filename}' (${Math.round(activeStream.total_bytes / 1024)} KB).`;
      activeStream = null;
      persistSnapshot();
    } else {
      advanceActiveStream();
    }
    return chunk;
  },
  writeFileAsync: (relPath, content) => {
    const norm = String(relPath || "").replace(/\\/g, "/");
    const now = Date.now();
    lazyFiles.delete(norm);
    fileCache.set(norm, { content: String(content || ""), updated_at: now });
    rebuildProjectsFromCache();
    persistSnapshot();
    void idbPut("files", { path: norm, content: String(content || ""), updated_at: now }).catch(() => {});
    if (state.backend === "fs_access" && activeDirHandle && !state.needs_permission) {
      void writeHandleFile(activeDirHandle, norm, String(content || "")).catch(() => {});
    }
  },
  deleteFileAsync: (relPath) => {
    const norm = String(relPath || "").replace(/\\/g, "/");
    fileCache.delete(norm);
    lazyFiles.delete(norm);
    rebuildProjectsFromCache();
    persistSnapshot();
    void idbDelete("files", norm).catch(() => {});
  },
  saveAutosaveArchive: (json) => {
    const str = String(json || "");
    cachedAutosaveJson = str;
    // Only mirror small snapshots into localStorage; large projects use OPFS + IndexedDB.
    if (str.length <= LOCAL_STORAGE_SAFE_LIMIT) {
      try { window.localStorage.setItem(AUTOSAVE_KEY, str); } catch (_) {}
    }
    void opfsWriteText("workspace_autosave.eigen.json", str).catch(() => {});
    void idbPut("meta", { json: str, updated_at: Date.now() }, "workspace_autosave").catch(() => {});
    void refreshStorageQuotaAsync();
  },
  loadAutosaveArchive: () => cachedAutosaveJson || "",
  saveRecoveryStoreJson: (json) => {
    const str = String(json || "");
    cachedRecoveryJson = str;
    void opfsWriteText("recovery_store.json", str).catch(() => {});
    void idbPut("meta", { json: str, updated_at: Date.now() }, RECOVERY_KEY).catch(() => {});
    void refreshStorageQuotaAsync();
  },
  loadRecoveryStoreJson: () => cachedRecoveryJson || "",
  pollStorageQuotaJson: () => {
    cachedQuota.direct_file_name = directSaveName || null;
    void refreshStorageQuotaAsync();
    return JSON.stringify(cachedQuota);
  },
  bindDirectSaveFile: async (suggestedName) => {
    if (typeof window.showSaveFilePicker !== "function") return false;
    try {
      directSaveHandle = await window.showSaveFilePicker({
        suggestedName: String(suggestedName || "project.eigen.json"),
        types: [{
          description: "EigenGraph Workspace Archive",
          accept: { "application/json": [".eigen.json", ".json", ".ifcx"] }
        }]
      });
      directSaveName = (directSaveHandle && directSaveHandle.name) || String(suggestedName || "project.eigen.json");
      cachedQuota.direct_file_name = directSaveName;
      return true;
    } catch (_) {
      return false;
    }
  },
  saveDirectFile: (content) => {
    if (!directSaveHandle) return false;
    const payload = String(content || "");
    void (async () => {
      try {
        const writable = await directSaveHandle.createWritable();
        await writable.write(payload);
        await writable.close();
        state.status_msg = `Saved directly to '${directSaveName}'.`;
        persistSnapshot();
        void refreshStorageQuotaAsync();
      } catch (err) {
        state.error_msg = `Direct save failed: ${err}`;
        persistSnapshot();
      }
    })();
    return true;
  },
  getDirectFileName: () => directSaveName || "",
  openFilePicker: (accept) => {
    if (!activeFileInput) {
      activeFileInput = document.createElement("input");
      activeFileInput.type = "file";
      activeFileInput.style.display = "none";
      document.body.appendChild(activeFileInput);
      activeFileInput.addEventListener("change", async () => {
        try {
          const file = activeFileInput.files && activeFileInput.files[0];
          if (!file) return;
          if (file.size <= INLINE_CACHE_LIMIT) {
            const text = await file.text();
            if (!(await tryImportVaultBundle(file.name, text))) {
              pendingPickedFileJson = JSON.stringify({ filename: file.name, content: text });
              state.status_msg = `Imported '${file.name}' (${Math.round(file.size / 1024)} KB).`;
              persistSnapshot();
            }
          } else {
            startFileStream(file, file.name, file.name, "picked_import");
          }
        } catch (err) {
          state.error_msg = (err && err.message) ? err.message : String(err);
          persistSnapshot();
        } finally {
          activeFileInput.value = "";
        }
      });
    }
    activeFileInput.accept = accept || ".ifcx,.eigen,.json,.geojson,.csv,.xyz,.e2k";
    activeFileInput.click();
  },
  pollPickedFileJson: () => {
    const out = pendingPickedFileJson;
    pendingPickedFileJson = "";
    return out || "";
  },
  listCachedFilesJson: () => {
    const items = [];
    for (const [relPath, entry] of fileCache.entries()) {
      const norm = String(relPath || "").replace(/\\/g, "/");
      const parts = norm.split("/");
      const category = parts.length > 1 ? parts[0] : "Vault Root";
      items.push({
        rel_path: norm,
        category,
        size_bytes: entry && typeof entry.content === "string" ? entry.content.length : 0
      });
    }
    for (const [relPath, lazy] of lazyFiles.entries()) {
      const norm = String(relPath || "").replace(/\\/g, "/");
      if (fileCache.has(norm)) continue;
      const parts = norm.split("/");
      const category = parts.length > 1 ? parts[0] : "Vault Root";
      items.push({
        rel_path: norm,
        category,
        size_bytes: Number(lazy.size_bytes || 0)
      });
    }
    items.sort((a, b) => a.rel_path.localeCompare(b.rel_path));
    return JSON.stringify(items);
  },
  saveGeminiKeyOptIn: (remember, apiKey) => {
    try {
      if (remember && apiKey && String(apiKey).trim().length > 0) {
        window.localStorage.setItem("eigengraph_gemini_optin_v1", "1");
        window.localStorage.setItem("eigengraph_gemini_key_v1", String(apiKey).trim());
      } else {
        window.localStorage.removeItem("eigengraph_gemini_optin_v1");
        window.localStorage.removeItem("eigengraph_gemini_key_v1");
      }
    } catch (_) {}
  },
  loadGeminiKeyOptInJson: () => {
    try {
      const optIn = window.localStorage.getItem("eigengraph_gemini_optin_v1") === "1";
      const key = optIn ? (window.localStorage.getItem("eigengraph_gemini_key_v1") || "") : "";
      return JSON.stringify({ remember: optIn, api_key: key });
    } catch (_) {
      return JSON.stringify({ remember: false, api_key: "" });
    }
  }
};

window.EigenGraphImageRefBridge = (function () {
  const pendingImages = [];

  function analyzeCanvasPixels(ctx, w, h) {
    const fallback = {
      aspect_ratio: w / Math.max(1, h),
      upper_sky_ratio: 0.25,
      roof_slope_hint: "pitched_or_gable",
      horizontal_band_score: 0.45,
      dark_opening_ratio: 0.14,
      dominant_hex: "#94A3B8",
      estimated_window_bays: 2,
      estimated_floors_visual: 2,
      has_canopy_or_porch: true,
      roof_hex: "#64748B"
    };
    try {
      const data = ctx.getImageData(0, 0, w, h).data;
      let upperSky = 0;
      let upperTotal = 0;
      let darkPixels = 0;
      let totalPixels = 0;
      let sumR = 0;
      let sumG = 0;
      let sumB = 0;
      let roofR = 0;
      let roofG = 0;
      let roofB = 0;
      let roofSamples = 0;
      let rowTransitions = 0;
      let colTransitions = 0;
      const zoneDark = [0, 0, 0, 0, 0, 0, 0, 0, 0];
      const zoneCount = [0, 0, 0, 0, 0, 0, 0, 0, 0];
      const midRowChanges = new Array(Math.max(1, Math.floor(h / 2))).fill(0);
      let colTransitionStripes = 0;
      let prevColDark = false;
      const midY = Math.floor(h * 0.52);

      for (let y = 0; y < h; y += 2) {
        const zy = y < h * 0.33 ? 0 : (y < h * 0.67 ? 1 : 2);
        for (let x = 0; x < w; x += 2) {
          const zx = x < w * 0.33 ? 0 : (x < w * 0.67 ? 1 : 2);
          const zIdx = zy * 3 + zx;
          const idx = (y * w + x) * 4;
          const r = data[idx];
          const g = data[idx + 1];
          const b = data[idx + 2];
          const lum = 0.299 * r + 0.587 * g + 0.114 * b;
          totalPixels += 1;
          sumR += r;
          sumG += g;
          sumB += b;
          zoneCount[zIdx] += 1;
          if (lum < 72) {
            darkPixels += 1;
            zoneDark[zIdx] += 1;
          }
          if (y < h * 0.28) {
            upperTotal += 1;
            if (lum > 165 || (b > r + 15 && lum > 110)) upperSky += 1;
            else {
              roofR += r;
              roofG += g;
              roofB += b;
              roofSamples += 1;
            }
          }
          if (Math.abs(y - midY) <= 1) {
            const isDark = lum < 85;
            if (isDark !== prevColDark) colTransitionStripes += 1;
            prevColDark = isDark;
          }
          if (x + 2 < w && y + 2 < h) {
            const idxRight = (y * w + (x + 2)) * 4;
            const idxDown = ((y + 2) * w + x) * 4;
            const lumR = 0.299 * data[idxRight] + 0.587 * data[idxRight + 1] + 0.114 * data[idxRight + 2];
            const lumD = 0.299 * data[idxDown] + 0.587 * data[idxDown + 1] + 0.114 * data[idxDown + 2];
            if (Math.abs(lum - lumD) > 22) {
              rowTransitions += 1;
              const ry = Math.min(midRowChanges.length - 1, Math.floor(y / 2));
              midRowChanges[ry] += 1;
            }
            if (Math.abs(lum - lumR) > 22) colTransitions += 1;
          }
        }
      }
      const avgR = Math.min(255, Math.round(sumR / Math.max(1, totalPixels)));
      const avgG = Math.min(255, Math.round(sumG / Math.max(1, totalPixels)));
      const avgB = Math.min(255, Math.round(sumB / Math.max(1, totalPixels)));
      const rfR = Math.min(255, Math.round((roofSamples > 0 ? roofR / roofSamples : avgR * 0.8)));
      const rfG = Math.min(255, Math.round((roofSamples > 0 ? roofG / roofSamples : avgG * 0.8)));
      const rfB = Math.min(255, Math.round((roofSamples > 0 ? roofB / roofSamples : avgB * 0.8)));
      const toHex = (n) => n.toString(16).padStart(2, "0").toUpperCase();
      const upperRatio = upperSky / Math.max(1, upperTotal);
      const horizScore = rowTransitions / Math.max(1, rowTransitions + colTransitions);
      const lowerCenterShadow = zoneDark[7] / Math.max(1, zoneCount[7]);
      const estimatedBays = Math.max(1, Math.min(4, Math.round(colTransitionStripes / 6)));
      const strongHorizBands = midRowChanges.filter((v) => v > (w / 6)).length;
      const estimatedFloors = Math.max(1, Math.min(6, Math.round(strongHorizBands / 6) || (w < h ? 2 : 1)));
      return {
        aspect_ratio: Number((w / Math.max(1, h)).toFixed(3)),
        upper_sky_ratio: Number(upperRatio.toFixed(3)),
        roof_slope_hint: upperRatio > 0.42 ? "pitched_or_gable" : "flat_or_low_slope",
        horizontal_band_score: Number(horizScore.toFixed(3)),
        dark_opening_ratio: Number((darkPixels / Math.max(1, totalPixels)).toFixed(3)),
        dominant_hex: `#${toHex(avgR)}${toHex(avgG)}${toHex(avgB)}`,
        estimated_window_bays: estimatedBays,
        estimated_floors_visual: estimatedFloors,
        has_canopy_or_porch: lowerCenterShadow > 0.16,
        roof_hex: `#${toHex(rfR)}${toHex(rfG)}${toHex(rfB)}`
      };
    } catch (_) {
      return fallback;
    }
  }

  async function processImageFile(file) {
    if (!file) return false;
    const mime = String(file.type || "image/jpeg").toLowerCase();
    const dataUrlRaw = await new Promise((resolve, reject) => {
      const reader = new FileReader();
      reader.onload = () => resolve(String(reader.result || ""));
      reader.onerror = () => reject(new Error("Failed to read image file"));
      reader.readAsDataURL(file);
    });
    const img = await new Promise((resolve, reject) => {
      const el = new Image();
      el.onload = () => resolve(el);
      el.onerror = () => reject(new Error("Invalid image format"));
      el.src = dataUrlRaw;
    });
    const maxEdge = 512;
    const origW = Math.max(1, img.naturalWidth || img.width || 512);
    const origH = Math.max(1, img.naturalHeight || img.height || 384);
    const scale = Math.min(1.0, maxEdge / Math.max(origW, origH));
    const w = Math.max(1, Math.round(origW * scale));
    const h = Math.max(1, Math.round(origH * scale));
    const canvas = document.createElement("canvas");
    canvas.width = w;
    canvas.height = h;
    const ctx = canvas.getContext("2d");
    let metrics = null;
    let compressedUrl = dataUrlRaw;
    if (ctx) {
      ctx.drawImage(img, 0, 0, w, h);
      metrics = analyzeCanvasPixels(ctx, w, h);
      try {
        compressedUrl = canvas.toDataURL("image/jpeg", 0.82);
      } catch (_) {}
    }
    pendingImages.push({
      filename: file.name || "reference.jpg",
      mime_type: "image/jpeg",
      size_bytes: Number(file.size || compressedUrl.length),
      width_px: origW,
      height_px: origH,
      data_url: compressedUrl,
      metrics,
      visual_brief: ""
    });
    state.status_msg = `Attached reference photo '${file.name}' (${origW}x${origH}).`;
    persistSnapshot();
    return true;
  }

  return {
    ingestFile: processImageFile,
    openImagePicker: () => {
      try {
        const inp = document.createElement("input");
        inp.type = "file";
        inp.accept = "image/jpeg,image/jpg,image/png,image/webp,.jpg,.jpeg,.png,.webp";
        inp.style.display = "none";
        inp.onchange = async () => {
          try {
            if (inp.files && inp.files[0]) {
              await processImageFile(inp.files[0]);
            }
          } catch (err) {
            state.status_msg = "Image upload failed: " + ((err && err.message) ? err.message : String(err));
            persistSnapshot();
          } finally {
            try { inp.remove(); } catch (_) {}
          }
        };
        document.body.appendChild(inp);
        inp.click();
      } catch (err) {
        state.status_msg = "Could not open image picker: " + ((err && err.message) ? err.message : String(err));
        persistSnapshot();
      }
    },
    pollImagesJson: () => {
      if (pendingImages.length === 0) return "";
      const drained = pendingImages.splice(0, pendingImages.length);
      return JSON.stringify(drained);
    }
  };
})();

window.addEventListener("dragover", (e) => {
  if (e && e.dataTransfer && e.dataTransfer.types && Array.from(e.dataTransfer.types).includes("Files")) {
    e.preventDefault();
  }
});
window.addEventListener("drop", async (e) => {
  if (!e || !e.dataTransfer || !e.dataTransfer.files || e.dataTransfer.files.length === 0) return;
  e.preventDefault();
  try {
    const file = e.dataTransfer.files[0];
    const lowName = file && file.name ? file.name.toLowerCase() : "";
    const isImg = Boolean(
      file &&
      ((file.type && file.type.startsWith("image/")) ||
        lowName.endsWith(".jpg") ||
        lowName.endsWith(".jpeg") ||
        lowName.endsWith(".png") ||
        lowName.endsWith(".webp"))
    );
    if (isImg && window.EigenGraphImageRefBridge) {
      await window.EigenGraphImageRefBridge.ingestFile(file);
    } else if (file && file.size <= INLINE_CACHE_LIMIT) {
      const text = await file.text();
      if (!(await tryImportVaultBundle(file.name, text))) {
        pendingPickedFileJson = JSON.stringify({ filename: file.name, content: text });
        state.status_msg = `Dropped '${file.name}' (${Math.round(file.size / 1024)} KB).`;
        persistSnapshot();
      }
    } else if (file) {
      startFileStream(file, file.name, file.name, "picked_import");
    }
  } catch (err) {
    state.error_msg = (err && err.message) ? err.message : String(err);
    persistSnapshot();
  }
});

void hydrateOnStartup();
})();
