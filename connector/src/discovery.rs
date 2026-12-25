//! Real Device Discovery Helpers, `250 ms` Hotplug Debouncer & Power/Sleep Recovery
//! Coordinator (`docs/07 §4.2`).

use std::collections::BTreeMap;
use std::process::Command;

use crate::lifecycle::{OrganFsm, OrganState};
use crate::registry::SenseIdentity;

pub const HOTPLUG_DEBOUNCE_MS: u64 = 250;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoveredDevice {
    pub device_id: String,
    pub kind: String,
    pub label: String,
    pub link_type: String,
}

/// Real probe for attached Android devices via `adb devices` (returns empty if `adb` absent).
pub fn probe_adb_devices() -> Vec<DiscoveredDevice> {
    let Ok(output) = Command::new("adb").arg("devices").output() else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let mut found = Vec::new();
    for line in text.lines().skip(1) {
        let mut parts = line.split_whitespace();
        let (Some(serial), Some(state)) = (parts.next(), parts.next()) else {
            continue;
        };
        if state == "device" {
            found.push(DiscoveredDevice {
                device_id: format!("adb_{}", serial),
                kind: "android_phone".to_string(),
                label: serial.to_string(),
                link_type: "adb".to_string(),
            });
        }
    }
    found
}

/// `250 ms` hotplug debouncer coalescing rapid USB attach/detach bursts.
#[derive(Clone, Debug, Default)]
pub struct HotplugDebouncer {
    pending: BTreeMap<String, (bool, u64)>,
}

impl HotplugDebouncer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn notify(&mut self, device_id: impl Into<String>, plugged_in: bool, now_ms: u64) {
        self.pending.insert(device_id.into(), (plugged_in, now_ms));
    }

    /// Emits devices whose latest edge remained stable for `>= HOTPLUG_DEBOUNCE_MS`.
    pub fn flush_settled(&mut self, now_ms: u64) -> Vec<(String, bool)> {
        let mut settled = Vec::new();
        let mut keep = BTreeMap::new();
        for (id, (plugged, ts)) in std::mem::take(&mut self.pending) {
            if now_ms.saturating_sub(ts) >= HOTPLUG_DEBOUNCE_MS {
                settled.push((id, plugged));
            } else {
                keep.insert(id, (plugged, ts));
            }
        }
        self.pending = keep;
        settled
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerRecoveryEvent {
    Suspend,
    Resume,
    DxgiAccessLost,
    WasapiEndpointInvalidated,
}

/// Applies sleep/wake & device-lost transitions cleanly via the strict 11-state FSM
/// (`STREAMING -> SUSPENDED -> READY` on resume with fresh `session_id`, or
/// `STREAMING -> RECOVERING -> READY` on DXGI/WASAPI loss).
pub fn handle_power_event(
    event: PowerRecoveryEvent,
    fsm: &mut OrganFsm,
    identity: &mut SenseIdentity,
    now_ms: u64,
) -> Result<OrganState, String> {
    match event {
        PowerRecoveryEvent::Suspend => fsm.transition(OrganState::Suspended, "os_suspend", now_ms, false),
        PowerRecoveryEvent::Resume => {
            let next = fsm.transition(OrganState::Ready, "os_resume_reinit", now_ms, false)?;
            identity.rotate_session();
            Ok(next)
        }
        PowerRecoveryEvent::DxgiAccessLost => {
            fsm.transition(OrganState::Recovering, "DXGI_ERROR_ACCESS_LOST", now_ms, false)
        }
        PowerRecoveryEvent::WasapiEndpointInvalidated => {
            fsm.transition(OrganState::Recovering, "WASAPI_DEVICE_INVALIDATED", now_ms, false)
        }
    }
}
