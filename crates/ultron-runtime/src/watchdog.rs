//! Per-body watchdog, circuit breaker, selective channel listening, and coalescing
//! priority inbox (latest-wins per `(body_id, channel)` — zero blind FIFO queue bloat!).
//!
//! Zero external crates (`std` only), `#![forbid(unsafe_code)]`.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::time::{SystemTime, UNIX_EPOCH};

use ultron_contracts::{
    ActionOutcomeReport, ChannelHealth, FaultSeverity, FeaturePredicate, HealthFault,
    MonotonicTick, ObservationEnvelope, SignalPayload,
};

use crate::json::{json_escape, json_num};

pub const DEFAULT_HEARTBEAT_INTERVAL_MS: u64 = 1200;
pub const DEFAULT_MISSED_HEARTBEATS_BEFORE_OPEN: u64 = 3;
pub const DEFAULT_HEARTBEAT_TIMEOUT_MS: u64 =
    DEFAULT_HEARTBEAT_INTERVAL_MS * DEFAULT_MISSED_HEARTBEATS_BEFORE_OPEN; // 3600 ms
pub const DEFAULT_COOLDOWN_MS: u64 = 5000;
pub const DEFAULT_MAX_FAILURES_BEFORE_MANUAL: u32 = 5;
pub const MAX_PRIORITY_ITEMS: usize = 512;
pub const MAX_COALESCED_SLOTS: usize = 2048;

/// Monotonic-safe wall timestamp in milliseconds since UNIX epoch (outer ring only!).
pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Circuit-breaker lifecycle per connected Body (`old_docs` hardened into deterministic FSM).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CircuitState {
    Closed,
    Open,
    HalfOpen,
    ManualRecoveryRequired,
}

impl CircuitState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Closed => "Closed",
            Self::Open => "Open",
            Self::HalfOpen => "HalfOpen",
            Self::ManualRecoveryRequired => "ManualRecoveryRequired",
        }
    }
}

/// Priority classification for incoming boundary messages.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum MsgPriority {
    Normal = 0,
    High = 1,
    Critical = 2,
}

/// Per-body health watchdog, backoff scheduler, circuit breaker, and selective listen gate.
#[derive(Clone, Debug)]
pub struct BodyWatchdog {
    pub body_id: String,
    pub last_seen_ms: u64,
    pub heartbeat_timeout_ms: u64,
    pub cooldown_ms: u64,
    pub consecutive_failures: u32,
    pub recovery_attempts: u32,
    pub backoff_ms: u64,
    pub opened_at_ms: Option<u64>,
    pub circuit: CircuitState,
    pub listen_enabled: bool,
    pub muted_channels: BTreeSet<String>,
    pub fps_cap_hz: Option<u32>,
    pub frames_received: u64,
    pub frames_coalesced: u64,
    pub dropped_stale_clock: u64,
    pub steady_state_heartbeats: u64,
    pub last_capture_clock: u64,
}

impl BodyWatchdog {
    pub fn new(body_id: String, timestamp_ms: u64) -> Self {
        Self {
            body_id,
            last_seen_ms: timestamp_ms,
            heartbeat_timeout_ms: DEFAULT_HEARTBEAT_TIMEOUT_MS,
            cooldown_ms: DEFAULT_COOLDOWN_MS,
            consecutive_failures: 0,
            recovery_attempts: 0,
            backoff_ms: 1000,
            opened_at_ms: None,
            circuit: CircuitState::Closed,
            listen_enabled: true,
            muted_channels: BTreeSet::new(),
            fps_cap_hz: None,
            frames_received: 0,
            frames_coalesced: 0,
            dropped_stale_clock: 0,
            steady_state_heartbeats: 0,
            last_capture_clock: 0,
        }
    }

