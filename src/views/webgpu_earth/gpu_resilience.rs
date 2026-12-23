//! gpu_resilience.rs — `v1.0.3` Update `7/10`: WebGPU Hardware Readiness Diagnostics,
//! Automatic `DeviceLost` Recovery Signaling & Adaptive GPU Quality Tiers (`docs/PRD.md` Section 7.5).

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;

use eframe::wgpu;
use serde::{Deserialize, Serialize};

static DEVICE_LOST_FLAG: AtomicBool = AtomicBool::new(false);
static DEVICE_LOST_COUNT: AtomicU32 = AtomicU32::new(0);
static UNCAPTURED_ERR_COUNT: AtomicU32 = AtomicU32::new(0);
static LAST_DEVICE_LOST_REASON: Mutex<Option<String>> = Mutex::new(None);
static LAST_UNCAPTURED_ERR: Mutex<Option<String>> = Mutex::new(None);

/// Signals from `wgpu::Device::set_device_lost_callback` without blocking render threads.
pub(crate) fn signal_device_lost(reason: String) {
    DEVICE_LOST_COUNT.fetch_add(1, Ordering::Relaxed);
    if let Ok(mut slot) = LAST_DEVICE_LOST_REASON.lock() {
        *slot = Some(reason);
    }
    DEVICE_LOST_FLAG.store(true, Ordering::Release);
}

/// Signals from `wgpu::Device::on_uncaptured_error` safely across platforms.
pub(crate) fn signal_uncaptured_error(err: String) {
    UNCAPTURED_ERR_COUNT.fetch_add(1, Ordering::Relaxed);
    if let Ok(mut slot) = LAST_UNCAPTURED_ERR.lock() {
        *slot = Some(err);
    }
}

/// Adaptive rendering quality tier for Pure WebGPU (`wgpu` + WGSL) viewports.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum GpuQualityTier {
    /// Automatically chooses tier from `wgpu::AdapterInfo` and live frame-time telemetry.
    #[default]
    Auto,
    /// Discrete desktop GPUs: `2048px` PCF shadows, architectural outlines, 60 FPS target.
    Ultra,
    /// Integrated / laptop GPUs: `1024px` shadows, outlines on, balanced power/perf.
    Balanced,
    /// Low-VRAM / software / mobile GPUs: shadows off, simplified outlines, 30+ FPS stability.
    MobileLowVram,
}

impl GpuQualityTier {
    pub const ALL: [Self; 4] = [Self::Auto, Self::Ultra, Self::Balanced, Self::MobileLowVram];

    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto (Adaptive)",
            Self::Ultra => "Ultra (2048px PCF)",
            Self::Balanced => "Balanced (1024px)",
            Self::MobileLowVram => "Mobile / Low-VRAM",
        }
    }

    pub fn short_badge(self) -> &'static str {
        match self {
            Self::Auto => "AUTO",
            Self::Ultra => "ULTRA",
            Self::Balanced => "BAL",
            Self::MobileLowVram => "MOB",
        }
    }

    pub fn as_key(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Ultra => "ultra",
            Self::Balanced => "balanced",
            Self::MobileLowVram => "mobile",
        }
    }

    pub fn from_key(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "auto" | "adaptive" => Some(Self::Auto),
            "ultra" | "high" | "desktop" => Some(Self::Ultra),
            "balanced" | "bal" | "medium" | "med" => Some(Self::Balanced),
            "mobile" | "mob" | "low" | "low-vram" | "saver" => Some(Self::MobileLowVram),
            _ => None,
        }
    }

    pub fn shadow_map_size(self) -> u32 {
        match self {
            Self::Auto | Self::Ultra => 2048,
            Self::Balanced => 1024,
            Self::MobileLowVram => 0,
        }
    }

    pub fn shadows_enabled(self) -> bool {
        self.shadow_map_size() > 0
    }

    pub fn edge_outlines_enabled(self) -> bool {
        self != Self::MobileLowVram
    }

    pub fn target_fps(self) -> u32 {
        match self {
            Self::MobileLowVram => 30,
            _ => 60,
        }
    }

    /// Selects the concrete starting tier from hardware `AdapterInfo` fields.
    pub fn recommend_for_adapter(device_type: wgpu::DeviceType, adapter_name: &str) -> Self {
        let lower = adapter_name.to_ascii_lowercase();
        if lower.contains("swiftshader")
            || lower.contains("llvmpipe")
            || lower.contains("lavapipe")
            || lower.contains("mali")
            || lower.contains("adreno")
            || lower.contains("powervr")
        {
            return Self::MobileLowVram;
        }
        match device_type {
            wgpu::DeviceType::DiscreteGpu => Self::Ultra,
            wgpu::DeviceType::IntegratedGpu | wgpu::DeviceType::VirtualGpu => Self::Balanced,
            wgpu::DeviceType::Cpu | wgpu::DeviceType::Other => Self::MobileLowVram,
        }
    }

    /// Steps one tier down for sustained frame-time drops under `Auto` mode.
    pub fn step_down(self) -> Self {
        match self {
            Self::Auto | Self::Ultra => Self::Balanced,
            Self::Balanced | Self::MobileLowVram => Self::MobileLowVram,
        }
    }
}

