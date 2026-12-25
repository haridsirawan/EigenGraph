//! web_bridge.rs — Cross-platform browser/WASM integration helpers for timestamps, downloads, and persistent Web Vault I/O.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WebVaultProjectMeta {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub filename: String,
    #[serde(default)]
    pub rel_path: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub node_count: usize,
    #[serde(default)]
    pub member_count: usize,
    #[serde(default)]
    pub size_bytes: usize,
    #[serde(default)]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WebVaultStateSnapshot {
    #[serde(default)]
    pub connected: bool,
    #[serde(default)]
    pub guest_mode: bool,
    #[serde(default)]
    pub vault_name: String,
    #[serde(default)]
    pub backend: String,
    #[serde(default)]
    pub fs_supported: bool,
    #[serde(default)]
    pub needs_permission: bool,
    #[serde(default)]
    pub busy: bool,
    #[serde(default)]
    pub status_msg: String,
    #[serde(default)]
    pub error_msg: String,
    #[serde(default)]
    pub version: u64,
    #[serde(default)]
    pub projects: Vec<WebVaultProjectMeta>,
}

/// Returns a human-readable UNIX epoch timestamp string without panicking on `wasm32`.
pub fn unix_timestamp_label() -> String {
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| format!("Epoch +{}s", d.as_secs()))
            .unwrap_or_else(|_| "Live".to_string())
    }

    #[cfg(target_arch = "wasm32")]
    {
        let secs = (js_sys::Date::now() / 1000.0).max(0.0) as u64;
        format!("Epoch +{}s", secs)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ImportedFilePayload {
    pub filename: String,
    pub content: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WebVaultFileMeta {
    #[serde(default)]
    pub rel_path: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub size_bytes: usize,
}

#[cfg(not(target_arch = "wasm32"))]
static PENDING_NATIVE_IMPORTED_FILE: std::sync::Mutex<Option<ImportedFilePayload>> =
    std::sync::Mutex::new(None);

#[cfg(target_arch = "wasm32")]
mod js_vault {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = EigenGraphVaultBridge, js_name = getVersion)]
        pub fn get_version() -> u32;

        #[wasm_bindgen(js_namespace = EigenGraphVaultBridge, js_name = getStateJson)]
        pub fn get_state_json() -> String;

        #[wasm_bindgen(js_namespace = EigenGraphVaultBridge, js_name = connectExistingVault)]
        pub fn connect_existing_vault();

        #[wasm_bindgen(js_namespace = EigenGraphVaultBridge, js_name = connectIndexedDbVault)]
        pub fn connect_indexeddb_vault(name: &str);

        #[wasm_bindgen(js_namespace = EigenGraphVaultBridge, js_name = createNewVault)]
        pub fn create_new_vault(name: &str, force_indexeddb: bool);

        #[wasm_bindgen(js_namespace = EigenGraphVaultBridge, js_name = reconnectVault)]
        pub fn reconnect_vault();

        #[wasm_bindgen(js_namespace = EigenGraphVaultBridge, js_name = refreshVault)]
        pub fn refresh_vault();

        #[wasm_bindgen(js_namespace = EigenGraphVaultBridge, js_name = disconnectVault)]
        pub fn disconnect_vault();

        #[wasm_bindgen(js_namespace = EigenGraphVaultBridge, js_name = enterGuestMode)]
        pub fn enter_guest_mode();

        #[wasm_bindgen(js_namespace = EigenGraphVaultBridge, js_name = readFileSync)]
        pub fn read_file_sync(rel_path: &str) -> String;

        #[wasm_bindgen(js_namespace = EigenGraphVaultBridge, js_name = readFileSnippetSync)]
        pub fn read_file_snippet_sync(rel_path: &str) -> String;

        #[wasm_bindgen(js_namespace = EigenGraphVaultBridge, js_name = isFileLazy)]
        pub fn is_file_lazy(rel_path: &str) -> bool;

        #[wasm_bindgen(js_namespace = EigenGraphVaultBridge, js_name = requestFileAsync)]
        pub fn request_file_async(rel_path: &str, mode: &str) -> bool;

        #[wasm_bindgen(js_namespace = EigenGraphVaultBridge, js_name = pollStreamStateJson)]
        pub fn poll_stream_state_json() -> String;

        #[wasm_bindgen(js_namespace = EigenGraphVaultBridge, js_name = takeStreamChunkBytes)]
        pub fn take_stream_chunk_bytes() -> js_sys::Uint8Array;

        #[wasm_bindgen(js_namespace = EigenGraphVaultBridge, js_name = writeFileAsync)]
        pub fn write_file_async(rel_path: &str, content: &str);

        #[wasm_bindgen(js_namespace = EigenGraphVaultBridge, js_name = deleteFileAsync)]
        pub fn delete_file_async(rel_path: &str);

        #[wasm_bindgen(js_namespace = EigenGraphVaultBridge, js_name = saveAutosaveArchive)]
        pub fn save_autosave_archive(json: &str);

        #[wasm_bindgen(js_namespace = EigenGraphVaultBridge, js_name = loadAutosaveArchive)]
        pub fn load_autosave_archive() -> String;

        #[wasm_bindgen(js_namespace = EigenGraphVaultBridge, js_name = saveRecoveryStoreJson)]
        pub fn save_recovery_store_json(json: &str);

        #[wasm_bindgen(js_namespace = EigenGraphVaultBridge, js_name = loadRecoveryStoreJson)]
        pub fn load_recovery_store_json() -> String;

        #[wasm_bindgen(js_namespace = EigenGraphVaultBridge, js_name = pollStorageQuotaJson)]
        pub fn poll_storage_quota_json() -> String;

        #[wasm_bindgen(js_namespace = EigenGraphVaultBridge, js_name = bindDirectSaveFile)]
        pub fn bind_direct_save_file(suggested_name: &str);

        #[wasm_bindgen(js_namespace = EigenGraphVaultBridge, js_name = saveDirectFile)]
        pub fn save_direct_file(content: &str) -> bool;

        #[wasm_bindgen(js_namespace = EigenGraphVaultBridge, js_name = getDirectFileName)]
        pub fn get_direct_file_name() -> String;

        #[wasm_bindgen(js_namespace = EigenGraphVaultBridge, js_name = openFilePicker)]
        pub fn open_file_picker(accept: &str);

        #[wasm_bindgen(js_namespace = EigenGraphVaultBridge, js_name = pollPickedFileJson)]
        pub fn poll_picked_file_json() -> String;

        #[wasm_bindgen(js_namespace = EigenGraphVaultBridge, js_name = listCachedFilesJson)]
        pub fn list_cached_files_json() -> String;

        #[wasm_bindgen(js_namespace = EigenGraphVaultBridge, js_name = downloadVaultBundle)]
        pub fn download_vault_bundle(vault_name: &str);

        #[wasm_bindgen(js_namespace = EigenGraphVaultBridge, js_name = saveGeminiKeyOptIn)]
        pub fn save_gemini_key_opt_in(remember: bool, api_key: &str);

        #[wasm_bindgen(js_namespace = EigenGraphVaultBridge, js_name = loadGeminiKeyOptInJson)]
        pub fn load_gemini_key_opt_in_json() -> String;
    }

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = EigenGraphWorkerBridge, js_name = isSupported)]
        pub fn worker_is_supported() -> bool;

        #[wasm_bindgen(js_namespace = EigenGraphWorkerBridge, js_name = startReplayJob)]
        pub fn worker_start_replay_job(job_id: u32, payload_json: &str) -> bool;

        #[wasm_bindgen(js_namespace = EigenGraphWorkerBridge, js_name = pollJobStateJson)]
        pub fn worker_poll_job_state_json(job_id: u32) -> String;

        #[wasm_bindgen(js_namespace = EigenGraphWorkerBridge, js_name = cancelJob)]
        pub fn worker_cancel_job(job_id: u32);
    }

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = EigenGraphWebLlmBridge, js_name = isSupported)]
        pub fn webllm_is_supported() -> bool;

        #[wasm_bindgen(js_namespace = EigenGraphWebLlmBridge, js_name = getStateJson)]
        pub fn webllm_get_state_json() -> String;

        #[wasm_bindgen(js_namespace = EigenGraphWebLlmBridge, js_name = loadModel)]
        pub fn webllm_load_model(model_id: &str, custom_model_url: &str, custom_model_lib_url: &str);

        #[wasm_bindgen(js_namespace = EigenGraphWebLlmBridge, js_name = unloadModel)]
        pub fn webllm_unload_model();

        #[wasm_bindgen(js_namespace = EigenGraphWebLlmBridge, js_name = startChat)]
        pub fn webllm_start_chat(req_id: u32, payload_json: &str) -> bool;

        #[wasm_bindgen(js_namespace = EigenGraphWebLlmBridge, js_name = pollRepliesJson)]
        pub fn webllm_poll_replies_json() -> String;

        #[wasm_bindgen(js_namespace = EigenGraphWebLlmBridge, js_name = saveConfig)]
        pub fn webllm_save_config(json: &str);

        #[wasm_bindgen(js_namespace = EigenGraphWebLlmBridge, js_name = loadConfigJson)]
        pub fn webllm_load_config_json() -> String;

        #[wasm_bindgen(js_namespace = EigenGraphWebLlmBridge, js_name = interruptChat)]
        pub fn webllm_interrupt_chat();

        #[wasm_bindgen(js_namespace = EigenGraphWebLlmBridge, js_name = clearCache)]
        pub fn webllm_clear_cache();
    }

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = EigenGraphGeoStreamBridge, js_name = geocodeSearch)]
        pub fn geo_geocode_search(req_id: u32, query: &str) -> bool;

        #[wasm_bindgen(js_namespace = EigenGraphGeoStreamBridge, js_name = fetchRealWorldSite)]
        pub fn geo_fetch_real_world_site(
            req_id: u32,
            lat: f64,
            lon: f64,
            radius_m: f64,
            grid_res: u32,
            place_label: &str,
        ) -> bool;

        #[wasm_bindgen(js_namespace = EigenGraphGeoStreamBridge, js_name = pollEventsJson)]
        pub fn geo_poll_events_json() -> String;
    }

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = EigenGraphTileBridge, js_name = requestTile)]
        pub fn tile_request(basemap: &str, z: u8, x: u32, y: u32) -> bool;

        #[wasm_bindgen(js_namespace = EigenGraphTileBridge, js_name = pollNextTileMetaJson)]
        pub fn tile_poll_next_meta_json() -> String;

        #[wasm_bindgen(js_namespace = EigenGraphTileBridge, js_name = takeLastTileBytes)]
        pub fn tile_take_last_bytes() -> js_sys::Uint8Array;

        #[wasm_bindgen(js_namespace = EigenGraphTileBridge, js_name = requestDemTile)]
        pub fn dem_tile_request(z: u8, x: u32, y: u32) -> bool;

        #[wasm_bindgen(js_namespace = EigenGraphTileBridge, js_name = pollNextDemMetaJson)]
        pub fn dem_tile_poll_next_meta_json() -> String;

        #[wasm_bindgen(js_namespace = EigenGraphTileBridge, js_name = takeLastDemElevations)]
        pub fn dem_tile_take_last_elevations() -> js_sys::Float32Array;

        #[wasm_bindgen(js_namespace = EigenGraphTileBridge, js_name = requestOsmTile)]
        pub fn osm_tile_request(
            z: u8,
            x: u32,
            y: u32,
            south: f64,
            west: f64,
            north: f64,
            east: f64,
        ) -> bool;

        #[wasm_bindgen(js_namespace = EigenGraphTileBridge, js_name = pollNextOsmTileJson)]
        pub fn osm_tile_poll_next_json() -> String;

        #[wasm_bindgen(js_namespace = EigenGraphTileBridge, js_name = getCacheStatsJson)]
        pub fn earth_tile_cache_stats_json() -> String;

        #[wasm_bindgen(js_namespace = EigenGraphTileBridge, js_name = clearPersistentCache)]
        pub fn earth_tile_clear_persistent_cache() -> bool;
    }

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = EigenGraphImageRefBridge, js_name = openImagePicker)]
        pub fn image_ref_open_picker();

        #[wasm_bindgen(js_namespace = EigenGraphImageRefBridge, js_name = pollImagesJson)]
        pub fn image_ref_poll_images_json() -> String;
    }
}

/// Returns true when the browser environment supports inline Blob WebWorker background execution.
pub fn worker_bridge_supported() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        js_vault::worker_is_supported()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

/// Dispatches an asynchronous NL-THA + `StructGNN-CRC` job to the browser Blob WebWorker.
pub fn worker_bridge_start_replay(job_id: u32, payload_json: &str) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        js_vault::worker_start_replay_job(job_id, payload_json)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (job_id, payload_json);
        false
    }
}

/// Polls non-blocking JSON progress / completion payload from the browser Blob WebWorker.
pub fn worker_bridge_poll_replay(job_id: u32) -> String {
    #[cfg(target_arch = "wasm32")]
    {
        js_vault::worker_poll_job_state_json(job_id)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = job_id;
        String::new()
    }
}

/// Cancels an active or superseded browser Blob WebWorker job.
pub fn worker_bridge_cancel_replay(job_id: u32) {
    #[cfg(target_arch = "wasm32")]
    js_vault::worker_cancel_job(job_id);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = job_id;
}

pub fn vault_bridge_version() -> u64 {
    #[cfg(target_arch = "wasm32")]
    {
        js_vault::get_version() as u64
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        0
    }
}

pub fn vault_state_snapshot() -> WebVaultStateSnapshot {
    #[cfg(target_arch = "wasm32")]
    {
        let raw = js_vault::get_state_json();
        serde_json::from_str::<WebVaultStateSnapshot>(&raw).unwrap_or_default()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        WebVaultStateSnapshot::default()
    }
}

pub fn vault_connect_existing() {
    #[cfg(target_arch = "wasm32")]
    js_vault::connect_existing_vault();
}

pub fn vault_connect_indexeddb(name: &str) {
    #[cfg(target_arch = "wasm32")]
    js_vault::connect_indexeddb_vault(name);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = name;
}

pub fn vault_create_new(name: &str, force_indexeddb: bool) {
    #[cfg(target_arch = "wasm32")]
    js_vault::create_new_vault(name, force_indexeddb);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (name, force_indexeddb);
}

pub fn vault_reconnect() {
    #[cfg(target_arch = "wasm32")]
    js_vault::reconnect_vault();
}