    /// Returns true if this observation channel should be dropped under selective listening.
    /// Safety anomalies, `Unavailable`/`Occluded`, and `AbsentSignal` ALWAYS bypass mute!
    pub fn is_channel_muted(&self, channel: &str, is_safety_bypass: bool) -> bool {
        if is_safety_bypass {
            return false;
        }
        !self.listen_enabled || self.muted_channels.contains(channel)
    }

    /// Records a healthy heartbeat / capability / observation arrival from this body.
    pub fn record_seen(&mut self, timestamp_ms: u64, is_steady_heartbeat: bool) -> Option<CircuitState> {
        let prev = self.circuit;
        if timestamp_ms >= self.last_seen_ms {
            self.last_seen_ms = timestamp_ms;
        }
        if is_steady_heartbeat {
            self.steady_state_heartbeats = self.steady_state_heartbeats.saturating_add(1);
        }
        match self.circuit {
            CircuitState::HalfOpen => {
                self.circuit = CircuitState::Closed;
                self.consecutive_failures = 0;
                self.recovery_attempts = 0;
                self.backoff_ms = 1000;
                self.opened_at_ms = None;
                Some(self.circuit)
            }
            CircuitState::Open => {
                // Only transition back to Closed once cooldown elapsed (via HalfOpen probe).
                if let Some(opened) = self.opened_at_ms {
                    if timestamp_ms.saturating_sub(opened) >= self.cooldown_ms {
                        self.circuit = CircuitState::HalfOpen;
                        return Some(self.circuit);
                    }
                }
                None
            }
            CircuitState::ManualRecoveryRequired => None,
            CircuitState::Closed => {
                if self.consecutive_failures > 0 {
                    self.consecutive_failures = 0;
                    self.backoff_ms = 1000;
                }
                if prev != self.circuit {
                    Some(self.circuit)
                } else {
                    None
                }
            }
        }
    }

    /// Records an explicit body fault or timeout, stepping backoff `1s -> 2s -> 4s -> 8s`.
    pub fn record_failure(&mut self, timestamp_ms: u64) -> CircuitState {
        self.consecutive_failures = self.consecutive_failures.saturating_add(1);
        self.recovery_attempts = self.recovery_attempts.saturating_add(1);
        self.backoff_ms = (self.backoff_ms.saturating_mul(2)).min(8000);
        if self.recovery_attempts >= DEFAULT_MAX_FAILURES_BEFORE_MANUAL {
            self.circuit = CircuitState::ManualRecoveryRequired;
            self.opened_at_ms = Some(timestamp_ms);
        } else {
            self.circuit = CircuitState::Open;
            self.opened_at_ms = Some(timestamp_ms);
        }
        self.circuit
    }

    /// Explicit operator/runtime reset out of `ManualRecoveryRequired` or `Open`.
    pub fn reset_circuit(&mut self, timestamp_ms: u64) {
        self.circuit = CircuitState::Closed;
        self.consecutive_failures = 0;
        self.recovery_attempts = 0;
        self.backoff_ms = 1000;
        self.opened_at_ms = None;
        self.last_seen_ms = timestamp_ms;
    }