/// Current runtime health of the WebGPU device.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum GpuDeviceHealth {
    #[default]
    Healthy,
    Degraded(String),
    Lost {
        reason: String,
        count: u32,
    },
    Recovering {
        attempt: u32,
    },
}

/// Complete WebGPU diagnostics, adaptive quality controller & `DeviceLost` recovery tracker.
#[derive(Clone, Debug)]
pub struct GpuResilienceState {
    pub requested_tier: GpuQualityTier,
    pub active_tier: GpuQualityTier,
    pub health: GpuDeviceHealth,
    pub adapter_name: String,
    pub adapter_backend: String,
    pub adapter_driver: String,
    pub adapter_device_type: String,
    pub device_lost_count: u32,
    pub recovery_count: u32,
    pub uncaptured_error_count: u32,
    pub last_error: Option<String>,
    pub ema_frame_ms: f32,
    slow_frame_streak: u32,
}

impl Default for GpuResilienceState {
    fn default() -> Self {
        Self {
            requested_tier: GpuQualityTier::Auto,
            active_tier: GpuQualityTier::Balanced,
            health: GpuDeviceHealth::Healthy,
            adapter_name: "Uninitialized".to_string(),
            adapter_backend: "WebGPU".to_string(),
            adapter_driver: String::new(),
            adapter_device_type: "Unknown".to_string(),
            device_lost_count: 0,
            recovery_count: 0,
            uncaptured_error_count: 0,
            last_error: None,
            ema_frame_ms: 16.6,
            slow_frame_streak: 0,
        }
    }
}

impl GpuResilienceState {
    /// Captures hardware metadata from `wgpu::AdapterInfo` and initializes adaptive quality tier.
    pub fn record_adapter(&mut self, info: &wgpu::AdapterInfo) {
        self.adapter_name = info.name.clone();
        self.adapter_backend = format!("{:?}", info.backend);
        self.adapter_driver = info.driver.clone();
        self.adapter_device_type = format!("{:?}", info.device_type);
        if self.requested_tier == GpuQualityTier::Auto {
            self.active_tier =
                GpuQualityTier::recommend_for_adapter(info.device_type, &info.name);
        } else {
            self.active_tier = self.requested_tier;
        }
        self.health = GpuDeviceHealth::Healthy;
    }