pub fn vault_refresh() {
    #[cfg(target_arch = "wasm32")]
    js_vault::refresh_vault();
}

pub fn vault_disconnect() {
    #[cfg(target_arch = "wasm32")]
    js_vault::disconnect_vault();
}

pub fn vault_enter_guest_mode() {
    #[cfg(target_arch = "wasm32")]
    js_vault::enter_guest_mode();
}

/// Triggers browser download of a complete Obsidian-style `.eigen-vault.json` archive
/// on Firefox, Safari, or Chrome when local directory sync is unavailable.
pub fn vault_download_bundle(vault_name: &str) {
    #[cfg(target_arch = "wasm32")]
    js_vault::download_vault_bundle(vault_name);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = vault_name;
}

pub fn vault_read_file(rel_path: &str) -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        let content = js_vault::read_file_sync(rel_path);
        if content.is_empty() {
            None
        } else {
            Some(content)
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = rel_path;
        None
    }
}

/// Reads either full inline cached text or the bounded head preview of a lazy large file for quick snippets.
pub fn vault_read_file_snippet(rel_path: &str) -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        let content = js_vault::read_file_snippet_sync(rel_path);
        if content.is_empty() {
            None
        } else {
            Some(content)
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = rel_path;
        None
    }
}

/// Returns true when the given Vault file is indexed lazily on disk/handle rather than held in RAM.
pub fn vault_is_file_lazy(rel_path: &str) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        js_vault::is_file_lazy(rel_path)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = rel_path;
        false
    }
}

/// Starts asynchronous chunked binary streaming of a lazy Vault file in browser WASM.
pub fn vault_request_file_async(rel_path: &str, mode: &str) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        js_vault::request_file_async(rel_path, mode)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (rel_path, mode);
        false
    }
}

#[cfg(target_arch = "wasm32")]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct JsStreamStatus {
    #[serde(default)]
    active: bool,
    #[serde(default)]
    id: u64,
    #[serde(default)]
    ready: bool,
    #[serde(default)]
    filename: String,
    #[serde(default)]
    rel_path: String,
    #[serde(default)]
    mode: String,
    #[serde(default)]
    loaded_bytes: usize,
    #[serde(default)]
    total_bytes: usize,
    #[serde(default)]
    eof: bool,
}

#[cfg(target_arch = "wasm32")]
struct WasmStreamBuffer {
    stream_id: u64,
    filename: String,
    rel_path: String,
    mode: String,
    bytes: Vec<u8>,
}

#[cfg(target_arch = "wasm32")]
static ACTIVE_WASM_STREAM: std::sync::Mutex<Option<WasmStreamBuffer>> =
    std::sync::Mutex::new(None);

/// Result of polling any active chunked large-file stream from browser JS into Rust memory.
#[derive(Debug, Clone)]
pub enum FileStreamPollResult {
    Idle,
    Progress {
        filename: String,
        loaded_bytes: usize,
        total_bytes: usize,
    },
    Completed {
        filename: String,
        rel_path: String,
        mode: String,
        content: String,
    },
}

/// Drains one ready binary chunk per call from JS `Blob.slice` without crossing JS's 512 MB single-string ceiling.
pub fn poll_file_stream_event() -> FileStreamPollResult {
    #[cfg(target_arch = "wasm32")]
    {
        let raw_status = js_vault::poll_stream_state_json();
        let Ok(st) = serde_json::from_str::<JsStreamStatus>(&raw_status) else {
            return FileStreamPollResult::Idle;
        };
        if !st.active {
            return FileStreamPollResult::Idle;
        }
        if !st.ready {
            return FileStreamPollResult::Progress {
                filename: st.filename,
                loaded_bytes: st.loaded_bytes,
                total_bytes: st.total_bytes,
            };
        }
        let chunk_arr = js_vault::take_stream_chunk_bytes();
        let chunk = chunk_arr.to_vec();
        let Ok(mut guard) = ACTIVE_WASM_STREAM.lock() else {
            return FileStreamPollResult::Idle;
        };
        let buf_state = match guard.as_mut() {
            Some(existing) if existing.stream_id == st.id => existing,
            _ => {
                *guard = Some(WasmStreamBuffer {
                    stream_id: st.id,
                    filename: st.filename.clone(),
                    rel_path: st.rel_path.clone(),
                    mode: st.mode.clone(),
                    bytes: Vec::with_capacity(st.total_bytes.min(128 * 1024 * 1024)),
                });
                guard.as_mut().unwrap()
            }
        };
        buf_state.bytes.extend_from_slice(&chunk);
        if st.eof {
            let finished = guard.take().unwrap();
            let text = match String::from_utf8(finished.bytes) {
                Ok(s) => s,
                Err(e) => String::from_utf8_lossy(e.as_bytes()).into_owned(),
            };
            FileStreamPollResult::Completed {
                filename: finished.filename,
                rel_path: finished.rel_path,
                mode: finished.mode,
                content: text,
            }
        } else {
            FileStreamPollResult::Progress {
                filename: st.filename,
                loaded_bytes: st.loaded_bytes,
                total_bytes: st.total_bytes,
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        FileStreamPollResult::Idle
    }
}

pub fn vault_list_files() -> Vec<WebVaultFileMeta> {
    #[cfg(target_arch = "wasm32")]
    {
        let raw = js_vault::list_cached_files_json();
        serde_json::from_str::<Vec<WebVaultFileMeta>>(&raw).unwrap_or_default()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        Vec::new()
    }
}

pub fn vault_write_file(rel_path: &str, content: &str) {
    #[cfg(target_arch = "wasm32")]
    js_vault::write_file_async(rel_path, content);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (rel_path, content);
}

pub fn vault_delete_file(rel_path: &str) {
    #[cfg(target_arch = "wasm32")]
    js_vault::delete_file_async(rel_path);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = rel_path;
}

pub fn workspace_autosave_save(json: &str) {
    #[cfg(target_arch = "wasm32")]
    js_vault::save_autosave_archive(json);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = json;
}

pub fn workspace_autosave_load() -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        let raw = js_vault::load_autosave_archive();
        if raw.trim().is_empty() {
            None
        } else {
            Some(raw)
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        None
    }
}

pub fn trigger_file_picker(accept: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        js_vault::open_file_picker(accept);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = accept;
        if let Some((filename, content)) = pick_file_native("Open EigenGraph File (.ifcx, .eigen, .json, .csv)") {
            if let Ok(mut guard) = PENDING_NATIVE_IMPORTED_FILE.lock() {
                *guard = Some(ImportedFilePayload { filename, content });
            }
        }
    }
}

pub fn poll_imported_file() -> Option<ImportedFilePayload> {
    #[cfg(target_arch = "wasm32")]
    {
        let raw = js_vault::poll_picked_file_json();
        if raw.trim().is_empty() {
            return None;
        }
        serde_json::from_str::<ImportedFilePayload>(&raw).ok()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Ok(mut guard) = PENDING_NATIVE_IMPORTED_FILE.lock() {
            guard.take()
        } else {
            None
        }
    }
}

/// Opens a native OS file picker dialog and reads the selected file into UTF-8 text.
#[cfg(not(target_arch = "wasm32"))]
pub fn pick_file_native(prompt_title: &str) -> Option<(String, String)> {
    #[cfg(target_os = "macos")]
    {
        let script = format!(
            "POSIX path of (choose file with prompt \"{}\")",
            prompt_title.replace('"', "")
        );
        if let Ok(out) = std::process::Command::new("osascript")
            .args(["-e", &script])
            .output()
        {
            if out.status.success() {
                let path_str = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !path_str.is_empty() {
                    let path = std::path::PathBuf::from(&path_str);
                    if let Ok(content) = std::fs::read_to_string(&path) {
                        let fname = path
                            .file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or("imported_file")
                            .to_string();
                        return Some((fname, content));
                    }
                }
            }
        }
        None
    }
    #[cfg(target_os = "linux")]
    {
        if let Ok(out) = std::process::Command::new("zenity")
            .args(["--file-selection", &format!("--title={prompt_title}")])
            .output()
        {
            if out.status.success() {
                let path_str = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !path_str.is_empty() {
                    let path = std::path::PathBuf::from(&path_str);
                    if let Ok(content) = std::fs::read_to_string(&path) {
                        let fname = path
                            .file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or("imported_file")
                            .to_string();
                        return Some((fname, content));
                    }
                }
            }
        }
        None
    }
    #[cfg(target_os = "windows")]
    {
        let ps_cmd = format!(
            "Add-Type -AssemblyName System.Windows.Forms; $f = New-Object System.Windows.Forms.OpenFileDialog; $f.Title = '{}'; if($f.ShowDialog() -eq 'OK'){{ $f.FileName }}",
            prompt_title.replace('\'', "")
        );
        if let Ok(out) = std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", &ps_cmd])
            .output()
        {
            if out.status.success() {
                let path_str = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !path_str.is_empty() {
                    let path = std::path::PathBuf::from(&path_str);
                    if let Ok(content) = std::fs::read_to_string(&path) {
                        let fname = path
                            .file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or("imported_file")
                            .to_string();
                        return Some((fname, content));
                    }
                }
            }
        }
        None
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        let _ = prompt_title;
        None
    }
}

/// Opens a native OS folder selection dialog when running natively on desktop.
#[cfg(not(target_arch = "wasm32"))]
pub fn pick_folder_native(prompt_title: &str) -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        let script = format!(
            "POSIX path of (choose folder with prompt \"{}\")",
            prompt_title.replace('"', "")
        );
        if let Ok(out) = std::process::Command::new("osascript")
            .args(["-e", &script])
            .output()
        {
            if out.status.success() {
                let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !path.is_empty() {
                    return Some(path.trim_end_matches('/').to_string());
                }
            }
        }
        None
    }
    #[cfg(target_os = "linux")]
    {
        if let Ok(out) = std::process::Command::new("zenity")
            .args(["--file-selection", "--directory", &format!("--title={prompt_title}")])
            .output()
        {
            if out.status.success() {
                let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !path.is_empty() {
                    return Some(path);
                }
            }
        }
        None
    }
    #[cfg(target_os = "windows")]
    {
        let ps_cmd = format!(
            "Add-Type -AssemblyName System.Windows.Forms; $f = New-Object System.Windows.Forms.FolderBrowserDialog; $f.Description = '{}'; if($f.ShowDialog() -eq 'OK'){{ $f.SelectedPath }}",
            prompt_title.replace('\'', "")
        );
        if let Ok(out) = std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", &ps_cmd])
            .output()
        {
            if out.status.success() {
                let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !path.is_empty() {
                    return Some(path);
                }
            }
        }
        None
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        let _ = prompt_title;
        None
    }
}

/// Triggers an immediate browser file download when running on WebAssembly (`wasm32`).
#[cfg(target_arch = "wasm32")]
pub fn trigger_browser_download(
    filename: &str,
    bytes: &[u8],
    mime_type: &str,
) -> Result<String, String> {
    use wasm_bindgen::JsCast as _;

    let window = web_sys::window().ok_or_else(|| "Browser window unavailable".to_string())?;
    let document = window
        .document()
        .ok_or_else(|| "Browser document unavailable".to_string())?;

    let uint8_array = js_sys::Uint8Array::from(bytes);
    let array = js_sys::Array::new();
    array.push(&uint8_array.buffer());

    let props = web_sys::BlobPropertyBag::new();
    props.set_type(mime_type);

    let blob = web_sys::Blob::new_with_buffer_source_sequence_and_options(&array, &props)
        .map_err(|e| format!("Failed to create download blob: {e:?}"))?;

    let url = web_sys::Url::create_object_url_with_blob(&blob)
        .map_err(|e| format!("Failed to create object URL: {e:?}"))?;

    let anchor = document
        .create_element("a")
        .map_err(|e| format!("Failed to create anchor element: {e:?}"))?
        .dyn_into::<web_sys::HtmlAnchorElement>()
        .map_err(|_| "Created element is not an HtmlAnchorElement".to_string())?;

    anchor.set_href(&url);
    anchor.set_download(filename);
    anchor.set_attribute("style", "display:none").ok();

    if let Some(body) = document.body() {
        let _ = body.append_child(&anchor);
        anchor.click();
        let _ = body.remove_child(&anchor);
    } else {
        anchor.click();
    }

    let _ = web_sys::Url::revoke_object_url(&url);
    Ok(format!("Browser Download ({filename})"))
}

/// Saves a UTF-8 text deliverable via browser download on `wasm32` or the local Vault `Exports` folder natively.
pub fn save_text_file(filename: &str, content: &str, mime_type: &str) -> Result<String, String> {
    #[cfg(target_arch = "wasm32")]
    {
        trigger_browser_download(filename, content.as_bytes(), mime_type)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = mime_type;
        let exports_dir = crate::core::InternalVault::vault_root_dir().join("Exports");
        std::fs::create_dir_all(&exports_dir)
            .map_err(|e| format!("Failed to create Exports dir: {e}"))?;
        let out_path = exports_dir.join(filename);
        std::fs::write(&out_path, content.as_bytes())
            .map_err(|e| format!("Failed to write {filename}: {e}"))?;
        Ok(format!("Saved {}", out_path.display()))
    }
}

/// Real-time IoT / SHM sensor packet ingested via WebSocket, MQTT-over-WS, or manual CSV/JSON feed.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct ShmTelemetryPacket {
    #[serde(default)]
    pub sensor_id: String,
    #[serde(default = "default_story_one")]
    pub story_number: usize,
    #[serde(default)]
    pub strain_micro: f32,
    #[serde(default)]
    pub freq_hz: f32,
    #[serde(default)]
    pub accel_g: f32,
    #[serde(default)]
    pub accel_x_g: Option<f32>,
    #[serde(default)]
    pub accel_y_g: Option<f32>,
    #[serde(default)]
    pub accel_z_g: Option<f32>,
    #[serde(default)]
    pub drift_ratio: Option<f32>,
    #[serde(default)]
    pub temp_c: f32,
    #[serde(default)]
    pub timestamp: String,
}

fn default_story_one() -> usize {
    1
}

static PENDING_SHM_PACKETS: std::sync::Mutex<Vec<ShmTelemetryPacket>> =
    std::sync::Mutex::new(Vec::new());
static PENDING_WATCHDOG_SHM_PACKETS: std::sync::Mutex<Vec<ShmTelemetryPacket>> =
    std::sync::Mutex::new(Vec::new());
