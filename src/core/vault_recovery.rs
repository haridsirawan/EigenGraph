//! vault_recovery.rs — `v1.0.3` Update `6/10`: Crash-Safe OPFS/IndexedDB Vault Recovery,
//! 10 Rolling Checkpoints, SHA-256 Integrity Verification, Storage Quota Telemetry & Direct Disk Sync
//! (`docs/PRD.md` FR-1.3, FR-1.4, FR-1.5).

use serde::{Deserialize, Serialize};

use crate::core::ded_engine::compute_sha256_hex;

/// Maximum rolling recovery checkpoints kept in the crash-safe store.
pub const MAX_RECOVERY_CHECKPOINTS: usize = 10;

/// Maximum payload size mirrored into browser `localStorage` fallback (bytes).
/// Larger archives bypass `localStorage` and reside strictly inside OPFS / IndexedDB.
pub const LOCAL_STORAGE_SAFE_LIMIT_BYTES: usize = 256 * 1024;

/// Metadata describing one crash-recovery snapshot in the rolling 10-slot ring.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecoveryCheckpointMeta {
    pub slot_id: u64,
    pub label: String,
    pub project_name: String,
    pub element_count: usize,
    pub size_bytes: usize,
    pub sha256_prefix: String,
    pub timestamp_label: String,
    pub clean_shutdown: bool,
}

/// Complete recovery checkpoint including serialized `.eigen.json` archive and full SHA-256 digest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecoveryCheckpointRecord {
    pub meta: RecoveryCheckpointMeta,
    pub archive_json: String,
    pub sha256_hex: String,
}

impl RecoveryCheckpointRecord {
    /// Recomputes SHA-256 over `archive_json` and checks exact match against the stored seal.
    pub fn verify_integrity(&self) -> bool {
        compute_sha256_hex(&self.archive_json) == self.sha256_hex
    }
}

/// Live client-side storage capability & quota readout (`OPFS`, `IndexedDB`, `File System Access`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StorageQuotaTelemetry {
    pub backend_label: String,
    pub used_bytes: u64,
    pub quota_bytes: u64,
    pub opfs_supported: bool,
    pub idb_supported: bool,
    pub fs_access_supported: bool,
    pub checkpoint_count: usize,
    pub direct_file_name: Option<String>,
    pub last_error: Option<String>,
}

impl Default for StorageQuotaTelemetry {
    fn default() -> Self {
        Self {
            #[cfg(target_arch = "wasm32")]
            backend_label: "OPFS / IndexedDB".to_string(),
            #[cfg(not(target_arch = "wasm32"))]
            backend_label: "Native Filesystem Vault".to_string(),
            used_bytes: 0,
            quota_bytes: 0,
            opfs_supported: false,
            idb_supported: false,
            fs_access_supported: false,
            checkpoint_count: 0,
            direct_file_name: None,
            last_error: None,
        }
    }
}

impl StorageQuotaTelemetry {
    pub fn used_mb(&self) -> f64 {
        self.used_bytes as f64 / (1024.0 * 1024.0)
    }

    pub fn quota_mb(&self) -> f64 {
        self.quota_bytes as f64 / (1024.0 * 1024.0)
    }

    pub fn usage_ratio(&self) -> f64 {
        if self.quota_bytes == 0 {
            return 0.0;
        }
        (self.used_bytes as f64 / self.quota_bytes as f64).clamp(0.0, 1.0)
    }

    pub fn is_near_quota(&self) -> bool {
        self.quota_bytes > 0 && self.usage_ratio() >= 0.85
    }