    /// Periodic watchdog sweep (`1.2s * 3 = 3.6s` timeout -> `Open`, cooldown `5s` -> `HalfOpen`).
    pub fn sweep(&mut self, timestamp_ms: u64) -> Option<HealthFault> {
        match self.circuit {
            CircuitState::Closed => {
                if timestamp_ms.saturating_sub(self.last_seen_ms) >= self.heartbeat_timeout_ms {
                    let state = self.record_failure(timestamp_ms);
                    return Some(HealthFault {
                        subsystem: format!("watchdog:{}", self.body_id),
                        severity: if state == CircuitState::ManualRecoveryRequired {
                            FaultSeverity::Critical
                        } else {
                            FaultSeverity::Degraded
                        },
                        code: "BODY_HEARTBEAT_TIMEOUT".to_string(),
                        detail: format!(
                            "body '{}' silent for {} ms -> circuit={} backoff={}ms",
                            self.body_id,
                            timestamp_ms.saturating_sub(self.last_seen_ms),
                            state.as_str(),
                            self.backoff_ms
                        ),
                        tick: MonotonicTick::ZERO,
                    });
                }
            }
            CircuitState::Open => {
                if let Some(opened) = self.opened_at_ms {
                    if timestamp_ms.saturating_sub(opened) >= self.cooldown_ms {
                        self.circuit = CircuitState::HalfOpen;
                        return Some(HealthFault {
                            subsystem: format!("watchdog:{}", self.body_id),
                            severity: FaultSeverity::Warning,
                            code: "BODY_CIRCUIT_HALF_OPEN".to_string(),
                            detail: format!(
                                "body '{}' cooldown elapsed; probing HalfOpen recovery",
                                self.body_id
                            ),
                            tick: MonotonicTick::ZERO,
                        });
                    }
                }
            }
            CircuitState::HalfOpen | CircuitState::ManualRecoveryRequired => {}
        }
        None
    }

    pub fn to_json(&self) -> String {
        let muted: Vec<String> = self.muted_channels.iter().map(|c| json_escape(c)).collect();
        let fps = self
            .fps_cap_hz
            .map(|f| f.to_string())
            .unwrap_or_else(|| "null".to_string());
        format!(
            "{{\"body_id\":{},\"circuit_state\":{},\"listen_enabled\":{},\"muted_channels\":[{}],\"fps_cap_hz\":{},\"consecutive_failures\":{},\"recovery_attempts\":{},\"backoff_ms\":{},\"last_seen_ms\":{},\"frames_received\":{},\"frames_coalesced\":{},\"dropped_stale_clock\":{},\"steady_state_heartbeats\":{},\"last_capture_clock\":{}}}",
            json_escape(&self.body_id),
            json_escape(self.circuit.as_str()),
            self.listen_enabled,
            muted.join(","),
            fps,
            self.consecutive_failures,
            self.recovery_attempts,
            self.backoff_ms,
            self.last_seen_ms,
            self.frames_received,
            self.frames_coalesced,
            self.dropped_stale_clock,
            self.steady_state_heartbeats,
            self.last_capture_clock,
        )
    }
}

/// Queued observation paired with its `high_stakes` boundary flag and critical priority bit.
#[derive(Clone, Debug)]
pub struct QueuedObs {
    pub obs: ObservationEnvelope,
    pub high_stakes: bool,
    pub is_critical: bool,
}

/// Extracts a deterministic per-object coalescing key so multiple objects seen on the same
/// `(body_id, channel)` (e.g., `cup_1` and `door_1` on `vision`) NEVER overwrite each other!
pub fn observation_entity_key(obs: &ObservationEnvelope) -> String {
    match &obs.raw_difference_payload {
        SignalPayload::StructuredFeatures {
            entity_hint: Some(e),
            ..
        }
        | SignalPayload::Geometry {
            entity_hint: Some(e),
            ..
        } => e.as_str().to_string(),
        SignalPayload::Attributes(_) => format!("attr:{}", obs.modality_channel),
        _ => String::new(),
    }
}

/// Item routed through the zero-drop priority lane (never overwritten by latest-wins coalescing).
#[derive(Clone, Debug)]
pub enum PriorityItem {
    Observation(QueuedObs),
    Outcome(ActionOutcomeReport),
}

/// Result of admitting an observation into the coalescing `BodyInbox`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnqueueStatus {
    StoredLatest,
    CoalescedOverPrevious,
    QueuedPriority,
    DroppedMuted,
    RejectedCircuitOpen,
    RejectedOverloaded,
}

impl EnqueueStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::StoredLatest => "stored_latest",
            Self::CoalescedOverPrevious => "coalesced_over_previous",
            Self::QueuedPriority => "queued_priority",
            Self::DroppedMuted => "dropped_muted",
            Self::RejectedCircuitOpen => "rejected_circuit_open",
            Self::RejectedOverloaded => "rejected_overloaded",
        }
    }
}