static SHM_SOCKET_STATE: std::sync::Mutex<(bool, String)> =
    std::sync::Mutex::new((false, String::new()));

#[cfg(target_arch = "wasm32")]
std::thread_local! {
    static ACTIVE_SHM_WS: std::cell::RefCell<Option<web_sys::WebSocket>> =
        const { std::cell::RefCell::new(None) };
}

/// Parses an incoming JSON object or CSV line (`sensor_id,strain_micro,freq_hz[,accel_g,temp_c,story,ax,ay,az,drift]`)
/// into `ShmTelemetryPacket`.
pub fn parse_shm_packet_payload(raw: &str) -> Result<ShmTelemetryPacket, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Empty SHM telemetry packet.".to_string());
    }
    if trimmed.starts_with('{') {
        let mut pkt: ShmTelemetryPacket = serde_json::from_str(trimmed)
            .map_err(|e| format!("Invalid SHM JSON packet: {e}"))?;
        if pkt.sensor_id.trim().is_empty() {
            pkt.sensor_id = "SG-01".to_string();
        }
        if pkt.story_number == 0 {
            pkt.story_number = 1;
        }
        if pkt.accel_x_g.is_none() && pkt.accel_g != 0.0 {
            pkt.accel_x_g = Some(pkt.accel_g);
        } else if pkt.accel_g == 0.0 {
            if let Some(ax) = pkt.accel_x_g {
                pkt.accel_g = ax;
            }
        }
        if pkt.timestamp.trim().is_empty() {
            pkt.timestamp = unix_timestamp_label();
        }
        return Ok(pkt);
    }
    let parts: Vec<&str> = trimmed.split(',').map(|s| s.trim()).collect();
    if parts.len() < 3 {
        return Err("CSV telemetry packet requires at least: sensor_id,strain_micro,freq_hz".to_string());
    }
    let strain_micro = parts[1]
        .parse::<f32>()
        .map_err(|_| format!("Invalid strain value '{}'", parts[1]))?;
    let freq_hz = parts[2]
        .parse::<f32>()
        .map_err(|_| format!("Invalid frequency value '{}'", parts[2]))?;
    let accel_g = parts.get(3).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.015);
    let temp_c = parts.get(4).and_then(|v| v.parse::<f32>().ok()).unwrap_or(28.5);
    let story_number = parts
        .get(5)
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(1)
        .max(1);
    let accel_x_g = parts
        .get(6)
        .and_then(|v| v.parse::<f32>().ok())
        .or(Some(accel_g));
    let accel_y_g = parts.get(7).and_then(|v| v.parse::<f32>().ok());
    let accel_z_g = parts.get(8).and_then(|v| v.parse::<f32>().ok());
    let drift_ratio = parts.get(9).and_then(|v| v.parse::<f32>().ok());
    Ok(ShmTelemetryPacket {
        sensor_id: if parts[0].is_empty() { "SG-01" } else { parts[0] }.to_string(),
        story_number,
        strain_micro,
        freq_hz,
        accel_g,
        accel_x_g,
        accel_y_g,
        accel_z_g,
        drift_ratio,
        temp_c,
        timestamp: unix_timestamp_label(),
    })
}

fn push_shm_packet(pkt: ShmTelemetryPacket) {
    if let Ok(mut queue) = PENDING_SHM_PACKETS.lock() {
        if queue.len() >= 1024 {
            queue.remove(0);
        }
        queue.push(pkt.clone());
    }
    if let Ok(mut wd_queue) = PENDING_WATCHDOG_SHM_PACKETS.lock() {
        if wd_queue.len() >= 1024 {
            wd_queue.remove(0);
        }
        wd_queue.push(pkt);
    }
}

fn set_shm_socket_state(connected: bool, msg: String) {
    if let Ok(mut state) = SHM_SOCKET_STATE.lock() {
        *state = (connected, msg);
    }
}

/// Opens a browser WebSocket SHM telemetry stream (`wasm32`) or validates/primes native loopback stream.
pub fn shm_connect_websocket(url: &str) -> Result<String, String> {
    let trimmed = url.trim();
    if !(trimmed.starts_with("ws://") || trimmed.starts_with("wss://")) {
        return Err("WebSocket endpoint must start with ws:// or wss://".to_string());
    }

    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::{closure::Closure, JsCast as _};

        shm_disconnect_websocket();
        let ws = web_sys::WebSocket::new(trimmed)
            .map_err(|e| format!("Failed to open WebSocket ({trimmed}): {e:?}"))?;

        let url_open = trimmed.to_string();
        let on_open = Closure::wrap(Box::new(move || {
            set_shm_socket_state(true, format!("WebSocket Connected: {url_open}"));
        }) as Box<dyn FnMut()>);
        ws.set_onopen(Some(on_open.as_ref().unchecked_ref()));
        on_open.forget();

        let on_msg = Closure::wrap(Box::new(move |ev: web_sys::MessageEvent| {
            if let Some(txt) = ev.data().as_string() {
                if let Ok(pkt) = parse_shm_packet_payload(&txt) {
                    push_shm_packet(pkt);
                }
            }
        }) as Box<dyn FnMut(web_sys::MessageEvent)>);
        ws.set_onmessage(Some(on_msg.as_ref().unchecked_ref()));
        on_msg.forget();

        let on_err = Closure::wrap(Box::new(move |_ev: web_sys::ErrorEvent| {
            set_shm_socket_state(
                false,
                "WebSocket transport error (stream unreachable or blocked by CORS/TLS).".to_string(),
            );
        }) as Box<dyn FnMut(web_sys::ErrorEvent)>);
        ws.set_onerror(Some(on_err.as_ref().unchecked_ref()));
        on_err.forget();

        let on_close = Closure::wrap(Box::new(move |_ev: web_sys::CloseEvent| {
            set_shm_socket_state(false, "WebSocket telemetry stream closed.".to_string());
        }) as Box<dyn FnMut(web_sys::CloseEvent)>);
        ws.set_onclose(Some(on_close.as_ref().unchecked_ref()));
        on_close.forget();

        ACTIVE_SHM_WS.with(|cell| {
            *cell.borrow_mut() = Some(ws);
        });
        let msg = format!("Connecting WebSocket stream to {trimmed}...");
        set_shm_socket_state(true, msg.clone());
        Ok(msg)
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        let msg = format!("Native MQTT/WS telemetry channel armed ({trimmed})");
        set_shm_socket_state(true, msg.clone());
        Ok(msg)
    }
}

/// Closes any active WebSocket telemetry stream.
pub fn shm_disconnect_websocket() {
    #[cfg(target_arch = "wasm32")]
    {
        ACTIVE_SHM_WS.with(|cell| {
            if let Some(ws) = cell.borrow_mut().take() {
                let _ = ws.close();
            }
        });
    }
    set_shm_socket_state(false, "Telemetry stream disconnected.".to_string());
}

/// Enqueues a parsed SHM packet into the non-blocking UI telemetry queue.
pub fn shm_inject_packet(pkt: ShmTelemetryPacket) {
    push_shm_packet(pkt);
}

/// Drains newly arrived SHM telemetry packets for processing in `FacilityView`.
pub fn shm_poll_packets() -> Vec<ShmTelemetryPacket> {
    if let Ok(mut queue) = PENDING_SHM_PACKETS.lock() {
        std::mem::take(&mut *queue)
    } else {
        Vec::new()
    }
}

/// Drains newly arrived SHM telemetry packets for the Phase 78 Spatial Rolling Watchdog
/// without stealing packets consumed by `FacilityView`.
pub fn shm_watchdog_poll_packets() -> Vec<ShmTelemetryPacket> {
    if let Ok(mut queue) = PENDING_WATCHDOG_SHM_PACKETS.lock() {
        std::mem::take(&mut *queue)
    } else {
        Vec::new()
    }
}

static COLLAB_RELAY_STATE: std::sync::Mutex<(bool, String)> =
    std::sync::Mutex::new((false, String::new()));
static PENDING_COLLAB_RELAY_EVENTS: std::sync::Mutex<Vec<CollabRelayEvent>> =
    std::sync::Mutex::new(Vec::new());

/// Phase 81 (`v0.8.1`): Live Peer IFCX Delta Sync Relay message packet exchanged over WebSocket
/// (`ws://`/`wss://`) or deterministic native/loopback peer channels.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollabRelayEvent {
    pub peer_author: String,
    pub discipline: String,
    pub checkpoint_id: String,
    pub payload_json: String,
}

#[cfg(target_arch = "wasm32")]
thread_local! {
    static ACTIVE_COLLAB_WS: std::cell::RefCell<Option<web_sys::WebSocket>> =
        const { std::cell::RefCell::new(None) };
}

fn set_collab_relay_state(connected: bool, msg: String) {
    if let Ok(mut guard) = COLLAB_RELAY_STATE.lock() {
        *guard = (connected, msg);
    }
}

/// Opens a collaborative IFCX delta sync relay stream (`ws://`/`wss://` in Browser WASM, or loopback on native).
pub fn collab_relay_connect(url: &str) -> Result<String, String> {
    let trimmed = url.trim();
    if !(trimmed.starts_with("ws://") || trimmed.starts_with("wss://")) {
        return Err("Collab relay endpoint must start with ws:// or wss://".to_string());
    }
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::{closure::Closure, JsCast as _};

        collab_relay_disconnect();
        let ws = web_sys::WebSocket::new(trimmed)
            .map_err(|e| format!("Failed to open Collab Relay WebSocket ({trimmed}): {e:?}"))?;

        let u_open = trimmed.to_string();
        let on_open = Closure::wrap(Box::new(move || {
            set_collab_relay_state(true, format!("Collab Relay Connected: {u_open}"));
        }) as Box<dyn FnMut()>);
        ws.set_onopen(Some(on_open.as_ref().unchecked_ref()));
        on_open.forget();

        let on_msg = Closure::wrap(Box::new(move |ev: web_sys::MessageEvent| {
            if let Some(txt) = ev.data().as_string() {
                if let Ok(parsed) = serde_json::from_str::<CollabRelayEvent>(&txt) {
                    collab_relay_inject_event(parsed);
                } else if crate::core::ifcx::IfcxDocument::looks_like_ifcx(txt.trim_start()) {
                    collab_relay_inject_event(CollabRelayEvent {
                        peer_author: "Remote Peer".to_string(),
                        discipline: "PeerReview".to_string(),
                        checkpoint_id: "RELAY".to_string(),
                        payload_json: txt,
                    });
                }
            }
        }) as Box<dyn FnMut(web_sys::MessageEvent)>);
        ws.set_onmessage(Some(on_msg.as_ref().unchecked_ref()));
        on_msg.forget();

        let on_err = Closure::wrap(Box::new(move |_ev: web_sys::ErrorEvent| {
            set_collab_relay_state(
                false,
                "Collab relay WebSocket transport error (check server or TLS).".to_string(),
            );
        }) as Box<dyn FnMut(web_sys::ErrorEvent)>);
        ws.set_onerror(Some(on_err.as_ref().unchecked_ref()));
        on_err.forget();

        let on_close = Closure::wrap(Box::new(move |_ev: web_sys::CloseEvent| {
            set_collab_relay_state(false, "Collab relay disconnected.".to_string());
        }) as Box<dyn FnMut(web_sys::CloseEvent)>);
        ws.set_onclose(Some(on_close.as_ref().unchecked_ref()));
        on_close.forget();

        ACTIVE_COLLAB_WS.with(|cell| {
            *cell.borrow_mut() = Some(ws);
        });
        let msg = format!("Connecting Collab Relay to {trimmed}...");
        set_collab_relay_state(true, msg.clone());
        Ok(msg)
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        let msg = format!("Collab IFCX Relay armed ({trimmed})");
        set_collab_relay_state(true, msg.clone());
        Ok(msg)
    }
}

/// Closes any active collaborative IFCX delta sync relay stream.
pub fn collab_relay_disconnect() {
    #[cfg(target_arch = "wasm32")]
    {
        ACTIVE_COLLAB_WS.with(|cell| {
            if let Some(ws) = cell.borrow_mut().take() {
                let _ = ws.close();
            }
        });
    }
    set_collab_relay_state(false, "Collab relay disconnected.".to_string());
}

/// Publishes a signed IFCX payload onto the connected collaborative relay channel.
pub fn collab_relay_publish_json(payload_json: &str) -> Result<String, String> {
    #[cfg(target_arch = "wasm32")]
    {
        let mut sent = false;
        ACTIVE_COLLAB_WS.with(|cell| {
            if let Some(ref ws) = *cell.borrow() {
                if ws.ready_state() == web_sys::WebSocket::OPEN {
                    sent = ws.send_with_str(payload_json).is_ok();
                }
            }
        });
        if sent {
            return Ok("Broadcast signed IFCX delta over WebSocket relay.".to_string());
        }
        return Err("Relay WebSocket is not open; queued locally.".to_string());
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        Ok(format!(
            "Prepared {} byte IFCX delta for peer sync relay.",
            payload_json.len()
        ))
    }
}

/// Enqueues an incoming peer IFCX delta event into the non-blocking poll buffer.
pub fn collab_relay_inject_event(ev: CollabRelayEvent) {
    if let Ok(mut queue) = PENDING_COLLAB_RELAY_EVENTS.lock() {
        if queue.len() >= 128 {
            queue.remove(0);
        }
        queue.push(ev);
    }
}

/// Drains queued incoming peer IFCX delta events.
pub fn collab_relay_poll_events() -> Vec<CollabRelayEvent> {
    if let Ok(mut queue) = PENDING_COLLAB_RELAY_EVENTS.lock() {
        std::mem::take(&mut *queue)
    } else {
        Vec::new()
    }
}

/// Returns `(connected, status_message)` for the Collaborative IFCX Sync Relay.
pub fn collab_relay_snapshot() -> (bool, String) {
    if let Ok(guard) = COLLAB_RELAY_STATE.lock() {
        guard.clone()
    } else {
        (false, String::new())
    }
}

/// Returns current `(is_connected, status_message)` for the SHM telemetry stream.
pub fn shm_connection_snapshot() -> (bool, String) {
    if let Ok(guard) = SHM_SOCKET_STATE.lock() {
        guard.clone()
    } else {
        (false, String::new())
    }
}

