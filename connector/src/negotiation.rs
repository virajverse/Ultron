//! Capability Negotiation, `CapacityState` Reservation, 4-Tier Thermal Governor & Smart Standby
//! (`docs/07 §4.5`).

use crate::registry::ThermalLimitsC;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResourcePool {
    pub current: f64,
    pub maximum: f64,
    pub reserved: f64,
}

impl ResourcePool {
    pub fn new(maximum: f64) -> Self {
        Self {
            current: 0.0,
            maximum: maximum.max(0.0),
            reserved: 0.0,
        }
    }

    pub fn available(&self) -> f64 {
        (self.maximum - self.reserved - self.current).max(0.0)
    }

    pub fn try_reserve(&mut self, amount: f64) -> bool {
        if amount < 0.0 || !amount.is_finite() {
            return false;
        }
        if amount <= self.available() {
            self.reserved += amount;
            true
        } else {
            false
        }
    }

    pub fn release(&mut self, amount: f64) {
        if !amount.is_finite() || amount < 0.0 {
            return;
        }
        self.reserved = (self.reserved - amount).max(0.0);
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CapacityState {
    pub cpu_pct: ResourcePool,
    pub ram_mb: ResourcePool,
    pub vram_mb: ResourcePool,
    pub bandwidth_mbps: ResourcePool,
    pub sensor_channels: ResourcePool,
}

impl CapacityState {
    pub fn new(ram_mb: f64, vram_mb: f64, bandwidth_mbps: f64, max_channels: f64) -> Self {
        Self {
            cpu_pct: ResourcePool::new(100.0),
            ram_mb: ResourcePool::new(ram_mb),
            vram_mb: ResourcePool::new(vram_mb),
            bandwidth_mbps: ResourcePool::new(bandwidth_mbps),
            sensor_channels: ResourcePool::new(max_channels),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NegotiationResult {
    pub supported: bool,
    pub selected_mode: Option<String>,
    pub fallback_options: Vec<String>,
    pub reason: String,
}

/// Explicit gap-analysis negotiation: never silently fakes metric depth on RGB-only hardware!
pub fn negotiate_modality(
    requested: &str,
    available_modalities: &[&str],
    has_depth_sensor: bool,
) -> NegotiationResult {
    if available_modalities.contains(&requested) {
        return NegotiationResult {
            supported: true,
            selected_mode: Some(requested.to_string()),
            fallback_options: Vec::new(),
            reason: "exact_match".to_string(),
        };
    }
    if requested == "depth_map" && !has_depth_sensor {
        let mut fallbacks = Vec::new();
        if available_modalities.contains(&"camera_rgb") {
            fallbacks.push("monocular_proxy_uncalibrated".to_string());
        }
        fallbacks.push("unsupported".to_string());
        return NegotiationResult {
            supported: false,
            selected_mode: None,
            fallback_options: fallbacks,
            reason: "no_metric_depth_sensor".to_string(),
        };
    }
    NegotiationResult {
        supported: false,
        selected_mode: None,
        fallback_options: vec!["unsupported".to_string()],
        reason: "modality_unavailable".to_string(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ThermalTier {
    Normal,
    Warm,
    Hot,
    Critical,
}

impl ThermalTier {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Normal => "NORMAL",
            Self::Warm => "WARM",
            Self::Hot => "HOT",
            Self::Critical => "CRITICAL",
        }
    }

    pub fn evaluate(temp_c: f64, limits: &ThermalLimitsC) -> Self {
        // Fail-safe: unreadable/corrupt temperature MUST NOT masquerade as Normal!
        if !temp_c.is_finite() {
            return Self::Critical;
        }
        if temp_c >= limits.critical || temp_c >= limits.emergency {
            Self::Critical
        } else if temp_c >= limits.hot {
            Self::Hot
        } else if temp_c >= limits.warm {
            Self::Warm
        } else {
            Self::Normal
        }
    }

    pub fn fps_cap(self, max_fps: u32) -> u32 {
        if max_fps == 0 {
            return 0;
        }
        match self {
            Self::Normal => max_fps,
            Self::Warm => (max_fps / 2).max(1),
            Self::Hot => (max_fps / 6).max(1),
            Self::Critical => 0,
        }
    }

    pub fn channel_health(self) -> &'static str {
        match self {
            Self::Normal | Self::Warm => "Ok",
            Self::Hot => "Degraded",
            Self::Critical => "Unavailable",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StandbyMode {
    Streaming,
    Standby,
    DeepRest,
}

pub fn effective_fps(
    profile_max_fps: u32,
    runtime_fps_hint: u32,
    thermal_tier: ThermalTier,
    battery_cap_fps: u32,
    network_cap_fps: u32,
) -> u32 {
    profile_max_fps
        .min(runtime_fps_hint)
        .min(thermal_tier.fps_cap(profile_max_fps))
        .min(battery_cap_fps)
        .min(network_cap_fps)
}

/// Ordered execution provider fallback chain for RTX 5060 Blackwell (CC 12.0 requires CUDA 12.8+).
pub fn select_execution_provider(
    has_tensorrt: bool,
    has_cuda_12_8: bool,
    has_directml: bool,
) -> &'static str {
    if has_tensorrt {
        "TensorRT"
    } else if has_cuda_12_8 {
        "CUDA_12.8+"
    } else if has_directml {
        "DirectML"
    } else {
        "CPU"
    }
}