    /// Formats a compact single-line telemetry summary for `/vault-health` and status bars.
    pub fn format_badge(&self) -> String {
        let quota_str = if self.quota_bytes > 0 {
            format!("{:.1}/{:.0} MB ({:.0}%)", self.used_mb(), self.quota_mb(), self.usage_ratio() * 100.0)
        } else {
            format!("{:.2} MB used", self.used_mb())
        };
        let caps = format!(
            "OPFS:{} IDB:{} FS:{}",
            if self.opfs_supported { "OK" } else { "-" },
            if self.idb_supported { "OK" } else { "-" },
            if self.fs_access_supported { "OK" } else { "-" },
        );
        let direct = self
            .direct_file_name
            .as_deref()
            .map(|n| format!(" · Direct:{n}"))
            .unwrap_or_default();
        format!(
            "Vault[{}] · {quota_str} · {caps} · {} checkpoints{direct}",
            self.backend_label, self.checkpoint_count
        )
    }
}

/// Rolling 10-slot crash-recovery manager with SHA-256 tamper verification.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct VaultRecoveryStore {
    next_slot_id: u64,
    pub checkpoints: Vec<RecoveryCheckpointRecord>,
    pub pending_crash_recovery: Option<RecoveryCheckpointMeta>,
    pub quota: StorageQuotaTelemetry,
    pub clean_shutdown_recorded: bool,
}

impl VaultRecoveryStore {
    pub fn new() -> Self {
        Self {
            next_slot_id: 1,
            checkpoints: Vec::new(),
            pending_crash_recovery: None,
            quota: StorageQuotaTelemetry::default(),
            clean_shutdown_recorded: false,
        }
    }

    /// Appends a rolling recovery checkpoint capped at [`MAX_RECOVERY_CHECKPOINTS`] (10).
    /// Skips creating a duplicate slot if the latest checkpoint already matches the exact SHA-256 digest.
    pub fn push_checkpoint(
        &mut self,
        project_name: &str,
        label: &str,
        element_count: usize,
        archive_json: &str,
        clean_shutdown: bool,
    ) -> RecoveryCheckpointMeta {
        let sha256_hex = compute_sha256_hex(archive_json);
        if let Some(last) = self.checkpoints.last_mut() {
            if last.sha256_hex == sha256_hex {
                if clean_shutdown {
                    last.meta.clean_shutdown = true;
                    self.clean_shutdown_recorded = true;
                }
                return last.meta.clone();
            }
        }
        let slot_id = self.next_slot_id.max(1);
        self.next_slot_id = slot_id.saturating_add(1);
        let prefix: String = sha256_hex.chars().take(12).collect();
        let meta = RecoveryCheckpointMeta {
            slot_id,
            label: label.to_string(),
            project_name: project_name.to_string(),
            element_count,
            size_bytes: archive_json.len(),
            sha256_prefix: prefix,
            timestamp_label: crate::core::web_bridge::unix_timestamp_label(),
            clean_shutdown,
        };
        self.checkpoints.push(RecoveryCheckpointRecord {
            meta: meta.clone(),
            archive_json: archive_json.to_string(),
            sha256_hex,
        });
        if self.checkpoints.len() > MAX_RECOVERY_CHECKPOINTS {
            let overflow = self.checkpoints.len() - MAX_RECOVERY_CHECKPOINTS;
            self.checkpoints.drain(0..overflow);
        }
        self.quota.checkpoint_count = self.checkpoints.len();
        self.clean_shutdown_recorded = clean_shutdown;
        meta
    }

    /// Evaluates loaded checkpoints on startup and surfaces the newest unclean snapshot in
    /// `pending_crash_recovery` so the UI displays the *"Restore Unsaved Session"* banner.
    /// If the latest checkpoint belongs to a clean shutdown / manual save, no banner is shown.
    pub fn detect_unclean_session_on_startup(&mut self) -> Option<RecoveryCheckpointMeta> {
        let candidate = match self.checkpoints.last() {
            Some(last) if last.meta.clean_shutdown => None,
            Some(last) if last.verify_integrity() => Some(last.meta.clone()),
            Some(_) => self
                .checkpoints
                .iter()
                .rev()
                .find(|rec| !rec.meta.clean_shutdown && rec.verify_integrity())
                .map(|rec| rec.meta.clone()),
            None => None,
        };
        self.pending_crash_recovery = candidate.clone();
        self.quota.checkpoint_count = self.checkpoints.len();
        candidate
    }