/// Parsed Gemini `generateContent` turn supporting text and native `functionCall` parts.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GeminiParsedTurn {
    pub text: String,
    #[serde(default)]
    pub function_calls: Vec<crate::core::agent_tools::GeminiToolCall>,
    #[serde(default)]
    pub raw_model_content: Option<serde_json::Value>,
}

/// Asynchronous response delivered by the Gemini REST `generateContent` client.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeminiApiReply {
    pub request_id: u64,
    pub model: String,
    pub ok: bool,
    pub text: String,
    pub error: Option<String>,
    #[serde(default)]
    pub function_calls: Vec<crate::core::agent_tools::GeminiToolCall>,
    #[serde(default)]
    pub raw_model_content: Option<serde_json::Value>,
}

static PENDING_GEMINI_REPLIES: std::sync::Mutex<Vec<GeminiApiReply>> =
    std::sync::Mutex::new(Vec::new());
static NEXT_GEMINI_REQ_ID: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(1);

fn push_gemini_reply(reply: GeminiApiReply) {
    if let Ok(mut queue) = PENDING_GEMINI_REPLIES.lock() {
        queue.push(reply);
    }
}

/// Parses a Google Gemini `generateContent` JSON payload, preserving candidate `content`
/// (`thoughtSignature` etc.) and extracting both text and `functionCall` parts.
pub fn parse_gemini_turn_response(raw_json: &str) -> Result<GeminiParsedTurn, String> {
    let val: serde_json::Value = serde_json::from_str(raw_json)
        .map_err(|e| format!("Invalid Gemini API JSON response: {e}"))?;
    if let Some(err_obj) = val.get("error") {
        let msg = err_obj
            .get("message")
            .and_then(|v| v.as_str())
            .unwrap_or("Gemini API returned an unspecified error.");
        return Err(msg.to_string());
    }
    let mut turn = GeminiParsedTurn::default();
    if let Some(content) = val
        .get("candidates")
        .and_then(|c| c.get(0))
        .and_then(|c| c.get("content"))
    {
        turn.raw_model_content = Some(content.clone());
        if let Some(parts) = content.get("parts").and_then(|p| p.as_array()) {
            for p in parts {
                if let Some(t) = p.get("text").and_then(|v| v.as_str()) {
                    if !turn.text.is_empty() && !t.is_empty() {
                        turn.text.push('\n');
                    }
                    turn.text.push_str(t);
                }
                if let Some(fc) = p.get("functionCall") {
                    if let Some(name) = fc.get("name").and_then(|v| v.as_str()) {
                        let args = fc
                            .get("args")
                            .cloned()
                            .unwrap_or_else(|| serde_json::json!({}));
                        turn.function_calls.push(crate::core::agent_tools::GeminiToolCall {
                            name: name.to_string(),
                            args,
                        });
                    }
                }
            }
        }
    }
    if turn.text.trim().is_empty() && turn.function_calls.is_empty() {
        Err("Gemini API returned an empty response candidate.".to_string())
    } else {
        Ok(turn)
    }
}

/// Parses a Google Gemini `generateContent` JSON payload and extracts concatenated candidate text.
pub fn parse_gemini_generate_content_response(raw_json: &str) -> Result<String, String> {
    let turn = parse_gemini_turn_response(raw_json)?;
    if turn.text.trim().is_empty() {
        Err("Gemini API returned an empty response candidate.".to_string())
    } else {
        Ok(turn.text)
    }
}

/// Builds a multi-turn Google Gemini `generateContent` JSON request body (`contents` with `"user"` / `"model"` roles).
pub fn build_gemini_generate_content_payload(
    system_prompt: &str,
    history_turns: &[(bool, String)],
) -> serde_json::Value {
    build_gemini_generate_content_payload_for_model(system_prompt, history_turns, "gemini-2.5-flash")
}

/// Builds a structured Gemini `generateContent` payload from raw `contents` turns and optional `tools` declarations.
pub fn build_gemini_tool_contents_payload(
    system_prompt: &str,
    contents: &[serde_json::Value],
    tools_json: Option<&serde_json::Value>,
    model_id: &str,
) -> serde_json::Value {
    let safe_contents: Vec<serde_json::Value> = if contents.is_empty() {
        vec![serde_json::json!({
            "role": "user",
            "parts": [{ "text": "Analyze the active EigenGraph workspace." }]
        })]
    } else {
        contents.to_vec()
    };
    let lower = model_id.to_ascii_lowercase();
    let max_output_tokens = if lower.contains("pro")
        || lower.contains("gemini-3")
        || lower.contains("gemini-4")
        || lower.contains("thinking")
    {
        4096
    } else {
        2048
    };
    let mut body = serde_json::json!({
        "system_instruction": {
            "parts": [{ "text": system_prompt }]
        },
        "contents": safe_contents,
        "generationConfig": {
            "temperature": 0.25,
            "maxOutputTokens": max_output_tokens
        }
    });
    if let Some(tools) = tools_json {
        body["tools"] = tools.clone();
    }
    body
}

/// Builds a multi-turn Google Gemini `generateContent` payload tuned per model family
/// (allocating extra output token budget for reasoning overhead).
pub fn build_gemini_generate_content_payload_for_model(
    system_prompt: &str,
    history_turns: &[(bool, String)],
    model_id: &str,
) -> serde_json::Value {
    let mut contents = Vec::new();
    let tail_start = history_turns.len().saturating_sub(10);
    for (is_user, text) in &history_turns[tail_start..] {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            continue;
        }
        contents.push(serde_json::json!({
            "role": if *is_user { "user" } else { "model" },
            "parts": [{ "text": trimmed }]
        }));
    }
    build_gemini_tool_contents_payload(system_prompt, &contents, None, model_id)
}

/// Dispatches a non-blocking Gemini `generateContent` request with raw `contents` (supporting `functionCall` / `functionResponse`).
pub fn gemini_send_raw_contents(
    api_key: &str,
    model_id: &str,
    system_prompt: &str,
    contents: &[serde_json::Value],
    tools_json: Option<&serde_json::Value>,
) -> Result<u64, String> {
    let key_trimmed = api_key.trim().to_string();
    if key_trimmed.is_empty() {
        return Err("Gemini API key is empty.".to_string());
    }
    let clean_model = if model_id.trim().is_empty() {
        "gemini-2.5-flash".to_string()
    } else {
        model_id.trim().to_string()
    };
    let req_id = NEXT_GEMINI_REQ_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let body = build_gemini_tool_contents_payload(system_prompt, contents, tools_json, &clean_model);
    let payload_str = body.to_string();

    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
            clean_model, key_trimmed
        );
        let model_for_reply = clean_model.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let result = async {
                let opts = web_sys::RequestInit::new();
                opts.set_method("POST");
                opts.set_mode(web_sys::RequestMode::Cors);
                let headers = web_sys::Headers::new()
                    .map_err(|e| format!("Headers init error: {e:?}"))?;
                headers
                    .set("Content-Type", "application/json")
                    .map_err(|e| format!("Headers set error: {e:?}"))?;
                opts.set_headers(&headers);
                opts.set_body(&wasm_bindgen::JsValue::from_str(&payload_str));
                let req = web_sys::Request::new_with_str_and_init(&url, &opts)
                    .map_err(|e| format!("Request build error: {e:?}"))?;
                let window = web_sys::window()
                    .ok_or_else(|| "Browser window unavailable".to_string())?;
                let resp_val = wasm_bindgen_futures::JsFuture::from(window.fetch_with_request(&req))
                    .await
                    .map_err(|e| format!("Network fetch error: {e:?}"))?;
                let resp: web_sys::Response = resp_val
                    .dyn_into()
                    .map_err(|e| format!("Invalid Response object: {e:?}"))?;
                let text_promise = resp
                    .text()
                    .map_err(|e| format!("Response.text() error: {e:?}"))?;
                let text_js = wasm_bindgen_futures::JsFuture::from(text_promise)
                    .await
                    .map_err(|e| format!("Response read error: {e:?}"))?;
                let raw = text_js.as_string().unwrap_or_default();
                parse_gemini_turn_response(&raw)
            }
            .await;
            match result {
                Ok(turn) => push_gemini_reply(GeminiApiReply {
                    request_id: req_id,
                    model: model_for_reply,
                    ok: true,
                    text: turn.text,
                    error: None,
                    function_calls: turn.function_calls,
                    raw_model_content: turn.raw_model_content,
                }),
                Err(err) => push_gemini_reply(GeminiApiReply {
                    request_id: req_id,
                    model: model_for_reply,
                    ok: false,
                    text: String::new(),
                    error: Some(err),
                    function_calls: Vec::new(),
                    raw_model_content: None,
                }),
            }
        });
        Ok(req_id)
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::io::Write;
        use std::process::{Command, Stdio};
        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent",
            clean_model
        );
        let model_for_reply = clean_model;
        std::thread::spawn(move || {
            let outcome: Result<GeminiParsedTurn, String> = (|| {
                let mut child = Command::new("curl")
                    .arg("-sS")
                    .arg("--max-time")
                    .arg("35")
                    .arg("-X")
                    .arg("POST")
                    .arg("-H")
                    .arg("Content-Type: application/json")
                    .arg("-H")
                    .arg(format!("x-goog-api-key: {key_trimmed}"))
                    .arg("-d")
                    .arg("@-")
                    .arg(&url)
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .spawn()
                    .map_err(|e| format!("Failed to invoke curl for Gemini API: {e}"))?;
                if let Some(mut stdin) = child.stdin.take() {
                    stdin
                        .write_all(payload_str.as_bytes())
                        .map_err(|e| format!("Failed writing Gemini payload: {e}"))?;
                }
                let output = child
                    .wait_with_output()
                    .map_err(|e| format!("Gemini API request interrupted: {e}"))?;
                if !output.status.success() {
                    let stderr = String::from_utf8_lossy(&output.stderr);
                    return Err(format!("curl exited with {}: {}", output.status, stderr.trim()));
                }
                let raw = String::from_utf8_lossy(&output.stdout).to_string();
                parse_gemini_turn_response(&raw)
            })();
            match outcome {
                Ok(turn) => push_gemini_reply(GeminiApiReply {
                    request_id: req_id,
                    model: model_for_reply,
                    ok: true,
                    text: turn.text,
                    error: None,
                    function_calls: turn.function_calls,
                    raw_model_content: turn.raw_model_content,
                }),
                Err(err) => push_gemini_reply(GeminiApiReply {
                    request_id: req_id,
                    model: model_for_reply,
                    ok: false,
                    text: String::new(),
                    error: Some(err),
                    function_calls: Vec::new(),
                    raw_model_content: None,
                }),
            }
        });
        Ok(req_id)
    }
}

/// Dispatches a non-blocking Gemini `generateContent` request with multi-turn context (`history_turns`).
pub fn gemini_send_conversation(
    api_key: &str,
    model_id: &str,
    system_prompt: &str,
    history_turns: &[(bool, String)],
) -> Result<u64, String> {
    let mut contents = Vec::new();
    let tail_start = history_turns.len().saturating_sub(10);
    for (is_user, text) in &history_turns[tail_start..] {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            continue;
        }
        contents.push(serde_json::json!({
            "role": if *is_user { "user" } else { "model" },
            "parts": [{ "text": trimmed }]
        }));
    }
    gemini_send_raw_contents(api_key, model_id, system_prompt, &contents, None)
}

/// Dispatches a single-turn Gemini prompt (thin wrapper over [`gemini_send_conversation`]).
pub fn gemini_send_prompt(
    api_key: &str,
    model_id: &str,
    system_prompt: &str,
    user_prompt: &str,
) -> Result<u64, String> {
    gemini_send_conversation(
        api_key,
        model_id,
        system_prompt,
        &[(true, user_prompt.to_string())],
    )
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct GeminiDeviceOptInPayload {
    #[serde(default)]
    remember: bool,
    #[serde(default)]
    api_key: String,
}

#[cfg(not(target_arch = "wasm32"))]
fn native_device_key_path() -> std::path::PathBuf {
    if let Ok(home) = std::env::var("HOME") {
        let p = std::path::PathBuf::from(home).join(".eigengraph");
        if std::fs::create_dir_all(&p).is_ok() {
            return p.join("device_ai_key.json");
        }
    }
    std::env::temp_dir().join("eigengraph_device_ai_key.json")
}

/// Saves or deletes the opt-in local device Gemini API key at an explicit path (never inside `.eigen` exports).
pub fn gemini_key_save_device_opt_in_at(path: &std::path::Path, remember: bool, api_key: &str) {
    if remember && !api_key.trim().is_empty() {
        let payload = GeminiDeviceOptInPayload {
            remember: true,
            api_key: api_key.trim().to_string(),
        };
        if let Ok(json) = serde_json::to_string(&payload) {
            let _ = std::fs::write(path, json);
        }
    } else {
        let _ = std::fs::remove_file(path);
    }
}

/// Loads `(remember, api_key)` from an explicit device-local key file.
pub fn gemini_key_load_device_opt_in_at(path: &std::path::Path) -> (bool, String) {
    if let Ok(raw) = std::fs::read_to_string(path) {
        if let Ok(parsed) = serde_json::from_str::<GeminiDeviceOptInPayload>(&raw) {
            if parsed.remember && !parsed.api_key.trim().is_empty() {
                return (true, parsed.api_key);
            }
        }
    }
    (false, String::new())
}

/// Persists (when `remember == true`) or wipes (when `remember == false`) the Gemini API key on this device only.
pub fn gemini_key_save_device_opt_in(remember: bool, api_key: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        js_vault::save_gemini_key_opt_in(remember, api_key);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let path = native_device_key_path();
        gemini_key_save_device_opt_in_at(&path, remember, api_key);
    }
}

/// Restores the device-local opt-in Gemini API key `(remember, api_key)`.
pub fn gemini_key_load_device_opt_in() -> (bool, String) {
    #[cfg(target_arch = "wasm32")]
    {
        let raw = js_vault::load_gemini_key_opt_in_json();
        if let Ok(parsed) = serde_json::from_str::<GeminiDeviceOptInPayload>(&raw) {
            return (parsed.remember, parsed.api_key);
        }
        (false, String::new())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let path = native_device_key_path();
        gemini_key_load_device_opt_in_at(&path)
    }
}

/// Polls completed asynchronous Gemini API replies without blocking UI rendering.
pub fn gemini_poll_responses() -> Vec<GeminiApiReply> {
    if let Ok(mut queue) = PENDING_GEMINI_REPLIES.lock() {
        std::mem::take(&mut *queue)
    } else {
        Vec::new()
    }
}

