//! Strict 11-State Organ/Adapter FSM, Exponential Backoff (`1->2->4->8 s`), and
//! Decoupled `1.2 s` Heartbeat Cadence (`docs/07 §4.8`).

pub const HEARTBEAT_INTERVAL_MS: u64 = 1_200;
pub const MAX_RECONNECT_ATTEMPTS: u32 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum OrganState {
    Uninitialized,
    Discovered,
    Initializing,
    Calibrating,
    Ready,
    Streaming,
    Degraded,
    Recovering,
    Suspended,
    Offline,
    Failed,
}

impl OrganState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Uninitialized => "UNINITIALIZED",
            Self::Discovered => "DISCOVERED",
            Self::Initializing => "INITIALIZING",
            Self::Calibrating => "CALIBRATING",
            Self::Ready => "READY",
            Self::Streaming => "STREAMING",
            Self::Degraded => "DEGRADED",
            Self::Recovering => "RECOVERING",
            Self::Suspended => "SUSPENDED",
            Self::Offline => "OFFLINE",
            Self::Failed => "FAILED",
        }
    }

    /// Exact allowed transition matrix from `docs/07 §4.8`.
    pub fn can_transition_to(self, next: OrganState) -> bool {
        use OrganState::*;
        match self {
            Uninitialized => matches!(next, Discovered | Failed),
            Discovered => matches!(next, Initializing | Offline),
            Initializing => matches!(next, Calibrating | Ready | Failed | Offline),
            Calibrating => matches!(next, Ready | Degraded | Failed),
            Ready => matches!(next, Streaming | Suspended | Degraded | Offline),
            Streaming => matches!(next, Ready | Degraded | Suspended | Recovering | Offline),
            Degraded => matches!(next, Streaming | Recovering | Suspended | Offline),
            Recovering => matches!(next, Ready | Calibrating | Failed | Offline),
            Suspended => matches!(next, Ready | Streaming | Offline),
            Offline => matches!(next, Discovered | Initializing),
            Failed => matches!(next, Initializing | Offline),
        }
    }
}

#[derive(Clone, Debug)]
pub struct OrganFsm {
    state: OrganState,
    reconnect_attempts: u32,
    /// Latched on entering `FAILED` so `FAILED -> OFFLINE -> DISCOVERED -> INITIALIZING`
    /// cannot bypass explicit `manual_reset = true`!
    requires_manual_reset: bool,
    pub last_transition_unix_ms: u64,
    pub last_reason: String,
}

impl OrganFsm {
    pub fn new(now_ms: u64) -> Self {
        Self {
            state: OrganState::Uninitialized,
            reconnect_attempts: 0,
            requires_manual_reset: false,
            last_transition_unix_ms: now_ms,
            last_reason: "boot".to_string(),
        }
    }

    pub fn state(&self) -> OrganState {
        self.state
    }

    pub fn reconnect_attempts(&self) -> u32 {
        self.reconnect_attempts
    }

    pub fn transition(
        &mut self,
        next: OrganState,
        reason: impl Into<String>,
        now_ms: u64,
        manual_reset: bool,
    ) -> Result<OrganState, String> {
        if self.requires_manual_reset && next == OrganState::Initializing && !manual_reset {
            return Err(
                "recovery from FAILED requires explicit manual_reset=true (even via OFFLINE)"
                    .to_string(),
            );
        }
        if !self.state.can_transition_to(next) {
            return Err(format!(
                "illegal FSM transition {} -> {}",
                self.state.as_str(),
                next.as_str()
            ));
        }
        self.state = next;
        self.last_transition_unix_ms = now_ms;
        self.last_reason = reason.into();
        if next == OrganState::Failed {
            self.requires_manual_reset = true;
        } else if next == OrganState::Initializing && manual_reset {
            self.requires_manual_reset = false;
        }
        if matches!(next, OrganState::Ready | OrganState::Streaming) {
            self.reconnect_attempts = 0;
        }
        Ok(next)
    }

    /// Returns `Some(backoff_ms)` for attempts `1..=5` (`1000, 2000, 4000, 8000, 8000`),
    /// or `None` once exhausted (caller transitions to `FAILED`).
    pub fn next_backoff_ms(&mut self) -> Option<u64> {
        if self.reconnect_attempts >= MAX_RECONNECT_ATTEMPTS {
            return None;
        }
        let shift = self.reconnect_attempts.min(3);
        self.reconnect_attempts += 1;
        Some(1_000u64 << shift)
    }
}