/// Adaptive FPS cap heuristic driven by current coalescing/inbox pressure (`30 -> 15 -> 5 Hz`).
pub fn adaptive_fps_hint(active_slots: usize, priority_depth: usize, override_cap: Option<u32>) -> u32 {
    let pressure_cap = if priority_depth >= 128 || active_slots >= 256 {
        5
    } else if priority_depth >= 32 || active_slots >= 64 {
        15
    } else {
        30
    };
    override_cap.map(|c| c.min(pressure_cap)).unwrap_or(pressure_cap)
}

/// Returns true if an observation must NEVER be silently coalesced or muted.
pub fn is_safety_critical_observation(obs: &ObservationEnvelope, priority: MsgPriority) -> bool {
    priority == MsgPriority::Critical
        || matches!(
            obs.channel_health,
            ChannelHealth::Unavailable | ChannelHealth::Occluded | ChannelHealth::Unknown
        )
        || matches!(obs.raw_difference_payload, SignalPayload::AbsentSignal { .. })
}

/// Coalescing latest-state inbox + zero-drop priority lane + per-body watchdog registry.
#[derive(Debug, Default)]
pub struct BodyInbox {
    pub watchdogs: BTreeMap<String, BodyWatchdog>,
    pub latest_obs: BTreeMap<(String, String, String), QueuedObs>,
    pub priority_queue: VecDeque<PriorityItem>,
    pub pending_faults: VecDeque<HealthFault>,
    pub goal_predicates: Vec<FeaturePredicate>,
    pub total_enqueued: u64,
    pub total_coalesced: u64,
    pub total_priority_enqueued: u64,
    pub total_muted_drops: u64,
    pub total_overload_rejects: u64,
    pub total_batches_committed: u64,
    pub total_clock_clamps: u64,
    pub shutdown: bool,
}

impl BodyInbox {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn ensure_watchdog(&mut self, body_id: &str, timestamp_ms: u64) -> &mut BodyWatchdog {
        const MAX_WATCHDOGS: usize = 1024;
        if !self.watchdogs.contains_key(body_id) && self.watchdogs.len() >= MAX_WATCHDOGS {
            if let Some(oldest) = self
                .watchdogs
                .iter()
                .min_by_key(|(_, wd)| wd.last_seen_ms)
                .map(|(k, _)| k.clone())
            {
                self.watchdogs.remove(&oldest);
            }
        }
        self.watchdogs
            .entry(body_id.to_string())
            .or_insert_with(|| BodyWatchdog::new(body_id.to_string(), timestamp_ms))
    }

    pub fn has_pending(&self) -> bool {
        !self.latest_obs.is_empty()
            || !self.priority_queue.is_empty()
            || !self.pending_faults.is_empty()
    }

    /// Returns true strictly when a `MsgPriority::Critical` observation is queued (H5).
    pub fn has_critical_pending(&self) -> bool {
        self.priority_queue.iter().any(|item| match item {
            PriorityItem::Observation(q) => q.is_critical,
            PriorityItem::Outcome(_) => false,
        })
    }

    /// Admits one observation using latest-wins coalescing per `(body_id, channel, entity_key)`
    /// for high-rate multi-object streams (camera/mic) and zero-drop FIFO strictly for critical/safety items.
    pub fn admit_observation(
        &mut self,
        obs: ObservationEnvelope,
        priority: MsgPriority,
        timestamp_ms: u64,
        client_declared_future_clock: bool,
    ) -> (EnqueueStatus, u32) {
        self.admit_observation_with_stakes(
            obs,
            priority,
            timestamp_ms,
            client_declared_future_clock,
            false,
        )
    }