    /// Sets user-requested GPU quality tier (`Auto` re-evaluates against adapter metadata).
    pub fn set_quality_tier(&mut self, tier: GpuQualityTier) {
        self.requested_tier = tier;
        self.slow_frame_streak = 0;
        self.active_tier = match tier {
            GpuQualityTier::Auto => {
                let dt = match self.adapter_device_type.as_str() {
                    "DiscreteGpu" => wgpu::DeviceType::DiscreteGpu,
                    "IntegratedGpu" => wgpu::DeviceType::IntegratedGpu,
                    "VirtualGpu" => wgpu::DeviceType::VirtualGpu,
                    "Cpu" => wgpu::DeviceType::Cpu,
                    _ => wgpu::DeviceType::Other,
                };
                GpuQualityTier::recommend_for_adapter(dt, &self.adapter_name)
            }
            explicit => explicit,
        };
    }

    /// Updates rolling EMA frame time and smoothly downgrades `Auto` tier under sustained load.
    /// Returns `Some(new_tier)` if an automatic step-down occurred.
    pub fn observe_frame_time_ms(&mut self, frame_ms: f32) -> Option<GpuQualityTier> {
        let clamped = frame_ms.clamp(1.0, 500.0);
        self.ema_frame_ms = self.ema_frame_ms * 0.90 + clamped * 0.10;
        if self.requested_tier != GpuQualityTier::Auto {
            self.slow_frame_streak = 0;
            return None;
        }
        let threshold_ms = match self.active_tier {
            GpuQualityTier::Ultra => 40.0,
            GpuQualityTier::Balanced => 68.0,
            _ => return None,
        };
        if self.ema_frame_ms > threshold_ms {
            self.slow_frame_streak = self.slow_frame_streak.saturating_add(1);
            if self.slow_frame_streak >= 60 {
                self.slow_frame_streak = 0;
                let next = self.active_tier.step_down();
                if next != self.active_tier {
                    self.active_tier = next;
                    return Some(next);
                }
            }
        } else {
            self.slow_frame_streak = self.slow_frame_streak.saturating_sub(1);
        }
        None
    }

    /// Polls lock-free atomic flags written by `wgpu` `DeviceLost` & uncaptured-error callbacks.
    /// Returns `Some(reason)` once when a fresh `DeviceLost` event is detected.
    pub fn poll_device_events(&mut self) -> Option<String> {
        let err_cnt = UNCAPTURED_ERR_COUNT.load(Ordering::Relaxed);
        if err_cnt > self.uncaptured_error_count {
            self.uncaptured_error_count = err_cnt;
            if let Ok(slot) = LAST_UNCAPTURED_ERR.lock() {
                if let Some(ref msg) = *slot {
                    self.last_error = Some(msg.clone());
                    if matches!(self.health, GpuDeviceHealth::Healthy) {
                        self.health = GpuDeviceHealth::Degraded(msg.clone());
                    }
                }
            }
        }
        if DEVICE_LOST_FLAG.swap(false, Ordering::AcqRel) {
            let count = DEVICE_LOST_COUNT.load(Ordering::Relaxed);
            let reason = LAST_DEVICE_LOST_REASON
                .lock()
                .ok()
                .and_then(|s| s.clone())
                .unwrap_or_else(|| "Unknown WebGPU device loss".to_string());
            self.device_lost_count = count;
            self.last_error = Some(reason.clone());
            self.health = GpuDeviceHealth::Lost {
                reason: reason.clone(),
                count,
            };
            return Some(reason);
        }
        None
    }

    /// Marks completion of a `DeviceLost` pipeline/cache rebuild recovery pass.
    pub fn mark_recovered(&mut self) {
        self.recovery_count = self.recovery_count.saturating_add(1);
        self.health = GpuDeviceHealth::Healthy;
        self.slow_frame_streak = 0;
    }

    /// Formats a concise single-line readout badge for `/gpu-diag`.
    pub fn format_badge(&self) -> String {
        let health_lbl = match &self.health {
            GpuDeviceHealth::Healthy => "HEALTHY".to_string(),
            GpuDeviceHealth::Degraded(_) => "DEGRADED".to_string(),
            GpuDeviceHealth::Lost { count, .. } => format!("LOST#{count}"),
            GpuDeviceHealth::Recovering { attempt } => format!("RECOVER#{attempt}"),
        };
        format!(
            "GPU[{} · {}] · {} · Tier:{} ({}px shadow) · EMA {:.1} ms · lost={} rec={} err={}",
            self.adapter_backend,
            health_lbl,
            self.adapter_name,
            self.active_tier.short_badge(),
            self.active_tier.shadow_map_size(),
            self.ema_frame_ms,
            self.device_lost_count,
            self.recovery_count,
            self.uncaptured_error_count,
        )
    }