/// Canonical built-in EigenThink (Qwen 3.5 4B) prebuilt MLC WebGPU identifier.
pub const EIGENTHINK_MODEL_ID: &str = "Qwen3.5-4B-q4f16_1-MLC";
/// Automatic WebGPU fallback identifier for GPUs without `shader-f16` support.
pub const EIGENTHINK_FALLBACK_F32_MODEL_ID: &str = "Qwen3.5-4B-q4f32_1-MLC";
/// Human-readable display name for EigenThink local WebGPU reasoning engine.
pub const EIGENTHINK_DISPLAY_NAME: &str = "EigenThink (Qwen 3.5 4B • Local WebGPU)";
/// Optional custom Cloudflare R2 MLC URL override (empty = official prebuilt @mlc-ai/web-llm catalog).
pub const EIGENTHINK_HF_MODEL_URL: &str = "";
/// Optional custom WebGPU `.wasm` library override (empty = official prebuilt @mlc-ai/web-llm runtime).
pub const EIGENTHINK_HF_WASM_LIB_URL: &str = "";
/// Hardware/storage summary shown in Settings for the single built-in EigenThink model.
pub const EIGENTHINK_VRAM_HINT: &str = "~3.8 GB VRAM • Cloudflare R2 / Prebuilt MLC WebGPU • IndexedDB Cached";
/// Canonical fine-tuned EigenThink Qwen 3.5 4B MLC WebGPU model identifier produced by `ml/eigenthink/build_mlc_webgpu_4b.sh`.
pub const EIGENTHINK_FINETUNED_MODEL_ID: &str = "EigenThink-Qwen3.5-4B-q4f16_1-MLC";
/// Canonical Cloudflare R2 bucket name hosting EigenThink static model weight shards (no user data).
pub const EIGENTHINK_R2_BUCKET_NAME: &str = "eigengraph-models";
/// Canonical repository/bucket identifier retained for compatibility.
pub const EIGENTHINK_FINETUNED_HF_REPO: &str = "eigengraph-models";
/// Default Cloudflare R2 public URL for fine-tuned EigenThink MLC WebGPU weights.
pub const EIGENTHINK_FINETUNED_DEFAULT_R2_URL: &str =
    "https://models.eigengraph.net/eigenthink-4b/";
/// Backward-compatible alias pointing to Cloudflare R2 primary model weights URL.
pub const EIGENTHINK_FINETUNED_DEFAULT_HF_URL: &str = EIGENTHINK_FINETUNED_DEFAULT_R2_URL;
/// Default WebGPU `.wasm` shader library URL hosted on Cloudflare R2 for fine-tuned EigenThink MLC weights.
pub const EIGENTHINK_FINETUNED_DEFAULT_WASM_URL: &str =
    "https://models.eigengraph.net/eigenthink-4b/EigenThink-Qwen3.5-4B-q4f16_1-webgpu.wasm";

/// Resolved WebGPU weight target for EigenThink (either prebuilt catalog or validated custom fine-tuned HTTPS bundle).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EigenThinkWeightTarget {
    pub model_id: String,
    pub model_url: String,
    pub model_lib_url: String,
    pub is_finetuned_custom: bool,
}

/// Validates and normalizes an HTTPS URL for fine-tuned EigenThink weights or WebGPU `.wasm` libraries.
pub fn normalize_eigenthink_https_url(
    raw: &str,
    ensure_trailing_slash: bool,
) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }
    if trimmed.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("Weight URL cannot contain whitespace or control characters.".to_string());
    }
    if !trimmed.starts_with("https://") {
        return Err("Weight URL must use the https:// scheme.".to_string());
    }
    let after_scheme = &trimmed["https://".len()..];
    if after_scheme.is_empty() || after_scheme.starts_with('/') {
        return Err("Weight URL must include a valid HTTPS host.".to_string());
    }
    if ensure_trailing_slash && !trimmed.ends_with('/') {
        Ok(format!("{trimmed}/"))
    } else {
        Ok(trimmed.to_string())
    }
}

/// Resolves the active EigenThink WebGPU weight source from saved `WebLlmConfigPrefs`,
/// preserving validated custom fine-tuned HTTPS weights or falling back cleanly to prebuilt Qwen 3.5 9B.
pub fn resolve_eigenthink_weight_target(prefs: &WebLlmConfigPrefs) -> EigenThinkWeightTarget {
    let raw_url = prefs.custom_model_url.trim();
    if !raw_url.is_empty() {
        if let Ok(model_url) = normalize_eigenthink_https_url(raw_url, true) {
            let model_lib_url = normalize_eigenthink_https_url(&prefs.custom_model_lib_url, false)
                .unwrap_or_default();
            let raw_id = prefs.model_id.trim();
            let model_id = if raw_id.is_empty() || raw_id == EIGENTHINK_MODEL_ID {
                EIGENTHINK_FINETUNED_MODEL_ID.to_string()
            } else {
                raw_id.to_string()
            };
            return EigenThinkWeightTarget {
                model_id,
                model_url,
                model_lib_url,
                is_finetuned_custom: true,
            };
        }
    }

    if let Ok(default_hf_url) = normalize_eigenthink_https_url(EIGENTHINK_HF_MODEL_URL, true) {
        if !default_hf_url.is_empty() {
            let default_lib_url =
                normalize_eigenthink_https_url(EIGENTHINK_HF_WASM_LIB_URL, false)
                    .unwrap_or_default();
            return EigenThinkWeightTarget {
                model_id: EIGENTHINK_FINETUNED_MODEL_ID.to_string(),
                model_url: default_hf_url,
                model_lib_url: default_lib_url,
                is_finetuned_custom: true,
            };
        }
    }

    EigenThinkWeightTarget {
        model_id: EIGENTHINK_MODEL_ID.to_string(),
        model_url: String::new(),
        model_lib_url: String::new(),
        is_finetuned_custom: false,
    }
}

/// Curated local WebGPU WebLLM model metadata (locked to single built-in EigenThink Qwen 3.5 9B).
#[derive(Debug, Clone, Copy)]
pub struct WebLlmPresetSpec {
    pub model_id: &'static str,
    pub label: &'static str,
    pub vram_hint: &'static str,
}

/// Single canonical built-in model entry for zero-config local WebGPU inference.
pub const WEBLLM_PRESETS: &[WebLlmPresetSpec] = &[WebLlmPresetSpec {
    model_id: EIGENTHINK_MODEL_ID,
    label: EIGENTHINK_DISPLAY_NAME,
    vram_hint: EIGENTHINK_VRAM_HINT,
}];

/// Live status snapshot of the browser WebGPU WebLLM worker.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WebLlmEngineSnapshot {
    #[serde(default)]
    pub supported: bool,
    #[serde(default)]
    pub webgpu_available: bool,
    #[serde(default)]
    pub shader_f16_supported: bool,
    #[serde(default)]
    pub max_buffer_mb: u32,
    #[serde(default)]
    pub cached_in_indexeddb: bool,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub model_id: String,
    #[serde(default)]
    pub custom_model_url: String,
    #[serde(default)]
    pub custom_model_lib_url: String,
    #[serde(default)]
    pub progress: f32,
    #[serde(default)]
    pub progress_text: String,
    #[serde(default)]
    pub streaming_text: String,
    #[serde(default)]
    pub active_req_id: u64,
    #[serde(default)]
    pub busy: bool,
    #[serde(default)]
    pub ready: bool,
    #[serde(default)]
    pub loaded_model_id: String,
    #[serde(default)]
    pub last_error: String,
    #[serde(default)]
    pub version: u64,
}

/// Device-local WebLLM preferences (never exported inside `.eigen` project files unless configured).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WebLlmConfigPrefs {
    #[serde(default = "default_webllm_model_id")]
    pub model_id: String,
    #[serde(default)]
    pub custom_model_url: String,
    #[serde(default)]
    pub custom_model_lib_url: String,
    #[serde(default = "default_true_flag")]
    pub use_json_tool_router: bool,
    #[serde(default)]
    pub workspace_profile_key: Option<String>,
    #[serde(default)]
    pub launchpad_dismissed: bool,
    #[serde(default)]
    pub gpu_quality_tier_key: Option<String>,
    #[serde(default)]
    pub title_block_json: Option<String>,
}

fn default_webllm_model_id() -> String {
    EIGENTHINK_MODEL_ID.to_string()
}

fn default_true_flag() -> bool {
    true
}

impl Default for WebLlmConfigPrefs {
    fn default() -> Self {
        Self {
            model_id: default_webllm_model_id(),
            custom_model_url: String::new(),
            custom_model_lib_url: String::new(),
            use_json_tool_router: true,
            workspace_profile_key: None,
            launchpad_dismissed: false,
            gpu_quality_tier_key: None,
            title_block_json: None,
        }
    }
}

/// Asynchronous response returned by the local WebGPU WebLLM worker.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebLlmChatReply {
    pub request_id: u64,
    pub model: String,
    pub ok: bool,
    pub text: String,
    pub error: Option<String>,
}

static PENDING_WEBLLM_REPLIES: std::sync::Mutex<Vec<WebLlmChatReply>> =
    std::sync::Mutex::new(Vec::new());

/// Queues a local WebLLM chat reply (used by tests or native simulation).
pub fn push_webllm_reply(reply: WebLlmChatReply) {
    if let Ok(mut queue) = PENDING_WEBLLM_REPLIES.lock() {
        queue.push(reply);
    }
}

/// Returns whether WebLLM WebGPU local inference is available in the current runtime.
pub fn webllm_is_supported() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        js_vault::webllm_is_supported()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

/// Returns the non-blocking status snapshot of the browser WebGPU WebLLM worker.
pub fn webllm_state_snapshot() -> WebLlmEngineSnapshot {
    #[cfg(target_arch = "wasm32")]
    {
        let raw = js_vault::webllm_get_state_json();
        serde_json::from_str::<WebLlmEngineSnapshot>(&raw).unwrap_or_default()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        WebLlmEngineSnapshot {
            supported: false,
            webgpu_available: false,
            status: "native_stub".to_string(),
            model_id: default_webllm_model_id(),
            progress_text: "EigenThink (Qwen 3.5 4B) runs locally via Browser WebGPU on eigengraph.net"
                .to_string(),
            ..Default::default()
        }
    }
}

/// Starts asynchronous loading/downloading of a preset or custom fine-tuned Qwen 3.5 WebGPU model.
pub fn webllm_load_model(model_id: &str, custom_model_url: &str, custom_model_lib_url: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        js_vault::webllm_load_model(model_id, custom_model_url, custom_model_lib_url);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (model_id, custom_model_url, custom_model_lib_url);
    }
}

/// Zero-config loader for EigenThink Qwen 3.5 9B (respects saved fine-tuned HTTPS weights or prebuilt catalog).
pub fn webllm_load_eigenthink() {
    let target = resolve_eigenthink_weight_target(&webllm_load_prefs());
    webllm_load_model(&target.model_id, &target.model_url, &target.model_lib_url);
}

/// Interrupts an active streaming WebGPU generation inside the WebLLM worker.
pub fn webllm_interrupt_chat() {
    #[cfg(target_arch = "wasm32")]
    {
        js_vault::webllm_interrupt_chat();
    }
}

/// Deletes the cached EigenThink model weights from browser IndexedDB.
pub fn webllm_clear_cache() {
    #[cfg(target_arch = "wasm32")]
    {
        js_vault::webllm_clear_cache();
    }
}

/// Releases the loaded WebLLM WebGPU worker and frees browser VRAM.
pub fn webllm_unload_model() {
    #[cfg(target_arch = "wasm32")]
    {
        js_vault::webllm_unload_model();
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn native_webllm_prefs_path() -> std::path::PathBuf {
    if let Ok(home) = std::env::var("HOME") {
        let p = std::path::PathBuf::from(home).join(".eigengraph");
        if std::fs::create_dir_all(&p).is_ok() {
            return p.join("webllm_prefs.json");
        }
    }
    std::env::temp_dir().join("eigengraph_webllm_prefs.json")
}

/// Saves device-local WebLLM preferences to an explicit path.
pub fn webllm_save_prefs_at(path: &std::path::Path, prefs: &WebLlmConfigPrefs) {
    if let Ok(json) = serde_json::to_string_pretty(prefs) {
        let _ = std::fs::write(path, json);
    }
}

/// Loads device-local WebLLM preferences from an explicit path.
pub fn webllm_load_prefs_at(path: &std::path::Path) -> WebLlmConfigPrefs {
    if let Ok(raw) = std::fs::read_to_string(path) {
        if let Ok(parsed) = serde_json::from_str::<WebLlmConfigPrefs>(&raw) {
            return parsed;
        }
    }
    WebLlmConfigPrefs::default()
}

/// Persists device-local WebLLM preferences.
pub fn webllm_save_prefs(prefs: &WebLlmConfigPrefs) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Ok(json) = serde_json::to_string(prefs) {
            js_vault::webllm_save_config(&json);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let path = native_webllm_prefs_path();
        webllm_save_prefs_at(&path, prefs);
    }
}

/// Restores device-local WebLLM preferences, preserving validated custom fine-tuned HTTPS weights
/// or normalizing to built-in zero-config EigenThink 9B.
pub fn webllm_load_prefs() -> WebLlmConfigPrefs {
    #[cfg(target_arch = "wasm32")]
    let mut prefs = {
        let raw = js_vault::webllm_load_config_json();
        if let Ok(parsed) = serde_json::from_str::<WebLlmConfigPrefs>(&raw) {
            parsed
        } else {
            WebLlmConfigPrefs::default()
        }
    };
    #[cfg(not(target_arch = "wasm32"))]
    let mut prefs = {
        let path = native_webllm_prefs_path();
        webllm_load_prefs_at(&path)
    };
    let resolved = resolve_eigenthink_weight_target(&prefs);
    prefs.model_id = resolved.model_id;
    prefs.custom_model_url = resolved.model_url;
    prefs.custom_model_lib_url = resolved.model_lib_url;
    prefs
}

/// Persists the active Dynamic Island Workspace Profile key locally on Web & Native.
pub fn save_workspace_profile_key(profile_key: &str) {
    let mut prefs = webllm_load_prefs();
    prefs.workspace_profile_key = Some(profile_key.to_string());
    webllm_save_prefs(&prefs);
}

/// Loads the previously persisted Dynamic Island Workspace Profile key, if any.
pub fn load_workspace_profile_key() -> Option<String> {
    webllm_load_prefs().workspace_profile_key
}

/// Persists whether the FTUE Launchpad should stay hidden on startup.
pub fn save_launchpad_dismissed(dismissed: bool) {
    let mut prefs = webllm_load_prefs();
    prefs.launchpad_dismissed = dismissed;
    webllm_save_prefs(&prefs);
}

/// Loads whether the user permanently dismissed the FTUE Launchpad on startup.
pub fn load_launchpad_dismissed() -> bool {
    webllm_load_prefs().launchpad_dismissed
}

/// Persists the preferred adaptive WebGPU quality tier (`auto` | `ultra` | `balanced` | `mobile`).
pub fn save_gpu_quality_tier_key(key: &str) {
    let mut prefs = webllm_load_prefs();
    prefs.gpu_quality_tier_key = Some(key.to_string());
    webllm_save_prefs(&prefs);
}

/// Loads the persisted adaptive WebGPU quality tier key, if any.
pub fn load_gpu_quality_tier_key() -> Option<String> {
    webllm_load_prefs().gpu_quality_tier_key
}

/// Persists the custom engineering firm [`crate::core::TitleBlockProfile`] locally on Web & Native.
pub fn save_title_block_profile(profile: &crate::core::TitleBlockProfile) {
    if let Ok(json) = profile.to_json() {
        let mut prefs = webllm_load_prefs();
        prefs.title_block_json = Some(json);
        webllm_save_prefs(&prefs);
    }
}

/// Loads the persisted custom engineering firm [`crate::core::TitleBlockProfile`], if any.
pub fn load_title_block_profile() -> crate::core::TitleBlockProfile {
    webllm_load_prefs()
        .title_block_json
        .as_deref()
        .and_then(|raw| crate::core::TitleBlockProfile::from_json(raw).ok())
        .unwrap_or_default()
}

/// Persists the rolling 10-slot crash-recovery store via OPFS/IndexedDB (WASM) or atomic disk file (Native).
pub fn save_recovery_store(store: &crate::core::VaultRecoveryStore) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Ok(json) = store.to_json() {
            js_vault::save_recovery_store_json(&json);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let path = crate::core::VaultRecoveryStore::native_default_path();
        let _ = store.save_to_disk_at(&path);
    }
}