    pub fn admit_observation_with_stakes(
        &mut self,
        obs: ObservationEnvelope,
        priority: MsgPriority,
        timestamp_ms: u64,
        client_declared_future_clock: bool,
        high_stakes: bool,
    ) -> (EnqueueStatus, u32) {
        let is_safety = is_safety_critical_observation(&obs, priority);
        let body_key = obs.body_identity.as_str().to_string();
        let ch_key = obs.modality_channel.clone();
        let ent_key = observation_entity_key(&obs);

        if client_declared_future_clock {
            self.total_clock_clamps = self.total_clock_clamps.saturating_add(1);
            if self.pending_faults.len() < MAX_PRIORITY_ITEMS {
                self.pending_faults.push_back(HealthFault {
                    subsystem: format!("runtime:clock:{}:{}", body_key, ch_key),
                    severity: FaultSeverity::Warning,
                    code: "CLIENT_CLOCK_CLAMPED".to_string(),
                    detail: format!(
                        "obs '{}' declared future capture_clock {} on enqueue; clamped",
                        obs.observation_id.as_str(),
                        obs.monotonic_capture_clock.0
                    ),
                    tick: MonotonicTick::ZERO,
                });
            }
        }
        let (muted, circuit_blocked, fps_override) = {
            let wd = self.ensure_watchdog(&body_key, timestamp_ms);
            wd.frames_received = wd.frames_received.saturating_add(1);
            if client_declared_future_clock {
                wd.dropped_stale_clock = wd.dropped_stale_clock.saturating_add(1);
            }
            let _ = wd.record_seen(timestamp_ms, false);
            let blocked = !is_safety && wd.circuit == CircuitState::ManualRecoveryRequired;
            let muted = wd.is_channel_muted(&ch_key, is_safety);
            (muted, blocked, wd.fps_cap_hz)
        };

        let hint = adaptive_fps_hint(self.latest_obs.len(), self.priority_queue.len(), fps_override);
        if circuit_blocked {
            return (EnqueueStatus::RejectedCircuitOpen, hint);
        }
        if muted {
            self.total_muted_drops = self.total_muted_drops.saturating_add(1);
            return (EnqueueStatus::DroppedMuted, hint);
        }

        if is_safety {
            // Hard cap prevents Critical-priority OOM DoS (`AUD-H16`); caller gets 503 and retries!
            const MAX_CRITICAL_HARD_CAP: usize = MAX_PRIORITY_ITEMS * 4;
            let cap = if priority == MsgPriority::Critical {
                MAX_CRITICAL_HARD_CAP
            } else {
                MAX_PRIORITY_ITEMS * 2
            };
            if self.priority_queue.len() >= cap {
                self.total_overload_rejects = self.total_overload_rejects.saturating_add(1);
                return (EnqueueStatus::RejectedOverloaded, hint);
            }
            self.priority_queue
                .push_back(PriorityItem::Observation(QueuedObs {
                    obs,
                    high_stakes,
                    is_critical: priority == MsgPriority::Critical,
                }));
            self.total_priority_enqueued = self.total_priority_enqueued.saturating_add(1);
            return (EnqueueStatus::QueuedPriority, hint);
        }

        let slot_key = (body_key.clone(), ch_key, ent_key);
        if !self.latest_obs.contains_key(&slot_key) && self.latest_obs.len() >= MAX_COALESCED_SLOTS {
            self.total_overload_rejects = self.total_overload_rejects.saturating_add(1);
            return (EnqueueStatus::RejectedOverloaded, hint);
        }
        self.total_enqueued = self.total_enqueued.saturating_add(1);
        if let Some(prev) = self
            .latest_obs
            .insert(slot_key, QueuedObs {
                obs,
                high_stakes,
                is_critical: false,
            })
        {
            let _ = prev;
            self.total_coalesced = self.total_coalesced.saturating_add(1);
            if let Some(wd) = self.watchdogs.get_mut(&body_key) {
                wd.frames_coalesced = wd.frames_coalesced.saturating_add(1);
            }
            (EnqueueStatus::CoalescedOverPrevious, hint)
        } else {
            (EnqueueStatus::StoredLatest, hint)
        }
    }