    /// Marks the newest checkpoint as belonging to a clean shutdown / explicit manual save.
    pub fn mark_clean_shutdown(&mut self) {
        if let Some(last) = self.checkpoints.last_mut() {
            last.meta.clean_shutdown = true;
        }
        self.clean_shutdown_recorded = true;
        self.pending_crash_recovery = None;
    }

    /// Dismisses the *"Restore Unsaved Session"* banner without deleting the recovery slot.
    pub fn dismiss_crash_banner(&mut self) {
        self.pending_crash_recovery = None;
    }

    /// Verifies SHA-256 integrity of a specific rolling slot.
    pub fn verify_checkpoint(&self, slot_id: u64) -> bool {
        self.checkpoints
            .iter()
            .find(|r| r.meta.slot_id == slot_id)
            .is_some_and(RecoveryCheckpointRecord::verify_integrity)
    }

    /// Removes any checkpoint slot failing SHA-256 integrity checks so a single truncated
    /// snapshot never blocks clean crash recovery on startup.
    pub fn auto_prune_corrupted_slots(&mut self) -> usize {
        let before = self.checkpoints.len();
        self.checkpoints.retain(RecoveryCheckpointRecord::verify_integrity);
        let removed = before.saturating_sub(self.checkpoints.len());
        self.quota.checkpoint_count = self.checkpoints.len();
        if removed > 0 {
            self.detect_unclean_session_on_startup();
        }
        removed
    }

    /// Returns a concise single-line summary of the newest integrity-verified recovery slot.
    pub fn latest_verified_recovery_summary(&self) -> Option<String> {
        let rec = self
            .checkpoints
            .iter()
            .rev()
            .find(|r| r.verify_integrity())?;
        Some(format!(
            "Slot #{} · {} · {} els · SHA {}",
            rec.meta.slot_id, rec.meta.project_name, rec.meta.element_count, rec.meta.sha256_prefix
        ))
    }

    /// Verifies integrity across all stored checkpoints, returning `(valid_count, total_count)`.
    pub fn verify_all_checkpoints(&self) -> (usize, usize) {
        let total = self.checkpoints.len();
        let valid = self.checkpoints.iter().filter(|r| r.verify_integrity()).count();
        (valid, total)
    }

    /// Returns the verified archive JSON for the given slot ID (or latest slot if `None`).
    pub fn get_verified_archive(&self, slot_id: Option<u64>) -> Option<(&RecoveryCheckpointMeta, &str)> {
        let rec = match slot_id {
            Some(id) => self.checkpoints.iter().find(|r| r.meta.slot_id == id)?,
            None => self.checkpoints.last()?,
        };
        if !rec.verify_integrity() {
            return None;
        }
        Some((&rec.meta, rec.archive_json.as_str()))
    }

    /// Total byte size of all stored rolling recovery archives.
    pub fn total_archive_bytes(&self) -> u64 {
        self.checkpoints
            .iter()
            .map(|r| r.meta.size_bytes as u64)
            .sum()
    }

