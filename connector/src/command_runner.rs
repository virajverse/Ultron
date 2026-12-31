//! Durable Safe `CommandRunner` (`docs/07 §4.7`):
//! - Atomic CRC-32C `intent_wal.bin` (bounded 512 entries) preventing double irreversible execution
//!   across Connector crashes.
//! - Full `ActionIntent.safety_bounds` & `abort_policy` enforcement (`docs/05 §2.3`).
//! - `coordination_group_id` cross-organ failure barriers.
//! - RAII single-authority `ActuatorLock` tagged with `intent_id`.
//! - Live cancellation / E-stop (`LocalReflexOverride` + `reflex_reason` + `priority: "critical"`).
//! - Mandatory real post-action re-observation (never emits `ObservedEffect` without proof!).

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::consent::{CapabilityKey, ConsentMatrix, PrivacyCheck};
use crate::json::{JsonVal, json_escape, parse_json, reject_unknown_fields};
use crate::registry::SenseContext;
use crate::wire::crc32c;

pub const MAX_INTENT_WAL_ENTRIES: usize = 512;
const MAX_FAILED_GROUPS: usize = 256;
static TMP_SEQ: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WalStatus {
    Dispatched,
    OutcomePendingAck,
    Acked,
}

impl WalStatus {
    fn as_str(self) -> &'static str {
        match self {
            Self::Dispatched => "dispatched",
            Self::OutcomePendingAck => "outcome_pending_ack",
            Self::Acked => "acked",
        }
    }

    fn from_str_strict(s: &str) -> Result<Self, String> {
        match s {
            "dispatched" => Ok(Self::Dispatched),
            "outcome_pending_ack" => Ok(Self::OutcomePendingAck),
            "acked" => Ok(Self::Acked),
            other => Err(format!("invalid WAL status '{}'", other)),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalEntry {
    pub intent_id: String,
    pub actuator_id: String,
    pub irreversible: bool,
    pub status: WalStatus,
    pub final_outcome_status: String,
    pub observed_post_state_ref: Option<String>,
}

/// Durable atomic CRC-32C idempotency WAL surviving Connector crashes.
pub struct IntentWal {
    path: PathBuf,
    entries: Vec<WalEntry>,
    blocked_groups: BTreeSet<String>,
}

impl IntentWal {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, String> {
        let p = path.as_ref().to_path_buf();
        if !p.exists() {
            return Ok(Self {
                path: p,
                entries: Vec::new(),
                blocked_groups: BTreeSet::new(),
            });
        }
        let raw = fs::read(&p).map_err(|e| format!("read intent WAL failed: {}", e))?;
        if raw.len() < 8 || &raw[0..4] != b"IWAL" {
            return Err("corrupt intent WAL magic/header".to_string());
        }
        let expected_crc = u32::from_le_bytes(raw[4..8].try_into().unwrap());
        let payload = &raw[8..];
        let actual_crc = crc32c(payload);
        if actual_crc != expected_crc {
            return Err("intent WAL CRC-32C mismatch".to_string());
        }
        let text = std::str::from_utf8(payload).map_err(|_| "intent WAL invalid UTF-8")?;
        let val = parse_json(text)?;
        let root = val.as_obj().ok_or("intent WAL root must be object")?;
        reject_unknown_fields(root, &["entries", "blocked_groups"], "IntentWal")?;
        let mut blocked_groups = BTreeSet::new();
        if let Some(groups) = root.get("blocked_groups") {
            for group in groups.as_arr().ok_or("blocked_groups must be array")? {
                blocked_groups.insert(group.as_str().filter(|g| !g.is_empty())
                    .ok_or("invalid blocked group")?.to_string());
            }
            if blocked_groups.len() > MAX_FAILED_GROUPS { return Err("too many blocked groups".into()); }
        }
        let arr = root
            .get("entries")
            .and_then(JsonVal::as_arr)
            .ok_or("missing entries")?;
        let mut entries = Vec::with_capacity(arr.len());
        for item in arr {
            let o = item.as_obj().ok_or("WAL entry must be object")?;
            reject_unknown_fields(
                o,
                &[
                    "intent_id",
                    "actuator_id",
                    "irreversible",
                    "status",
                    "final_outcome_status",
                    "observed_post_state_ref",
                ],
                "WalEntry",
            )?;
            entries.push(WalEntry {
                intent_id: o.get("intent_id").and_then(JsonVal::as_str).ok_or("bad intent_id")?.to_string(),
                actuator_id: o.get("actuator_id").and_then(JsonVal::as_str).ok_or("bad actuator_id")?.to_string(),
                irreversible: o.get("irreversible").and_then(JsonVal::as_bool).unwrap_or(false),
                status: WalStatus::from_str_strict(
                    o.get("status").and_then(JsonVal::as_str).ok_or("bad status")?,
                )?,
                final_outcome_status: o
                    .get("final_outcome_status")
                    .and_then(JsonVal::as_str)
                    .unwrap_or("Unknown")
                    .to_string(),
                observed_post_state_ref: o
                    .get("observed_post_state_ref")
                    .and_then(JsonVal::as_str)
                    .map(|s| s.to_string()),
            });
        }
        Ok(Self { path: p, entries, blocked_groups })
    }

    pub fn lookup(&self, intent_id: &str) -> Option<&WalEntry> {
        self.entries.iter().find(|e| e.intent_id == intent_id)
    }

    pub fn upsert(&mut self, entry: WalEntry) -> Result<(), String> {
            if let Some(existing) = self.entries.iter().position(|e| e.intent_id == entry.intent_id) {
                let prev = self.entries.remove(existing);
                self.entries.insert(existing, entry);
                if let Err(e) = self.persist_atomic() {
                    self.entries[existing] = prev;
                    return Err(e);
                }
                return Ok(());
            } else {
                let mut evicted: Option<(usize, WalEntry)> = None;
                if self.entries.len() >= MAX_INTENT_WAL_ENTRIES {
                    // Evict oldest acked entry only; refuse rather than silently dropping unacked durability!
                    if let Some(pos) = self.entries.iter().position(|e| e.status == WalStatus::Acked) {
                        evicted = Some((pos, self.entries.remove(pos)));
                    } else {
                        return Err(format!(
                            "intent WAL full with {} unacked entries; refusing to overwrite",
                            self.entries.len()
                        ));
                    }
                }
                self.entries.push(entry);
                if let Err(e) = self.persist_atomic() {
                    let _ = self.entries.pop();
                    if let Some((pos, old)) = evicted {
                        self.entries.insert(pos, old);
                    }
                    return Err(e);
                }
                return Ok(());
            }
    }

    fn persist_atomic(&self) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| format!("create WAL dir failed: {}", e))?;
            }
        }
        let items: Vec<String> = self
            .entries
            .iter()
            .map(|e| {
                format!(
                    "{{\"intent_id\":{},\"actuator_id\":{},\"irreversible\":{},\"status\":{},\"final_outcome_status\":{},\"observed_post_state_ref\":{}}}",
                    json_escape(&e.intent_id),
                    json_escape(&e.actuator_id),
                    e.irreversible,
                    json_escape(e.status.as_str()),
                    json_escape(&e.final_outcome_status),
                    e.observed_post_state_ref
                        .as_deref()
                        .map(json_escape)
                        .unwrap_or_else(|| "null".to_string()),
                )
            })
            .collect();
        let groups = self.blocked_groups.iter().map(|g| json_escape(g)).collect::<Vec<_>>().join(",");
        let json = format!("{{\"entries\":[{}],\"blocked_groups\":[{}]}}", items.join(","), groups);
        let crc = crc32c(json.as_bytes());
        let mut bytes = Vec::with_capacity(8 + json.len());
        bytes.extend_from_slice(b"IWAL");
        bytes.extend_from_slice(&crc.to_le_bytes());
        bytes.extend_from_slice(json.as_bytes());

        let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp = self
            .path
            .with_extension(format!("{}.{}.tmp", std::process::id(), seq));
        let mut f = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(&tmp)
            .map_err(|e| format!("open tmp WAL failed: {}", e))?;
        f.write_all(&bytes)
            .and_then(|_| f.flush())
            .and_then(|_| f.sync_all())
            .map_err(|e| {
                let _ = fs::remove_file(&tmp);
                format!("write tmp WAL failed: {}", e)
            })?;
        drop(f);
        fs::rename(&tmp, &self.path).map_err(|e| {
            let _ = fs::remove_file(&tmp);
            format!("rename WAL failed: {}", e)
        })
    }
}