    /// Admits an `ActionOutcomeReport` into the bounded priority lane.
    pub fn admit_outcome(&mut self, report: ActionOutcomeReport) -> EnqueueStatus {
        if self.priority_queue.len() >= MAX_PRIORITY_ITEMS * 4 {
            self.total_overload_rejects = self.total_overload_rejects.saturating_add(1);
            return EnqueueStatus::RejectedOverloaded;
        }
        self.priority_queue.push_back(PriorityItem::Outcome(report));
        self.total_priority_enqueued = self.total_priority_enqueued.saturating_add(1);
        EnqueueStatus::QueuedPriority
    }

    /// Atomically drains one deterministic batch (`(body_id, channel, entity_key)` sorted
    /// latest-wins frames + all pending priority observations/outcomes) for ONE `BrainKernel::step` + ONE fsync!
    pub fn drain_batch(
        &mut self,
    ) -> (
        Vec<ObservationEnvelope>,
        Vec<bool>,
        Vec<ActionOutcomeReport>,
        Vec<FeaturePredicate>,
    ) {
        let cap = self.latest_obs.len() + self.priority_queue.len();
        let mut obs_out = Vec::with_capacity(cap);
        let mut stakes_out = Vec::with_capacity(cap);
        let mut outcomes_out = Vec::new();

        while let Some(item) = self.priority_queue.pop_front() {
            match item {
                PriorityItem::Observation(q) => {
                    obs_out.push(q.obs);
                    stakes_out.push(q.high_stakes);
                }
                PriorityItem::Outcome(r) => outcomes_out.push(r),
            }
        }
        // `BTreeMap` iteration is strictly deterministic in `(body_id, channel, entity_key)` order!
        let drained = std::mem::take(&mut self.latest_obs);
        for (_, q) in drained {
            obs_out.push(q.obs);
            stakes_out.push(q.high_stakes);
        }
        let goals = self.goal_predicates.clone();
        if !obs_out.is_empty() || !outcomes_out.is_empty() {
            self.total_batches_committed = self.total_batches_committed.saturating_add(1);
        }
        (obs_out, stakes_out, outcomes_out, goals)
    }

    /// Runs watchdog sweep across all registered/seen bodies and drains queued runtime faults.
    pub fn sweep_watchdogs(&mut self, timestamp_ms: u64) -> Vec<HealthFault> {
        let mut faults = Vec::new();
        while let Some(f) = self.pending_faults.pop_front() {
            faults.push(f);
        }
        for wd in self.watchdogs.values_mut() {
            if let Some(f) = wd.sweep(timestamp_ms) {
                faults.push(f);
            }
        }
        faults
    }

    pub fn stats_json(&self) -> String {
        let fps_hint = adaptive_fps_hint(self.latest_obs.len(), self.priority_queue.len(), None);
        format!(
            "{{\"active_coalesced_slots\":{},\"priority_depth\":{},\"total_enqueued\":{},\"total_coalesced\":{},\"total_priority_enqueued\":{},\"total_muted_drops\":{},\"total_overload_rejects\":{},\"total_batches_committed\":{},\"total_clock_clamps\":{},\"recommended_fps_hint\":{}}}",
            self.latest_obs.len(),
            self.priority_queue.len(),
            self.total_enqueued,
            self.total_coalesced,
            self.total_priority_enqueued,
            self.total_muted_drops,
            self.total_overload_rejects,
            self.total_batches_committed,
            self.total_clock_clamps,
            fps_hint,
        )
    }
}

/// Formats a finite `f64` safely for telemetry strings.
pub fn fmt_opt_f64(v: Option<f64>) -> String {
    match v {
        Some(n) => json_num(n),
        None => "null".to_string(),
    }
}
