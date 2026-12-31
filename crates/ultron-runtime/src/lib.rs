//! Outer-ring continuous runtime host and zero-dependency HTTP/JSON gateway for ULTRON.
//!
//! Wires pure `#![no_std]` `BrainKernel` (`ultron-core`) directly to `PersistentBrainStore`
//! (`ultron-store`), `HealthSinkPort` (`ultron-contracts`), per-body watchdogs/circuit
//! breakers, coalescing latest-wins sensory slots, and a bounded worker pool.
//! - Zero external crates (`std` only), `#![forbid(unsafe_code)]`.
//! - Optional Bearer token auth (`ULTRON_API_TOKEN`) checked in constant time.
//! - Server owns the monotonic `tick`; client capture clocks are strictly clamped `<= server_tick`.
//! - Never exposes `update_identity_component` or `configure_creator_secret` over HTTP.
//! - Default bind address: `127.0.0.1:7979` (configurable via `--bind` or `ULTRON_BIND`).

#![forbid(unsafe_code)]

pub mod auth;
pub mod calibration;
pub mod json;
pub mod ops;
pub mod watchdog;

use std::collections::{BTreeMap, VecDeque};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use ultron_contracts::{
    ActionIntent, ActionOutcomeReport, ActuationPrimitive, BodyHealth, BodyId,
    CandidateProposition, CapabilityAdvertisement, CausalSeq, ChannelHealth, DynamicTelemetry,
    EntityId, EpistemicStatus, EpistemicValue, EventLogPort, ExecutionStatus, FaultSeverity,
    FeatureMap, FeaturePredicate, FeatureValue, GoalId, GoalOrigin, GoalState, HealthFault,
    HealthSinkPort, IdentityComponentKind, KernelEvent, LanguageInboundCandidate,
    LanguageOutboundSpec, ModalitySpec, MonotonicTick, ObservationEnvelope, ObservationId,
    PortError, ProvenanceId, RelationId, Reliability, ReliabilityOrUnknown, ReversibilityClass,
    SelfId, SignalPayload, StampedEvent, WorldStratum, ct_eq_bytes,
};
use ultron_core::goals::ResourceClaim;
use ultron_core::meaning::ConstructedMeaning;
use ultron_core::prediction::ActionCandidate;
use ultron_core::{BrainKernel, InnatePriors, StepOutput};
use ultron_store::{PersistentBrainStore, RecoveryReport};

use crate::json::{JsonVal, json_escape, json_num, parse_json, parse_query};
use crate::watchdog::{
    BodyInbox, CircuitState, EnqueueStatus, MsgPriority, adaptive_fps_hint, fmt_opt_f64,
    is_safety_critical_observation, now_ms,
};

pub const DEFAULT_BIND_ADDR: &str = "127.0.0.1:7979";
pub const MAX_HTTP_BODY_BYTES: usize = 1024 * 1024;
pub const DEFAULT_WORKER_THREADS: usize = 8;
pub const DEFAULT_MAX_PENDING_CONNS: usize = 128;
pub const TICK_WAKE_TIMEOUT_MS: u64 = 50;
pub const MAX_EVENTS_QUERY_LIMIT: usize = 512;
const MAX_RECENT_FAULTS: usize = 256;
const MAX_KNOWLEDGE_EPISODES: usize = 64;
const MAX_PENDING_OUTBOUND_INTENTS: usize = 256;
const MAX_PENDING_OUTBOUND_COMM: usize = 64;
const MAX_PENDING_ABORTS: usize = 256;
const MAX_ABORT_REASON_BYTES: usize = 256;
static ASYNC_OBS_SEQ: AtomicU64 = AtomicU64::new(1);

/// Configuration for the bounded multi-threaded runtime server.
#[derive(Clone, Debug)]
pub struct ServerConfig {
    pub worker_threads: usize,
    pub max_pending_connections: usize,
    pub tick_wake_timeout_ms: u64,
    pub api_token: Option<String>,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            worker_threads: DEFAULT_WORKER_THREADS,
            max_pending_connections: DEFAULT_MAX_PENDING_CONNS,
            tick_wake_timeout_ms: TICK_WAKE_TIMEOUT_MS,
            api_token: None,
        }
    }
}

/// Shared lock-free-ordered handle for the coalescing priority inbox + tick coordinator.
/// Lock rule: NEVER hold `inbox` and `runtime` mutexes simultaneously!
pub type SharedInbox = Arc<(Mutex<BodyInbox>, Condvar)>;

/// Bounded outer-ring `HealthSinkPort` retaining recent structured faults.
#[derive(Clone, Debug, Default)]
pub struct RingHealthSink {
    faults: VecDeque<HealthFault>,
}

impl RingHealthSink {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn recent(&self) -> Vec<HealthFault> {
        self.faults.iter().cloned().collect()
    }

    pub fn len(&self) -> usize {
        self.faults.len()
    }

    pub fn is_empty(&self) -> bool {
        self.faults.is_empty()
    }
}

impl HealthSinkPort for RingHealthSink {
    fn report_fault(&mut self, fault: &HealthFault) {
        if self.faults.len() >= MAX_RECENT_FAULTS {
            self.faults.pop_front();
        }
        self.faults.push_back(fault.clone());
    }
}

/// Live runtime owning `BrainKernel`, durable `PersistentBrainStore`, `RingHealthSink`,
/// and the shared handle to the coalescing latest-wins `BodyInbox`.
pub struct UltronRuntime {
    priors: InnatePriors,
    brain: BrainKernel,
    store: PersistentBrainStore,
    health: RingHealthSink,
    recovery_report: RecoveryReport,
    obs_counter: u64,
    server_tick: u64,
    server_epoch: u64,
    server_tick_hint: Arc<AtomicU64>,
    inbox: SharedInbox,
    outbound_notify: Arc<(Mutex<u64>, Condvar)>,
    active_waiters: Arc<AtomicUsize>,
    max_long_poll_waiters: usize,
    pending_outbound_intents: VecDeque<ActionIntent>,
    pending_outbound_comm: VecDeque<LanguageOutboundSpec>,
    pending_aborts: VecDeque<(String, String, String, Option<String>)>,
    relation_counter: u64,
    body_auth: auth::BodyAuthRegistry,
    calibration: calibration::BodyCalibrationRegistry,
    metrics: Arc<ops::RuntimeMetrics>,
    config_file: ops::RuntimeConfigFile,
    config_path: Option<std::path::PathBuf>,
    events_since_checkpoint: u64,
    auto_checkpoint_failed_at_count: Option<u64>,
    last_activity_instant: Instant,
    last_consolidation_check_instant: Instant,
    shutdown_requested: Arc<AtomicBool>,
}

impl UltronRuntime {
    /// Opens an existing durable store directory (restoring `BrainKernel` from snapshot + WAL)
    /// or initializes a clean Day-0 genesis Brain and persists `SelfInitialized`.
    pub fn open_or_genesis(
        data_dir: impl AsRef<Path>,
        self_id: SelfId,
        priors: InnatePriors,
    ) -> Result<Self, PortError> {
        let (mut store, recovery_report) = PersistentBrainStore::open(data_dir)?;
        let mut health = RingHealthSink::new();
        for f in store.recovery_faults(MonotonicTick::ZERO) {
            health.report_fault(&f);
        }

        let has_existing = store.snapshot_path().exists() || !store.wal().is_empty();
        let brain = if has_existing {
            let (restored, _events) = store.restore_brain(priors.clone())?;
            restored
        } else {
            let (genesis_brain, ev0) = BrainKernel::genesis(self_id, priors.clone())
                .map_err(|e| rt_err(format!("genesis failed: {:?}", e)))?;
            store.append_batch(std::slice::from_ref(&ev0))?;
            genesis_brain
        };
        let initial_tick = brain.last_tick().0;
        let data_dir_ref = store.dir().to_path_buf();
        let mut body_auth = auth::BodyAuthRegistry::new();
        if let Err(e) = body_auth.attach_nonce_store(data_dir_ref.join("body_auth_nonces.json")) {
            // Fail closed on corrupt anti-replay nonce store so captured nonces can never replay (`AUD-H08`)!
            return Err(ultron_contracts::PortError {
                adapter: "ultron-runtime:body_auth".to_string(),
                detail: format!("failed to load persisted body auth nonces: {}", e),
            });
        }
        if let Err(e) = body_auth.attach_state_store(data_dir_ref.join("body_auth_state.json")) {
            // Fail closed on corrupt persisted auth state so revoked bodies can never resurrect!
            return Err(ultron_contracts::PortError {
                adapter: "ultron-runtime:body_auth".to_string(),
                detail: format!("failed to load persisted body auth state: {}", e),
            });
        }
        let mut calibration = calibration::BodyCalibrationRegistry::new();
        if let Err(e) = calibration.load_from_path(&data_dir_ref.join("calibrations.json")) {
            let f = HealthFault {
                subsystem: "runtime:calibration".to_string(),
                severity: FaultSeverity::Warning,
                code: "CALIBRATION_LOAD_FAILED".to_string(),
                detail: e,
                tick: MonotonicTick(initial_tick),
            };
            health.report_fault(&f);
        }
        let now_inst = Instant::now();
        let server_epoch = now_ms();
        let min_async_seed = (brain.next_seq().0.saturating_add(1) << 20).max(server_epoch);
        let _ = ASYNC_OBS_SEQ.fetch_max(min_async_seed, Ordering::AcqRel);

        let mut pending_outbound_intents = VecDeque::new();
        for pending in brain.decision().pending_all() {
            if initial_tick
                <= pending
                    .issued_at_tick
                    .0
                    .saturating_add(pending.intent.validity_timeout_ticks)
            {
                pending_outbound_intents.push_back(pending.intent.clone());
            }
        }

        Ok(Self {
            priors,
            brain,
            store,
            health,
            recovery_report,
            obs_counter: 0,
            server_tick: initial_tick,
            server_epoch,
            server_tick_hint: Arc::new(AtomicU64::new(initial_tick)),
            inbox: Arc::new((Mutex::new(BodyInbox::new()), Condvar::new())),
            outbound_notify: Arc::new((Mutex::new(0), Condvar::new())),
            active_waiters: Arc::new(AtomicUsize::new(0)),
            max_long_poll_waiters: (DEFAULT_WORKER_THREADS / 2).max(1),
            pending_outbound_intents,
            pending_outbound_comm: VecDeque::new(),
            pending_aborts: VecDeque::new(),
            relation_counter: 0,
            body_auth,
            calibration,
            metrics: Arc::new(ops::RuntimeMetrics::new()),
            config_file: ops::RuntimeConfigFile::default(),
            config_path: None,
            events_since_checkpoint: 0,
            auto_checkpoint_failed_at_count: None,
            last_activity_instant: now_inst,
            last_consolidation_check_instant: now_inst,
            shutdown_requested: Arc::new(AtomicBool::new(false)),
        })
    }

    pub fn apply_runtime_config(
        &mut self,
        cfg: ops::RuntimeConfigFile,
        path: Option<std::path::PathBuf>,
    ) {
        self.store
            .set_archive_retention(cfg.max_archived_segments, cfg.max_archive_bytes);
        self.body_auth.set_require_auth(cfg.require_body_auth);
        self.config_file = cfg;
        self.config_path = path;
    }

    pub fn load_body_secrets_json(&mut self, json_text: &str) -> Result<usize, String> {
        self.body_auth.load_from_json_env(json_text)
    }

    pub fn register_body_secret(&mut self, body_id: &str, secret: Vec<u8>) -> Result<(), String> {
        self.body_auth.register_secret(body_id, secret)
    }

    pub fn metrics(&self) -> Arc<ops::RuntimeMetrics> {
        Arc::clone(&self.metrics)
    }