/// Loads the rolling 10-slot crash-recovery store and detects any unclean prior session.
pub fn load_recovery_store() -> crate::core::VaultRecoveryStore {
    #[cfg(target_arch = "wasm32")]
    {
        let raw = js_vault::load_recovery_store_json();
        if let Ok(mut store) = crate::core::VaultRecoveryStore::from_json(&raw) {
            store.detect_unclean_session_on_startup();
            return store;
        }
        crate::core::VaultRecoveryStore::new()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let path = crate::core::VaultRecoveryStore::native_default_path();
        crate::core::VaultRecoveryStore::load_from_disk_at(&path)
            .unwrap_or_else(crate::core::VaultRecoveryStore::new)
    }
}

/// Returns live browser storage quota telemetry (`OPFS`, `IndexedDB`, `File System Access`) or native disk summary.
pub fn storage_quota_snapshot(store: &crate::core::VaultRecoveryStore) -> crate::core::StorageQuotaTelemetry {
    #[cfg(target_arch = "wasm32")]
    {
        let raw = js_vault::poll_storage_quota_json();
        if let Ok(mut q) = serde_json::from_str::<crate::core::StorageQuotaTelemetry>(&raw) {
            q.checkpoint_count = store.checkpoints.len();
            return q;
        }
    }
    let mut q = store.quota.clone();
    q.checkpoint_count = store.checkpoints.len();
    q.used_bytes = q.used_bytes.max(store.total_archive_bytes());
    #[cfg(not(target_arch = "wasm32"))]
    {
        q.fs_access_supported = true;
    }
    q
}

/// Triggers browser File System Access save-handle binding (`showSaveFilePicker`) when available.
pub fn bind_direct_save_file(suggested_name: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        js_vault::bind_direct_save_file(suggested_name);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = suggested_name;
    }
}

/// Attempts an in-place write via the bound File System Access handle; returns `false` if no handle is bound.
pub fn try_save_direct_file(content: &str) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        js_vault::save_direct_file(content)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = content;
        false
    }
}

/// Returns the filename of the currently bound direct-save handle, if any.
pub fn direct_save_file_name() -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        let name = js_vault::get_direct_file_name();
        if name.trim().is_empty() { None } else { Some(name) }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        None
    }
}