/// RAII single-authority lock bound to `intent_id`.
#[derive(Debug)]
pub struct ActuatorGuard {
    actuator_id: String,
    intent_id: String,
    holders: Arc<Mutex<BTreeMap<String, String>>>,
}

impl Drop for ActuatorGuard {
    fn drop(&mut self) {
        if let Ok(mut map) = self.holders.lock() {
            if map.get(&self.actuator_id).map(String::as_str) == Some(self.intent_id.as_str()) {
                map.remove(&self.actuator_id);
            }
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct ActuatorLockTable {
    holders: Arc<Mutex<BTreeMap<String, String>>>,
}

impl ActuatorLockTable {
    pub fn acquire(&self, actuator_id: &str, intent_id: &str) -> Result<ActuatorGuard, String> {
        let mut map = self
            .holders
            .lock()
            .map_err(|_| "actuator lock table poisoned".to_string())?;
        if let Some(owner) = map.get(actuator_id) {
            return Err(format!(
                "actuator '{}' busy (owned by intent '{}')",
                actuator_id, owner
            ));
        }
        map.insert(actuator_id.to_string(), intent_id.to_string());
        Ok(ActuatorGuard {
            actuator_id: actuator_id.to_string(),
            intent_id: intent_id.to_string(),
            holders: Arc::clone(&self.holders),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbortPolicyMode {
    HaltImmediately,
    ReturnToSafeState,
    PauseAndReport,
}

#[derive(Clone, Debug)]
pub struct ExecutableCommand {
    pub intent_id: String,
    pub actuator_id: String,
    pub capability: CapabilityKey,
    pub coordination_group_id: Option<String>,
    pub allow_irreversible: bool,
    pub is_irreversible: bool,
    pub human_confirmed: bool,
    pub effort_ratio: f64,
    pub max_effort_ratio: f64,
    pub max_duration_ms: u64,
    pub abort_on_reflex: bool,
    pub abort_policy: AbortPolicyMode,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandExecutionOutcome {
    pub intent_id: String,
    pub execution_status: &'static str,
    pub wal_status: Option<WalStatus>,
    pub observed_post_state_ref: Option<String>,
    pub reflex_reason: Option<String>,
    pub priority: &'static str,
    pub abort_action_taken: Option<&'static str>,
    pub skipped_duplicate: bool,
}

/// Coordinates durable idempotency, safety bounds, cross-organ barriers, abort tokens,
/// E-stop reflex override, and mandatory real post-action re-observation.
pub struct CommandRunner {
    wal: IntentWal,
    locks: ActuatorLockTable,
    aborted_intents: BTreeSet<String>,
    aborted_order: VecDeque<String>,
    pub e_stop: Arc<AtomicBool>,
}

impl CommandRunner {
    pub fn new(wal_path: impl AsRef<Path>) -> Result<Self, String> {
        Ok(Self {
            wal: IntentWal::open(wal_path)?,
            locks: ActuatorLockTable::default(),
            aborted_intents: BTreeSet::new(),
            aborted_order: VecDeque::new(),
            e_stop: Arc::new(AtomicBool::new(false)),
        })
    }

    // Persist a group barrier before dispatch and retain it after failure or uncertain crash.
    fn record_failed_group(&mut self, gid: String) -> Result<(), String> {
        if self.wal.blocked_groups.contains(&gid) { return Ok(()); }
        if self.wal.blocked_groups.len() >= MAX_FAILED_GROUPS {
            return Err("coordination barrier capacity exhausted; reconciliation required".into());
        }
        self.wal.blocked_groups.insert(gid);
        if let Err(error) = self.wal.persist_atomic() {
            self.trigger_e_stop();
            return Err(error);
        }
        Ok(())
    }

    fn complete_group(&mut self, gid: &str) -> Result<(), String> {
        if self.wal.blocked_groups.remove(gid) {
            if let Err(error) = self.wal.persist_atomic() {
                self.wal.blocked_groups.insert(gid.to_string());
                self.trigger_e_stop();
                return Err(error);
            }
        }
        Ok(())
    }

    fn is_group_failed(&self, gid: &str) -> bool {
        self.wal.blocked_groups.contains(gid)
    }

    pub fn locks(&self) -> ActuatorLockTable {
        self.locks.clone()
    }

    pub fn mark_aborted(&mut self, intent_id: impl Into<String>) {
        let id = intent_id.into();
        if self.aborted_intents.contains(&id) {
            return;
        }
        while self.aborted_intents.len() >= 1024 {
            if let Some(oldest) = self.aborted_order.pop_front() {
                self.aborted_intents.remove(&oldest);
            } else {
                break;
            }
        }
        self.aborted_order.push_back(id.clone());
        self.aborted_intents.insert(id);
    }

    fn take_aborted(&mut self, intent_id: &str) -> bool {
        if self.aborted_intents.remove(intent_id) {
            if let Some(pos) = self.aborted_order.iter().position(|x| x == intent_id) {
                self.aborted_order.remove(pos);
            }
            true
        } else {
            false
        }
    }

    /// Returns durable WAL entries waiting for HTTP 200/202 outcome acknowledgment (`AUD-H38b`).
    pub fn pending_ack_entries(&self) -> Vec<WalEntry> {
        self.wal
            .entries
            .iter()
            .filter(|e| e.status == WalStatus::OutcomePendingAck)
            .cloned()
            .collect()
    }

    /// Phase 1 of async durable execution (e.g. non-blocking `Mouth` worker thread):
    /// performs E-stop, abort, barrier, WAL idempotency, safety-bounds, and live consent checks,
    /// persisting `WalStatus::Dispatched` before returning `Ok(None)`.
    pub fn begin_async_intent(
        &mut self,
        cmd: &ExecutableCommand,
        consent: &ConsentMatrix,
        context: SenseContext,
        active_window_title: Option<&str>,
    ) -> Result<Option<CommandExecutionOutcome>, String> {
        if self.e_stop.load(Ordering::Acquire) {
            if let Some(ref gid) = cmd.coordination_group_id {
                self.record_failed_group(gid.clone())?;
            }
            return Ok(Some(CommandExecutionOutcome {
                intent_id: cmd.intent_id.clone(),
                execution_status: "LocalReflexOverride",
                wal_status: None,
                observed_post_state_ref: None,
                reflex_reason: Some("local_estop_kill_switch".to_string()),
                priority: "critical",
                abort_action_taken: Some(abort_policy_tag(cmd.abort_policy)),
                skipped_duplicate: false,
            }));
        }
        if self.take_aborted(&cmd.intent_id) {
            if let Some(ref gid) = cmd.coordination_group_id {
                self.record_failed_group(gid.clone())?;
            }
            return Ok(Some(CommandExecutionOutcome {
                intent_id: cmd.intent_id.clone(),
                execution_status: "Cancelled",
                wal_status: None,
                observed_post_state_ref: None,
                reflex_reason: Some("aborted_before_dispatch".to_string()),
                priority: "critical",
                abort_action_taken: Some(abort_policy_tag(cmd.abort_policy)),
                skipped_duplicate: false,
            }));
        }
        if let Some(prev) = self.wal.lookup(&cmd.intent_id) {
            let status = match prev.status {
                WalStatus::Dispatched => "Unknown",
                WalStatus::OutcomePendingAck | WalStatus::Acked => {
                    match prev.final_outcome_status.as_str() {
                        "ObservedEffect" => "ObservedEffect",
                        "NoObservableChange" => "NoObservableChange",
                        "RejectedPrecondition" => "RejectedPrecondition",
                        "LocalReflexOverride" => "LocalReflexOverride",
                        "Timeout" => "Timeout",
                        "Failed" => "Failed",
                        "Cancelled" => "Cancelled",
                        "Preempted" => "Preempted",
                        _ => "Unknown",
                    }
                }
            };
            return Ok(Some(CommandExecutionOutcome {
                intent_id: cmd.intent_id.clone(),
                execution_status: status,
                wal_status: Some(prev.status),
                observed_post_state_ref: prev.observed_post_state_ref.clone(),
                reflex_reason: Some("deduped_from_durable_wal".to_string()),
                priority: "normal",
                abort_action_taken: None,
                skipped_duplicate: true,
            }));
        }
        if let Some(ref gid) = cmd.coordination_group_id {
            if self.is_group_failed(gid) {
                return Ok(Some(CommandExecutionOutcome {
                    intent_id: cmd.intent_id.clone(),
                    execution_status: "Cancelled",
                    wal_status: None,
                    observed_post_state_ref: None,
                    reflex_reason: Some(format!("coordination_group_aborted:{}", gid)),
                    priority: "normal",
                    abort_action_taken: Some(abort_policy_tag(cmd.abort_policy)),
                    skipped_duplicate: false,
                }));
            }
        }
        if cmd.is_irreversible && !cmd.allow_irreversible {
            return Ok(Some(CommandExecutionOutcome {
                intent_id: cmd.intent_id.clone(),
                execution_status: "RejectedPrecondition",
                wal_status: None,
                observed_post_state_ref: None,
                reflex_reason: Some("safety_bounds_disallow_irreversible".to_string()),
                priority: "normal",
                abort_action_taken: None,
                skipped_duplicate: false,
            }));
        }
        if !cmd.effort_ratio.is_finite()
            || !cmd.max_effort_ratio.is_finite()
            || cmd.effort_ratio < 0.0
            || cmd.max_effort_ratio < 0.0
            || cmd.effort_ratio > cmd.max_effort_ratio
        {
            return Ok(Some(CommandExecutionOutcome {
                intent_id: cmd.intent_id.clone(),
                execution_status: "RejectedPrecondition",
                wal_status: None,
                observed_post_state_ref: None,
                reflex_reason: Some("effort_ratio_exceeds_safety_bound".to_string()),
                priority: "normal",
                abort_action_taken: None,
                skipped_duplicate: false,
            }));
        }
        match consent.check_actuation_in_context(
            cmd.capability,
            cmd.is_irreversible,
            cmd.human_confirmed,
            context,
            active_window_title,
        ) {
            PrivacyCheck::Permitted => {}
            PrivacyCheck::Denied { reason } | PrivacyCheck::Masked { reason, .. } => {
                return Ok(Some(CommandExecutionOutcome {
                    intent_id: cmd.intent_id.clone(),
                    execution_status: "RejectedPrecondition",
                    wal_status: None,
                    observed_post_state_ref: None,
                    reflex_reason: Some(reason.to_string()),
                    priority: "normal",
                    abort_action_taken: None,
                    skipped_duplicate: false,
                }));
            }
        }
        if let Some(ref gid) = cmd.coordination_group_id {
            self.record_failed_group(gid.clone())?;
        }
        self.wal.upsert(WalEntry {
            intent_id: cmd.intent_id.clone(),
            actuator_id: cmd.actuator_id.clone(),
            irreversible: cmd.is_irreversible,
            status: WalStatus::Dispatched,
            final_outcome_status: "Unknown".to_string(),
            observed_post_state_ref: None,
        })?;
        Ok(None)
    }

    /// Phase 2 of async durable execution: records final status into `OutcomePendingAck` WAL.
    pub fn complete_async_intent(
        &mut self,
        cmd: &ExecutableCommand,
        raw_status: &'static str,
        post_ref: Option<String>,
        reflex_reason: Option<String>,
        priority: &'static str,
    ) -> Result<CommandExecutionOutcome, String> {
        let (final_status, final_reason, final_prio) = if self.e_stop.load(Ordering::Acquire) {
            (
                "LocalReflexOverride",
                Some("local_estop_kill_switch".to_string()),
                "critical",
            )
        } else {
            (raw_status, reflex_reason, priority)
        };
        if final_status != "ObservedEffect" {
            if let Some(ref gid) = cmd.coordination_group_id {
                self.record_failed_group(gid.clone())?;
            }
        }
        self.wal.upsert(WalEntry {
            intent_id: cmd.intent_id.clone(),
            actuator_id: cmd.actuator_id.clone(),
            irreversible: cmd.is_irreversible,
            status: WalStatus::OutcomePendingAck,
            final_outcome_status: final_status.to_string(),
            observed_post_state_ref: post_ref.clone(),
        })?;
        if final_status == "ObservedEffect" {
            if let Some(ref gid) = cmd.coordination_group_id { self.complete_group(gid)?; }
        }
        Ok(CommandExecutionOutcome {
            intent_id: cmd.intent_id.clone(),
            execution_status: final_status,
            wal_status: Some(WalStatus::OutcomePendingAck),
            observed_post_state_ref: post_ref,
            reflex_reason: final_reason,
            priority: final_prio,
            abort_action_taken: if final_status == "ObservedEffect" {
                None
            } else {
                Some(abort_policy_tag(cmd.abort_policy))
            },
            skipped_duplicate: false,
        })
    }

    pub fn trigger_e_stop(&self) {
        self.e_stop.store(true, Ordering::Release);
    }

    pub fn clear_e_stop(&self) {
        self.e_stop.store(false, Ordering::Release);
    }

    pub fn mark_outcome_acked(&mut self, intent_id: &str) -> Result<(), String> {
        if let Some(mut entry) = self.wal.lookup(intent_id).cloned() {
            entry.status = WalStatus::Acked;
            self.wal.upsert(entry)?;
        }
        Ok(())
    }

    /// Executes a command safely with zero assumed success:
    /// `execute_fn` performs the real driver call; `re_observe_fn` MUST independently re-observe
    /// the resulting physical/UI state before `ObservedEffect` can ever be emitted.
    pub fn execute<E, O>(
        &mut self,
        cmd: &ExecutableCommand,
        consent: &ConsentMatrix,
        execute_fn: E,
        re_observe_fn: O,
    ) -> Result<CommandExecutionOutcome, String>
    where
        E: FnOnce(&AtomicBool) -> Result<(), String>,
        O: FnOnce() -> Option<String>,
    {
        self.execute_in_context(cmd, consent, SenseContext::Office, None, execute_fn, re_observe_fn)
    }

    pub fn execute_in_context<E, O>(
        &mut self,
        cmd: &ExecutableCommand,
        consent: &ConsentMatrix,
        context: SenseContext,
        active_window_title: Option<&str>,
        execute_fn: E,
        re_observe_fn: O,
    ) -> Result<CommandExecutionOutcome, String>
    where
        E: FnOnce(&AtomicBool) -> Result<(), String>,
        O: FnOnce() -> Option<String>,
    {
        // 1. Hardware E-stop ALWAYS halts unconditionally (`docs/07 §2`), never bypassed by `abort_on_reflex: false`!
        if self.e_stop.load(Ordering::Acquire) {
            if let Some(ref gid) = cmd.coordination_group_id {
                self.record_failed_group(gid.clone())?;
            }
            return Ok(CommandExecutionOutcome {
                intent_id: cmd.intent_id.clone(),
                execution_status: "LocalReflexOverride",
                wal_status: None,
                observed_post_state_ref: None,
                reflex_reason: Some("local_estop_kill_switch".to_string()),
                priority: "critical",
                abort_action_taken: Some(abort_policy_tag(cmd.abort_policy)),
                skipped_duplicate: false,
            });
        }
        if self.take_aborted(&cmd.intent_id) {
            if let Some(ref gid) = cmd.coordination_group_id {
                self.record_failed_group(gid.clone())?;
            }
            return Ok(CommandExecutionOutcome {
                intent_id: cmd.intent_id.clone(),
                execution_status: "Cancelled",
                wal_status: None,
                observed_post_state_ref: None,
                reflex_reason: Some("aborted_before_dispatch".to_string()),
                priority: "critical",
                abort_action_taken: Some(abort_policy_tag(cmd.abort_policy)),
                skipped_duplicate: false,
            });
        }

        // 2. Durable crash-safe idempotency check (NEVER double-execute ANY already-dispatched intent_id!).
        if let Some(prev) = self.wal.lookup(&cmd.intent_id).cloned() {
            let (status, post_ref) = match prev.status {
                WalStatus::Dispatched => {
                    // Crash occurred after `Dispatched` WAL write; reconcile post-state WITHOUT re-running driver!
                    let reconciled_ref = prev
                        .observed_post_state_ref
                        .or_else(|| re_observe_fn().filter(|r| !r.trim().is_empty()));
                    ("Unknown", reconciled_ref)
                }
                WalStatus::OutcomePendingAck | WalStatus::Acked => {
                    let s = match prev.final_outcome_status.as_str() {
                        "ObservedEffect" => "ObservedEffect",
                        "NoObservableChange" => "NoObservableChange",
                        "RejectedPrecondition" => "RejectedPrecondition",
                        "LocalReflexOverride" => "LocalReflexOverride",
                        "Timeout" => "Timeout",
                        "Failed" => "Failed",
                        "Cancelled" => "Cancelled",
                        "Preempted" => "Preempted",
                        _ => "Unknown",
                    };
                    (s, prev.observed_post_state_ref)
                }
            };
            return Ok(CommandExecutionOutcome {
                intent_id: cmd.intent_id.clone(),
                execution_status: status,
                wal_status: Some(prev.status),
                observed_post_state_ref: post_ref,
                reflex_reason: Some("deduped_from_durable_wal".to_string()),
                priority: "normal",
                abort_action_taken: None,
                skipped_duplicate: true,
            });
        }

        // 3. Cross-organ coordination barrier!
        if let Some(ref gid) = cmd.coordination_group_id {
            if self.is_group_failed(gid) {
                return Ok(CommandExecutionOutcome {
                    intent_id: cmd.intent_id.clone(),
                    execution_status: "Cancelled",
                    wal_status: None,
                    observed_post_state_ref: None,
                    reflex_reason: Some(format!("coordination_group_aborted:{}", gid)),
                    priority: "normal",
                    abort_action_taken: Some(abort_policy_tag(cmd.abort_policy)),
                    skipped_duplicate: false,
                });
            }
        }

        // 4. Safety bounds & consent enforcement!
        if cmd.is_irreversible && !cmd.allow_irreversible {
            return Ok(CommandExecutionOutcome {
                intent_id: cmd.intent_id.clone(),
                execution_status: "RejectedPrecondition",
                wal_status: None,
                observed_post_state_ref: None,
                reflex_reason: Some("safety_bounds_disallow_irreversible".to_string()),
                priority: "normal",
                abort_action_taken: None,
                skipped_duplicate: false,
            });
        }
        if !cmd.effort_ratio.is_finite()
            || !cmd.max_effort_ratio.is_finite()
            || cmd.effort_ratio < 0.0
            || cmd.max_effort_ratio < 0.0
            || cmd.effort_ratio > cmd.max_effort_ratio
        {
            return Ok(CommandExecutionOutcome {
                intent_id: cmd.intent_id.clone(),
                execution_status: "RejectedPrecondition",
                wal_status: None,
                observed_post_state_ref: None,
                reflex_reason: Some("effort_ratio_exceeds_safety_bound".to_string()),
                priority: "normal",
                abort_action_taken: None,
                skipped_duplicate: false,
            });
        }
        match consent.check_actuation_in_context(
            cmd.capability,
            cmd.is_irreversible,
            cmd.human_confirmed,
            context,
            active_window_title,
        ) {
            PrivacyCheck::Permitted => {}
            PrivacyCheck::Denied { reason } | PrivacyCheck::Masked { reason, .. } => {
                return Ok(CommandExecutionOutcome {
                    intent_id: cmd.intent_id.clone(),
                    execution_status: "RejectedPrecondition",
                    wal_status: None,
                    observed_post_state_ref: None,
                    reflex_reason: Some(reason.to_string()),
                    priority: "normal",
                    abort_action_taken: None,
                    skipped_duplicate: false,
                });
            }
        }

        // 5. RAII single-authority actuator lock.
        let _guard = self.locks.acquire(&cmd.actuator_id, &cmd.intent_id)?;

        // 6. Persist WAL BEFORE invoking driver!
        if let Some(ref gid) = cmd.coordination_group_id {
            self.record_failed_group(gid.clone())?;
        }
        self.wal.upsert(WalEntry {
            intent_id: cmd.intent_id.clone(),
            actuator_id: cmd.actuator_id.clone(),
            irreversible: cmd.is_irreversible,
            status: WalStatus::Dispatched,
            final_outcome_status: "Unknown".to_string(),
            observed_post_state_ref: None,
        })?;

        // 7. Real driver execution (tracks `max_duration_ms` deadline & `e_stop`).
        let start = Instant::now();
        let exec_res = execute_fn(&self.e_stop);
        let timed_out = cmd.max_duration_ms > 0
            && start.elapsed() > Duration::from_millis(cmd.max_duration_ms);
        if let Err(err) = exec_res {
            if let Some(ref gid) = cmd.coordination_group_id {
                self.record_failed_group(gid.clone())?;
            }
            let post_ref = re_observe_fn().filter(|r| !r.trim().is_empty());
            self.wal.upsert(WalEntry {
                intent_id: cmd.intent_id.clone(),
                actuator_id: cmd.actuator_id.clone(),
                irreversible: cmd.is_irreversible,
                status: WalStatus::OutcomePendingAck,
                final_outcome_status: "Failed".to_string(),
                observed_post_state_ref: post_ref.clone(),
            })?;
            return Ok(CommandExecutionOutcome {
                intent_id: cmd.intent_id.clone(),
                execution_status: "Failed",
                wal_status: Some(WalStatus::OutcomePendingAck),
                observed_post_state_ref: post_ref,
                reflex_reason: Some(err),
                priority: "normal",
                abort_action_taken: Some(abort_policy_tag(cmd.abort_policy)),
                skipped_duplicate: false,
            });
        }

        if self.e_stop.load(Ordering::Acquire) {
            if let Some(ref gid) = cmd.coordination_group_id {
                self.record_failed_group(gid.clone())?;
            }
            // Still re-observe reality even if E-stop fired after partial execution!
            let post_ref = re_observe_fn().filter(|r| !r.trim().is_empty());
            self.wal.upsert(WalEntry {
                intent_id: cmd.intent_id.clone(),
                actuator_id: cmd.actuator_id.clone(),
                irreversible: cmd.is_irreversible,
                status: WalStatus::OutcomePendingAck,
                final_outcome_status: "LocalReflexOverride".to_string(),
                observed_post_state_ref: post_ref.clone(),
            })?;
            return Ok(CommandExecutionOutcome {
                intent_id: cmd.intent_id.clone(),
                execution_status: "LocalReflexOverride",
                wal_status: Some(WalStatus::OutcomePendingAck),
                observed_post_state_ref: post_ref,
                reflex_reason: Some("reflex_fired_during_execution".to_string()),
                priority: "critical",
                abort_action_taken: Some(abort_policy_tag(cmd.abort_policy)),
                skipped_duplicate: false,
            });
        }

        if timed_out {
            if let Some(ref gid) = cmd.coordination_group_id {
                self.record_failed_group(gid.clone())?;
            }
            let post_ref = re_observe_fn().filter(|r| !r.trim().is_empty());
            self.wal.upsert(WalEntry {
                intent_id: cmd.intent_id.clone(),
                actuator_id: cmd.actuator_id.clone(),
                irreversible: cmd.is_irreversible,
                status: WalStatus::OutcomePendingAck,
                final_outcome_status: "Timeout".to_string(),
                observed_post_state_ref: post_ref.clone(),
            })?;
            return Ok(CommandExecutionOutcome {
                intent_id: cmd.intent_id.clone(),
                execution_status: "Timeout",
                wal_status: Some(WalStatus::OutcomePendingAck),
                observed_post_state_ref: post_ref,
                reflex_reason: Some(format!("exceeded_max_duration_ms:{}", cmd.max_duration_ms)),
                priority: "high",
                abort_action_taken: Some(abort_policy_tag(cmd.abort_policy)),
                skipped_duplicate: false,
            });
        }

        // 8. Mandatory real post-action re-observation (zero assumed success!).
        let observed = re_observe_fn();
        let (status, post_ref) = match observed {
            Some(ref r) if !r.trim().is_empty() => ("ObservedEffect", Some(r.clone())),
            _ => ("NoObservableChange", None),
        };
        if status == "NoObservableChange" {
            if let Some(ref gid) = cmd.coordination_group_id {
                self.record_failed_group(gid.clone())?;
            }
        }
        self.wal.upsert(WalEntry {
            intent_id: cmd.intent_id.clone(),
            actuator_id: cmd.actuator_id.clone(),
            irreversible: cmd.is_irreversible,
            status: WalStatus::OutcomePendingAck,
            final_outcome_status: status.to_string(),
            observed_post_state_ref: post_ref.clone(),
        })?;
        if status == "ObservedEffect" {
            if let Some(ref gid) = cmd.coordination_group_id { self.complete_group(gid)?; }
        }
        Ok(CommandExecutionOutcome {
            intent_id: cmd.intent_id.clone(),
            execution_status: status,
            wal_status: Some(WalStatus::OutcomePendingAck),
            observed_post_state_ref: post_ref,
            reflex_reason: None,
            priority: "normal",
            abort_action_taken: None,
            skipped_duplicate: false,
        })
    }
}

fn abort_policy_tag(p: AbortPolicyMode) -> &'static str {
    match p {
        AbortPolicyMode::HaltImmediately => "HaltImmediately",
        AbortPolicyMode::ReturnToSafeState => "ReturnToSafeState",
        AbortPolicyMode::PauseAndReport => "PauseAndReport",
    }
}