    pub fn shutdown_flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.shutdown_requested)
    }

    pub fn calibration(&self) -> &calibration::BodyCalibrationRegistry {
        &self.calibration
    }

    pub fn body_auth(&self) -> &auth::BodyAuthRegistry {
        &self.body_auth
    }

    pub fn store(&self) -> &PersistentBrainStore {
        &self.store
    }

    /// Configures an external creator HMAC-SHA256 secret at host bootstrap ONLY (never HTTP!).
    pub fn configure_creator_secret_bootstrap(&mut self, secret: Vec<u8>) {
        self.brain.configure_creator_secret(secret);
    }

    pub fn brain(&self) -> &BrainKernel {
        &self.brain
    }

    pub fn health(&self) -> &RingHealthSink {
        &self.health
    }

    pub fn recovery_report(&self) -> &RecoveryReport {
        &self.recovery_report
    }

    pub fn shared_inbox(&self) -> SharedInbox {
        Arc::clone(&self.inbox)
    }

    pub fn server_tick(&self) -> u64 {
        self.server_tick
    }

    pub fn server_tick_hint(&self) -> Arc<AtomicU64> {
        Arc::clone(&self.server_tick_hint)
    }

    fn next_server_tick(&mut self) -> MonotonicTick {
        let next = self
            .server_tick
            .max(self.brain.last_tick().0)
            .saturating_add(1);
        self.server_tick = next;
        self.server_tick_hint.store(next, Ordering::Release);
        MonotonicTick(next)
    }

    fn mint_obs_id(&mut self) -> String {
        self.obs_counter = self.obs_counter.saturating_add(1);
        format!("obs-{}-{}", self.brain.next_seq().0, self.obs_counter)
    }

    fn record_faults(&mut self, faults: &[HealthFault]) {
        for f in faults {
            self.health.report_fault(f);
        }
    }

    /// Rolls `self.brain` and `self.server_tick` back to durable store state strictly on
    /// rare error paths, eliminating full `self.brain.clone()` allocations on every hot request (`AUD-M40`).
    fn rollback_from_store(&mut self, prev_tick: u64) {
        self.server_tick = prev_tick;
        self.server_tick_hint.store(prev_tick, Ordering::Release);
        match self.store.restore_brain(self.priors.clone()) {
            Ok((mut restored, _)) => {
                restored.preserve_runtime_secrets_from(&self.brain);
                self.brain = restored;
            }
            Err(e) => {
                eprintln!(
                    "CRITICAL: rollback_from_store failed ({}); live brain may require restart",
                    e.detail
                );
            }
        }
    }

    /// Executes one durable batched `BrainKernel::step` from background tick loop or HTTP.
    /// Clamps any future client `capture_clock` strictly `<= batch_tick` and surfaces
    /// `CLIENT_CLOCK_CLAMPED` faults (`Law 15`).
    pub fn execute_batch(
        &mut self,
        observations: Vec<ObservationEnvelope>,
        outcomes: Vec<ActionOutcomeReport>,
        goal_predicates: &[FeaturePredicate],
        deliberation_budget_exhausted: bool,
    ) -> Result<(MonotonicTick, StepOutput, Vec<HealthFault>), (u16, String)> {
        self.execute_batch_with_stakes(
            observations,
            &[],
            outcomes,
            goal_predicates,
            deliberation_budget_exhausted,
        )
    }

    pub fn execute_batch_with_stakes(
        &mut self,
        mut observations: Vec<ObservationEnvelope>,
        high_stakes_flags: &[bool],
        mut outcomes: Vec<ActionOutcomeReport>,
        goal_predicates: &[FeaturePredicate],
        deliberation_budget_exhausted: bool,
    ) -> Result<(MonotonicTick, StepOutput, Vec<HealthFault>), (u16, String)> {
        let prev_tick = self.server_tick;
        let batch_tick = self.next_server_tick();
        let mut runtime_faults = Vec::new();

        for obs in &mut observations {
            // Apply per-body 3D coordinate calibration (`T_body_to_world`) before BrainKernel!
            let _ = self.calibration.transform_observation(obs);
            if obs.monotonic_capture_clock.0 > batch_tick.0 {
                let fault = HealthFault {
                    subsystem: format!(
                        "runtime:clock:{}:{}",
                        obs.body_identity.as_str(),
                        obs.modality_channel
                    ),
                    severity: FaultSeverity::Warning,
                    code: "CLIENT_CLOCK_CLAMPED".to_string(),
                    detail: format!(
                        "obs '{}' declared future capture_clock {} > server_tick {}; clamped",
                        obs.observation_id.as_str(),
                        obs.monotonic_capture_clock.0,
                        batch_tick.0
                    ),
                    tick: batch_tick,
                };
                runtime_faults.push(fault);
                obs.monotonic_capture_clock = batch_tick;
            }
        }
        for rep in &mut outcomes {
            if rep.monotonic_completion_clock.0 > batch_tick.0 {
                let fault = HealthFault {
                    subsystem: "runtime:clock:outcome".to_string(),
                    severity: FaultSeverity::Warning,
                    code: "CLIENT_CLOCK_CLAMPED".to_string(),
                    detail: format!(
                        "outcome '{}' declared future completion_clock {} > server_tick {}; clamped",
                        rep.intent_id.as_str(),
                        rep.monotonic_completion_clock.0,
                        batch_tick.0
                    ),
                    tick: batch_tick,
                };
                runtime_faults.push(fault);
                rep.monotonic_completion_clock = batch_tick;
            }
        }

        let step_res = self.brain.step_with_high_stakes(
            batch_tick,
            &observations,
            high_stakes_flags,
            &outcomes,
            goal_predicates,
            deliberation_budget_exhausted,
        );
        let (out, _delta, _delayed) = match step_res {
            Ok(v) => v,
            Err(e) => {
                // Roll back kernel & tick atomically so live memory never drifts ahead of WAL!
                self.rollback_from_store(prev_tick);
                return Err((500, format!("step failed: {:?}", e)));
            }
        };

        if let Err(e) = self.store.append_batch(&out.emitted_events) {
            self.rollback_from_store(prev_tick);
            return Err((500, e.detail));
        }
        self.metrics
            .observations_ingested
            .fetch_add(observations.len() as u64, Ordering::Relaxed);
        self.metrics.steps_executed.fetch_add(1, Ordering::Relaxed);
        self.last_activity_instant = Instant::now();
        self.record_faults(&runtime_faults);
        self.record_faults(&out.faults);
        self.record_persisted_events(out.emitted_events.len());
        self.sync_aborts_from_events(&out.emitted_events);
        self.queue_background_outputs(&out);
        Ok((batch_tick, out, runtime_faults))
    }

    fn sync_aborts_from_events(&mut self, events: &[StampedEvent]) {
        let mut notified = false;
        for se in events {
            match &se.event {
                KernelEvent::IntentCancelled { intent_id, reason } => {
                    let target = self
                        .pending_outbound_intents
                        .iter()
                        .find(|i| &i.intent_id == intent_id)
                        .and_then(|i| i.target_body_selection.as_ref().map(|b| b.as_str().to_string()));
                    self.pending_outbound_intents
                        .retain(|i| &i.intent_id != intent_id);
                    if self.pending_aborts.len() >= MAX_PENDING_OUTBOUND_INTENTS {
                        self.pending_aborts.pop_front();
                    }
                    self.pending_aborts.push_back((
                        intent_id.as_str().to_string(),
                        "cancel".to_string(),
                        reason.clone(),
                        target,
                    ));
                    notified = true;
                }
                KernelEvent::IntentPreempted {
                    intent_id,
                    preempted_by,
                } => {
                    let target = self
                        .pending_outbound_intents
                        .iter()
                        .find(|i| &i.intent_id == intent_id)
                        .and_then(|i| i.target_body_selection.as_ref().map(|b| b.as_str().to_string()));
                    self.pending_outbound_intents
                        .retain(|i| &i.intent_id != intent_id);
                    if self.pending_aborts.len() >= MAX_PENDING_OUTBOUND_INTENTS {
                        self.pending_aborts.pop_front();
                    }
                    self.pending_aborts.push_back((
                        intent_id.as_str().to_string(),
                        "preempt".to_string(),
                        preempted_by.clone(),
                        target,
                    ));
                    notified = true;
                }
                _ => {}
            }
        }
        if notified {
            self.notify_outbound();
        }
    }

    pub fn record_watchdog_faults(&mut self, faults: Vec<HealthFault>) {
        let tick = MonotonicTick(self.server_tick);
        for mut f in faults {
            f.tick = tick;
            self.health.report_fault(&f);
        }
    }

    pub fn health_json(&self, inbox_stats_json: Option<&str>) -> String {
        let snap = self.brain.world_snapshot();
        let last_seq = self.store.wal().last_seq().map(|s| s.0).unwrap_or(0);
        let inbox_part = inbox_stats_json
            .map(|s| format!(",\"inbox\":{}", s))
            .unwrap_or_default();
        format!(
            "{{\"status\":\"ok\",\"self_id\":{},\"tick\":{},\"wal_events\":{},\"last_wal_seq\":{},\"state_digest\":{},\"entities\":{},\"bodies\":{},\"open_contradictions\":{},\"high_stakes_pause\":{},\"fault_count\":{},\"corrupt_tail_recovered\":{},\"awareness_mode\":{}{}}}",
            json_escape(self.brain.self_id().as_str()),
            self.server_tick.max(self.brain.last_tick().0),
            self.store.wal().len(),
            last_seq,
            json_escape(&self.brain.state_digest_hex()),
            snap.entities.len(),
            snap.bodies.len(),
            snap.open_contradiction_count(),
            snap.has_high_stakes_pause(),
            self.health.len(),
            self.recovery_report.corrupt_tail_detected,
            json_escape(&format!("{:?}", self.brain.last_awareness_mode())),
            inbox_part,
        )
    }

    pub fn state_json(&self, watchdogs_json: &str, inbox_stats_json: &str) -> String {
        let snap = self.brain.world_snapshot();
        let goals = self.brain.goals().active_summaries();
        let goal_json: Vec<String> = goals
            .iter()
            .map(|(gid, sum)| {
                format!(
                    "{{\"id\":{},\"summary\":{}}}",
                    json_escape(gid.as_str()),
                    json_escape(sum)
                )
            })
            .collect();
        let entity_json: Vec<String> = snap
            .entities
            .values()
            .map(|e| {
                let feats: Vec<String> = e
                    .features
                    .iter()
                    .map(|(k, v)| format!("{}:{}", json_escape(k), feature_val_json(v)))
                    .collect();
                format!(
                    "{{\"id\":{},\"label\":{},\"status\":{},\"confidence\":{},\"base_confidence\":{},\"last_observed_tick\":{},\"evidence_count\":{},\"provenance\":{},\"features\":{{{}}}}}",
                    json_escape(e.id.as_str()),
                    json_escape(&e.label),
                    json_escape(&format!("{:?}", e.status)),
                    json_num(e.confidence.get()),
                    json_num(e.base_confidence.get()),
                    e.last_observed_tick.0,
                    e.evidence_count,
                    json_escape(e.provenance.as_str()),
                    feats.join(","),
                )
            })
            .collect();
        let ctr_json: Vec<String> = snap
            .contradictions
            .values()
            .map(|c| {
                format!(
                    "{{\"id\":{},\"target_key\":{},\"existing_claim\":{},\"existing_source\":{},\"existing_confidence\":{},\"incoming_claim\":{},\"incoming_source\":{},\"incoming_confidence\":{},\"high_stakes_paused\":{},\"resolved\":{},\"winning_claim\":{}}}",
                    json_escape(&c.id),
                    json_escape(&c.target_key),
                    json_escape(&c.existing_claim),
                    json_escape(&c.existing_source_id),
                    json_num(c.existing_confidence.get()),
                    json_escape(&c.incoming_claim),
                    json_escape(&c.incoming_source_id),
                    json_num(c.incoming_confidence.get()),
                    c.high_stakes_paused,
                    c.resolved,
                    c.winning_claim
                        .as_deref()
                        .map(json_escape)
                        .unwrap_or_else(|| "null".to_string()),
                )
            })
            .collect();
        let pending_json: Vec<String> = self
            .brain
            .decision()
            .pending_all()
            .map(|p| {
                format!(
                    "{{\"intent_id\":{},\"desired_effect\":{},\"issued_at_tick\":{},\"validity_timeout_ticks\":{},\"target_body\":{},\"predicted_outcome\":{}}}",
                    json_escape(p.intent.intent_id.as_str()),
                    json_escape(&p.intent.desired_effect),
                    p.issued_at_tick.0,
                    p.intent.validity_timeout_ticks,
                    p.intent
                        .target_body_selection
                        .as_ref()
                        .map(|b| json_escape(b.as_str()))
                        .unwrap_or_else(|| "null".to_string()),
                    p.predicted_outcome
                        .as_deref()
                        .map(json_escape)
                        .unwrap_or_else(|| "null".to_string()),
                )
            })
            .collect();
        let body_json: Vec<String> = snap
            .bodies
            .values()
            .map(|b| {
                let chs: Vec<String> = b.modalities.iter().map(|c| json_escape(c)).collect();
                let prs: Vec<String> = b.primitives.iter().map(|p| json_escape(p)).collect();
                format!(
                    "{{\"body_id\":{},\"origin_label\":{},\"trust_tier\":{},\"health\":{},\"channels\":[{}],\"primitives\":[{}]}}",
                    json_escape(b.body_id.as_str()),
                    json_escape(&b.origin_label),
                    json_num(b.trust_tier.get()),
                    json_escape(&format!("{:?}", b.health)),
                    chs.join(","),
                    prs.join(","),
                )
            })
            .collect();
        let fault_json: Vec<String> = self
            .health
            .recent()
            .iter()
            .map(fault_to_json)
            .collect();
        let principles_count = self.brain.knowledge().all().count();
        let concepts_count = self.brain.concepts().len();
        let skills_count = self.brain.skills().len();

        format!(
            "{{\"self_id\":{},\"tick\":{},\"state_digest\":{},\"awareness_mode\":{},\"entities_count\":{},\"relations_count\":{},\"episodes_count\":{},\"principles_count\":{},\"concepts_count\":{},\"skills_count\":{},\"pending_intents_count\":{},\"concept_observations\":{},\"open_contradictions\":{},\"high_stakes_pause\":{},\"active_goals\":[{}],\"entities\":[{}],\"contradictions\":[{}],\"pending_intents\":[{}],\"bodies\":[{}],\"watchdogs\":{},\"inbox\":{},\"recent_faults\":[{}]}}",
            json_escape(self.brain.self_id().as_str()),
            self.server_tick.max(self.brain.last_tick().0),
            json_escape(&self.brain.state_digest_hex()),
            json_escape(&format!("{:?}", self.brain.last_awareness_mode())),
            snap.entities.len(),
            snap.relations.len(),
            self.brain.memory().all().len(),
            principles_count,
            concepts_count,
            skills_count,
            self.brain.pending_intent_count(),
            self.brain.concepts().observations_seen(),
            snap.open_contradiction_count(),
            snap.has_high_stakes_pause(),
            goal_json.join(","),
            entity_json.join(","),
            ctr_json.join(","),
            pending_json.join(","),
            body_json.join(","),
            watchdogs_json,
            inbox_stats_json,
            fault_json.join(","),
        )
    }

    pub fn knowledge_json(&self) -> String {
        let principles: Vec<String> = self
            .brain
            .knowledge()
            .all()
            .map(|p| {
                let preds: Vec<String> = p
                    .predicates
                    .iter()
                    .map(|pr| json_escape(&pr.canonical_string()))
                    .collect();
                let effs: Vec<String> = p
                    .effects
                    .iter()
                    .map(|ef| json_escape(&ef.canonical_string()))
                    .collect();
                format!(
                    "{{\"id\":{},\"action\":{},\"expected_effect\":{},\"status\":{},\"confidence\":{},\"successes\":{},\"contradictions\":{},\"predicates\":[{}],\"effects\":[{}]}}",
                    json_escape(p.id.as_str()),
                    json_escape(&p.cause_or_action),
                    json_escape(&p.expected_effect),
                    json_escape(&format!("{:?}", p.status)),
                    json_num(p.confidence.get()),
                    p.successes,
                    p.contradictions,
                    preds.join(","),
                    effs.join(","),
                )
            })
            .collect();
        let concepts: Vec<String> = self
            .brain
            .concepts()
            .all()
            .map(|c| {
                let members: Vec<String> = c
                    .member_predicates
                    .iter()
                    .map(|m| json_escape(&m.canonical_string()))
                    .collect();
                format!(
                    "{{\"id\":{},\"status\":{},\"confidence\":{},\"pmi_bits\":{},\"support\":{},\"members\":[{}]}}",
                    json_escape(&c.id),
                    json_escape(&format!("{:?}", c.status)),
                    json_num(c.confidence.get()),
                    json_num(c.pmi_bits),
                    c.support,
                    members.join(","),
                )
            })
            .collect();
        let skills: Vec<String> = self
            .brain
            .skills()
            .all()
            .map(|s| {
                let steps: Vec<String> = s.steps.iter().map(|st| json_escape(st)).collect();
                format!(
                    "{{\"id\":{},\"steps\":[{}],\"status\":{},\"reliability\":{},\"success_count\":{},\"failure_count\":{}}}",
                    json_escape(&s.id),
                    steps.join(","),
                    json_escape(&format!("{:?}", s.status)),
                    json_num(s.reliability.get()),
                    s.success_count,
                    s.failure_count,
                )
            })
            .collect();
        let all_eps = self.brain.memory().all();
        let ep_skip = all_eps.len().saturating_sub(MAX_KNOWLEDGE_EPISODES);
        let episodes: Vec<String> = all_eps
            .iter()
            .skip(ep_skip)
            .map(|e| {
                let r = &e.record;
                format!(
                    "{{\"id\":{},\"tick\":{},\"action\":{},\"prediction\":{},\"observed_outcome\":{},\"verification\":{},\"status\":{},\"provenance\":{}}}",
                    json_escape(r.episode_id.as_str()),
                    e.tick.0,
                    json_escape(&r.committed_action_summary),
                    json_escape(&r.prediction_summary),
                    json_escape(&r.observed_outcome_summary),
                    json_escape(&format!("{:?}", r.verification)),
                    json_escape(&format!("{:?}", r.epistemic_status)),
                    json_escape(r.provenance.as_str()),
                )
            })
            .collect();
        let scm_eqs: Vec<String> = self
            .brain
            .scm()
            .equations()
            .values()
            .map(|eq| {
                let ps: Vec<String> = eq.parents.iter().map(|p| json_escape(p)).collect();
                let ws: Vec<String> = eq.weights.iter().map(|w| json_num(*w)).collect();
                format!(
                    "{{\"variable\":{},\"kind\":{},\"parents\":[{}],\"weights\":[{}],\"intercept\":{},\"threshold\":{}}}",
                    json_escape(&eq.variable),
                    json_escape(&format!("{:?}", eq.kind)),
                    ps.join(","),
                    ws.join(","),
                    json_num(eq.intercept),
                    json_num(eq.threshold),
                )
            })
            .collect();
        let mut scm_edges = Vec::new();
        for (from, tos) in self.brain.scm().outgoing() {
            for to in tos {
                scm_edges.push(format!(
                    "{{\"from\":{},\"to\":{}}}",
                    json_escape(from),
                    json_escape(to)
                ));
            }
        }
        let tom_agents: Vec<String> = self
            .brain
            .tom()
            .agents()
            .map(|a| {
                format!(
                    "{{\"agent_id\":{},\"engagement\":{},\"interaction_count\":{},\"beliefs_count\":{}}}",
                    json_escape(&a.agent_id),
                    json_escape(&format!("{:?}", a.engagement)),
                    a.interaction_count,
                    a.beliefs.len(),
                )
            })
            .collect();
        let cal_buckets: Vec<String> = self
            .brain
            .metacognition()
            .buckets()
            .map(|b| {
                format!(
                    "{{\"domain_key\":{},\"predictions_count\":{},\"brier_score\":{},\"ece\":{},\"cusum_pos\":{},\"drift_alarm\":{},\"threshold_adjustment\":{}}}",
                    json_escape(&b.domain_key),
                    b.predictions_count,
                    fmt_opt_f64(b.brier_score()),
                    fmt_opt_f64(b.expected_calibration_error()),
                    json_num(b.cusum_pos),
                    b.drift_alarm,
                    json_num(b.threshold_adjustment),
                )
            })
            .collect();
        let topics: Vec<String> = self
            .brain
            .metacognition()
            .topics()
            .map(|t| {
                format!(
                    "{{\"topic\":{},\"encounters\":{},\"unknowns\":{},\"familiarity_ema\":{},\"last_tick\":{}}}",
                    json_escape(&t.topic),
                    t.encounters,
                    t.unknowns,
                    json_num(t.familiarity_ema),
                    t.last_tick.0,
                )
            })
            .collect();
        format!(
            "{{\"tick\":{},\"principles\":[{}],\"concepts\":[{}],\"skills\":[{}],\"episodes_total\":{},\"episodes\":[{}],\"scm\":{{\"equations\":[{}],\"edges\":[{}]}},\"tom\":{{\"agents\":[{}]}},\"metacognition\":{{\"buckets\":[{}],\"topics\":[{}]}}}}",
            self.server_tick.max(self.brain.last_tick().0),
            principles.join(","),
            concepts.join(","),
            skills.join(","),
            all_eps.len(),
            episodes.join(","),
            scm_eqs.join(","),
            scm_edges.join(","),
            tom_agents.join(","),
            cal_buckets.join(","),
            topics.join(","),
        )
    }

    pub fn events_json(&self, from_seq: u64, limit: usize) -> Result<String, (u16, String)> {
        let clamped_limit = limit.clamp(1, MAX_EVENTS_QUERY_LIMIT);
        let start = CausalSeq(from_seq.max(1));
        let wal_first = self.store.wal().first_seq().map(|s| s.0);
        let events = if wal_first.is_some_and(|f| start.0 >= f) && !self.store.wal().is_empty() {
            self.store
                .replay_batch(start, clamped_limit)
                .map_err(|e| (500, e.detail))?
        } else {
            self.store
                .replay_from(start)
                .map_err(|e| (500, e.detail))?
                .into_iter()
                .take(clamped_limit)
                .collect()
        };
        let next_seq = events
            .last()
            .map(|e| e.seq.0.saturating_add(1))
            .unwrap_or(start.0);
        let items: Vec<String> = events.iter().map(stamped_event_summary_json).collect();
        Ok(format!(
            "{{\"from_seq\":{},\"limit\":{},\"count\":{},\"next_seq\":{},\"events\":[{}]}}",
            start.0,
            clamped_limit,
            items.len(),
            next_seq,
            items.join(",")
        ))
    }

    pub fn handle_capability_json(&mut self, body: &str) -> Result<(String, String), (u16, String)> {
        self.handle_capability_json_for_body(body, None)
    }

    pub fn handle_capability_json_for_body(
        &mut self,
        body: &str,
        authed_body_id: Option<&str>,
    ) -> Result<(String, String), (u16, String)> {
        let val = parse_json(body).map_err(|e| (400, e))?;
        let obj = val
            .as_obj()
            .ok_or((400, "JSON body must be an object".to_string()))?;

        let body_id = req_non_empty_str(obj, "body_id")?;
        if let Some(authed) = authed_body_id {
            if authed != body_id {
                return Err((
                    403,
                    format!(
                        "capability body_id '{}' does not match authenticated body '{}'",
                        body_id, authed
                    ),
                ));
            }
        }
        let origin_label = obj
            .get("origin_label")
            .and_then(JsonVal::as_str)
            .unwrap_or(body_id);
        let trust_raw = obj.get("trust_tier").and_then(JsonVal::as_f64).unwrap_or(0.8);
        let trust = Reliability::new(trust_raw)
            .map_err(|_| (400, format!("invalid 'trust_tier': {}", trust_raw)))?;

        let mut modalities = Vec::new();
        if let Some(arr) = obj.get("modalities").and_then(JsonVal::as_arr) {
            for item in arr {
                let mobj = item
                    .as_obj()
                    .ok_or((400, "each modality entry must be an object".to_string()))?;
                let ch_name = req_non_empty_str(mobj, "channel_name")?;
                let ref_frame = mobj
                    .get("reference_frame")
                    .and_then(JsonVal::as_str)
                    .unwrap_or("default");
                let nom_rel = match mobj.get("nominal_reliability") {
                    Some(JsonVal::Null) => ReliabilityOrUnknown::Unknown,
                    Some(JsonVal::Num(n)) => ReliabilityOrUnknown::Calibrated(
                        Reliability::new(*n)
                            .map_err(|_| (400, format!("invalid 'nominal_reliability': {}", n)))?,
                    ),
                    _ => ReliabilityOrUnknown::Calibrated(trust),
                };
                modalities.push(ModalitySpec {
                    channel_name: ch_name.to_string(),
                    reference_frame: ref_frame.to_string(),
                    nominal_reliability: nom_rel,
                });
            }
        } else if let Some(arr) = obj.get("channels").and_then(JsonVal::as_arr) {
            for c in arr.iter().filter_map(JsonVal::as_str) {
                modalities.push(ModalitySpec {
                    channel_name: c.to_string(),
                    reference_frame: "default".to_string(),
                    nominal_reliability: ReliabilityOrUnknown::Calibrated(trust),
                });
            }
        }

        let mut primitives = Vec::new();
        if let Some(arr) = obj.get("primitives").and_then(JsonVal::as_arr) {
            for item in arr {
                if let Some(p_str) = item.as_str() {
                    primitives.push(ActuationPrimitive {
                        primitive_name: p_str.to_string(),
                        reversibility: ReversibilityClass::Reversible,
                        constraint_tags: Vec::new(),
                    });
                } else if let Some(pobj) = item.as_obj() {
                    let pname = req_non_empty_str(pobj, "primitive_name")?;
                    let rev = match pobj.get("reversibility").and_then(JsonVal::as_str) {
                        Some(s) => parse_reversibility(s)?,
                        None => ReversibilityClass::Reversible,
                    };
                    let tags = pobj
                        .get("constraint_tags")
                        .and_then(JsonVal::as_arr)
                        .map(|ts| {
                            ts.iter()
                                .filter_map(JsonVal::as_str)
                                .map(|s| s.to_string())
                                .collect::<Vec<_>>()
                        })
                        .unwrap_or_default();
                    primitives.push(ActuationPrimitive {
                        primitive_name: pname.to_string(),
                        reversibility: rev,
                        constraint_tags: tags,
                    });
                } else {
                    return Err((400, "each primitive must be a string or object".to_string()));
                }
            }
        }

        let health = match obj
            .get("health")
            .or_else(|| {
                obj.get("telemetry")
                    .and_then(JsonVal::as_obj)
                    .and_then(|t| t.get("health"))
            })
            .and_then(JsonVal::as_str)
        {
            Some(s) => parse_body_health(s)?,
            None => BodyHealth::Ready,
        };
        let tel_obj = obj.get("telemetry").and_then(JsonVal::as_obj);
        let latency_ticks_estimate = tel_obj
            .and_then(|t| t.get("latency_ticks_estimate"))
            .and_then(JsonVal::as_u64)
            .or(Some(1));
        let load_ratio = parse_opt_reliability_or_unknown(tel_obj.and_then(|t| t.get("load_ratio")))?;
        let energy_ratio =
            parse_opt_reliability_or_unknown(tel_obj.and_then(|t| t.get("energy_ratio")))?;
        let active_faults = tel_obj
            .and_then(|t| t.get("active_faults"))
            .and_then(JsonVal::as_arr)
            .map(|a| {
                a.iter()
                    .filter_map(JsonVal::as_str)
                    .map(|s| s.to_string())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();

        let prev_tick = self.server_tick;
        let tick = self.next_server_tick();
        let ad = CapabilityAdvertisement {
            body_identity: BodyId::new(body_id),
            origin_label: origin_label.to_string(),
            trust_tier: trust,
            modalities_observed: modalities,
            actuation_primitives: primitives,
            dynamic_telemetry: DynamicTelemetry {
                health,
                latency_ticks_estimate,
                load_ratio,
                energy_ratio,
                active_faults,
                reported_at: tick,
            },
        };
        let ev = self.brain.ingest_capability(tick, &ad);
        if let Err(e) = self.store.append_batch(std::slice::from_ref(&ev)) {
            self.rollback_from_store(prev_tick);
            return Err((500, e.detail));
        }
        self.record_persisted_events(1);
        let resp = format!(
            "{{\"ok\":true,\"body_id\":{},\"health\":{},\"seq\":{},\"tick\":{},\"server_epoch\":{},\"server_time_ms\":{},\"state_digest\":{}}}",
            json_escape(body_id),
            json_escape(&format!("{:?}", health)),
            ev.seq.0,
            ev.tick.0,
            self.server_epoch,
            now_ms(),
            json_escape(&self.brain.state_digest_hex())
        );
        Ok((body_id.to_string(), resp))
    }

    fn notify_outbound(&self) {
        if let Ok(mut seq_gen) = self.outbound_notify.0.lock() {
            *seq_gen = seq_gen.wrapping_add(1);
            self.outbound_notify.1.notify_all();
        }
    }

    pub fn outbound_notify_handle(&self) -> Arc<(Mutex<u64>, Condvar)> {
        Arc::clone(&self.outbound_notify)
    }

    pub fn server_epoch(&self) -> u64 {
        self.server_epoch
    }

    pub fn enqueue_outbound(
        &mut self,
        intents: impl IntoIterator<Item = ActionIntent>,
        comm: Option<LanguageOutboundSpec>,
    ) {
        let mut pushed = false;
        let mut overflow_intents = 0usize;
        for intent in intents {
            let live = self.brain.decision().pending(&intent.intent_id).is_some_and(|p| {
                self.server_tick
                    <= p.issued_at_tick
                        .0
                        .saturating_add(intent.validity_timeout_ticks)
            });
            if !live
                || self
                    .pending_outbound_intents
                    .iter()
                    .any(|existing| existing.intent_id == intent.intent_id)
            {
                continue;
            }
            if self.pending_outbound_intents.len() >= MAX_PENDING_OUTBOUND_INTENTS {
                self.pending_outbound_intents.pop_front();
                overflow_intents += 1;
            }
            self.pending_outbound_intents.push_back(intent);
            pushed = true;
        }
        let mut overflow_comm = 0usize;
        if let Some(c) = comm {
            if self.pending_outbound_comm.len() >= MAX_PENDING_OUTBOUND_COMM {
                self.pending_outbound_comm.pop_front();
                overflow_comm += 1;
            }
            self.pending_outbound_comm.push_back(c);
            pushed = true;
        }
        if overflow_intents > 0 || overflow_comm > 0 {
            self.health.report_fault(&HealthFault {
                subsystem: "runtime:outbound_queue".to_string(),
                severity: FaultSeverity::Warning,
                code: "OUTBOUND_QUEUE_OVERFLOW".to_string(),
                detail: format!(
                    "evicted oldest outbound items (intents={}, comm={})",
                    overflow_intents, overflow_comm
                ),
                tick: MonotonicTick(self.server_tick),
            });
        }
        if pushed {
            self.notify_outbound();
        }
    }

    pub fn queue_background_outputs(&mut self, out: &StepOutput) {
        self.enqueue_outbound(out.outbound_intents.iter().cloned(), out.outbound_comm.clone());
    }

    pub fn poll_outbound_json(&mut self, limit: usize) -> String {
        self.poll_outbound_json_for_body(limit, None)
    }

    pub fn has_pending_outbound_for_body(&self, body_filter: Option<&str>) -> bool {
        let matches_intent = |target: Option<&BodyId>| match (body_filter, target) {
            (Some(req_bid), Some(owner)) => req_bid == owner.as_str(),
            (Some(_), None) => false,
            (None, _) => true,
        };
        let matches_comm = |target: Option<&BodyId>| match (body_filter, target) {
            (Some(req_bid), Some(owner)) => req_bid == owner.as_str(),
            (Some(_), None) => false,
            (None, _) => true,
        };
        if self
            .pending_outbound_intents
            .iter()
            .any(|i| self.brain.decision().pending(&i.intent_id).is_some_and(|p|
                self.server_tick <= p.issued_at_tick.0.saturating_add(i.validity_timeout_ticks))
                && matches_intent(i.target_body_selection.as_ref()))
        {
            return true;
        }
        if self
            .pending_outbound_comm
            .iter()
            .any(|c| matches_comm(c.target_body_selection.as_ref()))
        {
            return true;
        }
        self.pending_aborts.iter().any(|(_, _, _, target)| {
            match (body_filter, target.as_deref()) {
                (Some(req_bid), Some(owner)) => req_bid == owner,
                (Some(_), None) => false,
                (None, _) => true,
            }
        })
    }

    pub fn poll_outbound_json_for_body(
        &mut self,
        limit: usize,
        body_filter: Option<&str>,
    ) -> String {
        let cap = limit.clamp(1, MAX_PENDING_OUTBOUND_INTENTS);
        let matches_intent = |target: Option<&BodyId>| match (body_filter, target) {
            (Some(req_bid), Some(owner)) => req_bid == owner.as_str(),
            (Some(_), None) => false,
            (None, _) => true,
        };
        let matches_comm = |target: Option<&BodyId>| match (body_filter, target) {
            (Some(req_bid), Some(owner)) => req_bid == owner.as_str(),
            (Some(_), None) => false,
            (None, _) => true,
        };

        let mut intents = Vec::new();
        let mut keep_intents = VecDeque::new();
        while let Some(i) = self.pending_outbound_intents.pop_front() {
            let issued_opt = self
                .brain
                .decision()
                .pending(&i.intent_id)
                .filter(|pending| {
                    self.server_tick
                        <= pending
                            .issued_at_tick
                            .0
                            .saturating_add(i.validity_timeout_ticks)
                })
                .map(|pending| pending.issued_at_tick.0);
            let Some(issued_at_tick) = issued_opt else {
                continue;
            };
            if matches_intent(i.target_body_selection.as_ref()) && intents.len() < cap {
                intents.push(action_intent_to_json_with_tick(&i, Some(issued_at_tick)));
            } else {
                keep_intents.push_back(i);
            }
        }
        self.pending_outbound_intents = keep_intents;

        let mut comms = Vec::new();
        let mut keep_comms = VecDeque::new();
        while let Some(c) = self.pending_outbound_comm.pop_front() {
            if matches_comm(c.target_body_selection.as_ref()) && comms.len() < cap {
                comms.push(outbound_comm_to_json(&c));
            } else {
                keep_comms.push_back(c);
            }
        }
        self.pending_outbound_comm = keep_comms;

        let mut aborts = Vec::new();
        let mut keep_aborts = VecDeque::new();
        while let Some((iid, kind, reason, target_body)) = self.pending_aborts.pop_front() {
            let visible = match (body_filter, target_body.as_deref()) {
                (Some(req_bid), Some(owner)) => req_bid == owner,
                (Some(_), None) => false,
                (None, _) => true,
            };
            if visible && aborts.len() < cap {
                aborts.push(format!(
                    "{{\"intent_id\":{},\"action\":{},\"reason\":{}}}",
                    json_escape(&iid),
                    json_escape(&kind),
                    json_escape(&reason)
                ));
            } else {
                keep_aborts.push_back((iid, kind, reason, target_body));
            }
        }
        self.pending_aborts = keep_aborts;
        let visible_remaining = self
            .pending_outbound_intents
            .iter()
            .filter(|i| matches_intent(i.target_body_selection.as_ref()))
            .count();
        format!(
            "{{\"ok\":true,\"tick\":{},\"server_epoch\":{},\"count\":{},\"comm_count\":{},\"aborted_count\":{},\"remaining_intents\":{},\"outbound_intents\":[{}],\"outbound_comm\":[{}],\"aborted_intents\":[{}]}}",
            self.server_tick,
            self.server_epoch,
            intents.len(),
            comms.len(),
            aborts.len(),
            visible_remaining,
            intents.join(","),
            comms.join(","),
            aborts.join(",")
        )
    }

    fn push_abort_notice(
        &mut self,
        intent_id: String,
        kind: &str,
        reason: String,
        target_body: Option<String>,
    ) {
        if self.pending_aborts.len() >= MAX_PENDING_ABORTS {
            self.pending_aborts.pop_front();
        }
        let mut truncated = reason;
        if truncated.len() > MAX_ABORT_REASON_BYTES {
            let mut end = MAX_ABORT_REASON_BYTES;
            while end > 0 && !truncated.is_char_boundary(end) {
                end -= 1;
            }
            truncated.truncate(end);
        }
        self.pending_aborts
            .push_back((intent_id, kind.to_string(), truncated, target_body));
        self.notify_outbound();
    }

    pub fn handle_intents_control_json(&mut self, body: &str) -> Result<String, (u16, String)> {
        self.handle_intents_control_json_for_body(body, None)
    }

    pub fn handle_intents_control_json_for_body(
        &mut self,
        body: &str,
        authed_body_id: Option<&str>,
    ) -> Result<String, (u16, String)> {
        let val = parse_json(body).map_err(|e| (400, e))?;
        let obj = val
            .as_obj()
            .ok_or((400, "JSON body must be an object".to_string()))?;
        let action = req_non_empty_str(obj, "action")?.to_ascii_lowercase();
        let intent_id = ultron_contracts::IntentId::new(req_non_empty_str(obj, "intent_id")?);

        // Validate action and progress BEFORE cloning `brain` or advancing `server_tick` (L3).
        if !matches!(action.as_str(), "cancel" | "preempt" | "progress") {
            return Err((
                400,
                format!("invalid action '{}' (expected cancel|preempt|progress)", action),
            ));
        }
        let progress_val = if action == "progress" {
            let p = obj
                .get("progress")
                .and_then(JsonVal::as_f64)
                .ok_or_else(|| (400, "missing numeric 'progress' in [0.0, 1.0]".to_string()))?;
            if !p.is_finite() || !(0.0..=1.0).contains(&p) {
                return Err((400, "progress must be finite and within [0.0, 1.0]".to_string()));
            }
            Some(p)
        } else {
            None
        };

        let target_body = self
            .brain
            .decision()
            .pending(&intent_id)
            .and_then(|p| p.intent.target_body_selection.as_ref())
            .map(|b| b.as_str().to_string());
        // Enforce owner binding when per-body HMAC auth is active (`None` target is operator-only — AUD-H10!).
        if let Some(req_bid) = authed_body_id {
            match target_body.as_deref() {
                Some(owner) if owner == req_bid => {}
                Some(owner) => {
                    return Err((
                        403,
                        format!(
                            "body '{}' cannot control intent owned by '{}'",
                            req_bid, owner
                        ),
                    ));
                }
                None => {
                    return Err((
                        403,
                        format!(
                            "body '{}' cannot control unassigned intent (operator only)",
                            req_bid
                        ),
                    ));
                }
            }
        }

        let prev_tick = self.server_tick;
        let tick = self.next_server_tick();

        let emitted: Vec<StampedEvent> = match action.as_str() {
            "cancel" => {
                let reason = obj
                    .get("reason")
                    .and_then(JsonVal::as_str)
                    .unwrap_or("operator_cancelled")
                    .to_string();
                let evs = self
                    .brain
                    .cancel_intent(tick, &intent_id, reason.clone())
                    .map_err(|e| {
                        self.server_tick = prev_tick;
                        self.server_tick_hint.store(prev_tick, Ordering::Release);
                        (404, format!("{:?}", e))
                    })?;
                if let Err(e) = self.store.append_batch(&evs) {
                    self.rollback_from_store(prev_tick);
                    return Err((500, e.detail));
                }
                self.pending_outbound_intents
                    .retain(|i| i.intent_id != intent_id);
                self.push_abort_notice(
                    intent_id.as_str().to_string(),
                    "cancel",
                    reason,
                    target_body,
                );
                self.metrics
                    .intents_cancelled
                    .fetch_add(1, Ordering::Relaxed);
                evs
            }
            "preempt" => {
                let by = obj
                    .get("preempted_by")
                    .or_else(|| obj.get("reason"))
                    .and_then(JsonVal::as_str)
                    .unwrap_or("higher_priority_interrupt")
                    .to_string();
                let evs = self
                    .brain
                    .preempt_intent(tick, &intent_id, by.clone())
                    .map_err(|e| {
                        self.server_tick = prev_tick;
                        self.server_tick_hint.store(prev_tick, Ordering::Release);
                        (404, format!("{:?}", e))
                    })?;
                if let Err(e) = self.store.append_batch(&evs) {
                    self.rollback_from_store(prev_tick);
                    return Err((500, e.detail));
                }
                self.pending_outbound_intents
                    .retain(|i| i.intent_id != intent_id);
                self.push_abort_notice(
                    intent_id.as_str().to_string(),
                    "preempt",
                    by,
                    target_body,
                );
                self.metrics
                    .intents_preempted
                    .fetch_add(1, Ordering::Relaxed);
                evs
            }
            "progress" => {
                let prog = progress_val.unwrap_or(0.0);
                let note = obj
                    .get("note")
                    .and_then(JsonVal::as_str)
                    .unwrap_or("")
                    .to_string();
                let ev = self
                    .brain
                    .report_intent_progress(tick, &intent_id, prog, note)
                    .map_err(|e| {
                        self.server_tick = prev_tick;
                        self.server_tick_hint.store(prev_tick, Ordering::Release);
                        (404, format!("{:?}", e))
                    })?;
                if let Err(e) = self.store.append_batch(std::slice::from_ref(&ev)) {
                    self.rollback_from_store(prev_tick);
                    return Err((500, e.detail));
                }
                vec![ev]
            }
            _ => unreachable!(),
        };

        self.last_activity_instant = Instant::now();
        self.record_persisted_events(emitted.len());
        Ok(format!(
            "{{\"ok\":true,\"action\":{},\"intent_id\":{},\"tick\":{},\"emitted_events\":{},\"pending_intents\":{},\"state_digest\":{}}}",
            json_escape(&action),
            json_escape(intent_id.as_str()),
            tick.0,
            emitted.len(),
            self.brain.pending_intent_count(),
            json_escape(&self.brain.state_digest_hex())
        ))
    }

    pub fn handle_body_calibration_json(&mut self, body: &str) -> Result<String, (u16, String)> {
        let val = parse_json(body).map_err(|e| (400, e))?;
        let obj = val
            .as_obj()
            .ok_or((400, "JSON body must be an object".to_string()))?;
        let body_id = req_non_empty_str(obj, "body_id")?.to_string();

        let tf = if let Some(pairs_arr) = obj.get("correspondences").and_then(JsonVal::as_arr) {
            let mut pairs = Vec::with_capacity(pairs_arr.len());
            for item in pairs_arr {
                let pm = item
                    .as_obj()
                    .ok_or((400, "each correspondence must be an object {src, dst}".to_string()))?;
                let src = parse_vec3_field(pm, "src")?;
                let dst = parse_vec3_field(pm, "dst")?;
                pairs.push((src, dst));
            }
            let est_scale = obj
                .get("estimate_scale")
                .and_then(JsonVal::as_bool)
                .unwrap_or(false);
            calibration::solve_from_correspondences(&pairs, est_scale).map_err(|e| (400, e))?
        } else {
            let translation = if obj.contains_key("translation") {
                parse_vec3_field(obj, "translation")?
            } else {
                [0.0, 0.0, 0.0]
            };
            let rpy_deg = if obj.contains_key("rotation_rpy_deg") {
                parse_vec3_field(obj, "rotation_rpy_deg")?
            } else {
                [0.0, 0.0, 0.0]
            };
            let scale = obj.get("scale").and_then(JsonVal::as_f64).unwrap_or(1.0);
            calibration::RigidTransform3D::from_rpy_translation(translation, rpy_deg, scale)
                .map_err(|e| (400, e))?
        };
        let resp = tf.to_json(&body_id);
        // Persist candidate registry BEFORE committing live memory so disk failure never diverges (`AUD-M28`)!
        let mut next_cal = self.calibration.clone();
        next_cal.set_transform(&body_id, tf);
        let cal_path = self.store.dir().join("calibrations.json");
        if let Err(e) = next_cal.save_to_path(&cal_path) {
            eprintln!("ultron-runtime: failed to persist calibrations: {}", e);
            let f = HealthFault {
                subsystem: "runtime:calibration".to_string(),
                severity: FaultSeverity::Warning,
                code: "CALIBRATION_SAVE_FAILED".to_string(),
                detail: e.clone(),
                tick: MonotonicTick(self.server_tick),
            };
            self.health.report_fault(&f);
            return Err((500, format!("failed to persist calibration: {}", e)));
        }
        self.calibration = next_cal;
        Ok(format!("{{\"ok\":true,\"calibration\":{}}}", resp))
    }

    pub fn handle_body_auth_register_json(&mut self, body: &str) -> Result<String, (u16, String)> {
        let val = parse_json(body).map_err(|e| (400, e))?;
        let obj = val
            .as_obj()
            .ok_or((400, "JSON body must be an object".to_string()))?;
        let body_id = req_non_empty_str(obj, "body_id")?;
        let secret_hex = req_non_empty_str(obj, "secret_hex")?;
        let kid = obj
            .get("kid")
            .and_then(JsonVal::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("default");
        let secret = auth::decode_hex_bytes(secret_hex)
            .ok_or((400, "secret_hex must be valid even hex".to_string()))?;
        self.body_auth
            .register_secret_with_kid(body_id, kid, secret)
            .map_err(|e| (400, e))?;
        Ok(format!(
            "{{\"ok\":true,\"body_id\":{},\"kid\":{},\"enforced\":{},\"registered_count\":{}}}",
            json_escape(body_id),
            json_escape(kid),
            self.body_auth.is_enforced(),
            self.body_auth.registered_count()
        ))
    }

    pub fn handle_body_auth_revoke(&mut self, body_id: &str) -> Result<String, (u16, String)> {
        let trimmed = body_id.trim();
        if trimmed.is_empty() || trimmed.contains('/') {
            return Err((400, "invalid body_id for revocation".to_string()));
        }
        let revoked = self.body_auth.revoke_body(trimmed).map_err(|e| (500, e))?;
        Ok(format!(
            "{{\"ok\":true,\"body_id\":{},\"revoked\":{},\"enforced\":{},\"registered_count\":{}}}",
            json_escape(trimmed),
            revoked,
            self.body_auth.is_enforced(),
            self.body_auth.registered_count()
        ))
    }

    pub fn handle_language_teach_json(&mut self, body: &str) -> Result<String, (u16, String)> {
        let val = parse_json(body).map_err(|e| (400, e))?;
        let obj = val
            .as_obj()
            .ok_or((400, "JSON body must be an object".to_string()))?;
        let tokens: Vec<String> = obj
            .get("tokens")
            .and_then(JsonVal::as_arr)
            .ok_or((400, "missing 'tokens' string array".to_string()))?
            .iter()
            .filter_map(JsonVal::as_str)
            .map(|s| s.to_string())
            .collect();
        let target_keys: Vec<String> = obj
            .get("target_keys")
            .and_then(JsonVal::as_arr)
            .ok_or((400, "missing 'target_keys' string array".to_string()))?
            .iter()
            .filter_map(JsonVal::as_str)
            .map(|s| s.to_string())
            .collect();
        let explicit = obj
            .get("explicit")
            .and_then(JsonVal::as_bool)
            .unwrap_or(false);
        if tokens.is_empty() || target_keys.is_empty() {
            return Err((400, "tokens and target_keys must both be non-empty".to_string()));
        }
        let prev_tick = self.server_tick;
        let tick = self.next_server_tick();
        let Some(ev) = self
            .brain
            .teach_lexicon_binding(tick, &tokens, &target_keys, explicit)
        else {
            self.rollback_from_store(prev_tick);
            return Err((400, "no valid normalized tokens or targets".to_string()));
        };
        if let Err(e) = self.store.append_batch(std::slice::from_ref(&ev)) {
            self.rollback_from_store(prev_tick);
            return Err((500, e.detail));
        }
        self.metrics.lexicon_teaches.fetch_add(1, Ordering::Relaxed);
        self.last_activity_instant = Instant::now();
        self.record_persisted_events(1);
        Ok(format!(
            "{{\"ok\":true,\"tick\":{},\"total_observations\":{},\"binding_count\":{},\"state_digest\":{}}}",
            tick.0,
            self.brain.lexicon().total_observations(),
            self.brain.lexicon().binding_count(),
            json_escape(&self.brain.state_digest_hex())
        ))
    }

    pub fn language_lookup_json(&self, token: &str) -> String {
        use ultron_core::lexicon::LexiconLookup;
        let syns = self
            .brain
            .lexicon()
            .synonyms_of(token, self.priors.ambiguity_margin);
        let syns_json: Vec<String> = syns.iter().map(|s| json_escape(s)).collect();
        match self.brain.resolve_token_meaning(token) {
            LexiconLookup::Unknown => format!(
                "{{\"ok\":true,\"token\":{},\"status\":\"Unknown\",\"needs_clarification\":true,\"synonyms\":[]}}",
                json_escape(token)
            ),
            LexiconLookup::Contradicted(b) => format!(
                "{{\"ok\":true,\"token\":{},\"status\":\"Contradicted\",\"needs_clarification\":true,\"target_key\":{},\"pmi_bits\":{},\"conditional_prob\":{},\"support\":{},\"confidence\":{},\"synonyms\":[]}}",
                json_escape(&b.token),
                json_escape(&b.target_key),
                json_num(b.pmi_bits),
                json_num(b.conditional_prob),
                b.support,
                json_num(b.confidence.get())
            ),
            LexiconLookup::Grounded(b) => format!(
                "{{\"ok\":true,\"token\":{},\"status\":{},\"needs_clarification\":false,\"target_key\":{},\"pmi_bits\":{},\"conditional_prob\":{},\"support\":{},\"confidence\":{},\"synonyms\":[{}]}}",
                json_escape(&b.token),
                json_escape(&format!("{:?}", b.status)),
                json_escape(&b.target_key),
                json_num(b.pmi_bits),
                json_num(b.conditional_prob),
                b.support,
                json_num(b.confidence.get()),
                syns_json.join(",")
            ),
            LexiconLookup::Ambiguous(list) => {
                let cands: Vec<String> = list
                    .iter()
                    .map(|b| {
                        format!(
                            "{{\"target_key\":{},\"status\":{},\"confidence\":{},\"pmi_bits\":{},\"support\":{}}}",
                            json_escape(&b.target_key),
                            json_escape(&format!("{:?}", b.status)),
                            json_num(b.confidence.get()),
                            json_num(b.pmi_bits),
                            b.support
                        )
                    })
                    .collect();
                format!(
                    "{{\"ok\":true,\"token\":{},\"status\":\"Ambiguous\",\"needs_clarification\":true,\"candidates\":[{}],\"synonyms\":[{}]}}",
                    json_escape(token),
                    cands.join(","),
                    syns_json.join(",")
                )
            }
        }
    }

    pub fn memory_search_json(&self, query: &str, limit: usize) -> String {
        self.metrics.memory_searches.fetch_add(1, Ordering::Relaxed);
        let hits = self.store.search_memory(query, limit);
        let items: Vec<String> = hits
            .iter()
            .map(|d| {
                format!(
                    "{{\"seq\":{},\"tick\":{},\"kind\":{},\"ref_id\":{},\"outcome_status\":{},\"snippet\":{}}}",
                    d.seq.0,
                    d.tick.0,
                    json_escape(d.kind.as_str()),
                    json_escape(&d.ref_id),
                    json_escape(&d.outcome_status),
                    json_escape(&d.snippet)
                )
            })
            .collect();
        format!(
            "{{\"ok\":true,\"query\":{},\"count\":{},\"indexed_docs\":{},\"results\":[{}]}}",
            json_escape(query),
            hits.len(),
            self.store.indexed_doc_count(),
            items.join(",")
        )
    }

    pub fn metrics_response(&self, as_json: bool) -> (String, String) {
        let snap = self.brain.world_snapshot();
        let tick = self.server_tick.max(self.brain.last_tick().0);
        let arch = self.store.archived_segment_count();
        let docs = self.store.indexed_doc_count();
        if as_json {
            (
                "application/json".to_string(),
                self.metrics
                    .to_json(snap.entities.len(), snap.open_contradiction_count(), tick, arch, docs),
            )
        } else {
            (
                "text/plain; version=0.0.4; charset=utf-8".to_string(),
                self.metrics.to_prometheus(
                    snap.entities.len(),
                    snap.open_contradiction_count(),
                    tick,
                    arch,
                    docs,
                ),
            )
        }
    }

    pub fn handle_backup_json(&mut self, body: &str) -> Result<String, (u16, String)> {
        let custom_dest = if !body.trim().is_empty() {
            let val = parse_json(body).map_err(|e| (400, e))?;
            val.as_obj()
                .and_then(|o| o.get("dest_dir").and_then(JsonVal::as_str))
                .filter(|s| !s.is_empty())
                .map(std::path::PathBuf::from)
        } else {
            None
        };
        // Persist a fresh materialized snapshot first so backup captures latest live state.
        let _ = self
            .store
            .save_snapshot(&self.priors, &self.brain)
            .map_err(|e| (500, e.detail))?;
        let dest = custom_dest.unwrap_or_else(|| {
            self.store
                .dir()
                .join("backups")
                .join(format!("backup-{}", now_ms()))
        });
        let manifest = ops::export_backup_bundle(&self.store, &dest).map_err(|e| (500, e.detail))?;
        self.metrics.backups_total.fetch_add(1, Ordering::Relaxed);
        Ok(manifest)
    }

    pub fn handle_config_reload(&mut self) -> Result<String, (u16, String)> {
        let Some(path) = self.config_path.clone() else {
            return Err((400, "no --config path configured at startup".to_string()));
        };
        let cfg = ops::RuntimeConfigFile::load(&path).map_err(|e| (400, e))?;
        let mut ignored: Vec<&str> = Vec::new();
        if cfg.bind.is_some() && cfg.bind != self.config_file.bind {
            ignored.push("bind");
        }
        if cfg.data_dir.is_some() && cfg.data_dir != self.config_file.data_dir {
            ignored.push("data_dir");
        }
        if cfg.workers.is_some() && cfg.workers != self.config_file.workers {
            ignored.push("workers");
        }
        if cfg.max_pending.is_some() && cfg.max_pending != self.config_file.max_pending {
            ignored.push("max_pending");
        }
        if cfg.tick_wake_timeout_ms.is_some()
            && cfg.tick_wake_timeout_ms != self.config_file.tick_wake_timeout_ms
        {
            ignored.push("tick_wake_timeout_ms");
        }
        if cfg.require_body_auth == false && self.body_auth.is_enforced() {
            ignored.push("require_body_auth");
        }
        let ignored_json: Vec<String> = ignored.iter().map(|k| json_escape(k)).collect();
        self.apply_runtime_config(cfg, Some(path));
        let mut effective = self.config_file.clone();
        effective.require_body_auth = self.body_auth.is_enforced();
        let json = effective.to_json();
        Ok(format!(
            "{{\"ok\":true,\"reloaded\":{},\"ignored_restart_required_keys\":[{}]}}",
            json,
            ignored_json.join(",")
        ))
    }

    pub fn run_idle_consolidation_if_due(&mut self) -> usize {
        if self.config_file.idle_consolidation_ms == 0 {
            return 0;
        }
        let idle_ms = self.last_activity_instant.elapsed().as_millis() as u64;
        let since_check_ms = self.last_consolidation_check_instant.elapsed().as_millis() as u64;
        if idle_ms < self.config_file.idle_consolidation_ms
            || since_check_ms < self.config_file.idle_consolidation_ms
        {
            return 0;
        }
        self.last_consolidation_check_instant = Instant::now();
        let tick = MonotonicTick(self.server_tick.max(self.brain.last_tick().0));
        let prev_tick = self.server_tick;
        let (_rep, evs) = self.brain.run_consolidation_if_due(tick, 0.45);
        if evs.is_empty() {
            return 0;
        }
        if let Err(e) = self.store.append_batch(&evs) {
            self.rollback_from_store(prev_tick);
            eprintln!("ultron-runtime: idle consolidation WAL append failed: {}", e.detail);
            let f = HealthFault {
                subsystem: "runtime:idle_consolidation".to_string(),
                severity: FaultSeverity::Warning,
                code: "IDLE_CONSOLIDATION_PERSIST_FAILED".to_string(),
                detail: e.detail,
                tick,
            };
            self.health.report_fault(&f);
            return 0;
        }
        if let Err(e) = self.store.flush_memory_index() {
            eprintln!("ultron-runtime: memory index flush failed: {}", e.detail);
            let f = HealthFault {
                subsystem: "runtime:memory_index".to_string(),
                severity: FaultSeverity::Warning,
                code: "MEMORY_INDEX_FLUSH_FAILED".to_string(),
                detail: e.detail,
                tick,
            };
            self.health.report_fault(&f);
        }
        self.last_activity_instant = Instant::now();
        self.metrics
            .idle_consolidations
            .fetch_add(1, Ordering::Relaxed);
        self.record_persisted_events(evs.len());
        evs.len()
    }

    pub fn handle_relation_json(&mut self, body: &str) -> Result<String, (u16, String)> {
        let val = parse_json(body).map_err(|e| (400, e))?;
        let obj = val
            .as_obj()
            .ok_or((400, "JSON body must be an object".to_string()))?;
        let from_entity = EntityId::new(req_non_empty_str(obj, "from_entity")?);
        let predicate = req_non_empty_str(obj, "predicate")?.to_string();
        let to_entity = EntityId::new(req_non_empty_str(obj, "to_entity")?);
        let is_causal = obj
            .get("is_causal")
            .and_then(JsonVal::as_bool)
            .unwrap_or(false);
        let stratum = match obj.get("stratum").and_then(JsonVal::as_str) {
            Some("SelfBodyCapability") => WorldStratum::SelfBodyCapability,
            Some("InternalEpistemicIntentional") => WorldStratum::InternalEpistemicIntentional,
            Some("ExternalEnvironment") | None => WorldStratum::ExternalEnvironment,
            Some(other) => return Err((400, format!("invalid stratum '{}'", other))),
        };
        let status = match obj.get("status").and_then(JsonVal::as_str) {
            Some("Hypothesis") | None => EpistemicStatus::Hypothesis,
            Some("Observed") => EpistemicStatus::Observed,
            Some("Inferred") => EpistemicStatus::Inferred,
            Some(other) => {
                return Err((
                    400,
                    format!(
                        "relation status '{}' rejected over HTTP (allowed: Hypothesis, Observed, Inferred)",
                        other
                    ),
                ));
            }
        };
        let conf_raw = obj
            .get("confidence")
            .and_then(JsonVal::as_f64)
            .unwrap_or(0.5);
        let confidence = Reliability::new(conf_raw)
            .map_err(|_| (400, format!("invalid confidence: {}", conf_raw)))?;
        self.relation_counter = self.relation_counter.saturating_add(1);
        let rel_id = RelationId::new(
            obj.get("relation_id")
                .and_then(JsonVal::as_str)
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("rel-{}-{}", self.brain.next_seq().0, self.relation_counter)),
        );
        let prov = ProvenanceId::new(
            obj.get("provenance")
                .and_then(JsonVal::as_str)
                .filter(|s| !s.is_empty())
                .unwrap_or(rel_id.as_str()),
        );

        let prev_tick = self.server_tick;
        let tick = self.next_server_tick();
        let ev = match self.brain.commit_world_relation(
            tick,
            rel_id.clone(),
            stratum,
            from_entity,
            predicate,
            to_entity,
            is_causal,
            status,
            confidence,
            prov,
        ) {
            Ok(v) => v,
            Err(e) => {
                self.rollback_from_store(prev_tick);
                let code = match e {
                    ultron_contracts::KernelError::DuplicateId(_) => 409,
                    _ => 400,
                };
                return Err((code, format!("{:?}", e)));
            }
        };
        if let Err(e) = self.store.append_batch(std::slice::from_ref(&ev)) {
            self.rollback_from_store(prev_tick);
            return Err((500, e.detail));
        }
        self.record_persisted_events(1);
        Ok(format!(
            "{{\"ok\":true,\"relation_id\":{},\"seq\":{},\"tick\":{},\"relations_count\":{},\"state_digest\":{}}}",
            json_escape(rel_id.as_str()),
            ev.seq.0,
            tick.0,
            self.brain.world_snapshot().relations.len(),
            json_escape(&self.brain.state_digest_hex())
        ))
    }

    pub fn handle_observe_sync(
        &mut self,
        obs: ObservationEnvelope,
        is_safety_bypass: bool,
        muted: bool,
        fps_hint: u32,
        high_stakes: bool,
    ) -> Result<String, (u16, String)> {
        if muted && !is_safety_bypass {
            return Ok(format!(
                "{{\"ok\":true,\"status\":\"dropped_muted\",\"fps_hint\":{},\"tick\":{},\"emitted_events\":0,\"outbound_intents\":[],\"faults\":[]}}",
                fps_hint, self.server_tick
            ));
        }
        let (tick, out, rt_faults) =
            self.execute_batch_with_stakes(vec![obs], &[high_stakes], Vec::new(), &[], false)?;
        let mut all_faults = out.faults.clone();
        all_faults.extend(rt_faults);
        Ok(step_output_to_json(
            tick,
            &out,
            &all_faults,
            &self.brain.state_digest_hex(),
            Some(fps_hint),
        ))
    }

    pub fn handle_step_json(
        &mut self,
        body: &str,
        flushed_obs: Vec<ObservationEnvelope>,
        flushed_stakes: Vec<bool>,
        flushed_outcomes: Vec<ActionOutcomeReport>,
        flushed_goals: Vec<FeaturePredicate>,
    ) -> Result<String, (u16, String)> {
        let mut obs_all = flushed_obs;
        let mut stakes_all = flushed_stakes;
        let mut outcomes_all = flushed_outcomes;
        let mut goals_all = flushed_goals;
        let mut budget_exhausted = false;
        let server_hint = self.server_tick.saturating_add(1);

        if !body.trim().is_empty() {
            let val = parse_json(body).map_err(|e| (400, e))?;
            let obj = val
                .as_obj()
                .ok_or((400, "JSON body must be an object".to_string()))?;
            if let Some(arr) = obj.get("observations").and_then(JsonVal::as_arr) {
                for item in arr {
                    let oobj = item
                        .as_obj()
                        .ok_or((400, "each observation must be an object".to_string()))?;
                    let (obs, _prio, _future, high_stakes) =
                        parse_observation_obj(oobj, server_hint, || self.mint_obs_id())?;
                    obs_all.push(obs);
                    stakes_all.push(high_stakes);
                }
            }
            if let Some(arr) = obj.get("outcomes").and_then(JsonVal::as_arr) {
                for item in arr {
                    let robj = item
                        .as_obj()
                        .ok_or((400, "each outcome must be an object".to_string()))?;
                    outcomes_all.push(parse_outcome_obj(robj, server_hint)?);
                }
            }
            if let Some(arr) = obj.get("goal_predicates").and_then(JsonVal::as_arr) {
                for item in arr {
                    goals_all.push(parse_feature_predicate(item)?);
                }
            }
            budget_exhausted = obj
                .get("deliberation_budget_exhausted")
                .and_then(JsonVal::as_bool)
                .unwrap_or(false);
        }

        let (tick, out, rt_faults) = self.execute_batch_with_stakes(
            obs_all,
            &stakes_all,
            outcomes_all,
            &goals_all,
            budget_exhausted,
        )?;
        let mut all_faults = out.faults.clone();
        all_faults.extend(rt_faults);
        Ok(step_output_to_json(
            tick,
            &out,
            &all_faults,
            &self.brain.state_digest_hex(),
            None,
        ))
    }

    pub fn handle_outcome_json(&mut self, body: &str) -> Result<String, (u16, String)> {
        self.handle_outcome_json_for_body(body, None)
    }

    pub fn handle_outcome_json_for_body(
        &mut self,
        body: &str,
        authed_body_id: Option<&str>,
    ) -> Result<String, (u16, String)> {
        let val = parse_json(body).map_err(|e| (400, e))?;
        let obj = val
            .as_obj()
            .ok_or((400, "JSON body must be an object".to_string()))?;
        let tick_hint = self.server_tick.saturating_add(1);
        let mode = obj
            .get("mode")
            .and_then(JsonVal::as_str)
            .unwrap_or("step");
        let rep = parse_outcome_obj(obj, tick_hint)?;
        // Enforce target_body_selection ownership & block `goal_predicates` on `/outcome` (`AUD-H09`, `AUD-H10`).
        if let Some(req_bid) = authed_body_id {
            if obj
                .get("goal_predicates")
                .and_then(JsonVal::as_arr)
                .is_some_and(|a| !a.is_empty())
            {
                return Err((
                    403,
                    "goal_predicates on /outcome require operator Bearer auth when body auth is enforced"
                        .to_string(),
                ));
            }
            match self
                .brain
                .decision()
                .pending(&rep.intent_id)
                .and_then(|p| p.intent.target_body_selection.as_ref())
                .map(|b| b.as_str())
            {
                Some(owner) if owner == req_bid => {}
                Some(owner) => {
                    return Err((
                        403,
                        format!(
                            "body '{}' cannot report outcome for intent owned by '{}'",
                            req_bid, owner
                        ),
                    ));
                }
                None => {
                    return Err((
                        403,
                        format!(
                            "body '{}' cannot report outcome for unassigned intent (operator only)",
                            req_bid
                        ),
                    ));
                }
            }
        }

        if let Some(pending) = self.brain.decision().pending(&rep.intent_id) {
            if rep.monotonic_completion_clock.0 < pending.issued_at_tick.0 {
                return Err((
                    409,
                    format!(
                        "rejected_stale_tick: outcome clock {} precedes intent issued_at_tick {}",
                        rep.monotonic_completion_clock.0, pending.issued_at_tick.0
                    ),
                ));
            }
        } else {
            let already_settled = self
                .brain
                .memory()
                .all()
                .iter()
                .any(|ep| ep.record.provenance.as_str() == rep.intent_id.as_str());
            if already_settled {
                return Err((
                    409,
                    "duplicate_already_settled: intent outcome was already recorded".to_string(),
                ));
            }
            return Err((
                409,
                "rejected_unmatched_or_expired: intent is not pending; reconcile before retrying"
                    .to_string(),
            ));
        }
        if mode == "direct" {
            let prev_tick = self.server_tick;
            let tick = self.next_server_tick();
            let domain_key = obj
                .get("domain_key")
                .and_then(JsonVal::as_str)
                .unwrap_or("autonomous");
            let observed_effect = obj.get("observed_effect").and_then(JsonVal::as_str);
            let observed_preconditions = obj
                .get("observed_preconditions")
                .and_then(JsonVal::as_arr)
                .map(|a| {
                    a.iter()
                        .filter_map(JsonVal::as_str)
                        .map(|s| s.to_string())
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            let channel_health = match obj.get("channel_health").and_then(JsonVal::as_str) {
                Some(s) => parse_channel_health(s)?,
                None => ChannelHealth::Ok,
            };
            let preconditions_all_held = obj
                .get("preconditions_all_held")
                .and_then(JsonVal::as_bool)
                .unwrap_or(true);
            let mut rep_clamped = rep;
            let mut rt_faults = Vec::new();
            if rep_clamped.monotonic_completion_clock.0 > tick.0 {
                rt_faults.push(HealthFault {
                    subsystem: "runtime:clock:outcome".to_string(),
                    severity: FaultSeverity::Warning,
                    code: "CLIENT_CLOCK_CLAMPED".to_string(),
                    detail: format!(
                        "outcome '{}' future clock {} clamped to {}",
                        rep_clamped.intent_id.as_str(),
                        rep_clamped.monotonic_completion_clock.0,
                        tick.0
                    ),
                    tick,
                });
                rep_clamped.monotonic_completion_clock = tick;
            }
            let out = match self.brain.ingest_outcome_and_learn(
                tick,
                domain_key,
                &rep_clamped,
                observed_effect,
                observed_preconditions,
                channel_health,
                preconditions_all_held,
            ) {
                Ok(v) => v,
                Err(e) => {
                    self.rollback_from_store(prev_tick);
                    return Err((400, format!("{:?}", e)));
                }
            };
            if let Err(e) = self.store.append_batch(&out.emitted_events) {
                self.rollback_from_store(prev_tick);
                return Err((500, e.detail));
            }
            self.record_faults(&rt_faults);
            self.record_faults(&out.faults);
            self.record_persisted_events(out.emitted_events.len());
            let mut all_faults = out.faults.clone();
            all_faults.extend(rt_faults);
            return Ok(step_output_to_json(
                tick,
                &out,
                &all_faults,
                &self.brain.state_digest_hex(),
                None,
            ));
        }

        let mut obs_vec = Vec::new();
        let mut obs_stakes = Vec::new();
        if let Some(arr) = obj.get("observations").and_then(JsonVal::as_arr) {
            for item in arr {
                let oobj = item
                    .as_obj()
                    .ok_or((400, "each observation must be an object".to_string()))?;
                let (obs, _, _, hs) =
                    parse_observation_obj(oobj, tick_hint, || self.mint_obs_id())?;
                obs_vec.push(obs);
                obs_stakes.push(hs);
            }
        }
        let mut goal_preds = Vec::new();
        if let Some(arr) = obj.get("goal_predicates").and_then(JsonVal::as_arr) {
            for item in arr {
                goal_preds.push(parse_feature_predicate(item)?);
            }
        }
        let (tick, out, rt_faults) =
            self.execute_batch_with_stakes(obs_vec, &obs_stakes, vec![rep], &goal_preds, false)?;
        let mut all_faults = out.faults.clone();
        all_faults.extend(rt_faults);
        Ok(step_output_to_json(
            tick,
            &out,
            &all_faults,
            &self.brain.state_digest_hex(),
            None,
        ))
    }

    pub fn handle_language_inbound_json(&mut self, body: &str) -> Result<String, (u16, String)> {
        self.handle_language_inbound_json_for_body(body, None)
    }

    pub fn handle_language_inbound_json_for_body(
        &mut self,
        body: &str,
        authed_body_id: Option<&str>,
    ) -> Result<String, (u16, String)> {
        let val = parse_json(body).map_err(|e| (400, e))?;
        let obj = val
            .as_obj()
            .ok_or((400, "JSON body must be an object".to_string()))?;
        let surface_text = req_non_empty_str(obj, "surface_text")?;
        let raw_src = obj
            .get("source_observation")
            .and_then(JsonVal::as_str)
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .unwrap_or_else(|| self.mint_obs_id());
        // Namespace peripheral `source_observation` to prevent cross-body ToM spoofing (`AUD-M31`).
        let src_obs = match authed_body_id {
            Some(bid) => {
                let prefix = format!("{}:", bid);
                if raw_src.starts_with(&prefix) {
                    raw_src
                } else {
                    format!("{}{}", prefix, raw_src)
                }
            }
            None => raw_src,
        };
        let mut candidate_propositions = Vec::new();
        if let Some(arr) = obj.get("candidate_propositions").and_then(JsonVal::as_arr) {
            for item in arr {
                let pobj = item
                    .as_obj()
                    .ok_or((400, "each candidate_proposition must be an object".to_string()))?;
                candidate_propositions.push(CandidateProposition {
                    subject_hint: pobj
                        .get("subject_hint")
                        .and_then(JsonVal::as_str)
                        .map(|s| s.to_string()),
                    predicate_hint: pobj
                        .get("predicate_hint")
                        .and_then(JsonVal::as_str)
                        .unwrap_or("")
                        .to_string(),
                    object_hint: pobj
                        .get("object_hint")
                        .and_then(JsonVal::as_str)
                        .map(|s| s.to_string()),
                    requested_effect_hint: pobj
                        .get("requested_effect_hint")
                        .and_then(JsonVal::as_str)
                        .map(|s| s.to_string()),
                    causal_why_hint: pobj
                        .get("causal_why_hint")
                        .and_then(JsonVal::as_str)
                        .map(|s| s.to_string()),
                });
            }
        }
        let ambiguity_markers = obj
            .get("ambiguity_markers")
            .and_then(JsonVal::as_arr)
            .map(|a| {
                a.iter()
                    .filter_map(JsonVal::as_str)
                    .map(|s| s.to_string())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let encoding_confidence =
            parse_opt_reliability_or_unknown(obj.get("encoding_confidence"))?;
        let is_question = obj
            .get("is_question")
            .and_then(JsonVal::as_bool)
            .unwrap_or(false);
        // External HTTP language input is ALWAYS an external claim (`AUD-M31`).
        let is_external_claim = true;

        let prev_tick = self.server_tick;
        let tick = self.next_server_tick();
        let inbound = LanguageInboundCandidate {
            source_observation: ObservationId::new(src_obs),
            surface_text: surface_text.to_string(),
            candidate_propositions,
            ambiguity_markers,
            encoding_confidence,
            is_question,
            is_external_claim,
        };
        let out = match self.brain.ingest_language_candidate(tick, &inbound) {
            Ok(v) => v,
            Err(e) => {
                self.rollback_from_store(prev_tick);
                let code = match e {
                    ultron_contracts::KernelError::DuplicateId(_) => 409,
                    _ => 400,
                };
                return Err((code, format!("{:?}", e)));
            }
        };
        if let Err(e) = self.store.append_batch(&out.emitted_events) {
            self.rollback_from_store(prev_tick);
            return Err((500, e.detail));
        }
        self.record_faults(&out.faults);
        self.record_persisted_events(out.emitted_events.len());
        self.enqueue_outbound(None, out.outbound_comm.clone());
        Ok(step_output_to_json(
            tick,
            &out,
            &out.faults,
            &self.brain.state_digest_hex(),
            None,
        ))
    }

    /// Updates a 3D entity pose (`position`, `half_extents`) in `BrainKernel`'s sparse voxel index.
    pub fn handle_spatial_pose_json(&mut self, body: &str) -> Result<String, (u16, String)> {
        let val = parse_json(body).map_err(|e| (400, e))?;
        let obj = val
            .as_obj()
            .ok_or((400, "JSON body must be an object".to_string()))?;
        let entity_id = req_non_empty_str(obj, "entity_id")?;
        let pos_arr = obj
            .get("position")
            .and_then(JsonVal::as_arr)
            .filter(|a| a.len() == 3)
            .ok_or((400, "missing 'position' [x,y,z] array".to_string()))?;
        let read_vec3 = |a: &[JsonVal]| -> Result<ultron_core::spatial::Vec3, (u16, String)> {
            let x = a[0].as_f64().ok_or((400, "non-numeric vec3 x".to_string()))?;
            let y = a[1].as_f64().ok_or((400, "non-numeric vec3 y".to_string()))?;
            let z = a[2].as_f64().ok_or((400, "non-numeric vec3 z".to_string()))?;
            if !(x.is_finite() && y.is_finite() && z.is_finite()) {
                return Err((400, "vec3 components must be finite".to_string()));
            }
            Ok(ultron_core::spatial::Vec3 { x, y, z })
        };
        let pos = read_vec3(pos_arr)?;
        let ext = match obj.get("half_extents").and_then(JsonVal::as_arr) {
            Some(a) if a.len() == 3 => read_vec3(a)?,
            Some(_) => return Err((400, "'half_extents' must have 3 elements".to_string())),
            None => ultron_core::spatial::Vec3 { x: 0.5, y: 0.5, z: 0.5 },
        };
        let prev_tick = self.server_tick;
        let tick = self.next_server_tick();
        let Some((pose, events)) =
            self.brain
                .update_spatial_pose(tick, EntityId::new(entity_id), pos, ext)
        else {
            self.server_tick = prev_tick;
            self.server_tick_hint.store(prev_tick, Ordering::Release);
            return Err((400, "spatial pose rejected (out-of-order tick, NaN, or capacity full)".to_string()));
        };
        if let Err(e) = self.store.append_batch(&events) {
            self.rollback_from_store(prev_tick);
            return Err((500, e.detail));
        }
        self.record_persisted_events(events.len());
        Ok(format!(
            "{{\"ok\":true,\"tick\":{},\"entity_id\":{},\"position\":[{},{},{}],\"velocity\":[{},{},{}],\"half_extents\":[{},{},{}],\"teleport_detected\":{},\"state_digest\":{}}}",
            tick.0,
            json_escape(entity_id),
            json_num(pose.position.x),
            json_num(pose.position.y),
            json_num(pose.position.z),
            json_num(pose.velocity.x),
            json_num(pose.velocity.y),
            json_num(pose.velocity.z),
            json_num(pose.half_extents.x),
            json_num(pose.half_extents.y),
            json_num(pose.half_extents.z),
            pose.teleport_detected,
            json_escape(&self.brain.state_digest_hex()),
        ))
    }

    /// Queries 3D line-of-sight / volumetric occlusion ("what is behind what?") and
    /// object-permanence trajectory rollout for a tracked entity.
    pub fn spatial_occlusion_json(
        &self,
        entity_id: &str,
        observer: [f64; 3],
        predict_steps: u64,
    ) -> String {
        let eid = EntityId::new(entity_id);
        let obs_v = ultron_core::spatial::Vec3::from_array(observer);
        let sp = self.brain.spatial();
        let (is_occ, blocker, score) = sp.is_occluded_from(obs_v, &eid);
        let pose_json = match sp.get(&eid) {
            Some(p) => format!(
                "{{\"position\":[{},{},{}],\"velocity\":[{},{},{}],\"half_extents\":[{},{},{}],\"observed_tick\":{},\"teleport_detected\":{}}}",
                json_num(p.position.x),
                json_num(p.position.y),
                json_num(p.position.z),
                json_num(p.velocity.x),
                json_num(p.velocity.y),
                json_num(p.velocity.z),
                json_num(p.half_extents.x),
                json_num(p.half_extents.y),
                json_num(p.half_extents.z),
                p.observed_tick.0,
                p.teleport_detected,
            ),
            None => "null".to_string(),
        };
        let traj = sp.predict_motion_trajectory(
            &eid,
            predict_steps.min(16),
            Reliability::new(0.8).unwrap_or(Reliability::ZERO),
            0.12,
        );
        let traj_json: Vec<String> = traj
            .iter()
            .map(|tp| {
                format!(
                    "{{\"tick\":{},\"position\":[{},{},{}],\"confidence\":{}}}",
                    tp.tick.0,
                    json_num(tp.position.x),
                    json_num(tp.position.y),
                    json_num(tp.position.z),
                    json_num(tp.confidence.get()),
                )
            })
            .collect();
        let blk_json = blocker
            .as_ref()
            .map(|b| json_escape(b.as_str()))
            .unwrap_or_else(|| "null".to_string());
        format!(
            "{{\"ok\":true,\"entity_id\":{},\"observer\":[{},{},{}],\"is_occluded\":{},\"blocker_entity_id\":{},\"occlusion_score\":{},\"last_pose\":{},\"predicted_trajectory\":[{}]}}",
            json_escape(entity_id),
            json_num(observer[0]),
            json_num(observer[1]),
            json_num(observer[2]),
            is_occ,
            blk_json,
            json_num(score),
            pose_json,
            traj_json.join(","),
        )
    }

    /// Queries tracked 3D entities within Euclidean `radius` via the sparse voxel index.
    pub fn spatial_radius_json(&self, center: [f64; 3], radius: f64) -> String {
        let hits = self
            .brain
            .spatial()
            .query_radius(ultron_core::spatial::Vec3::from_array(center), radius);
        let items: Vec<String> = hits
            .iter()
            .map(|(id, dist)| {
                format!(
                    "{{\"entity_id\":{},\"distance\":{}}}",
                    json_escape(id.as_str()),
                    json_num(*dist),
                )
            })
            .collect();
        format!(
            "{{\"ok\":true,\"center\":[{},{},{}],\"radius\":{},\"entities\":[{}]}}",
            json_num(center[0]),
            json_num(center[1]),
            json_num(center[2]),
            json_num(radius),
            items.join(","),
        )
    }

    pub fn handle_goals_json(&mut self, body: &str) -> Result<String, (u16, String)> {
        let val = parse_json(body).map_err(|e| (400, e))?;
        let obj = val
            .as_obj()
            .ok_or((400, "JSON body must be an object".to_string()))?;
        let action = req_non_empty_str(obj, "action")?;
        let prev_tick = self.server_tick;
        let tick = self.next_server_tick();

        let emitted_res: Result<Vec<StampedEvent>, (u16, String)> = match action {
            "propose" => (|| {
                let gid = GoalId::new(req_non_empty_str(obj, "goal_id")?);
                let origin = match obj.get("origin").and_then(JsonVal::as_str) {
                    Some(s) => parse_goal_origin(s)?,
                    None => GoalOrigin::ExtrinsicDirective,
                };
                let summary = req_non_empty_str(obj, "summary")?.to_string();
                let why_matters = obj
                    .get("why_matters")
                    .and_then(JsonVal::as_str)
                    .unwrap_or("")
                    .to_string();
                let mut success_criteria = obj
                    .get("success_criteria")
                    .and_then(JsonVal::as_str)
                    .unwrap_or("")
                    .to_string();
                if let Some(arr) = obj.get("predicates").and_then(JsonVal::as_arr) {
                    let mut clauses = Vec::with_capacity(arr.len());
                    for item in arr {
                        let pred = parse_feature_predicate(item)?;
                        let entity_id = item
                            .as_obj()
                            .and_then(|o| o.get("entity_id"))
                            .and_then(JsonVal::as_str)
                            .filter(|s| !s.is_empty())
                            .map(|s| s.to_string());
                        clauses.push(
                            ultron_contracts::GoalCriterion {
                                entity_id,
                                predicate: pred,
                            }
                            .encode_clause(),
                        );
                    }
                    if !clauses.is_empty() {
                        let joined = clauses.join(" && ");
                        if success_criteria.trim().is_empty() {
                            success_criteria = joined;
                        } else {
                            success_criteria = format!("{} && {}", success_criteria.trim(), joined);
                        }
                    }
                }
                let preconditions = obj
                    .get("preconditions")
                    .and_then(JsonVal::as_arr)
                    .map(|a| {
                        a.iter()
                            .filter_map(JsonVal::as_str)
                            .map(|s| s.to_string())
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default();
                let rationale = obj
                    .get("rationale")
                    .and_then(JsonVal::as_str)
                    .unwrap_or("")
                    .to_string();
                let ev = self
                    .brain
                    .propose_goal(
                        tick,
                        gid,
                        origin,
                        summary,
                        why_matters,
                        success_criteria,
                        preconditions,
                        rationale,
                    )
                    .map_err(|e| (400, format!("{:?}", e)))?;
                Ok(vec![ev])
            })(),
            "transition" => (|| {
                let gid = GoalId::new(req_non_empty_str(obj, "goal_id")?);
                let state = parse_goal_state(req_non_empty_str(obj, "state")?)?;
                let rationale = obj
                    .get("rationale")
                    .and_then(JsonVal::as_str)
                    .unwrap_or("")
                    .to_string();
                let verified_obs = obj
                    .get("verified_by_observation")
                    .and_then(JsonVal::as_str)
                    .filter(|s| !s.is_empty())
                    .map(ObservationId::new);
                let ev = self
                    .brain
                    .transition_goal(tick, &gid, state, rationale, verified_obs)
                    .map_err(|e| (400, format!("{:?}", e)))?;
                Ok(vec![ev])
            })(),
            "push_interrupt" => (|| {
                let parent = GoalId::new(req_non_empty_str(obj, "parent_goal_id")?);
                let interrupt = GoalId::new(req_non_empty_str(obj, "interrupt_goal_id")?);
                self.brain
                    .push_interrupt_goal(tick, &parent, &interrupt)
                    .map_err(|e| (400, format!("{:?}", e)))
            })(),
            "pop_resume" => self
                .brain
                .pop_and_resume_goal(tick)
                .map_err(|e| (400, format!("{:?}", e))),
            "arbitrate" => (|| {
                let arr = obj
                    .get("claims")
                    .and_then(JsonVal::as_arr)
                    .ok_or((400, "missing 'claims' array".to_string()))?;
                let mut claims = Vec::with_capacity(arr.len());
                for item in arr {
                    let cobj = item
                        .as_obj()
                        .ok_or((400, "each claim must be an object".to_string()))?;
                    claims.push(ResourceClaim {
                        goal_id: GoalId::new(req_non_empty_str(cobj, "goal_id")?),
                        resource_key: req_non_empty_str(cobj, "resource_key")?.to_string(),
                        priority: cobj
                            .get("priority")
                            .and_then(JsonVal::as_f64)
                            .unwrap_or(0.5),
                    });
                }
                Ok(self.brain.arbitrate_goal_resources(tick, &claims))
            })(),
            other => Err((400, format!("unknown goal action '{}'", other))),
        };
        let emitted = match emitted_res {
            Ok(v) => v,
            Err(e) => {
                self.rollback_from_store(prev_tick);
                return Err(e);
            }
        };
        if let Err(e) = self.store.append_batch(&emitted) {
            self.rollback_from_store(prev_tick);
            return Err((500, e.detail));
        }
        self.record_persisted_events(emitted.len());
        Ok(format!(
            "{{\"ok\":true,\"action\":{},\"tick\":{},\"emitted_events\":{},\"interrupt_stack_depth\":{},\"state_digest\":{}}}",
            json_escape(action),
            tick.0,
            emitted.len(),
            self.brain.goals().stack_depth(),
            json_escape(&self.brain.state_digest_hex())
        ))
    }

    pub fn handle_contradiction_resolve_json(&mut self, body: &str) -> Result<String, (u16, String)> {
        let val = parse_json(body).map_err(|e| (400, e))?;
        let obj = val
            .as_obj()
            .ok_or((400, "JSON body must be an object".to_string()))?;
        let cid = req_non_empty_str(obj, "contradiction_id")?;
        let winning_is_incoming = obj
            .get("winning_is_incoming")
            .and_then(JsonVal::as_bool)
            .ok_or((400, "missing boolean 'winning_is_incoming'".to_string()))?;
        let rationale = obj
            .get("rationale")
            .and_then(JsonVal::as_str)
            .unwrap_or("explicit_operator_resolution")
            .to_string();
        let prev_tick = self.server_tick;
        let tick = self.next_server_tick();
        let ev = match self
            .brain
            .resolve_contradiction(tick, cid, winning_is_incoming, rationale)
        {
            Ok(v) => v,
            Err(e) => {
                self.rollback_from_store(prev_tick);
                let code = match e {
                    ultron_contracts::KernelError::DuplicateId(_) => 409,
                    _ => 400,
                };
                return Err((code, format!("{:?}", e)));
            }
        };
        if let Err(e) = self.store.append_batch(std::slice::from_ref(&ev)) {
            self.rollback_from_store(prev_tick);
            return Err((500, e.detail));
        }
        self.record_persisted_events(1);
        Ok(format!(
            "{{\"ok\":true,\"contradiction_id\":{},\"winning_is_incoming\":{},\"seq\":{},\"tick\":{},\"open_contradictions\":{},\"state_digest\":{}}}",
            json_escape(cid),
            winning_is_incoming,
            ev.seq.0,
            tick.0,
            self.brain.world_snapshot().open_contradiction_count(),
            json_escape(&self.brain.state_digest_hex())
        ))
    }

    pub fn handle_decision_json(&mut self, body: &str) -> Result<String, (u16, String)> {
        let val = parse_json(body).map_err(|e| (400, e))?;
        let obj = val
            .as_obj()
            .ok_or((400, "JSON body must be an object".to_string()))?;
        let action = req_non_empty_str(obj, "action")?;

        match action {
            "plan_multi_step" | "plan_hierarchical" => {
                let initial = obj
                    .get("initial_features")
                    .map(parse_feature_map_val)
                    .transpose()?
                    .unwrap_or_else(|| self.brain.last_observed_features().clone());
                let available_actions: Vec<String> = obj
                    .get("available_actions")
                    .and_then(JsonVal::as_arr)
                    .map(|a| {
                        a.iter()
                            .filter_map(JsonVal::as_str)
                            .map(|s| s.to_string())
                            .collect()
                    })
                    .unwrap_or_default();
                let mut goal_preds = Vec::new();
                if let Some(arr) = obj.get("goal_predicates").and_then(JsonVal::as_arr) {
                    for item in arr {
                        goal_preds.push(parse_feature_predicate(item)?);
                    }
                }
                let max_depth = obj
                    .get("max_depth")
                    .and_then(JsonVal::as_u64)
                    .unwrap_or(5)
                    .min(12) as usize;
                let beam_width = obj
                    .get("beam_width")
                    .and_then(JsonVal::as_u64)
                    .unwrap_or(8)
                    .min(64) as usize;
                let max_nodes = obj
                    .get("max_expanded_nodes")
                    .and_then(JsonVal::as_u64)
                    .unwrap_or(64)
                    .min(512) as usize;
                let hop_decay = obj
                    .get("hop_decay_rate")
                    .and_then(JsonVal::as_f64)
                    .unwrap_or(0.05);

                let plan = if action == "plan_hierarchical" {
                    self.brain.plan_goal_hierarchical(
                        &initial,
                        &available_actions,
                        &goal_preds,
                        max_depth,
                        beam_width,
                        max_nodes,
                        hop_decay,
                    )
                } else {
                    self.brain.plan_goal_multi_step(
                        &initial,
                        &available_actions,
                        &goal_preds,
                        max_depth,
                        beam_width,
                        max_nodes,
                        hop_decay,
                    )
                };
                let plan_json = match plan {
                    Some(p) => {
                        let steps: Vec<String> = p
                            .steps
                            .iter()
                            .map(|s| {
                                format!(
                                    "{{\"action\":{},\"principle_id\":{},\"expected_effect\":{},\"step_confidence\":{}}}",
                                    json_escape(&s.action),
                                    json_escape(&s.principle_id),
                                    json_escape(&s.expected_effect),
                                    json_num(s.step_confidence.get())
                                )
                            })
                            .collect();
                        format!(
                            "{{\"goal_reached\":{},\"joint_confidence\":{},\"steps\":[{}]}}",
                            p.goal_reached,
                            json_num(p.joint_confidence.get()),
                            steps.join(",")
                        )
                    }
                    None => "null".to_string(),
                };
                Ok(format!(
                    "{{\"ok\":true,\"action\":{},\"plan\":{}}}",
                    json_escape(action),
                    plan_json
                ))
            }
            "decide" => {
                let parent_goal = obj
                    .get("parent_goal_id")
                    .and_then(JsonVal::as_str)
                    .filter(|s| !s.is_empty())
                    .map(GoalId::new);
                let domain_key = obj
                    .get("domain_key")
                    .and_then(JsonVal::as_str)
                    .unwrap_or("autonomous");
                let ambiguity = obj
                    .get("ambiguity_requires_clarification")
                    .and_then(JsonVal::as_bool)
                    .unwrap_or(false);
                let budget_exhausted = obj
                    .get("deliberation_budget_exhausted")
                    .and_then(JsonVal::as_bool)
                    .unwrap_or(false);
                let max_horizon = obj
                    .get("max_horizon_depth")
                    .and_then(JsonVal::as_u32)
                    .unwrap_or(4);
                let depth_decay = obj
                    .get("depth_decay_rate")
                    .and_then(JsonVal::as_f64)
                    .unwrap_or(0.08);
                let cands_arr = obj
                    .get("candidates")
                    .and_then(JsonVal::as_arr)
                    .ok_or((400, "missing 'candidates' array".to_string()))?;
                let mut candidates = Vec::with_capacity(cands_arr.len());
                let world_snap = self.brain.world_snapshot();
                for item in cands_arr {
                    let mut cand = parse_action_candidate(
                        item,
                        self.brain.last_observed_features(),
                    )?;
                    // Never trust caller-supplied `reversibility` (`AUD-C03`): enforce worst-case
                    // registered `ActuationPrimitive.reversibility` (unknown primitive stays caller-checked only
                    // if no body advertises it AND never downgrades an advertised Irreversible/Partial primitive!).
                    if let Some(ref req_prim) = cand.required_primitive {
                        let worst_reg = world_snap
                            .bodies
                            .values()
                            .filter_map(|b| b.primitive_meta.get(req_prim).map(|(r, _)| *r))
                            .max_by_key(|r| match r {
                                ReversibilityClass::Reversible => 0u8,
                                ReversibilityClass::PartiallyReversible => 1u8,
                                ReversibilityClass::Irreversible => 2u8,
                            });
                        if let Some(reg_rev) = worst_reg {
                            let rank = |r: ReversibilityClass| match r {
                                ReversibilityClass::Reversible => 0u8,
                                ReversibilityClass::PartiallyReversible => 1u8,
                                ReversibilityClass::Irreversible => 2u8,
                            };
                            if rank(reg_rev) > rank(cand.reversibility) {
                                cand.reversibility = reg_rev;
                            }
                        } else if cand.reversibility == ReversibilityClass::Reversible && !cand.is_epistemic_probe {
                            // Unregistered non-probe actuation cannot claim Reversible to bypass 0.75 floor!
                            cand.reversibility = ReversibilityClass::PartiallyReversible;
                        }
                    } else if cand.is_epistemic_probe && !cand.is_wait_inaction {
                        // Fail closed (`AUD-R11`): never bypass the 0.75 commit floor via an unbound probe!
                        cand.is_epistemic_probe = false;
                        if cand.reversibility == ReversibilityClass::Reversible {
                            cand.reversibility = ReversibilityClass::PartiallyReversible;
                        }
                    }
                    candidates.push(cand);
                }
                let prev_tick = self.server_tick;
                let tick = self.next_server_tick();
                let (dec_out, step_out) = self.brain.deliberate_and_decide(
                    tick,
                    parent_goal,
                    domain_key,
                    &candidates,
                    ambiguity,
                    budget_exhausted,
                    max_horizon,
                    depth_decay,
                );
                if let Err(e) = self.store.append_batch(&step_out.emitted_events) {
                    self.rollback_from_store(prev_tick);
                    return Err((500, e.detail));
                }
                self.record_persisted_events(step_out.emitted_events.len());
                self.enqueue_outbound(
                    step_out.outbound_intents.iter().cloned(),
                    step_out.outbound_comm.clone(),
                );
                let rejected: Vec<String> = dec_out
                    .rejected_alternatives
                    .iter()
                    .map(|(a, r)| {
                        format!(
                            "{{\"action\":{},\"reason\":{}}}",
                            json_escape(a),
                            json_escape(r)
                        )
                    })
                    .collect();
                let intents: Vec<String> = step_out
                    .outbound_intents
                    .iter()
                    .map(action_intent_to_json)
                    .collect();
                Ok(format!(
                    "{{\"ok\":true,\"tick\":{},\"decision_id\":{},\"regime\":{},\"rationale\":{},\"outbound_intents\":[{}],\"rejected_alternatives\":[{}],\"outbound_comm\":{},\"state_digest\":{}}}",
                    tick.0,
                    json_escape(&dec_out.decision_id),
                    json_escape(&format!("{:?}", dec_out.regime)),
                    json_escape(&dec_out.rationale),
                    intents.join(","),
                    rejected.join(","),
                    step_out
                        .outbound_comm
                        .as_ref()
                        .map(outbound_comm_to_json)
                        .unwrap_or_else(|| "null".to_string()),
                    json_escape(&self.brain.state_digest_hex())
                ))
            }
            other => Err((400, format!("unknown decision action '{}'", other))),
        }
    }

    /// Strict RFC 2104 HMAC-SHA256 authenticated identity update ONLY.
    /// `update_identity_component` and `configure_creator_secret` are intentionally NEVER exposed.
    pub fn handle_identity_authenticated_json(&mut self, body: &str) -> Result<String, (u16, String)> {
        let val = parse_json(body).map_err(|e| (400, e))?;
        let obj = val
            .as_obj()
            .ok_or((400, "JSON body must be an object".to_string()))?;

        let nonce = match obj.get("nonce") {
            Some(JsonVal::Str(s)) => s
                .parse::<u64>()
                .map_err(|_| (400, format!("invalid string 'nonce': '{}'", s)))?,
            Some(v) => v
                .as_u64()
                .ok_or((400, "missing or invalid integer 'nonce'".to_string()))?,
            None => return Err((400, "missing 'nonce'".to_string())),
        };
        let mac_hex = req_non_empty_str(obj, "mac_hex")?;
        let mac = decode_hex_32(mac_hex)?;
        let component = parse_identity_component(req_non_empty_str(obj, "component")?)?;
        let key = req_non_empty_str(obj, "key")?.to_string();
        let value = req_non_empty_str(obj, "value")?.to_string();
        let evidence_count = obj
            .get("evidence_count")
            .and_then(JsonVal::as_u32)
            .ok_or((400, "missing or invalid 'evidence_count'".to_string()))?;
        let conf_raw = obj
            .get("confidence")
            .and_then(JsonVal::as_f64)
            .ok_or((400, "missing or invalid 'confidence'".to_string()))?;
        let confidence = Reliability::new(conf_raw)
            .map_err(|_| (400, format!("invalid 'confidence': {}", conf_raw)))?;
        let provenance = ProvenanceId::new(req_non_empty_str(obj, "provenance")?);

        let prev_tick = self.server_tick;
        let tick = self.next_server_tick();
        let evs = match self.brain.update_identity_authenticated(
            tick,
            nonce,
            &mac,
            component,
            key,
            value,
            evidence_count,
            confidence,
            provenance,
        ) {
            Ok(v) => v,
            Err(e) => {
                self.server_tick = prev_tick;
                self.server_tick_hint.store(prev_tick, Ordering::Release);
                return Err((403, format!("{:?}", e)));
            }
        };
        if let Err(e) = self.store.append_batch(&evs) {
            self.rollback_from_store(prev_tick);
            return Err((500, e.detail));
        }
        self.record_persisted_events(evs.len());
        Ok(format!(
            "{{\"ok\":true,\"tick\":{},\"nonce\":{},\"emitted_events\":{},\"state_digest\":{}}}",
            tick.0,
            nonce,
            evs.len(),
            json_escape(&self.brain.state_digest_hex())
        ))
    }

    pub fn handle_silent_step(&mut self) -> Result<String, (u16, String)> {
        self.handle_step_json("", Vec::new(), Vec::new(), Vec::new(), Vec::new())
    }

    /// Shared auto-checkpoint hook called across ALL mutating routes (M3, M4).
    /// Logs faults loudly and backs off by `checkpoint_every_events` on persistent disk errors.
    fn record_persisted_events(&mut self, count: usize) {
        if count == 0 {
            return;
        }
        self.events_since_checkpoint = self.events_since_checkpoint.saturating_add(count as u64);
        let threshold = self.config_file.checkpoint_every_events;
        if threshold == 0 || self.events_since_checkpoint < threshold {
            return;
        }
        if let Some(failed_at) = self.auto_checkpoint_failed_at_count {
            if self.events_since_checkpoint < failed_at.saturating_add(threshold) {
                return;
            }
        }
        if let Err((_code, msg)) = self.handle_checkpoint() {
            self.auto_checkpoint_failed_at_count = Some(self.events_since_checkpoint);
            eprintln!("ultron-runtime: auto-checkpoint failed: {}", msg);
            let f = HealthFault {
                subsystem: "runtime:checkpoint".to_string(),
                severity: FaultSeverity::Critical,
                code: "AUTO_CHECKPOINT_FAILED".to_string(),
                detail: msg,
                tick: MonotonicTick(self.server_tick),
            };
            self.health.report_fault(&f);
        }
    }

    pub fn handle_checkpoint(&mut self) -> Result<String, (u16, String)> {
        let snap = self
            .store
            .save_snapshot_and_compact(&self.priors, &self.brain)
            .map_err(|e| (500, e.detail))?;
        self.events_since_checkpoint = 0;
        self.auto_checkpoint_failed_at_count = None;
        self.metrics
            .checkpoints_total
            .fetch_add(1, Ordering::Relaxed);
        Ok(format!(
            "{{\"ok\":true,\"created_at_seq\":{},\"created_at_tick\":{},\"materialized\":{},\"archived_segments\":{},\"indexed_docs\":{},\"state_digest\":{}}}",
            snap.created_at_seq.0,
            snap.created_at_tick.0,
            snap.is_materialized,
            self.store.archived_segment_count(),
            self.store.indexed_doc_count(),
            json_escape(&snap.state_digest_hex)
        ))
    }
}

/// Handle returned by `spawn_runtime_server` so tests and host callers can stop cleanly.
pub struct RunningServer {
    runtime: Arc<Mutex<UltronRuntime>>,
    shutdown: Arc<AtomicBool>,
    inbox: SharedInbox,
    tick_thread: Option<thread::JoinHandle<()>>,
    workers: Vec<thread::JoinHandle<()>>,
}

impl RunningServer {
    pub fn signal_shutdown(&self) {
        self.shutdown.store(true, Ordering::Release);
    }

    /// Graceful drain order (H4): join HTTP workers FIRST so no `202 Accepted` item can
    /// enter `inbox` after `tick_thread` exits, then drain `inbox` on `tick_thread`, then
    /// run ONE final checkpoint logging any error.
    pub fn join(mut self) {
        self.signal_shutdown();
        for w in self.workers.drain(..) {
            let _ = w.join();
        }
        if let Ok(mut g) = self.inbox.0.lock() {
            g.shutdown = true;
            self.inbox.1.notify_all();
        }
        if let Some(h) = self.tick_thread.take() {
            let _ = h.join();
        }
        if let Ok(mut rt) = self.runtime.lock() {
            if let Err((_c, msg)) = rt.handle_checkpoint() {
                eprintln!("ultron-runtime: shutdown checkpoint failed: {}", msg);
                let f = HealthFault {
                    subsystem: "runtime:shutdown".to_string(),
                    severity: FaultSeverity::Critical,
                    code: "SHUTDOWN_CHECKPOINT_FAILED".to_string(),
                    detail: msg,
                    tick: MonotonicTick(rt.server_tick),
                };
                rt.health.report_fault(&f);
            }
        }
    }
}

/// Spawns the dedicated batched tick/WAL writer thread + fixed bounded HTTP worker pool.
/// Zero unbounded `thread::spawn` per socket!
pub fn serve_listener(
    listener: TcpListener,
    runtime: Arc<Mutex<UltronRuntime>>,
    api_token: Option<String>,
) -> std::io::Result<()> {
    serve_listener_with_config(
        listener,
        runtime,
        ServerConfig {
            api_token,
            ..ServerConfig::default()
        },
    )
}

pub fn serve_listener_with_config(
    listener: TcpListener,
    runtime: Arc<Mutex<UltronRuntime>>,
    config: ServerConfig,
) -> std::io::Result<()> {
    let (inbox, tick_hint) = {
        let rt = runtime
            .lock()
            .map_err(|_| std::io::Error::other("runtime lock poisoned"))?;
        (rt.shared_inbox(), rt.server_tick_hint())
    };
    let shutdown = {
        let rt = runtime
            .lock()
            .map_err(|_| std::io::Error::other("runtime lock poisoned"))?;
        rt.shutdown_flag()
    };
    let worker_count = config.worker_threads.max(1);
    let max_pending = config.max_pending_connections.max(1);
    let wake_timeout = Duration::from_millis(config.tick_wake_timeout_ms.max(5));
    // Scale long-poll waiter cap dynamically to worker pool size (`AUD-M29`) so `/health` never starves!
    if let Ok(mut rt) = runtime.lock() {
        rt.max_long_poll_waiters = if worker_count <= 1 {
            1
        } else {
            (worker_count / 2).max(1).min(worker_count - 1)
        };
    }
    let _ = listener.set_nonblocking(true);

    // Dedicated single-writer tick/WAL coordinator thread (wakes <50 ms on Condvar!).
    let tick_rt = Arc::clone(&runtime);
    let tick_inbox = Arc::clone(&inbox);
    let tick_stop = Arc::clone(&shutdown);
    let tick_thread = thread::spawn(move || {
        tick_coordinator_loop(tick_rt, tick_inbox, tick_stop, wake_timeout);
    });

    // Fixed bounded HTTP worker pool + bounded job queue (returns `429` on saturation!).
    let jobs: Arc<(Mutex<VecDeque<TcpStream>>, Condvar)> =
        Arc::new((Mutex::new(VecDeque::with_capacity(max_pending)), Condvar::new()));
    let mut workers = Vec::with_capacity(worker_count);
    for _ in 0..worker_count {
        let w_jobs = Arc::clone(&jobs);
        let w_rt = Arc::clone(&runtime);
        let w_inbox = Arc::clone(&inbox);
        let w_hint = Arc::clone(&tick_hint);
        let w_tok = config.api_token.clone();
        let w_stop = Arc::clone(&shutdown);
        workers.push(thread::spawn(move || {
            loop {
                let stream = {
                    let Ok(mut q) = w_jobs.0.lock() else {
                        break;
                    };
                    while q.is_empty() && !w_stop.load(Ordering::Acquire) {
                        let Ok((ng, _)) = w_jobs.1.wait_timeout(q, Duration::from_millis(25)) else {
                            return;
                        };
                        q = ng;
                    }
                    if w_stop.load(Ordering::Acquire) && q.is_empty() {
                        break;
                    }
                    q.pop_front()
                };
                if let Some(s) = stream {
                    let _ = s.set_nonblocking(false);
                    let _ = handle_connection_with_inbox(
                        s,
                        &w_rt,
                        &w_inbox,
                        &w_hint,
                        w_tok.as_deref(),
                    );
                }
            }
        }));
    }

    while !shutdown.load(Ordering::Acquire) {
        match listener.accept() {
            Ok((stream, _)) => {
                dispatch_or_reject_429(&jobs, max_pending, stream);
            }
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(5));
            }
            Err(_) => {
                thread::sleep(Duration::from_millis(10));
            }
        }
    }

    // Graceful drain order (H4): stop workers FIRST, then wake & join tick_thread so all
    // `202 Accepted` items drain before ONE final checkpoint.
    shutdown.store(true, Ordering::Release);
    jobs.1.notify_all();
    for w in workers {
        let _ = w.join();
    }
    if let Ok(mut g) = inbox.0.lock() {
        g.shutdown = true;
        inbox.1.notify_all();
    }
    let _ = tick_thread.join();
    if let Ok(mut rt) = runtime.lock() {
        if let Err((_c, msg)) = rt.handle_checkpoint() {
            eprintln!("ultron-runtime: shutdown checkpoint failed: {}", msg);
            let f = HealthFault {
                subsystem: "runtime:shutdown".to_string(),
                severity: FaultSeverity::Critical,
                code: "SHUTDOWN_CHECKPOINT_FAILED".to_string(),
                detail: msg,
                tick: MonotonicTick(rt.server_tick),
            };
            rt.health.report_fault(&f);
        }
    }
    Ok(())
}

/// Non-blocking starter variant returning a `RunningServer` handle for clean test teardown.
pub fn spawn_runtime_server(
    listener: TcpListener,
    runtime: Arc<Mutex<UltronRuntime>>,
    config: ServerConfig,
) -> std::io::Result<(RunningServer, thread::JoinHandle<()>)> {
    let (inbox, tick_hint, shutdown) = {
        let rt = runtime
            .lock()
            .map_err(|_| std::io::Error::other("runtime lock poisoned"))?;
        (rt.shared_inbox(), rt.server_tick_hint(), rt.shutdown_flag())
    };
    let worker_count = config.worker_threads.max(1);
    let max_pending = config.max_pending_connections.max(1);
    let wake_timeout = Duration::from_millis(config.tick_wake_timeout_ms.max(5));
    // Scale long-poll waiter cap dynamically to worker pool size (`AUD-M29`) so `/health` never starves!
    if let Ok(mut rt) = runtime.lock() {
        rt.max_long_poll_waiters = if worker_count <= 1 {
            1
        } else {
            (worker_count / 2).max(1).min(worker_count - 1)
        };
    }
    let _ = listener.set_nonblocking(true);

    let tick_rt = Arc::clone(&runtime);
    let tick_inbox = Arc::clone(&inbox);
    let tick_stop = Arc::clone(&shutdown);
    let tick_thread = thread::spawn(move || {
        tick_coordinator_loop(tick_rt, tick_inbox, tick_stop, wake_timeout);
    });

    let jobs: Arc<(Mutex<VecDeque<TcpStream>>, Condvar)> =
        Arc::new((Mutex::new(VecDeque::with_capacity(max_pending)), Condvar::new()));
    let mut workers = Vec::with_capacity(worker_count);
    for _ in 0..worker_count {
        let w_jobs = Arc::clone(&jobs);
        let w_rt = Arc::clone(&runtime);
        let w_inbox = Arc::clone(&inbox);
        let w_hint = Arc::clone(&tick_hint);
        let w_tok = config.api_token.clone();
        let w_stop = Arc::clone(&shutdown);
        workers.push(thread::spawn(move || {
            loop {
                let stream = {
                    let Ok(mut q) = w_jobs.0.lock() else {
                        break;
                    };
                    while q.is_empty() && !w_stop.load(Ordering::Acquire) {
                        let Ok((ng, _)) = w_jobs.1.wait_timeout(q, Duration::from_millis(25)) else {
                            return;
                        };
                        q = ng;
                    }
                    if w_stop.load(Ordering::Acquire) && q.is_empty() {
                        break;
                    }
                    q.pop_front()
                };
                if let Some(s) = stream {
                    let _ = s.set_nonblocking(false);
                    let _ = handle_connection_with_inbox(
                        s,
                        &w_rt,
                        &w_inbox,
                        &w_hint,
                        w_tok.as_deref(),
                    );
                }
            }
        }));
    }

    let acc_stop = Arc::clone(&shutdown);
    let acc_jobs = Arc::clone(&jobs);
    let accept_handle = thread::spawn(move || {
        while !acc_stop.load(Ordering::Acquire) {
            match listener.accept() {
                Ok((stream, _)) => {
                    dispatch_or_reject_429(&acc_jobs, max_pending, stream);
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(2));
                }
                Err(_) => {
                    thread::sleep(Duration::from_millis(5));
                }
            }
        }
        acc_jobs.1.notify_all();
    });

    Ok((
        RunningServer {
            runtime,
            shutdown,
            inbox,
            tick_thread: Some(tick_thread),
            workers,
        },
        accept_handle,
    ))
}

fn dispatch_or_reject_429(
    jobs: &Arc<(Mutex<VecDeque<TcpStream>>, Condvar)>,
    max_pending: usize,
    mut stream: TcpStream,
) {
    let rejected = match jobs.0.lock() {
        Ok(mut q) => {
            if q.len() >= max_pending {
                true
            } else {
                q.push_back(stream);
                jobs.1.notify_one();
                return;
            }
        }
        Err(_) => true,
    };
    if rejected {
        let _ = stream.set_nonblocking(false);
        let _ = stream.set_write_timeout(Some(Duration::from_millis(500)));
        let _ = write_json_response(
            &mut stream,
            429,
            "{\"error\":\"server_overloaded_try_again\"}",
        );
    }
}

fn tick_coordinator_loop(
    runtime: Arc<Mutex<UltronRuntime>>,
    inbox: SharedInbox,
    shutdown: Arc<AtomicBool>,
    wake_timeout: Duration,
) {
    let mut backoff_ms = 0u64;
    loop {
        if backoff_ms > 0 && !shutdown.load(Ordering::Acquire) {
            thread::sleep(Duration::from_millis(backoff_ms));
        }
        let (obs_batch, stakes_batch, out_batch, goals, wd_faults, should_exit) = {
            let Ok(mut guard) = inbox.0.lock() else {
                break;
            };
            if !guard.has_pending() && !guard.shutdown && !shutdown.load(Ordering::Acquire) {
                let Ok((ng, _)) = inbox.1.wait_timeout(guard, wake_timeout) else {
                    break;
                };
                guard = ng;
            }
            let (o, hs, r, g) = guard.drain_batch();
            let faults = guard.sweep_watchdogs(now_ms());
            // Exit strictly after workers finish & set `guard.shutdown = true` so `202 Accepted` items drain (`AUD-H12`)!
            let exit = guard.shutdown && !guard.has_pending();
            (o, hs, r, g, faults, exit)
        };

        if !obs_batch.is_empty() || !out_batch.is_empty() || !wd_faults.is_empty() {
            let mut retry_batch: Option<(Vec<ObservationEnvelope>, Vec<bool>, Vec<ActionOutcomeReport>)> = None;
            if let Ok(mut rt) = runtime.lock() {
                if !wd_faults.is_empty() {
                    rt.record_watchdog_faults(wd_faults);
                }
                if !obs_batch.is_empty() || !out_batch.is_empty() {
                    match rt.execute_batch_with_stakes(
                        obs_batch.clone(),
                        &stakes_batch,
                        out_batch.clone(),
                        &goals,
                        false,
                    ) {
                        Ok((_tick, out, _rt_faults)) => {
                            rt.queue_background_outputs(&out);
                            backoff_ms = 0;
                        }
                        Err((code, msg)) => {
                            let f = HealthFault {
                                subsystem: "runtime:tick_writer".to_string(),
                                severity: FaultSeverity::Critical,
                                code: format!("BATCH_COMMIT_ERR_{}", code),
                                detail: msg,
                                tick: MonotonicTick(rt.server_tick),
                            };
                            rt.record_watchdog_faults(vec![f]);
                            retry_batch = Some((obs_batch, stakes_batch, out_batch));
                            backoff_ms = if backoff_ms == 0 { 50 } else { (backoff_ms * 2).min(1000) };
                        }
                    }
                }
            } else if !obs_batch.is_empty() || !out_batch.is_empty() {
                retry_batch = Some((obs_batch, stakes_batch, out_batch));
                backoff_ms = 50;
            }
            // Re-queue failed/poisoned drained items preserving priority (`AUD-R05`) so 202-accepted data isn't lost!
            if let Some((ro, rs, rr)) = retry_batch {
                if let Ok(mut g) = inbox.0.lock() {
                    for rep in rr {
                        let _ = g.admit_outcome(rep);
                    }
                    for (ob, hs) in ro.into_iter().zip(rs.into_iter()) {
                        let prio = if is_safety_critical_observation(&ob, MsgPriority::Normal) {
                            MsgPriority::Critical
                        } else {
                            MsgPriority::Normal
                        };
                        let _ = g.admit_observation_with_stakes(ob, prio, now_ms(), false, hs);
                    }
                }
            }
        } else if !should_exit {
            let critical_waiting = inbox
                .0
                .lock()
                .ok()
                .is_some_and(|g| g.has_critical_pending());
            let any_waiting = inbox.0.lock().ok().is_some_and(|g| g.has_pending());
            if critical_waiting {
                if let Ok(rt) = runtime.lock() {
                    rt.metrics
                        .idle_preemptions
                        .fetch_add(1, Ordering::Relaxed);
                }
            } else if !any_waiting {
                if let Ok(mut rt) = runtime.lock() {
                    let _ = rt.run_idle_consolidation_if_due();
                }
            }
        }
        if should_exit {
            break;
        }
    }
}

/// Backward-compatible single-connection handler resolving `inbox` & `tick_hint` from `runtime`.
pub fn handle_connection(
    stream: TcpStream,
    runtime: &Arc<Mutex<UltronRuntime>>,
    api_token: Option<&str>,
) -> std::io::Result<()> {
    let (inbox, tick_hint) = match runtime.lock() {
        Ok(rt) => (rt.shared_inbox(), rt.server_tick_hint()),
        Err(_) => {
            let mut s = stream;
            return write_json_response(&mut s, 500, "{\"error\":\"runtime lock poisoned\"}");
        }
    };
    handle_connection_with_inbox(stream, runtime, &inbox, &tick_hint, api_token)
}

pub fn handle_connection_with_inbox(
    mut stream: TcpStream,
    runtime: &Arc<Mutex<UltronRuntime>>,
    inbox: &SharedInbox,
    tick_hint: &Arc<AtomicU64>,
    api_token: Option<&str>,
) -> std::io::Result<()> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));

    let (method, raw_path, headers, body) = match read_http_request(&mut stream) {
        Ok(r) => r,
        Err((status, msg)) => {
            return write_json_response(
                &mut stream,
                status,
                &format!("{{\"error\":{}}}", json_escape(&msg)),
            );
        }
    };
    let (path, query) = parse_query(&raw_path);

    let server_epoch = if let Ok(rt) = runtime.lock() {
        rt.metrics.requests_total.fetch_add(1, Ordering::Relaxed);
        rt.server_epoch
    } else {
        0
    };

    if method == "GET" && path == "/health" {
        let inbox_stats = inbox.0.lock().ok().map(|g| g.stats_json());
        let json = match runtime.lock() {
            Ok(rt) => rt.health_json(inbox_stats.as_deref()),
            Err(_) => {
                if let Ok(rt) = runtime.lock() {
                    rt.metrics.requests_error.fetch_add(1, Ordering::Relaxed);
                }
                return write_json_response(
                    &mut stream,
                    500,
                    "{\"error\":\"runtime lock poisoned\"}",
                );
            }
        };
        return write_json_response(&mut stream, 200, &json);
    }

    let operator_only_route = matches!(
        (method.as_str(), path),
        ("POST", "/body/auth/register")
            | ("POST", "/body/control")
            | ("POST", "/config/reload")
            | ("POST", "/backup")
            | ("POST", "/shutdown")
            | ("GET", "/memory/search")
            | ("GET", "/state")
            | ("GET", "/events")
            | ("GET", "/knowledge")
            | ("GET", "/body/auth/status")
            | ("POST", "/goals")
            | ("POST", "/contradictions/resolve")
            | ("POST", "/decision")
            | ("POST", "/relation")
            | ("POST", "/language/teach")
            | ("POST", "/checkpoint")
            | ("POST", "/spatial/pose")
    ) || (method == "DELETE" && path.starts_with("/body/auth/"));
    let body_auth_exempt = operator_only_route
        || matches!(
            (method.as_str(), path),
            ("GET", "/metrics")
                | ("GET", "/language/lookup")
                | ("GET", "/body/calibration")
                | ("GET", "/spatial/occlusion")
                | ("GET", "/spatial/radius")
        );

    // Split BodyHMAC vs Operator Bearer domains (`AUD-C02`, `AUD-R01`): peripheral bodies carrying
    // `X-Ultron-Signature` may authenticate purely via HMAC on non-operator routes without
    // possessing the global operator `ULTRON_API_TOKEN`!
    let mut has_valid_bearer = false;
    let body_hmac_candidate = !operator_only_route
        && headers.contains_key("x-ultron-signature")
        && headers.contains_key("x-ultron-body-id");
    if let Some(expected) = api_token {
        let provided = headers
            .get("authorization")
            .and_then(|v| v.strip_prefix("Bearer "))
            .unwrap_or("");
        if ct_eq_bytes(expected.as_bytes(), provided.as_bytes()) {
            has_valid_bearer = true;
        } else if !body_hmac_candidate {
            if let Ok(rt) = runtime.lock() {
                rt.metrics.auth_rejections.fetch_add(1, Ordering::Relaxed);
                rt.metrics.requests_error.fetch_add(1, Ordering::Relaxed);
            }
            return write_json_response(&mut stream, 401, "{\"error\":\"unauthorized\"}");
        }
    }
    let peer_is_loopback = stream
        .peer_addr()
        .map(|a| a.ip().is_loopback())
        .unwrap_or(false);
    let authed_body_id: Option<String>;
    {
        let auth_check = match runtime.lock() {
            Ok(mut rt) => {
                let bearer_allowed_on_identity =
                    method == "POST" && path == "/identity" && has_valid_bearer;
                if method == "POST"
                    && path == "/body/auth/register"
                    && !has_valid_bearer
                    && (!peer_is_loopback || rt.body_auth.is_enforced())
                {
                    rt.metrics.auth_rejections.fetch_add(1, Ordering::Relaxed);
                    rt.metrics.requests_error.fetch_add(1, Ordering::Relaxed);
                    Err((
                        403,
                        "unauthenticated /body/auth/register blocked (requires Bearer token or loopback first-boot)"
                            .to_string(),
                    ))
                } else if operator_only_route && rt.body_auth.is_enforced() && !has_valid_bearer {
                    rt.metrics.auth_rejections.fetch_add(1, Ordering::Relaxed);
                    rt.metrics.requests_error.fetch_add(1, Ordering::Relaxed);
                    Err((
                        403,
                        "operator route requires ULTRON_API_TOKEN Bearer auth when body auth is enforced"
                            .to_string(),
                    ))
                } else if bearer_allowed_on_identity || !rt.body_auth.is_enforced() {
                    if api_token.is_some() && !has_valid_bearer && !body_auth_exempt {
                        Err((401, "unauthorized".to_string()))
                    } else {
                        Ok(None)
                    }
                } else if body_auth_exempt && api_token.is_some() && has_valid_bearer {
                    Ok(None)
                } else {
                    // Sign full `raw_path` including `?query` string (H2); closes AUD-R02 when `api_token` is None!
                    match rt.body_auth.verify_request(&headers, &method, &raw_path, &body) {
                        Ok(bid) => Ok(bid),
                        Err(e) => {
                            rt.metrics.auth_rejections.fetch_add(1, Ordering::Relaxed);
                            rt.metrics.requests_error.fetch_add(1, Ordering::Relaxed);
                            Err(e)
                        }
                    }
                }
            }
            Err(_) => Err((500, "runtime lock poisoned".to_string())),
        };
        match auth_check {
            Ok(bid) => authed_body_id = bid,
            Err((code, msg)) => {
                return write_json_response(
                    &mut stream,
                    code,
                    &format!("{{\"error\":{}}}", json_escape(&msg)),
                );
            }
        }
    }

    if method == "GET" && path == "/metrics" {
        let as_json = query.get("format").map(|s| s.as_str()) == Some("json");
        let (ct, payload) = match runtime.lock() {
            Ok(rt) => rt.metrics_response(as_json),
            Err(_) => {
                return write_json_response(
                    &mut stream,
                    500,
                    "{\"error\":\"runtime lock poisoned\"}",
                );
            }
        };
        return write_content_response(&mut stream, 200, &ct, &payload);
    }

    // Fast lock-free-from-Brain async endpoints: enqueue straight into coalescing `BodyInbox`!
    if method == "POST" && path == "/heartbeat" {
        let tick_now = tick_hint.load(Ordering::Acquire);
        let (status, json) = handle_heartbeat_route(inbox, &body, server_epoch, tick_now);
        return write_json_response(&mut stream, status, &json);
    }
    if method == "POST" && path == "/body/control" {
        let (status, json) = handle_body_control_route(inbox, &body);
        return write_json_response(&mut stream, status, &json);
    }
    if method == "POST" && path == "/observe" {
        let val = match parse_json(&body) {
            Ok(v) => v,
            Err(e) => {
                return write_json_response(
                    &mut stream,
                    400,
                    &format!("{{\"error\":{}}}", json_escape(&e)),
                );
            }
        };
        let Some(obj) = val.as_obj() else {
            return write_json_response(
                &mut stream,
                400,
                "{\"error\":\"JSON body must be an object\"}",
            );
        };
        let enqueue = obj.get("enqueue").and_then(JsonVal::as_bool).unwrap_or(false);
        let hint_tick = tick_hint.load(Ordering::Acquire).saturating_add(1);
        let parsed = parse_observation_obj(obj, hint_tick, || {
            let seq = ASYNC_OBS_SEQ.fetch_add(1, Ordering::Relaxed);
            format!("obs-async-{}-{}", hint_tick, seq)
        });
        let (obs, prio, future_clock, high_stakes) = match parsed {
            Ok(p) => p,
            Err((code, msg)) => {
                return write_json_response(
                    &mut stream,
                    code,
                    &format!("{{\"error\":{}}}", json_escape(&msg)),
                );
            }
        };

        if enqueue {
            let (st, fps_hint, active_slots, prio_depth) = match inbox.0.lock() {
                Ok(mut g) => {
                    let (status, hint) = g.admit_observation_with_stakes(
                        obs,
                        prio,
                        now_ms(),
                        future_clock,
                        high_stakes,
                    );
                    let slots = g.latest_obs.len();
                    let pd = g.priority_queue.len();
                    inbox.1.notify_one();
                    (status, hint, slots, pd)
                }
                Err(_) => {
                    return write_json_response(
                        &mut stream,
                        500,
                        "{\"error\":\"inbox lock poisoned\"}",
                    );
                }
            };
            let http_code = match st {
                EnqueueStatus::RejectedOverloaded | EnqueueStatus::RejectedCircuitOpen => 503,
                _ => 202,
            };
            let resp = format!(
                "{{\"ok\":{},\"status\":{},\"coalesced\":{},\"clock_clamped\":{},\"high_stakes\":{},\"fps_hint\":{},\"active_coalesced_slots\":{},\"priority_depth\":{}}}",
                http_code == 202,
                json_escape(st.as_str()),
                st == EnqueueStatus::CoalescedOverPrevious,
                future_clock,
                high_stakes,
                fps_hint,
                active_slots,
                prio_depth,
            );
            return write_json_response(&mut stream, http_code, &resp);
        }

        // Synchronous path: check watchdog mute/circuit FIRST (never holding both locks!).
        let is_safety = is_safety_critical_observation(&obs, prio);
        let (muted, circuit_blocked, fps_hint) = match inbox.0.lock() {
            Ok(mut g) => {
                let body_key = obs.body_identity.as_str().to_string();
                let ch_key = obs.modality_channel.clone();
                if future_clock {
                    g.total_clock_clamps = g.total_clock_clamps.saturating_add(1);
                }
                let (muted, blocked, fps_cap) = {
                    let wd = g.ensure_watchdog(&body_key, now_ms());
                    wd.frames_received = wd.frames_received.saturating_add(1);
                    if future_clock {
                        wd.dropped_stale_clock = wd.dropped_stale_clock.saturating_add(1);
                    }
                    let _ = wd.record_seen(now_ms(), false);
                    let blocked = !is_safety && wd.circuit == CircuitState::ManualRecoveryRequired;
                    let muted = wd.is_channel_muted(&ch_key, is_safety);
                    (muted, blocked, wd.fps_cap_hz)
                };
                let hint = adaptive_fps_hint(g.latest_obs.len(), g.priority_queue.len(), fps_cap);
                (muted, blocked, hint)
            }
            Err(_) => {
                return write_json_response(
                    &mut stream,
                    500,
                    "{\"error\":\"inbox lock poisoned\"}",
                );
            }
        };
        if circuit_blocked {
            return write_json_response(
                &mut stream,
                503,
                &format!(
                    "{{\"error\":\"body_circuit_manual_recovery_required\",\"fps_hint\":{}}}",
                    fps_hint
                ),
            );
        }
        let mut rt = match runtime.lock() {
            Ok(g) => g,
            Err(_) => {
                return write_json_response(
                    &mut stream,
                    500,
                    "{\"error\":\"runtime lock poisoned\"}",
                );
            }
        };
        let (status, json) =
            match rt.handle_observe_sync(obs, is_safety, muted, fps_hint, high_stakes) {
                Ok(s) => (200, s),
                Err((code, msg)) => (code, format!("{{\"error\":{}}}", json_escape(&msg))),
            };
        return write_json_response(&mut stream, status, &json);
    }

    // For `GET /state`, snapshot watchdogs & inbox stats FIRST (release inbox before runtime!).
    if method == "GET" && path == "/state" {
        let (wd_json, inbox_json) = match inbox.0.lock() {
            Ok(g) => {
                let wds: Vec<String> = g.watchdogs.values().map(|w| w.to_json()).collect();
                (format!("[{}]", wds.join(",")), g.stats_json())
            }
            Err(_) => ("[]".to_string(), "{}".to_string()),
        };
        let rt = match runtime.lock() {
            Ok(g) => g,
            Err(_) => {
                return write_json_response(
                    &mut stream,
                    500,
                    "{\"error\":\"runtime lock poisoned\"}",
                );
            }
        };
        return write_json_response(&mut stream, 200, &rt.state_json(&wd_json, &inbox_json));
    }

    // For `POST /step`, validate JSON & auth FIRST before draining coalesced `BodyInbox` (`AUD-H13`)!
    if method == "POST" && path == "/step" {
        let parsed_body = if !body.trim().is_empty() {
            match parse_json(&body) {
                Ok(v) => Some(v),
                Err(e) => {
                    return write_json_response(
                        &mut stream,
                        400,
                        &format!("{{\"error\":{}}}", json_escape(&e)),
                    );
                }
            }
        } else {
            None
        };
        let flush_inbox = parsed_body
            .as_ref()
            .and_then(|v| v.as_obj().and_then(|o| o.get("flush_inbox").and_then(JsonVal::as_bool)))
            .unwrap_or(false);
        if let Some(ref _req_bid) = authed_body_id {
            if flush_inbox {
                return write_json_response(
                    &mut stream,
                    403,
                    "{\"error\":\"flush_inbox on /step requires operator Bearer auth when body auth is enforced\"}",
                );
            }
            if let Some(obj) = parsed_body.as_ref().and_then(JsonVal::as_obj) {
                if obj.get("goal_predicates").and_then(JsonVal::as_arr).is_some_and(|a| !a.is_empty()) {
                    return write_json_response(
                        &mut stream,
                        403,
                        "{\"error\":\"goal_predicates on /step require operator Bearer auth when body auth is enforced\"}",
                    );
                }
                if obj.get("deliberation_budget_exhausted").and_then(JsonVal::as_bool) == Some(true) {
                    return write_json_response(
                        &mut stream,
                        403,
                        "{\"error\":\"deliberation_budget_exhausted on /step requires operator Bearer auth\"}",
                    );
                }
            }
        }
        let mut rt = match runtime.lock() {
            Ok(g) => g,
            Err(_) => {
                return write_json_response(
                    &mut stream,
                    500,
                    "{\"error\":\"runtime lock poisoned\"}",
                );
            }
        };
        // Check `outcomes[].intent_id` owner binding BEFORE draining coalesced inbox (`AUD-R04`)!
        if let Some(req_bid) = authed_body_id.as_deref() {
            if let Some(obj) = parsed_body.as_ref().and_then(JsonVal::as_obj) {
                if let Some(arr) = obj.get("outcomes").and_then(JsonVal::as_arr) {
                    for item in arr {
                        if let Some(iid) = item.as_obj().and_then(|o| o.get("intent_id")).and_then(JsonVal::as_str) {
                            match rt
                                .brain
                                .decision()
                                .pending(&ultron_contracts::IntentId::new(iid))
                                .and_then(|p| p.intent.target_body_selection.as_ref())
                                .map(|b| b.as_str())
                            {
                                Some(owner) if owner == req_bid => {}
                                Some(owner) => {
                                    return write_json_response(
                                        &mut stream,
                                        403,
                                        &format!("{{\"error\":{}}}", json_escape(&format!("body '{}' cannot report outcome for intent owned by '{}'", req_bid, owner))),
                                    );
                                }
                                None => {
                                    return write_json_response(
                                        &mut stream,
                                        403,
                                        &format!("{{\"error\":{}}}", json_escape(&format!("body '{}' cannot report outcome for unassigned intent (operator only)", req_bid))),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
        let (f_obs, f_stakes, f_out, f_goals, f_faults) = if flush_inbox {
            match inbox.0.lock() {
                Ok(mut g) => {
                    let (o, hs, r, gp) = g.drain_batch();
                    let fl = g.sweep_watchdogs(now_ms());
                    (o, hs, r, gp, fl)
                }
                Err(_) => (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new()),
            }
        } else {
            (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new())
        };
        if !f_faults.is_empty() {
            rt.record_watchdog_faults(f_faults);
        }
        let (status, json) = match rt.handle_step_json(&body, f_obs.clone(), f_stakes.clone(), f_out.clone(), f_goals) {
            Ok(s) => (200, s),
            Err((code, msg)) => {
                if flush_inbox && (!f_obs.is_empty() || !f_out.is_empty()) {
                    if let Ok(mut g) = inbox.0.lock() {
                        for rep in f_out {
                            let _ = g.admit_outcome(rep);
                        }
                        for (ob, hs) in f_obs.into_iter().zip(f_stakes.into_iter()) {
                            let prio = if is_safety_critical_observation(&ob, MsgPriority::Normal) {
                                MsgPriority::Critical
                            } else {
                                MsgPriority::Normal
                            };
                            let _ = g.admit_observation_with_stakes(ob, prio, now_ms(), false, hs);
                        }
                    }
                }
                (code, format!("{{\"error\":{}}}", json_escape(&msg)))
            }
        };
        return write_json_response(&mut stream, status, &json);
    }

    if method == "POST" && path == "/capability" {
        let (status, body_id_opt, json) = match runtime.lock() {
            Ok(mut rt) => match rt.handle_capability_json_for_body(&body, authed_body_id.as_deref())
            {
                Ok((bid, s)) => (200, Some(bid), s),
                Err((code, msg)) => (code, None, format!("{{\"error\":{}}}", json_escape(&msg))),
            },
            Err(_) => (
                500,
                None,
                "{\"error\":\"runtime lock poisoned\"}".to_string(),
            ),
        };
        if let Some(bid) = body_id_opt {
            if let Ok(mut g) = inbox.0.lock() {
                let wd = g.ensure_watchdog(&bid, now_ms());
                let _ = wd.record_seen(now_ms(), false);
            }
        }
        return write_json_response(&mut stream, status, &json);
    }

    // Long-poll `<5 ms` wake route for outbound intents, comms, and aborts.
    // Releases `runtime.lock()` while waiting on `outbound_notify`.
    if method == "GET" && path == "/intents/wait" {
        let limit = query
            .get("limit")
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(32);
        let timeout_ms = query
            .get("timeout_ms")
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(10_000)
            .min(25_000);
        let body_filter: Option<String> = authed_body_id
            .clone()
            .or_else(|| query.get("body_id").map(|s| s.trim().to_string()).filter(|s| !s.is_empty()));
        let (notify, mut last_gen, waiters_ctr) = match runtime.lock() {
            Ok(mut rt) => {
                if rt.has_pending_outbound_for_body(body_filter.as_deref()) || timeout_ms == 0 {
                    let json = rt.poll_outbound_json_for_body(limit, body_filter.as_deref());
                    drop(rt);
                    return write_json_response(&mut stream, 200, &json);
                }
                let cur = rt.active_waiters.load(Ordering::Acquire);
                if cur >= rt.max_long_poll_waiters {
                    rt.metrics.requests_error.fetch_add(1, Ordering::Relaxed);
                    drop(rt);
                    return write_json_response(
                        &mut stream,
                        429,
                        "{\"error\":\"too_many_long_poll_waiters\"}",
                    );
                }
                rt.active_waiters.fetch_add(1, Ordering::AcqRel);
                let w = Arc::clone(&rt.active_waiters);
                let h = rt.outbound_notify_handle();
                drop(rt);
                let g = h.0.lock().map(|v| *v).unwrap_or(0);
                (h, g, w)
            }
            Err(_) => {
                return write_json_response(
                    &mut stream,
                    500,
                    "{\"error\":\"runtime lock poisoned\"}",
                );
            }
        };
        struct WaiterGuard(Arc<AtomicUsize>);
        impl Drop for WaiterGuard {
            fn drop(&mut self) {
                self.0.fetch_sub(1, Ordering::AcqRel);
            }
        }
        let _waiter_guard = WaiterGuard(waiters_ctr);
        let deadline = Instant::now() + Duration::from_millis(timeout_ms);
        loop {
            // Strict lock ordering: never hold `notify.0` while acquiring `runtime`!
            let wake = match runtime.lock() {
                Ok(rt) => {
                    rt.has_pending_outbound_for_body(body_filter.as_deref())
                        || rt.shutdown_requested.load(Ordering::Acquire)
                }
                Err(_) => true,
            };
            if wake || Instant::now() >= deadline {
                break;
            }
            let wait_dur = deadline
                .saturating_duration_since(Instant::now())
                .min(Duration::from_millis(250));
            if let Ok(mut g) = notify.0.lock() {
                if *g == last_gen {
                    let (ng, _res) = match notify.1.wait_timeout(g, wait_dur) {
                        Ok(pair) => pair,
                        Err(e) => e.into_inner(),
                    };
                    g = ng;
                }
                last_gen = *g;
            } else {
                break;
            }
        }
        let json = match runtime.lock() {
            Ok(mut rt) => rt.poll_outbound_json_for_body(limit, body_filter.as_deref()),
            Err(_) => {
                return write_json_response(
                    &mut stream,
                    500,
                    "{\"error\":\"runtime lock poisoned\"}",
                );
            }
        };
        return write_json_response(&mut stream, 200, &json);
    }

    let mut rt = match runtime.lock() {
        Ok(g) => g,
        Err(_) => {
            return write_json_response(
                &mut stream,
                500,
                "{\"error\":\"runtime lock poisoned\"}",
            );
        }
    };

    let (status, json) = match (method.as_str(), path) {
        ("POST", "/outcome") => {
            match rt.handle_outcome_json_for_body(&body, authed_body_id.as_deref()) {
                Ok(s) => (200, s),
                Err((code, msg)) => (code, format!("{{\"error\":{}}}", json_escape(&msg))),
            }
        }
        ("POST", "/language/inbound") => {
            match rt.handle_language_inbound_json_for_body(&body, authed_body_id.as_deref()) {
                Ok(s) => (200, s),
                Err((code, msg)) => (code, format!("{{\"error\":{}}}", json_escape(&msg))),
            }
        }
        ("POST", "/goals") => match rt.handle_goals_json(&body) {
            Ok(s) => (200, s),
            Err((code, msg)) => (code, format!("{{\"error\":{}}}", json_escape(&msg))),
        },
        ("POST", "/contradictions/resolve") => match rt.handle_contradiction_resolve_json(&body) {
            Ok(s) => (200, s),
            Err((code, msg)) => (code, format!("{{\"error\":{}}}", json_escape(&msg))),
        },
        ("POST", "/decision") => match rt.handle_decision_json(&body) {
            Ok(s) => (200, s),
            Err((code, msg)) => (code, format!("{{\"error\":{}}}", json_escape(&msg))),
        },
        ("POST", "/identity") => match rt.handle_identity_authenticated_json(&body) {
            Ok(s) => (200, s),
            Err((code, msg)) => (code, format!("{{\"error\":{}}}", json_escape(&msg))),
        },
        ("POST", "/checkpoint") => match rt.handle_checkpoint() {
            Ok(s) => (200, s),
            Err((code, msg)) => (code, format!("{{\"error\":{}}}", json_escape(&msg))),
        },
        ("GET", "/events") => {
            let from_seq = query
                .get("from_seq")
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(1);
            let limit = query
                .get("limit")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(100);
            match rt.events_json(from_seq, limit) {
                Ok(s) => (200, s),
                Err((code, msg)) => (code, format!("{{\"error\":{}}}", json_escape(&msg))),
            }
        }
        ("GET", "/knowledge") => (200, rt.knowledge_json()),
        ("GET", "/intents/poll") => {
            let limit = query
                .get("limit")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(32);
            let body_filter = authed_body_id.as_deref().or_else(|| {
                query
                    .get("body_id")
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
            });
            (200, rt.poll_outbound_json_for_body(limit, body_filter))
        }
        ("POST", "/relation") => match rt.handle_relation_json(&body) {
            Ok(s) => (200, s),
            Err((code, msg)) => (code, format!("{{\"error\":{}}}", json_escape(&msg))),
        },
        ("POST", "/intents/control") => {
            match rt.handle_intents_control_json_for_body(&body, authed_body_id.as_deref()) {
                Ok(s) => (200, s),
                Err((code, msg)) => (code, format!("{{\"error\":{}}}", json_escape(&msg))),
            }
        }
        ("POST", "/body/calibration") => {
            let cal_check = if let Some(req_bid) = authed_body_id.as_deref() {
                parse_json(&body)
                    .ok()
                    .and_then(|v| v.as_obj().and_then(|o| o.get("body_id")).and_then(JsonVal::as_str).map(str::to_string))
                    .map(|bid| {
                        if bid == req_bid {
                            Ok(())
                        } else {
                            Err((
                                403,
                                format!("body '{}' cannot overwrite calibration for '{}'", req_bid, bid),
                            ))
                        }
                    })
                    .unwrap_or(Ok(()))
            } else {
                Ok(())
            };
            match cal_check.and_then(|_| rt.handle_body_calibration_json(&body)) {
                Ok(s) => (200, s),
                Err((code, msg)) => (code, format!("{{\"error\":{}}}", json_escape(&msg))),
            }
        }
        ("GET", "/body/calibration") => (200, rt.calibration.list_json()),
        ("POST", "/body/auth/register") => match rt.handle_body_auth_register_json(&body) {
            Ok(s) => (200, s),
            Err((code, msg)) => (code, format!("{{\"error\":{}}}", json_escape(&msg))),
        },
        ("DELETE", p) if p.starts_with("/body/auth/") => {
            let raw_bid = &p["/body/auth/".len()..];
            // Percent-decode `{id}` to match `ultron_ctl revoke` encoding (`AUD-H15`).
            let bid = crate::json::percent_decode(raw_bid);
            match rt.handle_body_auth_revoke(&bid) {
                Ok(s) => {
                    if s.contains("\"revoked\":false") {
                        (404, s)
                    } else {
                        (200, s)
                    }
                }
                Err((code, msg)) => (code, format!("{{\"error\":{}}}", json_escape(&msg))),
            }
        }
        ("GET", "/body/auth/status") => (200, rt.body_auth.summary_json()),
        ("POST", "/language/teach") => match rt.handle_language_teach_json(&body) {
            Ok(s) => (200, s),
            Err((code, msg)) => (code, format!("{{\"error\":{}}}", json_escape(&msg))),
        },
        ("GET", "/language/lookup") => {
            let tok = query.get("token").map(|s| s.as_str()).unwrap_or("");
            (200, rt.language_lookup_json(tok))
        }
        ("POST", "/spatial/pose") => match rt.handle_spatial_pose_json(&body) {
            Ok(s) => (200, s),
            Err((code, msg)) => (code, format!("{{\"error\":{}}}", json_escape(&msg))),
        },
        ("GET", "/spatial/occlusion") => {
            let eid = query.get("entity_id").map(|s| s.as_str()).unwrap_or("");
            let pf = |k: &str, d: f64| {
                query.get(k).and_then(|s| s.parse::<f64>().ok()).filter(|v| v.is_finite()).unwrap_or(d)
            };
            let steps = query.get("predict_steps").and_then(|s| s.parse::<u64>().ok()).unwrap_or(3);
            (200, rt.spatial_occlusion_json(eid, [pf("obs_x", 0.0), pf("obs_y", 0.0), pf("obs_z", 0.0)], steps))
        }
        ("GET", "/spatial/radius") => {
            let pf = |k: &str, d: f64| {
                query.get(k).and_then(|s| s.parse::<f64>().ok()).filter(|v| v.is_finite()).unwrap_or(d)
            };
            (200, rt.spatial_radius_json([pf("x", 0.0), pf("y", 0.0), pf("z", 0.0)], pf("radius", 5.0)))
        }
        ("GET", "/memory/search") => {
            let q = query.get("q").map(|s| s.as_str()).unwrap_or("");
            let limit = query
                .get("limit")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(20);
            (200, rt.memory_search_json(q, limit))
        }
        ("POST", "/backup") => match rt.handle_backup_json(&body) {
            Ok(s) => (200, s),
            Err((code, msg)) => (code, format!("{{\"error\":{}}}", json_escape(&msg))),
        },
        ("POST", "/config/reload") => match rt.handle_config_reload() {
            Ok(s) => (200, s),
            Err((code, msg)) => (code, format!("{{\"error\":{}}}", json_escape(&msg))),
        },
        ("POST", "/shutdown") => {
            // Only signal shutdown here; workers + tick_thread drain cleanly and run ONE
            // final checkpoint after all `202 Accepted` items commit (H4).
            rt.shutdown_requested.store(true, Ordering::Release);
            (200, "{\"ok\":true,\"shutdown\":true,\"draining\":true}".to_string())
        }
        _ => (404, "{\"error\":\"not_found\"}".to_string()),
    };
    if status >= 400 {
        rt.metrics.requests_error.fetch_add(1, Ordering::Relaxed);
    }
    drop(rt);
    write_json_response(&mut stream, status, &json)
}

fn handle_heartbeat_route(
    inbox: &SharedInbox,
    body: &str,
    server_epoch: u64,
    server_tick: u64,
) -> (u16, String) {
    let val = match parse_json(body) {
        Ok(v) => v,
        Err(e) => return (400, format!("{{\"error\":{}}}", json_escape(&e))),
    };
    let Some(obj) = val.as_obj() else {
        return (400, "{\"error\":\"JSON body must be an object\"}".to_string());
    };
    let body_id = match req_non_empty_str(obj, "body_id") {
        Ok(s) => s,
        Err((c, m)) => return (c, format!("{{\"error\":{}}}", json_escape(&m))),
    };
    let steady = obj
        .get("steady_state")
        .and_then(JsonVal::as_bool)
        .unwrap_or(true);
    let ts = now_ms();
    match inbox.0.lock() {
        Ok(mut g) => {
            let (circuit_str, fps_hint) = {
                let wd = g.ensure_watchdog(body_id, ts);
                let _ = wd.record_seen(ts, steady);
                (wd.circuit.as_str(), wd.fps_cap_hz)
            };
            let hint = adaptive_fps_hint(g.latest_obs.len(), g.priority_queue.len(), fps_hint);
            (
                200,
                format!(
                    "{{\"ok\":true,\"body_id\":{},\"circuit_state\":{},\"fps_hint\":{},\"server_epoch\":{},\"server_tick\":{},\"server_time_ms\":{}}}",
                    json_escape(body_id),
                    json_escape(circuit_str),
                    hint,
                    server_epoch,
                    server_tick,
                    ts
                ),
            )
        }
        Err(_) => (500, "{\"error\":\"inbox lock poisoned\"}".to_string()),
    }
}

fn handle_body_control_route(inbox: &SharedInbox, body: &str) -> (u16, String) {
    let val = match parse_json(body) {
        Ok(v) => v,
        Err(e) => return (400, format!("{{\"error\":{}}}", json_escape(&e))),
    };
    let Some(obj) = val.as_obj() else {
        return (400, "{\"error\":\"JSON body must be an object\"}".to_string());
    };
    let body_id = match req_non_empty_str(obj, "body_id") {
        Ok(s) => s,
        Err((c, m)) => return (c, format!("{{\"error\":{}}}", json_escape(&m))),
    };
    let ts = now_ms();
    match inbox.0.lock() {
        Ok(mut g) => {
            let wd = g.ensure_watchdog(body_id, ts);
            if let Some(en) = obj.get("listen_enabled").and_then(JsonVal::as_bool) {
                wd.listen_enabled = en;
            }
            if let Some(arr) = obj.get("mute_channels").and_then(JsonVal::as_arr) {
                const MAX_MUTED_CHANNELS: usize = 128;
                for ch in arr.iter().filter_map(JsonVal::as_str) {
                    if !wd.muted_channels.contains(ch)
                        && wd.muted_channels.len() >= MAX_MUTED_CHANNELS
                    {
                        break;
                    }
                    wd.muted_channels.insert(ch.to_string());
                }
            }
            if let Some(arr) = obj.get("unmute_channels").and_then(JsonVal::as_arr) {
                for ch in arr.iter().filter_map(JsonVal::as_str) {
                    wd.muted_channels.remove(ch);
                }
            }
            if let Some(v) = obj.get("fps_cap_hz") {
                match v {
                    JsonVal::Null => wd.fps_cap_hz = None,
                    JsonVal::Num(_) => wd.fps_cap_hz = v.as_u32(),
                    _ => {
                        return (
                            400,
                            "{\"error\":\"'fps_cap_hz' must be integer or null\"}".to_string(),
                        );
                    }
                }
            }
            if obj.get("reset_circuit").and_then(JsonVal::as_bool).unwrap_or(false) {
                wd.reset_circuit(ts);
            }
            (200, wd.to_json())
        }
        Err(_) => (500, "{\"error\":\"inbox lock poisoned\"}".to_string()),
    }
}

fn parse_observation_obj(
    obj: &BTreeMap<String, JsonVal>,
    server_tick_hint: u64,
    mut mint_id: impl FnMut() -> String,
) -> Result<(ObservationEnvelope, MsgPriority, bool, bool), (u16, String)> {
    let body_id = req_non_empty_str(obj, "body_id")?;
    let channel = req_non_empty_str(obj, "channel")?;
    let obs_id = obj
        .get("observation_id")
        .and_then(JsonVal::as_str)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .unwrap_or_else(&mut mint_id);

    // Server owns monotonic `tick`! Client `capture_clock`/`tick` is accepted ONLY as a
    // past-or-equal capture marker and flagged for clamping if it tries to jump into the future.
    let raw_client_clock = obj
        .get("capture_clock")
        .or_else(|| obj.get("tick"))
        .and_then(JsonVal::as_f64);
    let (capture_tick, future_clock) = match raw_client_clock {
        Some(t) if t >= 0.0 && t.is_finite() => {
            let ct = if t >= (u64::MAX as f64) { u64::MAX } else { t as u64 };
            if ct > server_tick_hint {
                (MonotonicTick(ct), true) // Clamped inside `execute_batch` to exact `batch_tick`!
            } else {
                (MonotonicTick(ct), false)
            }
        }
        Some(_) => (MonotonicTick(server_tick_hint), true),
        None => (MonotonicTick(server_tick_hint), false),
    };

    let delivery_latency = obj
        .get("delivery_latency_estimate")
        .and_then(JsonVal::as_u64)
        .unwrap_or(0);
    let channel_health = match obj.get("channel_health").and_then(JsonVal::as_str) {
        Some(s) => parse_channel_health(s)?,
        None => ChannelHealth::Ok,
    };
    let priority = match obj.get("priority").and_then(JsonVal::as_str) {
        Some(s) => match s.to_ascii_lowercase().as_str() {
            "critical" => MsgPriority::Critical,
            "high" => MsgPriority::High,
            "normal" => MsgPriority::Normal,
            other => return Err((400, format!("invalid 'priority': '{}'", other))),
        },
        None => MsgPriority::Normal,
    };

    let conf = parse_opt_reliability_or_unknown(obj.get("confidence"))?;
    let (feat_status, feat_conf) = match conf.calibrated() {
        Some(r) => (EpistemicStatus::Observed, r),
        // Never invent a 0.5 prior when confidence is absent/Unknown (`docs/01 §3.3`, `03 §5.1`).
        None => (EpistemicStatus::Hypothesis, Reliability::ZERO),
    };
    let high_stakes = obj
        .get("high_stakes")
        .and_then(JsonVal::as_bool)
        .unwrap_or(false);

    let payload = parse_signal_payload(obj, &obs_id, feat_status, feat_conf, capture_tick)?;

    Ok((
        ObservationEnvelope {
            observation_id: ObservationId::new(obs_id),
            body_identity: BodyId::new(body_id),
            modality_channel: channel.to_string(),
            monotonic_capture_clock: capture_tick,
            delivery_latency_estimate: delivery_latency,
            raw_difference_payload: payload,
            measurement_confidence: conf,
            channel_health,
        },
        priority,
        future_clock,
        high_stakes,
    ))
}

fn parse_signal_payload(
    obj: &BTreeMap<String, JsonVal>,
    obs_id: &str,
    feat_status: EpistemicStatus,
    feat_conf: Reliability,
    tick: MonotonicTick,
) -> Result<SignalPayload, (u16, String)> {
    let explicit_kind = obj
        .get("payload_type")
        .and_then(JsonVal::as_str)
        .map(|s| s.to_ascii_lowercase());
    let entity_hint = obj
        .get("entity_id")
        .or_else(|| obj.get("entity_key"))
        .or_else(|| obj.get("entity_hint"))
        .and_then(JsonVal::as_str)
        .filter(|s| !s.is_empty())
        .map(EntityId::new);

    let kind = match explicit_kind.as_deref() {
        Some(k) => k,
        None => {
            if obj.contains_key("attributes") {
                "attributes"
            } else if obj.contains_key("coordinates") {
                "geometry"
            } else if obj.contains_key("tokens") {
                "surface_tokens"
            } else if obj.contains_key("surface_text") {
                "transduced_text"
            } else if obj.contains_key("reason") && !obj.contains_key("features") {
                "absent_signal"
            } else {
                "structured_features"
            }
        }
    };

    match kind {
        "structured_features" => {
            let mut features = BTreeMap::new();
            if let Some(fmap) = obj.get("features").and_then(JsonVal::as_obj) {
                for (k, v) in fmap {
                    let ev = match v {
                        JsonVal::Null => EpistemicValue::Unknown,
                        JsonVal::Bool(b) => EpistemicValue::known(
                            FeatureValue::Bool(*b),
                            feat_status,
                            feat_conf,
                            ProvenanceId::new(obs_id),
                            tick,
                        )
                        .map_err(|_| (400, format!("invalid feature '{}'", k)))?,
                        JsonVal::Num(n) => EpistemicValue::known(
                            FeatureValue::Num(*n),
                            feat_status,
                            feat_conf,
                            ProvenanceId::new(obs_id),
                            tick,
                        )
                        .map_err(|_| (400, format!("invalid feature '{}'", k)))?,
                        JsonVal::Str(s) => EpistemicValue::known(
                            FeatureValue::Cat(s.clone()),
                            feat_status,
                            feat_conf,
                            ProvenanceId::new(obs_id),
                            tick,
                        )
                        .map_err(|_| (400, format!("invalid feature '{}'", k)))?,
                        JsonVal::Arr(arr) if k == "detections" => {
                            // Honestly summarize `EyeOrgan` `detections[]` into typed epistemic scalar features
                            // instead of returning HTTP 400 (`AUD-C01`), keeping `null` strictly `Unknown` and
                            // hard-enforcing `depth_is_metric = false` for monocular depth!
                            features.insert(
                                "detections_count".to_string(),
                                EpistemicValue::known(
                                    FeatureValue::Num(arr.len() as f64),
                                    feat_status,
                                    feat_conf,
                                    ProvenanceId::new(obs_id),
                                    tick,
                                )
                                .map_err(|_| (400, "invalid detections_count".to_string()))?,
                            );
                            let mut label_counts: BTreeMap<String, u32> = BTreeMap::new();
                            let mut parsed_dets: Vec<(f64, String, Option<f64>, Option<f64>, Option<String>, Option<[f64; 4]>)> = Vec::new();
                            for item in arr.iter().take(32) {
                                let Some(dobj) = item.as_obj() else { continue; };
                                let Some(lbl) = dobj.get("label").and_then(JsonVal::as_str).filter(|s| !s.is_empty()) else {
                                    continue;
                                };
                                *label_counts.entry(lbl.to_string()).or_insert(0) += 1;
                                let conf_opt = dobj
                                    .get("confidence")
                                    .and_then(JsonVal::as_f64)
                                    .filter(|c| c.is_finite() && (0.0..=1.0).contains(c));
                                let depth_opt = dobj
                                    .get("depth_rel_norm")
                                    .and_then(JsonVal::as_f64)
                                    .filter(|d| d.is_finite() && (0.0..=1.0).contains(d));
                                let occ_opt = dobj
                                    .get("occluded_by")
                                    .and_then(JsonVal::as_str)
                                    .filter(|s| !s.is_empty())
                                    .map(str::to_string);
                                let bbox_opt = dobj.get("bbox_norm").and_then(JsonVal::as_arr).and_then(|ba| {
                                    if ba.len() != 4 {
                                        return None;
                                    }
                                    let b = [
                                        ba[0].as_f64()?,
                                        ba[1].as_f64()?,
                                        ba[2].as_f64()?,
                                        ba[3].as_f64()?,
                                    ];
                                    if b.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v))
                                        && b[2] > b[0]
                                        && b[3] > b[1]
                                    {
                                        Some(b)
                                    } else {
                                        None
                                    }
                                });
                                let rank = conf_opt.unwrap_or(-1.0);
                                parsed_dets.push((rank, lbl.to_string(), conf_opt, depth_opt, occ_opt, bbox_opt));
                            }
                            parsed_dets.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
                            for (idx, (_rk, lbl, conf_opt, depth_opt, occ_opt, bbox_opt)) in parsed_dets.iter().take(16).enumerate() {
                                let prefix = format!("det_{}_", idx);
                                features.insert(
                                    format!("{}label", prefix),
                                    EpistemicValue::known(
                                        FeatureValue::Cat(lbl.clone()),
                                        feat_status,
                                        feat_conf,
                                        ProvenanceId::new(obs_id),
                                        tick,
                                    )
                                    .map_err(|_| (400, "invalid det label".to_string()))?,
                                );
                                if let Some(b) = bbox_opt {
                                    for (axis, val) in [("x1", b[0]), ("y1", b[1]), ("x2", b[2]), ("y2", b[3])] {
                                        features.insert(
                                            format!("{}bbox_{}", prefix, axis),
                                            EpistemicValue::known(
                                                FeatureValue::Num(val),
                                                feat_status,
                                                feat_conf,
                                                ProvenanceId::new(obs_id),
                                                tick,
                                            )
                                            .map_err(|_| (400, "invalid det bbox".to_string()))?,
                                        );
                                    }
                                }
                                features.insert(
                                    format!("{}confidence", prefix),
                                    match conf_opt {
                                        Some(c) => EpistemicValue::known(
                                            FeatureValue::Num(*c),
                                            feat_status,
                                            feat_conf,
                                            ProvenanceId::new(obs_id),
                                            tick,
                                        )
                                        .map_err(|_| (400, "invalid det confidence".to_string()))?,
                                        None => EpistemicValue::Unknown,
                                    },
                                );
                                features.insert(
                                    format!("{}depth_rel", prefix),
                                    match depth_opt {
                                        Some(d) => EpistemicValue::known(
                                            FeatureValue::Num(*d),
                                            feat_status,
                                            feat_conf,
                                            ProvenanceId::new(obs_id),
                                            tick,
                                        )
                                        .map_err(|_| (400, "invalid det depth_rel".to_string()))?,
                                        None => EpistemicValue::Unknown,
                                    },
                                );
                                features.insert(
                                    format!("{}depth_is_metric", prefix),
                                    EpistemicValue::known(
                                        FeatureValue::Bool(false),
                                        feat_status,
                                        feat_conf,
                                        ProvenanceId::new(obs_id),
                                        tick,
                                    )
                                    .map_err(|_| (400, "invalid det depth_is_metric".to_string()))?,
                                );
                                features.insert(
                                    format!("{}occluded_by", prefix),
                                    match occ_opt {
                                        Some(o) => EpistemicValue::known(
                                            FeatureValue::Cat(o.clone()),
                                            feat_status,
                                            feat_conf,
                                            ProvenanceId::new(obs_id),
                                            tick,
                                        )
                                        .map_err(|_| (400, "invalid det occluded_by".to_string()))?,
                                        None => EpistemicValue::Unknown,
                                    },
                                );
                            }
                            if let Some((_rk, lbl, conf_opt, depth_opt, occ_opt, _bbox_opt)) = parsed_dets.into_iter().next() {
                                features.insert(
                                    "top_detection_label".to_string(),
                                    EpistemicValue::known(
                                        FeatureValue::Cat(lbl),
                                        feat_status,
                                        feat_conf,
                                        ProvenanceId::new(obs_id),
                                        tick,
                                    )
                                    .map_err(|_| (400, "invalid top_detection_label".to_string()))?,
                                );
                                features.insert(
                                    "top_detection_confidence".to_string(),
                                    match conf_opt {
                                        Some(c) => EpistemicValue::known(
                                            FeatureValue::Num(c),
                                            feat_status,
                                            feat_conf,
                                            ProvenanceId::new(obs_id),
                                            tick,
                                        )
                                        .map_err(|_| (400, "invalid top_detection_confidence".to_string()))?,
                                        None => EpistemicValue::Unknown,
                                    },
                                );
                                features.insert(
                                    "top_detection_depth_rel".to_string(),
                                    match depth_opt {
                                        Some(d) => EpistemicValue::known(
                                            FeatureValue::Num(d),
                                            feat_status,
                                            feat_conf,
                                            ProvenanceId::new(obs_id),
                                            tick,
                                        )
                                        .map_err(|_| (400, "invalid top_detection_depth_rel".to_string()))?,
                                        None => EpistemicValue::Unknown,
                                    },
                                );
                                features.insert(
                                    "top_detection_depth_is_metric".to_string(),
                                    EpistemicValue::known(
                                        FeatureValue::Bool(false),
                                        feat_status,
                                        feat_conf,
                                        ProvenanceId::new(obs_id),
                                        tick,
                                    )
                                    .map_err(|_| (400, "invalid top_detection_depth_is_metric".to_string()))?,
                                );
                                features.insert(
                                    "top_detection_occluded_by".to_string(),
                                    match occ_opt {
                                        Some(o) => EpistemicValue::known(
                                            FeatureValue::Cat(o),
                                            feat_status,
                                            feat_conf,
                                            ProvenanceId::new(obs_id),
                                            tick,
                                        )
                                        .map_err(|_| (400, "invalid top_detection_occluded_by".to_string()))?,
                                        None => EpistemicValue::Unknown,
                                    },
                                );
                            }
                            for (lbl, cnt) in label_counts.into_iter().take(8) {
                                let clean: String = lbl
                                    .chars()
                                    .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' })
                                    .collect();
                                features.insert(
                                    format!("det_count_{}", clean),
                                    EpistemicValue::known(
                                        FeatureValue::Num(cnt as f64),
                                        feat_status,
                                        feat_conf,
                                        ProvenanceId::new(obs_id),
                                        tick,
                                    )
                                    .map_err(|_| (400, "invalid det_count".to_string()))?,
                                );
                            }
                            continue;
                        }
                        _ => {
                            return Err((
                                400,
                                format!("feature '{}' must be bool, number, string, or null", k),
                            ));
                        }
                    };
                    features.insert(k.clone(), ev);
                }
            }
            Ok(SignalPayload::StructuredFeatures {
                entity_hint,
                features,
            })
        }
        "attributes" => {
            let amap = obj
                .get("attributes")
                .and_then(JsonVal::as_obj)
                .ok_or((400, "missing 'attributes' object".to_string()))?;
            if let Some(eid) = entity_hint {
                // Respect explicit `entity_id` (and enable `diff_features()` causal learning!)
                // while preserving exact finite `f64` values and explicit `Unknown` nulls.
                let mut features = BTreeMap::new();
                for (k, v) in amap {
                    let ev = match v {
                        JsonVal::Null => EpistemicValue::Unknown,
                        JsonVal::Num(n) => EpistemicValue::known(
                            FeatureValue::Num(*n),
                            feat_status,
                            feat_conf,
                            ProvenanceId::new(obs_id),
                            tick,
                        )
                        .map_err(|_| (400, format!("invalid attribute '{}'", k)))?,
                        _ => {
                            return Err((
                                400,
                                format!("attribute '{}' must be number or null", k),
                            ));
                        }
                    };
                    features.insert(k.clone(), ev);
                }
                Ok(SignalPayload::StructuredFeatures {
                    entity_hint: Some(eid),
                    features,
                })
            } else {
                let mut out = BTreeMap::new();
                for (k, v) in amap {
                    let ev = match v {
                        JsonVal::Null => EpistemicValue::Unknown,
                        JsonVal::Num(n) => EpistemicValue::known(
                            *n,
                            feat_status,
                            feat_conf,
                            ProvenanceId::new(obs_id),
                            tick,
                        )
                        .map_err(|_| (400, format!("invalid attribute '{}'", k)))?,
                        _ => {
                            return Err((
                                400,
                                format!("attribute '{}' must be number or null", k),
                            ));
                        }
                    };
                    out.insert(k.clone(), ev);
                }
                Ok(SignalPayload::Attributes(out))
            }
        }
        "geometry" => {
            let coords = obj
                .get("coordinates")
                .and_then(JsonVal::as_arr)
                .ok_or((400, "missing 'coordinates' array".to_string()))?
                .iter()
                .map(|v| {
                    v.as_f64()
                        .ok_or((400, "coordinates must be finite numbers".to_string()))
                })
                .collect::<Result<Vec<_>, _>>()?;
            let extents = match obj.get("extents").and_then(JsonVal::as_arr) {
                Some(arr) => arr
                    .iter()
                    .map(|v| {
                        v.as_f64()
                            .ok_or((400, "extents must be finite numbers".to_string()))
                    })
                    .collect::<Result<Vec<_>, _>>()?,
                None => Vec::new(),
            };
            Ok(SignalPayload::Geometry {
                entity_hint,
                coordinates: coords,
                extents,
            })
        }
        "surface_tokens" => {
            let tokens = obj
                .get("tokens")
                .and_then(JsonVal::as_arr)
                .ok_or((400, "missing 'tokens' array".to_string()))?
                .iter()
                .map(|v| {
                    v.as_str()
                        .map(|s| s.to_string())
                        .ok_or((400, "tokens must be strings".to_string()))
                })
                .collect::<Result<Vec<_>, _>>()?;
            Ok(SignalPayload::SurfaceTokens(tokens))
        }
        "transduced_text" => {
            let surface_text = req_non_empty_str(obj, "surface_text")?.to_string();
            let source_label = obj
                .get("source_label")
                .and_then(JsonVal::as_str)
                .unwrap_or("external")
                .to_string();
            Ok(SignalPayload::TransducedText {
                surface_text,
                source_label,
            })
        }
        "absent_signal" => {
            let reason = obj
                .get("reason")
                .and_then(JsonVal::as_str)
                .unwrap_or("sensor_signal_absent")
                .to_string();
            Ok(SignalPayload::AbsentSignal { reason })
        }
        other => Err((400, format!("unknown payload_type '{}'", other))),
    }
}

fn parse_outcome_obj(
    obj: &BTreeMap<String, JsonVal>,
    server_tick_hint: u64,
) -> Result<ActionOutcomeReport, (u16, String)> {
    let intent_id = req_non_empty_str(obj, "intent_id")?;
    let status = parse_execution_status(req_non_empty_str(obj, "execution_status")?)?;
    let observed_post_state_ref = obj
        .get("observed_post_state_ref")
        .and_then(JsonVal::as_str)
        .filter(|s| !s.is_empty())
        .map(ObservationId::new);
    let mut observed_effects = BTreeMap::new();
    if let Some(emap) = obj.get("observed_effects").and_then(JsonVal::as_obj) {
        for (k, v) in emap {
            let s = match v {
                JsonVal::Str(st) => st.clone(),
                JsonVal::Bool(b) => b.to_string(),
                JsonVal::Num(n) => format!("{}", n),
                JsonVal::Null => "UNKNOWN".to_string(),
                _ => {
                    return Err((
                        400,
                        format!("observed_effect '{}' must be scalar", k),
                    ));
                }
            };
            observed_effects.insert(k.clone(), s);
        }
    }
    let completion_clock = match obj
        .get("completion_clock")
        .or_else(|| obj.get("monotonic_completion_clock"))
        .and_then(JsonVal::as_f64)
    {
        Some(t) if t >= 0.0 && t.is_finite() => {
            MonotonicTick(if t >= (u64::MAX as f64) { u64::MAX } else { t as u64 })
        }
        _ => MonotonicTick(server_tick_hint),
    };
    let reflex_reason = obj
        .get("reflex_reason")
        .and_then(JsonVal::as_str)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    Ok(ActionOutcomeReport {
        intent_id: ultron_contracts::IntentId::new(intent_id),
        execution_status: status,
        observed_post_state_ref,
        observed_effects,
        monotonic_completion_clock: completion_clock,
        reflex_reason,
    })
}

fn parse_feature_predicate(val: &JsonVal) -> Result<FeaturePredicate, (u16, String)> {
    let obj = val
        .as_obj()
        .ok_or((400, "feature predicate must be an object".to_string()))?;
    let key = req_non_empty_str(obj, "key")?.to_string();
    let op = req_non_empty_str(obj, "op")?;
    match op {
        "eq_bool" => {
            let expected = obj
                .get("value")
                .and_then(JsonVal::as_bool)
                .ok_or((400, "eq_bool requires boolean 'value'".to_string()))?;
            Ok(FeaturePredicate::EqBool { key, expected })
        }
        "eq_cat" => {
            let expected = req_non_empty_str(obj, "value")?.to_string();
            Ok(FeaturePredicate::EqCat { key, expected })
        }
        "ne_cat" => {
            let forbidden = req_non_empty_str(obj, "value")?.to_string();
            Ok(FeaturePredicate::NeCat { key, forbidden })
        }
        "gt_num" => {
            let threshold = obj
                .get("value")
                .and_then(JsonVal::as_f64)
                .ok_or((400, "gt_num requires numeric 'value'".to_string()))?;
            Ok(FeaturePredicate::GtNum { key, threshold })
        }
        "le_num" => {
            let threshold = obj
                .get("value")
                .and_then(JsonVal::as_f64)
                .ok_or((400, "le_num requires numeric 'value'".to_string()))?;
            Ok(FeaturePredicate::LeNum { key, threshold })
        }
        other => Err((400, format!("unknown predicate op '{}'", other))),
    }
}

fn parse_feature_map_val(val: &JsonVal) -> Result<FeatureMap, (u16, String)> {
    let obj = val
        .as_obj()
        .ok_or((400, "features map must be an object".to_string()))?;
    let mut out = BTreeMap::new();
    for (k, v) in obj {
        match v {
            JsonVal::Bool(b) => {
                out.insert(k.clone(), FeatureValue::Bool(*b));
            }
            JsonVal::Num(n) => {
                out.insert(k.clone(), FeatureValue::Num(*n));
            }
            JsonVal::Str(s) => {
                out.insert(k.clone(), FeatureValue::Cat(s.clone()));
            }
            JsonVal::Null => {}
            _ => return Err((400, format!("feature '{}' must be bool/num/str", k))),
        }
    }
    Ok(out)
}

fn parse_action_candidate(
    val: &JsonVal,
    default_features: &FeatureMap,
) -> Result<ActionCandidate, (u16, String)> {
    let obj = val
        .as_obj()
        .ok_or((400, "candidate must be an object".to_string()))?;
    let action_name = req_non_empty_str(obj, "action_name")?.to_string();
    let target_summary = obj
        .get("target_summary")
        .and_then(JsonVal::as_str)
        .unwrap_or("autonomous")
        .to_string();
    let required_primitive = obj
        .get("required_primitive")
        .and_then(JsonVal::as_str)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    let context_tags = obj
        .get("context_tags")
        .and_then(JsonVal::as_arr)
        .map(|a| {
            a.iter()
                .filter_map(JsonVal::as_str)
                .map(|s| s.to_string())
                .collect()
        })
        .unwrap_or_default();
    let observed_features = match obj.get("observed_features") {
        Some(v) => parse_feature_map_val(v)?,
        None => default_features.clone(),
    };
    let reversibility = match obj.get("reversibility").and_then(JsonVal::as_str) {
        Some(s) => parse_reversibility(s)?,
        None => ReversibilityClass::Reversible,
    };
    let estimated_effort = obj
        .get("estimated_effort")
        .and_then(JsonVal::as_f64)
        .unwrap_or(0.1);
    let estimated_harm_severity = obj
        .get("estimated_harm_severity")
        .and_then(JsonVal::as_f64)
        .unwrap_or(0.05);
    let tier_one_violations = obj
        .get("tier_one_violations")
        .and_then(JsonVal::as_arr)
        .map(|a| {
            a.iter()
                .filter_map(JsonVal::as_str)
                .map(|s| s.to_string())
                .collect()
        })
        .unwrap_or_default();
    let is_epistemic_probe = obj
        .get("is_epistemic_probe")
        .and_then(JsonVal::as_bool)
        .unwrap_or(false);
    let is_wait_inaction = obj
        .get("is_wait_inaction")
        .and_then(JsonVal::as_bool)
        .unwrap_or(false);
    let horizon_depth = obj
        .get("horizon_depth")
        .and_then(JsonVal::as_u32)
        .unwrap_or(1);
    let mut cand = ActionCandidate {
        action_name,
        target_summary,
        required_primitive,
        context_tags,
        observed_features,
        reversibility,
        estimated_effort,
        estimated_harm_severity,
        tier_one_violations,
        is_epistemic_probe,
        is_wait_inaction,
        horizon_depth,
    };
    if let Some(tb) = obj
        .get("target_body")
        .and_then(JsonVal::as_str)
        .filter(|s| !s.is_empty())
    {
        cand.push_parameter("target_body", tb);
    }
    if let Some(pobj) = obj.get("parameters").and_then(JsonVal::as_obj) {
        for (k, v) in pobj {
            match v {
                JsonVal::Str(s) => cand.push_parameter(k, s),
                JsonVal::Bool(b) => cand.push_parameter(k, if *b { "true" } else { "false" }),
                JsonVal::Num(n) if n.is_finite() => cand.push_parameter(k, &json_num(*n)),
                JsonVal::Null => {}
                _ => {
                    return Err((
                        400,
                        format!("candidate parameter '{}' must be str/num/bool", k),
                    ));
                }
            }
        }
    }
    Ok(cand)
}

fn parse_body_health(s: &str) -> Result<BodyHealth, (u16, String)> {
    match s {
        "Ready" | "ready" => Ok(BodyHealth::Ready),
        "Degraded" | "degraded" => Ok(BodyHealth::Degraded),
        "Unavailable" | "unavailable" => Ok(BodyHealth::Unavailable),
        other => Err((400, format!("invalid BodyHealth '{}'", other))),
    }
}

fn parse_channel_health(s: &str) -> Result<ChannelHealth, (u16, String)> {
    match s {
        "Ok" | "ok" => Ok(ChannelHealth::Ok),
        "Degraded" | "degraded" => Ok(ChannelHealth::Degraded),
        "Occluded" | "occluded" => Ok(ChannelHealth::Occluded),
        "Unavailable" | "unavailable" => Ok(ChannelHealth::Unavailable),
        "Unknown" | "unknown" => Ok(ChannelHealth::Unknown),
        other => Err((400, format!("invalid ChannelHealth '{}'", other))),
    }
}

fn parse_reversibility(s: &str) -> Result<ReversibilityClass, (u16, String)> {
    match s {
        "Reversible" | "reversible" => Ok(ReversibilityClass::Reversible),
        "PartiallyReversible" | "partially_reversible" => {
            Ok(ReversibilityClass::PartiallyReversible)
        }
        "Irreversible" | "irreversible" => Ok(ReversibilityClass::Irreversible),
        other => Err((400, format!("invalid ReversibilityClass '{}'", other))),
    }
}

fn parse_execution_status(s: &str) -> Result<ExecutionStatus, (u16, String)> {
    match s {
        "ObservedEffect" | "observed_effect" => Ok(ExecutionStatus::ObservedEffect),
        "NoObservableChange" | "no_observable_change" => Ok(ExecutionStatus::NoObservableChange),
        "RejectedPrecondition" | "rejected_precondition" => {
            Ok(ExecutionStatus::RejectedPrecondition)
        }
        "LocalReflexOverride" | "local_reflex_override" => {
            Ok(ExecutionStatus::LocalReflexOverride)
        }
        "Timeout" | "timeout" => Ok(ExecutionStatus::Timeout),
        "Failed" | "failed" => Ok(ExecutionStatus::Failed),
        "Cancelled" | "cancelled" => Ok(ExecutionStatus::Cancelled),
        "Preempted" | "preempted" => Ok(ExecutionStatus::Preempted),
        "Unknown" | "unknown" => Ok(ExecutionStatus::Unknown),
        other => Err((400, format!("invalid ExecutionStatus '{}'", other))),
    }
}

fn parse_goal_origin(s: &str) -> Result<GoalOrigin, (u16, String)> {
    match s {
        "ExtrinsicDirective" | "extrinsic_directive" => Ok(GoalOrigin::ExtrinsicDirective),
        "IntrinsicEpistemic" | "intrinsic_epistemic" => Ok(GoalOrigin::IntrinsicEpistemic),
        "CoherenceMaintenance" | "coherence_maintenance" => Ok(GoalOrigin::CoherenceMaintenance),
        other => Err((400, format!("invalid GoalOrigin '{}'", other))),
    }
}

fn parse_goal_state(s: &str) -> Result<GoalState, (u16, String)> {
    match s {
        "Proposed" | "proposed" => Ok(GoalState::Proposed),
        "Active" | "active" => Ok(GoalState::Active),
        "Blocked" | "blocked" => Ok(GoalState::Blocked),
        "Suspended" | "suspended" => Ok(GoalState::Suspended),
        "Achieved" | "achieved" => Ok(GoalState::Achieved),
        "Failed" | "failed" => Ok(GoalState::Failed),
        "Abandoned" | "abandoned" => Ok(GoalState::Abandoned),
        "Superseded" | "superseded" => Ok(GoalState::Superseded),
        other => Err((400, format!("invalid GoalState '{}'", other))),
    }
}

fn parse_identity_component(s: &str) -> Result<IdentityComponentKind, (u16, String)> {
    match s {
        "CoreCommitment" | "core_commitment" => Ok(IdentityComponentKind::CoreCommitment),
        "CapabilitySelfModel" | "capability_self_model" => {
            Ok(IdentityComponentKind::CapabilitySelfModel)
        }
        "BehavioralTendency" | "behavioral_tendency" => {
            Ok(IdentityComponentKind::BehavioralTendency)
        }
        "AutobiographicalContinuity" | "autobiographical_continuity" => {
            Ok(IdentityComponentKind::AutobiographicalContinuity)
        }
        other => Err((400, format!("invalid IdentityComponentKind '{}'", other))),
    }
}

fn parse_opt_reliability_or_unknown(
    val: Option<&JsonVal>,
) -> Result<ReliabilityOrUnknown, (u16, String)> {
    match val {
        None | Some(JsonVal::Null) => Ok(ReliabilityOrUnknown::Unknown),
        Some(JsonVal::Num(n)) => Ok(ReliabilityOrUnknown::Calibrated(
            Reliability::new(*n)
                .map_err(|_| (400, format!("invalid reliability value: {}", n)))?,
        )),
        Some(_) => Err((400, "reliability field must be number or null".to_string())),
    }
}

fn req_non_empty_str<'a>(
    obj: &'a BTreeMap<String, JsonVal>,
    key: &str,
) -> Result<&'a str, (u16, String)> {
    obj.get(key)
        .and_then(JsonVal::as_str)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| (400, format!("missing non-empty '{}'", key)))
}

fn decode_hex_32(hex: &str) -> Result<[u8; 32], (u16, String)> {
    let bytes = hex.as_bytes();
    if bytes.len() != 64 {
        return Err((400, "mac_hex must be exactly 64 hex chars".to_string()));
    }
    let mut out = [0u8; 32];
    for i in 0..32 {
        let pair = std::str::from_utf8(&bytes[i * 2..i * 2 + 2])
            .map_err(|_| (400, "invalid hex bytes".to_string()))?;
        out[i] = u8::from_str_radix(pair, 16)
            .map_err(|_| (400, format!("invalid hex byte '{}'", pair)))?;
    }
    Ok(out)
}

fn feature_val_json(v: &FeatureValue) -> String {
    match v {
        FeatureValue::Bool(b) => b.to_string(),
        FeatureValue::Num(n) => json_num(*n),
        FeatureValue::Cat(s) => json_escape(s),
    }
}

fn fault_to_json(f: &HealthFault) -> String {
    format!(
        "{{\"subsystem\":{},\"severity\":{},\"code\":{},\"detail\":{},\"tick\":{}}}",
        json_escape(&f.subsystem),
        json_escape(&format!("{:?}", f.severity)),
        json_escape(&f.code),
        json_escape(&f.detail),
        f.tick.0
    )
}

fn action_intent_to_json(intent: &ActionIntent) -> String {
    action_intent_to_json_with_tick(intent, None)
}

fn action_intent_to_json_with_tick(intent: &ActionIntent, issued_at_tick: Option<u64>) -> String {
    let params: Vec<String> = intent
        .parameters
        .iter()
        .map(|(k, v)| format!("{}:{}", json_escape(k), json_escape(v)))
        .collect();
    let pres: Vec<String> = intent
        .preconditions_expected
        .iter()
        .map(|p| json_escape(p))
        .collect();
    let issued_part = issued_at_tick
        .map(|t| format!(",\"issued_at_tick\":{}", t))
        .unwrap_or_default();
    format!(
        "{{\"intent_id\":{},\"desired_effect\":{},\"parameters\":{{{}}},\"preconditions_expected\":[{}],\"predicted_outcome_summary\":{},\"validity_timeout_ticks\":{},\"reversibility_class\":{},\"safety_bounds\":{{\"max_duration_ticks\":{},\"max_effort_ratio\":{},\"allow_irreversible\":{},\"abort_on_reflex\":{}}},\"abort_policy\":{},\"target_body_selection\":{}{}}}",
        json_escape(intent.intent_id.as_str()),
        json_escape(&intent.desired_effect),
        params.join(","),
        pres.join(","),
        json_escape(&intent.predicted_outcome_summary),
        intent.validity_timeout_ticks,
        json_escape(&format!("{:?}", intent.reversibility_class)),
        intent.safety_bounds.max_duration_ticks,
        json_num(intent.safety_bounds.max_effort_ratio.get()),
        intent.safety_bounds.allow_irreversible,
        intent.safety_bounds.abort_on_reflex,
        json_escape(&format!("{:?}", intent.abort_policy)),
        intent
            .target_body_selection
            .as_ref()
            .map(|b| json_escape(b.as_str()))
            .unwrap_or_else(|| "null".to_string()),
        issued_part,
    )
}

fn outbound_comm_to_json(spec: &LanguageOutboundSpec) -> String {
    let claims: Vec<String> = spec
        .grounded_claims
        .iter()
        .map(|c| {
            let refs: Vec<String> = c.provenance_refs.iter().map(|r| json_escape(r)).collect();
            let conf = match c.confidence {
                ReliabilityOrUnknown::Calibrated(r) => json_num(r.get()),
                ReliabilityOrUnknown::Unknown => "null".to_string(),
            };
            format!(
                "{{\"statement\":{},\"status\":{},\"confidence\":{},\"provenance_refs\":[{}]}}",
                json_escape(&c.statement),
                json_escape(&format!("{:?}", c.status)),
                conf,
                refs.join(","),
            )
        })
        .collect();
    let unks: Vec<String> = spec.explicit_unknowns.iter().map(|s| json_escape(s)).collect();
    let cavs: Vec<String> = spec.caveats.iter().map(|s| json_escape(s)).collect();
    format!(
        "{{\"intent_kind\":{},\"grounded_claims\":[{}],\"explicit_unknowns\":[{}],\"caveats\":[{}],\"question_to_ask\":{},\"target_body_selection\":{}}}",
        json_escape(&format!("{:?}", spec.intent_kind)),
        claims.join(","),
        unks.join(","),
        cavs.join(","),
        spec.question_to_ask
            .as_deref()
            .map(json_escape)
            .unwrap_or_else(|| "null".to_string()),
        spec.target_body_selection
            .as_ref()
            .map(|b| json_escape(b.as_str()))
            .unwrap_or_else(|| "null".to_string()),
    )
}

fn meaning_to_json(m: &ConstructedMeaning) -> String {
    let gents: Vec<String> = m
        .grounded_entities
        .iter()
        .map(|e| json_escape(e.as_str()))
        .collect();
    let reasons: Vec<String> = m.ambiguity_reasons.iter().map(|r| json_escape(r)).collect();
    format!(
        "{{\"source_observation\":{},\"surface_token\":{},\"grounded_entities\":[{}],\"missing_referent\":{},\"needs_clarification\":{},\"ambiguity_reasons\":[{}],\"disambiguated_reading\":{}}}",
        json_escape(m.source_observation.as_str()),
        json_escape(&m.surface_token),
        gents.join(","),
        m.missing_referent,
        m.needs_clarification,
        reasons.join(","),
        m.disambiguated_reading
            .as_deref()
            .map(json_escape)
            .unwrap_or_else(|| "null".to_string()),
    )
}

fn step_output_to_json(
    tick: MonotonicTick,
    out: &StepOutput,
    faults: &[HealthFault],
    state_digest: &str,
    fps_hint: Option<u32>,
) -> String {
    let intents: Vec<String> = out
        .outbound_intents
        .iter()
        .map(action_intent_to_json)
        .collect();
    let meanings: Vec<String> = out
        .constructed_meanings
        .iter()
        .map(meaning_to_json)
        .collect();
    let faults_j: Vec<String> = faults.iter().map(fault_to_json).collect();
    let comm_j = out
        .outbound_comm
        .as_ref()
        .map(outbound_comm_to_json)
        .unwrap_or_else(|| "null".to_string());
    let fps_part = fps_hint
        .map(|h| format!(",\"fps_hint\":{}", h))
        .unwrap_or_default();
    format!(
        "{{\"ok\":true,\"tick\":{},\"emitted_events\":{},\"outbound_intents\":[{}],\"outbound_comm\":{},\"meanings\":[{}],\"faults\":[{}],\"awareness_mode\":{},\"state_digest\":{}{}}}",
        tick.0,
        out.emitted_events.len(),
        intents.join(","),
        comm_j,
        meanings.join(","),
        faults_j.join(","),
        json_escape(&format!("{:?}", out.conscious_state.mode)),
        json_escape(state_digest),
        fps_part,
    )
}

fn stamped_event_summary_json(se: &StampedEvent) -> String {
    let (kind, detail) = match &se.event {
        KernelEvent::SelfInitialized { self_id } => {
            ("SelfInitialized", self_id.as_str().to_string())
        }
        KernelEvent::IdentityComponentUpdated { key, value, .. } => {
            ("IdentityComponentUpdated", format!("{}={}", key, value))
        }
        KernelEvent::WorldEntityUpserted(e) => {
            ("WorldEntityUpserted", format!("{}:{:?}", e.entity_id.as_str(), e.status))
        }
        KernelEvent::WorldRelationUpserted(r) => {
            ("WorldRelationUpserted", r.relation_id.as_str().to_string())
        }
        KernelEvent::HypothesisRecorded { hypothesis_id, statement, .. } => {
            ("HypothesisRecorded", format!("{}:{}", hypothesis_id.as_str(), statement))
        }
        KernelEvent::ContradictionOpened(c) => {
            ("ContradictionOpened", format!("{}:{}", c.contradiction_id, c.target_key))
        }
        KernelEvent::ContradictionResolved { contradiction_id, winning_is_incoming, .. } => {
            ("ContradictionResolved", format!("{}:incoming={}", contradiction_id, winning_is_incoming))
        }
        KernelEvent::CausalSampleRecorded(s) => {
            ("CausalSampleRecorded", format!("{}->{}", s.action, s.outcome_label))
        }
        KernelEvent::EpisodeRecorded(e) => {
            ("EpisodeRecorded", format!("{}:{:?}", e.episode_id.as_str(), e.verification))
        }
        KernelEvent::EpisodeCompressed { summary_id, .. } => {
            ("EpisodeCompressed", summary_id.clone())
        }
        KernelEvent::PrincipleUpserted(p) => {
            ("PrincipleUpserted", format!("{}:{}->{}", p.principle_id.as_str(), p.cause_or_action, p.expected_effect))
        }
        KernelEvent::PrincipleSuperseded { old_principle_id, new_principle_id, .. } => {
            ("PrincipleSuperseded", format!("{}->{}", old_principle_id.as_str(), new_principle_id.as_str()))
        }
        KernelEvent::GoalTransitioned { goal_id, state, .. } => {
            ("GoalTransitioned", format!("{}:{:?}", goal_id.as_str(), state))
        }
        KernelEvent::GoalInterruptPushed { parent_goal_id, interrupt_goal_id } => {
            ("GoalInterruptPushed", format!("{}<-{}", parent_goal_id.as_str(), interrupt_goal_id.as_str()))
        }
        KernelEvent::GoalInterruptPopped { parent_goal_id } => {
            ("GoalInterruptPopped", parent_goal_id.as_str().to_string())
        }
        KernelEvent::DecisionCommitted(d) => {
            ("DecisionCommitted", format!("{}:{:?}", d.decision_id, d.regime))
        }
        KernelEvent::IntentOutcomeRecorded { intent_id, status, .. } => {
            ("IntentOutcomeRecorded", format!("{}:{:?}", intent_id.as_str(), status))
        }
        KernelEvent::CalibrationUpdated(cb) => {
            ("CalibrationUpdated", format!("{}:n={}", cb.domain_key, cb.predictions_count))
        }
        KernelEvent::IntentExpired { intent_id, .. } => {
            ("IntentExpired", intent_id.as_str().to_string())
        }
        KernelEvent::ConsolidationCompleted { episodes_reviewed, principles_promoted, .. } => {
            ("ConsolidationCompleted", format!("ep={} prom={}", episodes_reviewed, principles_promoted))
        }
        KernelEvent::BodyCapabilityUpdated { body_id, health, .. } => {
            ("BodyCapabilityUpdated", format!("{}:{:?}", body_id.as_str(), health))
        }
        KernelEvent::ConceptStatsObserved { features } => {
            ("ConceptStatsObserved", format!("keys={}", features.len()))
        }
        KernelEvent::LatentConceptUpserted(c) => {
            ("LatentConceptUpserted", c.concept_id.clone())
        }
        KernelEvent::LatentConceptPruned { concept_id } => {
            ("LatentConceptPruned", concept_id.clone())
        }
        KernelEvent::CausalRegimeFlipped { action, regime_epoch, .. } => {
            ("CausalRegimeFlipped", format!("{}:epoch={}", action, regime_epoch))
        }
        KernelEvent::MacroSkillUpserted(s) => {
            ("MacroSkillUpserted", s.skill_id.clone())
        }
        KernelEvent::PolicyEvolved { proposal_id, parameter, .. } => {
            ("PolicyEvolved", format!("{}:{}", proposal_id, parameter))
        }
        KernelEvent::PolicyProposalRejected { reason } => {
            ("PolicyProposalRejected", reason.clone())
        }
        KernelEvent::PolicyRolledBack { rolled_back_from_proposal, .. } => {
            ("PolicyRolledBack", rolled_back_from_proposal.clone())
        }
        KernelEvent::SpatialPoseUpdated(sp) => {
            ("SpatialPoseUpdated", sp.entity_id.as_str().to_string())
        }
        KernelEvent::ScmEdgeUpserted { from_var, to_var } => {
            ("ScmEdgeUpserted", format!("{}->{}", from_var, to_var))
        }
        KernelEvent::ScmEquationUpserted(eq) => {
            ("ScmEquationUpserted", eq.variable.clone())
        }
        KernelEvent::AgentBeliefUpdated(ab) => {
            ("AgentBeliefUpdated", format!("{}:{}", ab.agent_id, ab.key))
        }
        KernelEvent::TopicBoundaryUpdated(tb) => {
            ("TopicBoundaryUpdated", format!("{}:n={}", tb.topic, tb.encounters))
        }
        KernelEvent::DialogueTurnRecorded(dt) => {
            ("DialogueTurnRecorded", format!("{}:turn={}", dt.agent_id, dt.turn_id))
        }
        KernelEvent::PremiseDependencyLinked { premise, dependent } => {
            ("PremiseDependencyLinked", format!("{}->{}", premise.as_str(), dependent.as_str()))
        }
        KernelEvent::BeliefRetracted { entity_id, reason, .. } => {
            ("BeliefRetracted", format!("{}:{}", entity_id.as_str(), reason))
        }
        KernelEvent::CreatorAuthNonceAdvanced { nonce } => {
            ("CreatorAuthNonceAdvanced", format!("nonce={}", nonce))
        }
        KernelEvent::FaultRecorded(f) => {
            ("FaultRecorded", format!("{}:{}", f.code, f.detail))
        }
        KernelEvent::IntentProgressUpdated {
            intent_id,
            progress,
            note,
        } => (
            "IntentProgressUpdated",
            format!("{}:{:.2}:{}", intent_id.as_str(), progress, note),
        ),
        KernelEvent::IntentCancelled { intent_id, reason } => (
            "IntentCancelled",
            format!("{}:{}", intent_id.as_str(), reason),
        ),
        KernelEvent::IntentPreempted {
            intent_id,
            preempted_by,
        } => (
            "IntentPreempted",
            format!("{}:{}", intent_id.as_str(), preempted_by),
        ),
        KernelEvent::LexiconObserved {
            tokens,
            target_keys,
            is_explicit_teach,
        } => (
            "LexiconObserved",
            format!(
                "toks={} targets={} explicit={}",
                tokens.len(),
                target_keys.len(),
                is_explicit_teach
            ),
        ),
    };
    format!(
        "{{\"seq\":{},\"tick\":{},\"kind\":{},\"detail\":{}}}",
        se.seq.0,
        se.tick.0,
        json_escape(kind),
        json_escape(&detail)
    )
}

fn read_http_request(
    stream: &mut TcpStream,
) -> Result<(String, String, BTreeMap<String, String>, String), (u16, String)> {
    // Absolute request deadline prevents slowloris 1-byte-every-4s worker exhaustion (`AUD-M30`).
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut buf = Vec::with_capacity(4096);
    let mut tmp = [0u8; 2048];
    let header_end = loop {
        if let Some(pos) = find_double_crlf(&buf) {
            break pos;
        }
        if Instant::now() >= deadline {
            return Err((408, "request timeout".to_string()));
        }
        if buf.len() >= 16384 {
            return Err((431, "headers too large".to_string()));
        }
        let n = stream
            .read(&mut tmp)
            .map_err(|e| (400, format!("read failed: {}", e)))?;
        if n == 0 {
            return Err((400, "empty HTTP request".to_string()));
        }
        buf.extend_from_slice(&tmp[..n]);
    };

    let head_str = std::str::from_utf8(&buf[..header_end])
        .map_err(|_| (400, "invalid UTF-8 in HTTP headers".to_string()))?;
    let mut lines = head_str.split("\r\n");
    let req_line = lines.next().ok_or((400, "missing request line".to_string()))?;
    let mut parts = req_line.split_whitespace();
    let method = parts
        .next()
        .ok_or((400, "missing HTTP method".to_string()))?
        .to_string();
    let path = parts
        .next()
        .ok_or((400, "missing HTTP path".to_string()))?
        .to_string();
    let version = parts
        .next()
        .ok_or((400, "missing HTTP version".to_string()))?;
    if !matches!(version, "HTTP/1.0" | "HTTP/1.1") || parts.next().is_some() {
        return Err((400, "invalid HTTP request line".to_string()));
    }

    let mut headers = BTreeMap::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim().to_string();
            if key == "content-length" && headers.contains_key("content-length") {
                return Err((400, "duplicate Content-Length header".to_string()));
            }
            headers.insert(key, val);
        }
    }
    if headers.contains_key("transfer-encoding") {
        return Err((400, "chunked transfer-encoding not supported".to_string()));
    }

    let content_len = match headers.get("content-length") {
        Some(v) => {
            if v.is_empty() || !v.bytes().all(|b| b.is_ascii_digit()) {
                return Err((400, "invalid Content-Length".to_string()));
            }
            v.parse::<usize>()
                .map_err(|_| (400, "invalid Content-Length".to_string()))?
        }
        None => 0,
    };
    if content_len > MAX_HTTP_BODY_BYTES {
        return Err((413, format!("body exceeds {} bytes", MAX_HTTP_BODY_BYTES)));
    }

    let body_start = header_end + 4;
    let mut body_bytes = buf[body_start..].to_vec();
    while body_bytes.len() < content_len {
        if Instant::now() >= deadline {
            return Err((408, "request body timeout".to_string()));
        }
        let to_read = (content_len - body_bytes.len()).min(tmp.len());
        let n = stream
            .read(&mut tmp[..to_read])
            .map_err(|e| (400, format!("body read failed: {}", e)))?;
        if n == 0 {
            return Err((400, "truncated HTTP request body".to_string()));
        }
        body_bytes.extend_from_slice(&tmp[..n]);
    }
    body_bytes.truncate(content_len);
    let body = String::from_utf8(body_bytes)
        .map_err(|_| (400, "invalid UTF-8 in HTTP body".to_string()))?;
    Ok((method, path, headers, body))
}

fn find_double_crlf(bytes: &[u8]) -> Option<usize> {
    bytes.windows(4).position(|w| w == b"\r\n\r\n")
}

fn parse_vec3_field(
    obj: &BTreeMap<String, JsonVal>,
    key: &str,
) -> Result<[f64; 3], (u16, String)> {
    let arr = obj
        .get(key)
        .and_then(JsonVal::as_arr)
        .ok_or((400, format!("missing array '{}'", key)))?;
    if arr.len() != 3 {
        return Err((400, format!("'{}' must have exactly 3 numbers", key)));
    }
    let x = arr[0]
        .as_f64()
        .ok_or((400, format!("'{}[0]' must be a number", key)))?;
    let y = arr[1]
        .as_f64()
        .ok_or((400, format!("'{}[1]' must be a number", key)))?;
    let z = arr[2]
        .as_f64()
        .ok_or((400, format!("'{}[2]' must be a number", key)))?;
    if !x.is_finite() || !y.is_finite() || !z.is_finite() {
        return Err((400, format!("'{}' entries must be finite", key)));
    }
    Ok([x, y, z])
}

fn write_json_response(stream: &mut TcpStream, status: u16, body: &str) -> std::io::Result<()> {
    write_content_response(stream, status, "application/json", body)
}

fn write_content_response(
    stream: &mut TcpStream,
    status: u16,
    content_type: &str,
    body: &str,
) -> std::io::Result<()> {
    let reason = match status {
        200 => "OK",
        202 => "Accepted",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        408 => "Request Timeout",
        409 => "Conflict",
        413 => "Payload Too Large",
        429 => "Too Many Requests",
        431 => "Request Header Fields Too Large",
        503 => "Service Unavailable",
        _ => "Internal Server Error",
    };
    let retry = if status == 429 || status == 503 {
        "Retry-After: 1\r\n"
    } else {
        ""
    };
    let head = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\n{}Connection: close\r\n\r\n",
        status,
        reason,
        content_type,
        body.len(),
        retry
    );
    stream.write_all(head.as_bytes())?;
    stream.write_all(body.as_bytes())?;
    stream.flush()
}

fn rt_err(detail: impl Into<String>) -> PortError {
    PortError {
        adapter: "ultron-runtime".to_string(),
        detail: detail.into(),
    }
}