/// Dispatches a non-blocking multi-turn chat request to the WebGPU WebLLM worker.
pub fn webllm_send_messages(
    model_id: &str,
    system_prompt: &str,
    messages: &[serde_json::Value],
) -> Result<u64, String> {
    #[cfg(target_arch = "wasm32")]
    {
        let req_id = NEXT_GEMINI_REQ_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let mut full_msgs = Vec::with_capacity(messages.len() + 1);
        if !system_prompt.trim().is_empty() {
            full_msgs.push(serde_json::json!({
                "role": "system",
                "content": system_prompt
            }));
        }
        for m in messages {
            full_msgs.push(m.clone());
        }
        let payload = serde_json::json!({
            "model_id": model_id,
            "messages": full_msgs,
            "temperature": 0.2,
            "max_tokens": 2048
        })
        .to_string();
        if js_vault::webllm_start_chat(req_id as u32, &payload) {
            Ok(req_id)
        } else {
            Err("Failed to dispatch chat request to WebLLM WebGPU worker.".to_string())
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (model_id, system_prompt, messages);
        Err("WebLLM WebGPU worker runs in browser WebAssembly (wasm32). Switch model to EigenAI Pro or Gemini Cloud on native desktop.".to_string())
    }
}

/// Polls completed asynchronous WebLLM responses (draining JS bridge queue on `wasm32` + test queue).
pub fn webllm_poll_responses() -> Vec<WebLlmChatReply> {
    #[cfg_attr(not(target_arch = "wasm32"), allow(unused_mut))]
    let mut out = if let Ok(mut queue) = PENDING_WEBLLM_REPLIES.lock() {
        std::mem::take(&mut *queue)
    } else {
        Vec::new()
    };
    #[cfg(target_arch = "wasm32")]
    {
        let raw = js_vault::webllm_poll_replies_json();
        if !raw.trim().is_empty() {
            if let Ok(mut js_replies) = serde_json::from_str::<Vec<WebLlmChatReply>>(&raw) {
                out.append(&mut js_replies);
            }
        }
    }
    out
}

fn json_value_to_tool_call(val: &serde_json::Value) -> Option<crate::core::agent_tools::GeminiToolCall> {
    let name = val
        .get("name")
        .or_else(|| val.get("tool"))
        .and_then(|v| v.as_str())?
        .trim();
    if name.is_empty() {
        return None;
    }
    let args = val
        .get("args")
        .or_else(|| val.get("arguments"))
        .cloned()
        .unwrap_or_else(|| serde_json::json!({}));
    Some(crate::core::agent_tools::GeminiToolCall {
        name: name.to_string(),
        args,
    })
}

fn strip_markdown_json_fence(input: &str) -> &str {
    let t = input.trim();
    if let Some(after_open) = t.strip_prefix("```json") {
        after_open
            .trim()
            .strip_suffix("```")
            .map(str::trim)
            .unwrap_or_else(|| after_open.trim())
    } else if let Some(after_open) = t.strip_prefix("```") {
        after_open
            .trim()
            .strip_suffix("```")
            .map(str::trim)
            .unwrap_or_else(|| after_open.trim())
    } else {
        t
    }
}

fn strip_trailing_json_commas(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.char_indices().peekable();
    let mut in_string = false;
    let mut escape = false;
    while let Some((idx, ch)) = chars.next() {
        if in_string {
            out.push(ch);
            if escape {
                escape = false;
            } else if ch == '\\' {
                escape = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        if ch == '"' {
            in_string = true;
            out.push(ch);
            continue;
        }
        if ch == ',' {
            let rest = input[idx + 1..].trim_start();
            if rest.starts_with('}') || rest.starts_with(']') {
                continue;
            }
        }
        out.push(ch);
    }
    out
}

fn parse_lenient_json(input: &str) -> Option<serde_json::Value> {
    if let Ok(val) = serde_json::from_str::<serde_json::Value>(input) {
        return Some(val);
    }
    let cleaned = strip_trailing_json_commas(input);
    serde_json::from_str::<serde_json::Value>(&cleaned).ok()
}

/// Strips Qwen 3.5 `<think>...</think>` reasoning blocks (including unclosed trailing `<think>...`
/// during live streaming) and returns `(visible_text, collected_thoughts)`.
pub fn strip_qwen_think_blocks(raw: &str) -> (String, Option<String>) {
    let mut visible = String::new();
    let mut thoughts = Vec::new();
    let mut rest = raw;

    while let Some(start) = rest.find("<think>") {
        let before = &rest[..start];
        if !before.trim().is_empty() {
            if !visible.is_empty() && !visible.ends_with('\n') {
                visible.push('\n');
            }
            visible.push_str(before.trim());
        }
        let after_open = &rest[start + "<think>".len()..];
        if let Some(end) = after_open.find("</think>") {
            let t = after_open[..end].trim();
            if !t.is_empty() {
                thoughts.push(t.to_string());
            }
            rest = &after_open[end + "</think>".len()..];
        } else {
            let t = after_open.trim();
            if !t.is_empty() {
                thoughts.push(t.to_string());
            }
            rest = "";
            break;
        }
    }

    if !rest.trim().is_empty() {
        if !visible.is_empty() && !visible.ends_with('\n') {
            visible.push('\n');
        }
        visible.push_str(rest.trim());
    }

    let combined_thoughts = if thoughts.is_empty() {
        None
    } else {
        Some(thoughts.join("\n"))
    };
    (visible.trim().to_string(), combined_thoughts)
}

/// Structured parse result from a Qwen 3.5 / EigenThink WebGPU turn, capturing valid calls plus
/// malformed `<tool_call>` diagnostics so the agent orchestrator can self-repair on the next turn.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParsedWebLlmTurn {
    pub prose: String,
    pub calls: Vec<crate::core::agent_tools::GeminiToolCall>,
    pub parse_errors: Vec<String>,
}

/// Parses Qwen 3.5 `<tool_call>...</tool_call>` blocks or structured JSON tool-call envelopes into
/// verified calls, cleaned prose, and malformed JSON diagnostics for self-repair.
pub fn parse_webllm_geobim_turn(raw_text: &str) -> ParsedWebLlmTurn {
    let (cleaned, _) = strip_qwen_think_blocks(raw_text);
    let mut calls = Vec::new();
    let mut parse_errors = Vec::new();
    let mut prose = String::new();
    let mut rest = cleaned.as_str();

    while let Some(start) = rest.find("<tool_call>") {
        let before = &rest[..start];
        if !before.trim().is_empty() {
            if !prose.is_empty() {
                prose.push('\n');
            }
            prose.push_str(before.trim());
        }
        let after_open = &rest[start + "<tool_call>".len()..];
        if let Some(end) = after_open.find("</tool_call>") {
            let block = strip_markdown_json_fence(&after_open[..end]);
            if let Some(val) = parse_lenient_json(block) {
                if let Some(arr) = val.get("tool_calls").and_then(|v| v.as_array()) {
                    let mut parsed_any = false;
                    for item in arr {
                        if let Some(c) = json_value_to_tool_call(item) {
                            calls.push(c);
                            parsed_any = true;
                        }
                    }
                    if !parsed_any {
                        parse_errors.push(
                            "<tool_call> 'tool_calls' array contained no valid {name, arguments} entries."
                                .to_string(),
                        );
                    }
                } else if let Some(c) = json_value_to_tool_call(&val) {
                    calls.push(c);
                } else {
                    parse_errors.push(
                        "<tool_call> JSON parsed but missed required 'name' / 'arguments' fields."
                            .to_string(),
                    );
                }
            } else {
                parse_errors.push(format!(
                    "Malformed JSON inside <tool_call>...</tool_call>: '{}'",
                    block.trim().chars().take(120).collect::<String>()
                ));
            }
            rest = &after_open[end + "</tool_call>".len()..];
        } else {
            parse_errors.push(
                "Unclosed <tool_call> tag detected — missing closing </tool_call>.".to_string(),
            );
            break;
        }
    }
    if !calls.is_empty() {
        if !rest.trim().is_empty() {
            if !prose.is_empty() {
                prose.push('\n');
            }
            prose.push_str(rest.trim());
        }
        return ParsedWebLlmTurn {
            prose: prose.trim().to_string(),
            calls,
            parse_errors,
        };
    }

    let candidate = strip_markdown_json_fence(&cleaned);
    if candidate.starts_with('{') {
        if let Some(val) = parse_lenient_json(candidate) {
            if let Some(arr) = val.get("tool_calls").and_then(|v| v.as_array()) {
                for item in arr {
                    if let Some(c) = json_value_to_tool_call(item) {
                        calls.push(c);
                    }
                }
            } else if let Some(c) = json_value_to_tool_call(&val) {
                calls.push(c);
            }
            if !calls.is_empty() {
                let reply_txt = val
                    .get("reply")
                    .or_else(|| val.get("message"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim()
                    .to_string();
                return ParsedWebLlmTurn {
                    prose: reply_txt,
                    calls,
                    parse_errors,
                };
            }
        }
    }

    ParsedWebLlmTurn {
        prose: if parse_errors.is_empty() {
            cleaned.trim().to_string()
        } else {
            prose.trim().to_string()
        },
        calls: Vec::new(),
        parse_errors,
    }
}

/// Parses Qwen 3.5 `<tool_call>...</tool_call>` blocks or structured JSON tool-call envelopes into
/// deterministic [`crate::core::agent_tools::GeminiToolCall`] invocations alongside cleaned prose.
pub fn parse_webllm_geobim_tool_calls(
    raw_text: &str,
) -> (String, Vec<crate::core::agent_tools::GeminiToolCall>) {
    let parsed = parse_webllm_geobim_turn(raw_text);
    (parsed.prose, parsed.calls)
}

/// Asynchronous Real-World Earth stream event (Nominatim geocoding or DEM + OSM site payload).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum GeoStreamEvent {
    Geocode {
        request_id: u64,
        ok: bool,
        query: String,
        json: String,
        error: Option<String>,
    },
    SiteBundle {
        request_id: u64,
        ok: bool,
        lat: f64,
        lon: f64,
        radius_m: f64,
        grid_res: usize,
        place_label: String,
        elevation_json: Option<String>,
        overpass_json: Option<String>,
        error: Option<String>,
    },
}

static PENDING_GEO_EVENTS: std::sync::Mutex<Vec<GeoStreamEvent>> =
    std::sync::Mutex::new(Vec::new());

/// Queues a GeoStreamEvent (used by native offline fallback & unit tests).
pub fn push_geo_stream_event(ev: GeoStreamEvent) {
    if let Ok(mut queue) = PENDING_GEO_EVENTS.lock() {
        queue.push(ev);
    }
}

/// Dispatches non-blocking Nominatim geocoding on browser wasm32 (or immediate catalog hits on native).
pub fn geo_stream_geocode(query: &str) -> u64 {
    let req_id = NEXT_GEMINI_REQ_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    #[cfg(target_arch = "wasm32")]
    {
        let _ = js_vault::geo_geocode_search(req_id as u32, query);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        push_geo_stream_event(GeoStreamEvent::Geocode {
            request_id: req_id,
            ok: true,
            query: query.to_string(),
            json: "[]".to_string(),
            error: None,
        });
    }
    req_id
}

/// Dispatches non-blocking real-world DEM + OSM Overpass fetch on browser wasm32 (or immediate fallback on native).
pub fn geo_stream_fetch_site(
    lat: f64,
    lon: f64,
    radius_m: f64,
    grid_res: usize,
    place_label: &str,
) -> u64 {
    let req_id = NEXT_GEMINI_REQ_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    #[cfg(target_arch = "wasm32")]
    {
        let _ = js_vault::geo_fetch_real_world_site(
            req_id as u32,
            lat,
            lon,
            radius_m,
            grid_res as u32,
            place_label,
        );
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        push_geo_stream_event(GeoStreamEvent::SiteBundle {
            request_id: req_id,
            ok: false,
            lat,
            lon,
            radius_m,
            grid_res,
            place_label: place_label.to_string(),
            elevation_json: None,
            overpass_json: None,
            error: Some("Native offline geodetic synthesis".to_string()),
        });
    }
    req_id
}

/// Drains completed Real-World Earth stream events without blocking UI rendering.
pub fn geo_stream_poll_events() -> Vec<GeoStreamEvent> {
    #[cfg_attr(not(target_arch = "wasm32"), allow(unused_mut))]
    let mut out = if let Ok(mut queue) = PENDING_GEO_EVENTS.lock() {
        std::mem::take(&mut *queue)
    } else {
        Vec::new()
    };
    #[cfg(target_arch = "wasm32")]
    {
        let raw = js_vault::geo_poll_events_json();
        if !raw.trim().is_empty() {
            if let Ok(mut js_evs) = serde_json::from_str::<Vec<GeoStreamEvent>>(&raw) {
                out.append(&mut js_evs);
            }
        }
    }
    out
}

/// Decoded `256x256` RGBA tile event returned by `EigenGraphTileBridge` (or native unit test harness).
#[derive(Debug, Clone)]
pub struct DecodedEarthTileEvent {
    pub basemap: String,
    pub z: u8,
    pub x: u32,
    pub y: u32,
    pub ok: bool,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct JsEarthTileMeta {
    basemap: String,
    z: u8,
    x: u32,
    y: u32,
    ok: bool,
    width: u32,
    height: u32,
}

static PENDING_EARTH_TILE_EVENTS: std::sync::Mutex<Vec<DecodedEarthTileEvent>> =
    std::sync::Mutex::new(Vec::new());

/// Queues a synthetic decoded Earth tile payload for deterministic native unit tests.
pub fn push_earth_tile_event_for_test(ev: DecodedEarthTileEvent) {
    if let Ok(mut queue) = PENDING_EARTH_TILE_EVENTS.lock() {
        queue.push(ev);
    }
}

/// Dispatches an asynchronous browser HTTP tile fetch & `createImageBitmap` decode (no-op on native).
pub fn earth_tile_request(basemap: &str, z: u8, x: u32, y: u32) {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = js_vault::tile_request(basemap, z, x, y);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (basemap, z, x, y);
    }
}

/// Drains up to `max_per_frame` decoded `256x256` RGBA Earth tiles without blocking UI rendering.
pub fn earth_tile_poll_decoded(max_per_frame: usize) -> Vec<DecodedEarthTileEvent> {
    let limit = max_per_frame.max(1);
    let mut out = Vec::with_capacity(limit.min(8));
    if let Ok(mut queue) = PENDING_EARTH_TILE_EVENTS.lock() {
        let take = queue.len().min(limit);
        if take > 0 {
            out.extend(queue.drain(0..take));
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        while out.len() < limit {
            let meta_raw = js_vault::tile_poll_next_meta_json();
            if meta_raw.trim().is_empty() {
                break;
            }
            let bytes = js_vault::tile_take_last_bytes().to_vec();
            if let Ok(meta) = serde_json::from_str::<JsEarthTileMeta>(&meta_raw) {
                out.push(DecodedEarthTileEvent {
                    basemap: meta.basemap,
                    z: meta.z,
                    x: meta.x,
                    y: meta.y,
                    ok: meta.ok,
                    width: meta.width,
                    height: meta.height,
                    rgba: bytes,
                });
            }
        }
    }
    out
}

/// Decoded boundary-aligned `33x33` Terrarium DEM elevation grid event from `EigenGraphTileBridge`.
#[derive(Debug, Clone)]
pub struct DecodedDemTileEvent {
    pub z: u8,
    pub x: u32,
    pub y: u32,
    pub ok: bool,
    pub grid_res: usize,
    pub elevations_m: Vec<f32>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct JsDemTileMeta {
    z: u8,
    x: u32,
    y: u32,
    ok: bool,
    grid_res: usize,
}

static PENDING_DEM_TILE_EVENTS: std::sync::Mutex<Vec<DecodedDemTileEvent>> =
    std::sync::Mutex::new(Vec::new());

/// Queues a synthetic decoded DEM tile payload for deterministic native unit tests.
pub fn push_dem_tile_event_for_test(ev: DecodedDemTileEvent) {
    if let Ok(mut queue) = PENDING_DEM_TILE_EVENTS.lock() {
        queue.push(ev);
    }
}

/// Dispatches an asynchronous AWS Terrarium DEM PNG fetch & decode (no-op on native).
pub fn earth_dem_tile_request(z: u8, x: u32, y: u32) {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = js_vault::dem_tile_request(z, x, y);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (z, x, y);
    }
}

/// Drains up to `max_per_frame` decoded `33x33` DEM elevation grids without blocking UI rendering.
pub fn earth_dem_tile_poll_decoded(max_per_frame: usize) -> Vec<DecodedDemTileEvent> {
    let limit = max_per_frame.max(1);
    let mut out = Vec::with_capacity(limit.min(8));
    if let Ok(mut queue) = PENDING_DEM_TILE_EVENTS.lock() {
        let take = queue.len().min(limit);
        if take > 0 {
            out.extend(queue.drain(0..take));
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        while out.len() < limit {
            let meta_raw = js_vault::dem_tile_poll_next_meta_json();
            if meta_raw.trim().is_empty() {
                break;
            }
            let elevs = js_vault::dem_tile_take_last_elevations().to_vec();
            if let Ok(meta) = serde_json::from_str::<JsDemTileMeta>(&meta_raw) {
                out.push(DecodedDemTileEvent {
                    z: meta.z,
                    x: meta.x,
                    y: meta.y,
                    ok: meta.ok,
                    grid_res: meta.grid_res,
                    elevations_m: elevs,
                });
            }
        }
    }
    out
}

/// Decoded Overpass bounding-box JSON payload event returned by `EigenGraphTileBridge`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecodedOsmTileEvent {
    pub z: u8,
    pub x: u32,
    pub y: u32,
    pub ok: bool,
    pub json: String,
}

static PENDING_OSM_TILE_EVENTS: std::sync::Mutex<Vec<DecodedOsmTileEvent>> =
    std::sync::Mutex::new(Vec::new());

/// Queues a synthetic Overpass JSON tile response for deterministic native unit tests.
pub fn push_osm_tile_event_for_test(ev: DecodedOsmTileEvent) {
    if let Ok(mut queue) = PENDING_OSM_TILE_EVENTS.lock() {
        queue.push(ev);
    }
}

/// Dispatches an asynchronous Overpass QL bounding-box fetch (no-op on native).
pub fn earth_osm_tile_request(
    z: u8,
    x: u32,
    y: u32,
    south: f64,
    west: f64,
    north: f64,
    east: f64,
) {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = js_vault::osm_tile_request(z, x, y, south, west, north, east);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (z, x, y, south, west, north, east);
    }
}

/// Drains up to `max_per_frame` completed OSM Overpass tile payloads without blocking rendering.
pub fn earth_osm_tile_poll_decoded(max_per_frame: usize) -> Vec<DecodedOsmTileEvent> {
    let limit = max_per_frame.max(1);
    let mut out = Vec::with_capacity(limit.min(4));
    if let Ok(mut queue) = PENDING_OSM_TILE_EVENTS.lock() {
        let take = queue.len().min(limit);
        if take > 0 {
            out.extend(queue.drain(0..take));
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        while out.len() < limit {
            let raw = js_vault::osm_tile_poll_next_json();
            if raw.trim().is_empty() {
                break;
            }
            if let Ok(ev) = serde_json::from_str::<DecodedOsmTileEvent>(&raw) {
                out.push(ev);
            }
        }
    }
    out
}

/// Persistent browser IndexedDB Real Earth tile cache statistics (`Update 2/10 -> v1.0.6`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EarthTileCacheStats {
    #[serde(default)]
    pub supported: bool,
    #[serde(default)]
    pub imagery_tiles: usize,
    #[serde(default)]
    pub dem_tiles: usize,
    #[serde(default)]
    pub osm_tiles: usize,
    #[serde(default)]
    pub total_bytes: u64,
    #[serde(default)]
    pub cache_hits: u64,
    #[serde(default)]
    pub network_fetches: u64,
}

impl EarthTileCacheStats {
    pub fn total_tiles(&self) -> usize {
        self.imagery_tiles + self.dem_tiles + self.osm_tiles
    }

    pub fn formatted_size_mb(&self) -> f64 {
        self.total_bytes as f64 / (1024.0 * 1024.0)
    }
}

#[cfg(not(target_arch = "wasm32"))]
static NATIVE_TILE_CACHE_STATS: std::sync::Mutex<Option<EarthTileCacheStats>> =
    std::sync::Mutex::new(None);

/// Sets mock persistent tile cache statistics for deterministic native unit tests.
pub fn set_earth_tile_cache_stats_for_test(stats: EarthTileCacheStats) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Ok(mut guard) = NATIVE_TILE_CACHE_STATS.lock() {
            *guard = Some(stats);
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = stats;
    }
}

/// Returns live persistent browser IndexedDB cache stats for Real Earth imagery, DEM, and OSM tiles.
pub fn earth_tile_cache_stats() -> EarthTileCacheStats {
    #[cfg(target_arch = "wasm32")]
    {
        let raw = js_vault::earth_tile_cache_stats_json();
        serde_json::from_str::<EarthTileCacheStats>(&raw).unwrap_or_default()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        NATIVE_TILE_CACHE_STATS
            .lock()
            .ok()
            .and_then(|g| g.clone())
            .unwrap_or_default()
    }
}

/// Clears all persistent IndexedDB cached imagery, DEM, and OSM tiles.
pub fn earth_tile_clear_persistent_cache() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        js_vault::earth_tile_clear_persistent_cache()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Ok(mut guard) = NATIVE_TILE_CACHE_STATS.lock() {
            *guard = Some(EarthTileCacheStats::default());
        }
        true
    }
}

/// Fast client-side pixel summary extracted from uploaded building reference photos.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReferenceImagePixelMetrics {
    #[serde(default)]
    pub aspect_ratio: f32,
    #[serde(default)]
    pub upper_sky_ratio: f32,
    #[serde(default)]
    pub roof_slope_hint: String,
    #[serde(default)]
    pub horizontal_band_score: f32,
    #[serde(default)]
    pub dark_opening_ratio: f32,
    #[serde(default)]
    pub dominant_hex: String,
    #[serde(default)]
    pub estimated_window_bays: usize,
    #[serde(default)]
    pub estimated_floors_visual: usize,
    #[serde(default)]
    pub has_canopy_or_porch: bool,
    #[serde(default)]
    pub roof_hex: String,
}

/// Structured architectural/structural interpretation inferred from a reference image filename + 3x3 pixel metrics.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReferenceImageArchitecturalHints {
    pub suggested_typology: String,
    pub suggested_plan_shape: String,
    pub suggested_stories: usize,
    pub suggested_bays_x: usize,
    pub suggested_bays_y: usize,
    pub suggested_span_x_m: f64,
    pub suggested_span_y_m: f64,
    pub suggested_roof_slope_deg: f64,
    pub suggested_windows_per_bay: usize,
    pub suggested_balcony_canopy: bool,
    pub suggested_structural_system: String,
    pub visual_summary: String,
}

/// Encoded reference photograph payload queued from browser file upload, native file picker, or drag-and-drop.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReferenceImagePayload {
    pub filename: String,
    pub mime_type: String,
    pub size_bytes: usize,
    pub width_px: u32,
    pub height_px: u32,
    pub data_url: String,
    #[serde(default)]
    pub metrics: Option<ReferenceImagePixelMetrics>,
    #[serde(default)]
    pub visual_brief: String,
}

static PENDING_REFERENCE_IMAGES: std::sync::Mutex<Vec<ReferenceImagePayload>> =
    std::sync::Mutex::new(Vec::new());

/// Encodes arbitrary binary bytes into standard base64 without external crate dependencies.
pub fn encode_base64_standard(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(((input.len() + 2) / 3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as usize;
        let b1 = if chunk.len() > 1 { chunk[1] as usize } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as usize } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[(triple >> 18) & 0x3f] as char);
        out.push(TABLE[(triple >> 12) & 0x3f] as char);
        if chunk.len() > 1 {
            out.push(TABLE[(triple >> 6) & 0x3f] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[triple & 0x3f] as char);
        } else {
            out.push('=');
        }
    }
    out
}