    /// Produces a copy-ready multi-line diagnostic report for troubleshooting.
    pub fn diagnostic_report(&self) -> String {
        format!(
            "EigenGraph WebGPU Diagnostic Report\n\
             Adapter: {} ({})\n\
             Backend: {}\n\
             Driver: {}\n\
             Requested Tier: {}\n\
             Active Tier: {} (shadow={}px, outlines={}, target={}fps)\n\
             Health: {:?}\n\
             EMA Frame Time: {:.2} ms\n\
             DeviceLost Count: {} | Recovery Count: {} | Uncaptured Errors: {}\n\
             Last Error: {}",
            self.adapter_name,
            self.adapter_device_type,
            self.adapter_backend,
            if self.adapter_driver.is_empty() { "N/A" } else { &self.adapter_driver },
            self.requested_tier.label(),
            self.active_tier.label(),
            self.active_tier.shadow_map_size(),
            self.active_tier.edge_outlines_enabled(),
            self.active_tier.target_fps(),
            self.health,
            self.ema_frame_ms,
            self.device_lost_count,
            self.recovery_count,
            self.uncaptured_error_count,
            self.last_error.as_deref().unwrap_or("None"),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quality_tiers_recommend_correctly_and_step_down_on_slow_frames() {
        assert_eq!(
            GpuQualityTier::recommend_for_adapter(wgpu::DeviceType::DiscreteGpu, "Apple M3 Max"),
            GpuQualityTier::Ultra
        );
        assert_eq!(
            GpuQualityTier::recommend_for_adapter(wgpu::DeviceType::IntegratedGpu, "Intel Iris Xe"),
            GpuQualityTier::Balanced
        );
        assert_eq!(
            GpuQualityTier::recommend_for_adapter(wgpu::DeviceType::Other, "SwiftShader"),
            GpuQualityTier::MobileLowVram
        );
        assert_eq!(GpuQualityTier::Ultra.shadow_map_size(), 2048);
        assert_eq!(GpuQualityTier::Balanced.shadow_map_size(), 1024);
        assert_eq!(GpuQualityTier::MobileLowVram.shadow_map_size(), 0);
        assert!(!GpuQualityTier::MobileLowVram.shadows_enabled());
        assert_eq!(GpuQualityTier::from_key("mob"), Some(GpuQualityTier::MobileLowVram));

        let mut st = GpuResilienceState::default();
        st.requested_tier = GpuQualityTier::Auto;
        st.active_tier = GpuQualityTier::Ultra;
        let mut stepped = None;
        for _ in 0..120 {
            if let Some(t) = st.observe_frame_time_ms(60.0) {
                stepped = Some(t);
                break;
            }
        }
        assert_eq!(stepped, Some(GpuQualityTier::Balanced));
        assert!(st.format_badge().contains("BAL"));
        assert!(st.diagnostic_report().contains("EigenGraph WebGPU Diagnostic Report"));
    }

    #[test]
    fn device_lost_signal_triggers_recovery_and_resets_cleanly() {
        let mut st = GpuResilienceState::default();
        // Drain any prior test flag
        let _ = st.poll_device_events();
        signal_device_lost("Simulated GPU reset".to_string());
        let lost = st.poll_device_events();
        assert_eq!(lost.as_deref(), Some("Simulated GPU reset"));
        assert!(matches!(st.health, GpuDeviceHealth::Lost { .. }));

        st.mark_recovered();
        assert_eq!(st.health, GpuDeviceHealth::Healthy);
        assert_eq!(st.recovery_count, 1);
    }
}