    /// Serializes the rolling recovery store to JSON for persistence.
    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string(self).map_err(|e| format!("Failed to serialize recovery store: {e}"))
    }

    /// Deserializes a rolling recovery store from JSON.
    pub fn from_json(raw: &str) -> Result<Self, String> {
        serde_json::from_str(raw).map_err(|e| format!("Failed to parse recovery store: {e}"))
    }

    /// Saves the recovery store atomically on native disk (`~/.eigengraph/recovery_store.json`).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn save_to_disk_at(&self, path: &std::path::Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let json = self.to_json()?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, json).map_err(|e| format!("Write recovery tmp failed: {e}"))?;
        std::fs::rename(&tmp, path).map_err(|e| format!("Atomic recovery rename failed: {e}"))?;
        Ok(())
    }

    /// Loads the recovery store from native disk, ignoring missing files gracefully.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load_from_disk_at(path: &std::path::Path) -> Option<Self> {
        let raw = std::fs::read_to_string(path).ok()?;
        let mut store = Self::from_json(&raw).ok()?;
        let _ = store.auto_prune_corrupted_slots();
        store.detect_unclean_session_on_startup();
        Some(store)
    }

    /// Default native recovery store path inside `~/.eigengraph/`.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn native_default_path() -> std::path::PathBuf {
        if let Ok(home) = std::env::var("HOME") {
            return std::path::PathBuf::from(home)
                .join(".eigengraph")
                .join("recovery_store.json");
        }
        std::env::temp_dir().join("eigengraph_recovery_store.json")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rolling_recovery_caps_at_ten_deduplicates_and_verifies_sha256() {
        let mut store = VaultRecoveryStore::new();
        for i in 1..=14 {
            let json = format!(r#"{{"rev":{i},"project":"Tower"}}"#);
            store.push_checkpoint("Tower", &format!("Autosave #{i}"), i * 5, &json, false);
        }
        assert_eq!(store.checkpoints.len(), MAX_RECOVERY_CHECKPOINTS);
        assert_eq!(store.checkpoints.first().unwrap().meta.slot_id, 5);
        assert_eq!(store.checkpoints.last().unwrap().meta.slot_id, 14);
        assert_eq!(store.verify_all_checkpoints(), (10, 10));

        // Duplicate payload does not add a redundant slot
        let last_json = r#"{"rev":14,"project":"Tower"}"#;
        let meta_dup = store.push_checkpoint("Tower", "Dup", 70, last_json, false);
        assert_eq!(meta_dup.slot_id, 14);
        assert_eq!(store.checkpoints.len(), MAX_RECOVERY_CHECKPOINTS);

        // Tampering breaks SHA-256 verification
        store.checkpoints[0].archive_json = r#"{"rev":999,"tampered":true}"#.to_string();
        assert!(!store.verify_checkpoint(5));
        assert!(store.get_verified_archive(Some(5)).is_none());
        assert_eq!(store.verify_all_checkpoints(), (9, 10));

        // Startup unclean-session detection & clean shutdown marking
        let unclean = store.detect_unclean_session_on_startup();
        assert_eq!(unclean.map(|m| m.slot_id), Some(14));
        store.mark_clean_shutdown();
        assert!(store.pending_crash_recovery.is_none());
        assert!(store.detect_unclean_session_on_startup().is_none());
    }

    #[test]
    fn native_atomic_roundtrip_and_quota_badge_work() {
        let mut store = VaultRecoveryStore::new();
        store.push_checkpoint("Bridge", "Manual Save", 42, r#"{"bridge":true}"#, false);
        let tmp = std::env::temp_dir().join("eigengraph_test_v103_recovery.json");
        store.save_to_disk_at(&tmp).unwrap();
        let loaded = VaultRecoveryStore::load_from_disk_at(&tmp).unwrap();
        let _ = std::fs::remove_file(&tmp);
        assert_eq!(loaded.checkpoints.len(), 1);
        assert!(loaded.pending_crash_recovery.is_some());

        let mut q = StorageQuotaTelemetry::default();
        q.opfs_supported = true;
        q.idb_supported = true;
        q.fs_access_supported = true;
        q.used_bytes = 90 * 1024 * 1024;
        q.quota_bytes = 100 * 1024 * 1024;
        q.checkpoint_count = 4;
        q.direct_file_name = Some("tower.eigen.json".to_string());
        assert!(q.is_near_quota());
        let badge = q.format_badge();
        assert!(badge.contains("OPFS:OK") && badge.contains("tower.eigen.json"));
    }
}