/// Parses `(width_px, height_px, mime_type)` directly from JPEG (`SOF0`/`SOF1`/`SOF2`) or PNG (`IHDR`) headers.
pub fn parse_image_dimensions_from_bytes(bytes: &[u8]) -> Option<(u32, u32, &'static str)> {
    // PNG header: 8-byte signature + IHDR length/type + width(u32 BE) + height(u32 BE)
    if bytes.len() >= 24 && &bytes[0..8] == b"\x89PNG\r\n\x1a\n" && &bytes[12..16] == b"IHDR" {
        let w = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
        let h = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
        if w > 0 && h > 0 {
            return Some((w, h, "image/png"));
        }
    }
    // JPEG header: SOI (FF D8) + scan segment markers for SOF0..SOF3 / SOF5..SOF7 / SOF9..SOF11
    if bytes.len() >= 4 && bytes[0] == 0xFF && bytes[1] == 0xD8 {
        let mut i = 2usize;
        while i + 9 < bytes.len() {
            while i < bytes.len() && bytes[i] != 0xFF {
                i += 1;
            }
            if i + 1 >= bytes.len() {
                break;
            }
            let marker = bytes[i + 1];
            i += 2;
            if marker == 0xD9 || marker == 0xDA {
                break;
            }
            if marker == 0x00 || marker == 0x01 || (0xD0..=0xD8).contains(&marker) {
                continue;
            }
            if i + 2 > bytes.len() {
                break;
            }
            let seg_len = u16::from_be_bytes([bytes[i], bytes[i + 1]]) as usize;
            let is_sof = matches!(marker, 0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB);
            if is_sof && i + 7 <= bytes.len() {
                let h = u16::from_be_bytes([bytes[i + 3], bytes[i + 4]]) as u32;
                let w = u16::from_be_bytes([bytes[i + 5], bytes[i + 6]]) as u32;
                if w > 0 && h > 0 {
                    return Some((w, h, "image/jpeg"));
                }
            }
            if seg_len < 2 || i + seg_len > bytes.len() {
                break;
            }
            i += seg_len;
        }
    }
    None
}

/// Derives deterministic BIM modeling hints from a reference building image's filename and pixel metrics.
pub fn analyze_reference_image_metadata(
    filename: &str,
    width_px: u32,
    height_px: u32,
    metrics: Option<&ReferenceImagePixelMetrics>,
) -> ReferenceImageArchitecturalHints {
    let low = filename.to_ascii_lowercase();
    let aspect = metrics
        .map(|m| m.aspect_ratio)
        .filter(|a| *a > 0.1)
        .unwrap_or_else(|| (width_px.max(1) as f32) / (height_px.max(1) as f32));

    let suggested_typology = if low.contains("warehouse") || low.contains("gudang") || low.contains("pabrik") {
        "warehouse"
    } else if low.contains("tower") || low.contains("menara") || low.contains("apartemen") {
        "tower"
    } else if low.contains("office") || low.contains("kantor") || low.contains("ruko") || low.contains("commercial") {
        "office"
    } else if low.contains("villa") {
        "villa"
    } else if low.contains("rumah") || low.contains("house") || low.contains("home") || low.contains("minimalis") {
        "residential"
    } else if aspect < 0.85 {
        "office"
    } else {
        "residential"
    }
    .to_string();

    let mut suggested_stories = match suggested_typology.as_str() {
        "tower" => 6,
        "office" => 3,
        "warehouse" => 1,
        "villa" | "residential" if aspect < 0.95 => 2,
        _ => 1,
    };
    for digit in 1..=9usize {
        if low.contains(&format!("{digit}f"))
            || low.contains(&format!("{digit}_floor"))
            || low.contains(&format!("{digit}-floor"))
            || low.contains(&format!("{digit}lantai"))
            || low.contains(&format!("{digit}_lantai"))
            || low.contains(&format!("{digit}-lantai"))
        {
            suggested_stories = digit;
            break;
        }
    }
    if let Some(m) = metrics {
        if m.horizontal_band_score > 0.62 && suggested_stories < 3 && suggested_typology != "warehouse" {
            suggested_stories = suggested_stories.max(2);
        }
    }

    let suggested_bays_x = if aspect >= 1.55 {
        3
    } else if aspect >= 1.05 {
        2
    } else {
        2
    };
    let suggested_bays_y = if suggested_typology == "warehouse" || suggested_typology == "office" {
        2
    } else {
        2
    };
    let (suggested_span_x_m, suggested_span_y_m) = match suggested_typology.as_str() {
        "warehouse" => (8.0, 7.5),
        "office" | "tower" => (6.0, 5.5),
        _ => (4.5, 4.2),
    };

    let suggested_roof_slope_deg = if low.contains("flat") || low.contains("dak") {
        0.0
    } else if low.contains("joglo") || low.contains("limasan") || low.contains("miring") {
        18.0
    } else if let Some(m) = metrics {
        if m.roof_slope_hint.contains("pitched") || suggested_typology == "residential" || suggested_typology == "villa" {
            14.0
        } else {
            0.0
        }
    } else if matches!(suggested_typology.as_str(), "residential" | "villa" | "warehouse") {
        14.0
    } else {
        0.0
    };

    let suggested_structural_system = if low.contains("steel") || low.contains("baja") || suggested_typology == "warehouse" {
        "steel".to_string()
    } else {
        "rc".to_string()
    };

    let suggested_plan_shape = if low.contains("l-shape") || low.contains("l_shape") || low.contains("bentuk l") {
        "l_shape"
    } else if low.contains("u-shape") || low.contains("u_shape") || low.contains("bentuk u") {
        "u_shape"
    } else if low.contains("podium") || low.contains("setback") || suggested_stories >= 4 {
        "podium_setback"
    } else if suggested_typology == "villa" && suggested_stories >= 2 {
        "l_shape"
    } else {
        "rectangular"
    }
    .to_string();

    if let Some(m) = metrics {
        if m.estimated_floors_visual > suggested_stories && m.estimated_floors_visual <= 6 {
            suggested_stories = m.estimated_floors_visual;
        }
    }

    let suggested_windows_per_bay = metrics
        .and_then(|m| (m.estimated_window_bays > 0).then_some(m.estimated_window_bays.clamp(1, 3)))
        .unwrap_or_else(|| {
            if matches!(suggested_typology.as_str(), "office" | "commercial" | "tower") {
                2
            } else {
                1
            }
        });
    let suggested_balcony_canopy = low.contains("balkon")
        || low.contains("balcony")
        || low.contains("kanopi")
        || low.contains("canopy")
        || low.contains("carport")
        || low.contains("teras")
        || metrics.is_some_and(|m| m.has_canopy_or_porch)
        || matches!(suggested_typology.as_str(), "residential" | "villa");

    let roof_desc = if suggested_roof_slope_deg > 0.5 {
        format!("pitched roof ~{suggested_roof_slope_deg:.0} deg")
    } else {
        "flat roof deck".to_string()
    };
    let color_note = metrics
        .map(|m| {
            format!(
                " | facade={}, roof={}, opening_ratio={:.0}%, sky_ratio={:.0}%",
                m.dominant_hex,
                if m.roof_hex.is_empty() { "#64748B" } else { m.roof_hex.as_str() },
                m.dark_opening_ratio * 100.0,
                m.upper_sky_ratio * 100.0
            )
        })
        .unwrap_or_default();
    let visual_summary = format!(
        "{} [{}] typology, ~{} story(s), {}x{} bays @ {:.1}x{:.1}m, {} win/bay, canopy={}, {}, system={}{color_note}",
        suggested_typology,
        suggested_plan_shape,
        suggested_stories,
        suggested_bays_x,
        suggested_bays_y,
        suggested_span_x_m,
        suggested_span_y_m,
        suggested_windows_per_bay,
        suggested_balcony_canopy,
        roof_desc,
        suggested_structural_system
    );

    ReferenceImageArchitecturalHints {
        suggested_typology,
        suggested_plan_shape,
        suggested_stories,
        suggested_bays_x,
        suggested_bays_y,
        suggested_span_x_m,
        suggested_span_y_m,
        suggested_roof_slope_deg,
        suggested_windows_per_bay,
        suggested_balcony_canopy,
        suggested_structural_system,
        visual_summary,
    }
}

/// Builds a [`ReferenceImagePayload`] from raw JPEG/PNG/WebP bytes (shared by native upload, drag-drop, and tests).
pub fn build_reference_image_from_bytes(filename: &str, bytes: &[u8]) -> ReferenceImagePayload {
    let low = filename.to_ascii_lowercase();
    let parsed_dim = parse_image_dimensions_from_bytes(bytes);
    let (width_px, height_px, mime_type) = match parsed_dim {
        Some((w, h, mime)) => (w, h, mime.to_string()),
        None => {
            let mime = if low.ends_with(".png") {
                "image/png"
            } else if low.ends_with(".webp") {
                "image/webp"
            } else {
                "image/jpeg"
            };
            (512, 384, mime.to_string())
        }
    };
    let aspect = (width_px.max(1) as f32) / (height_px.max(1) as f32);
    let metrics = ReferenceImagePixelMetrics {
        aspect_ratio: aspect,
        upper_sky_ratio: 0.35,
        roof_slope_hint: if low.contains("flat") || low.contains("dak") {
            "flat_or_low_slope".to_string()
        } else {
            "pitched_or_gable".to_string()
        },
        horizontal_band_score: 0.50,
        dark_opening_ratio: 0.14,
        dominant_hex: "#94A3B8".to_string(),
        estimated_window_bays: if aspect > 1.4 { 2 } else { 1 },
        estimated_floors_visual: if aspect < 0.95 { 2 } else { 1 },
        has_canopy_or_porch: true,
        roof_hex: "#64748B".to_string(),
    };
    let hints = analyze_reference_image_metadata(filename, width_px, height_px, Some(&metrics));
    // Cap inline data URL payload for overly huge raw images (> 2 MB) while preserving header metrics
    let encoded = if bytes.len() <= 2_000_000 {
        format!("data:{mime_type};base64,{}", encode_base64_standard(bytes))
    } else {
        String::new()
    };
    ReferenceImagePayload {
        filename: filename.to_string(),
        mime_type,
        size_bytes: bytes.len(),
        width_px,
        height_px,
        data_url: encoded,
        metrics: Some(metrics),
        visual_brief: hints.visual_summary,
    }
}

/// Triggers an OS/browser image upload picker for `.jpg`/`.jpeg`/`.png`/`.webp` reference photos.
pub fn trigger_image_reference_picker() {
    #[cfg(target_arch = "wasm32")]
    {
        js_vault::image_ref_open_picker();
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Some((fname, bytes)) = pick_image_bytes_native("Select Reference Building Photo (JPG / PNG / WebP)") {
            let payload = build_reference_image_from_bytes(&fname, &bytes);
            if let Ok(mut q) = PENDING_REFERENCE_IMAGES.lock() {
                q.push(payload);
            }
        }
    }
}

/// Polls uploaded reference images from browser JS (`wasm32`) or native OS picker without blocking UI frames.
pub fn poll_reference_images() -> Vec<ReferenceImagePayload> {
    #[cfg_attr(not(target_arch = "wasm32"), allow(unused_mut))]
    let mut out = if let Ok(mut q) = PENDING_REFERENCE_IMAGES.lock() {
        std::mem::take(&mut *q)
    } else {
        Vec::new()
    };
    #[cfg(target_arch = "wasm32")]
    {
        let raw = js_vault::image_ref_poll_images_json();
        if !raw.trim().is_empty() {
            if let Ok(mut js_imgs) = serde_json::from_str::<Vec<ReferenceImagePayload>>(&raw) {
                for img in &mut js_imgs {
                    if img.visual_brief.trim().is_empty() {
                        let hints = analyze_reference_image_metadata(
                            &img.filename,
                            img.width_px,
                            img.height_px,
                            img.metrics.as_ref(),
                        );
                        img.visual_brief = hints.visual_summary;
                    }
                }
                out.append(&mut js_imgs);
            }
        }
    }
    out
}

#[cfg(not(target_arch = "wasm32"))]
fn pick_image_bytes_native(prompt_title: &str) -> Option<(String, Vec<u8>)> {
    #[cfg(target_os = "macos")]
    {
        let script = format!(
            "POSIX path of (choose file with prompt \"{}\" of type {{\"public.jpeg\", \"public.png\", \"org.webmproject.webp\"}})",
            prompt_title.replace('"', "")
        );
        if let Ok(out) = std::process::Command::new("osascript")
            .arg("-e")
            .arg(script)
            .output()
        {
            if out.status.success() {
                let p_str = String::from_utf8_lossy(&out.stdout).trim().to_string();
                let path = std::path::PathBuf::from(&p_str);
                let fname = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("reference.jpg")
                    .to_string();
                if let Ok(bytes) = std::fs::read(&path) {
                    return Some((fname, bytes));
                }
            }
        }
    }
    #[cfg(target_os = "linux")]
    {
        if let Ok(out) = std::process::Command::new("zenity")
            .args([
                "--file-selection",
                &format!("--title={prompt_title}"),
                "--file-filter=Images | *.jpg *.jpeg *.png *.webp",
            ])
            .output()
        {
            if out.status.success() {
                let p_str = String::from_utf8_lossy(&out.stdout).trim().to_string();
                let path = std::path::PathBuf::from(&p_str);
                let fname = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("reference.jpg")
                    .to_string();
                if let Ok(bytes) = std::fs::read(&path) {
                    return Some((fname, bytes));
                }
            }
        }
    }
    let _ = prompt_title;
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shm_packet_json_and_csv_parser() {
        let json = r#"{"sensor_id":"SG-01","strain_micro":412.5,"freq_hz":3.41,"accel_g":0.022,"temp_c":30.1}"#;
        let pkt = parse_shm_packet_payload(json).unwrap();
        assert_eq!(pkt.sensor_id, "SG-01");
        assert!((pkt.strain_micro - 412.5).abs() < 1e-3);
        assert!((pkt.freq_hz - 3.41).abs() < 1e-3);

        let csv = "ACC-02,285.0,3.52,0.014,27.8";
        let pkt2 = parse_shm_packet_payload(csv).unwrap();
        assert_eq!(pkt2.sensor_id, "ACC-02");
        assert!((pkt2.temp_c - 27.8).abs() < 1e-3);
    }
}
