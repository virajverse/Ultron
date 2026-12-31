use std::{fs, path::PathBuf, sync::atomic::{AtomicU64, Ordering}};
use ultron_connector::{command_runner::{CommandRunner, ExecutableCommand, AbortPolicyMode}, consent::{ConsentMatrix, CapabilityKey, ConsentDecision}, registry::SenseContext};
static SEQ: AtomicU64 = AtomicU64::new(0);
struct Store(PathBuf);
impl Store {
    fn new() -> Self {
        let p=std::env::temp_dir().join(format!("ultron_barrier_{}_{}",std::process::id(),SEQ.fetch_add(1,Ordering::Relaxed)));
        fs::create_dir(&p).unwrap(); Self(p)
    }
    fn runner(&self)->CommandRunner { CommandRunner::new(self.0.join("intent.wal")).unwrap() }
}
impl Drop for Store { fn drop(&mut self) { let _=fs::remove_dir_all(&self.0); } }
fn command(id:&str)->ExecutableCommand {
    ExecutableCommand { intent_id:id.into(),actuator_id:"test-file".into(),capability:CapabilityKey::MouseKeyboard,
        coordination_group_id:Some("sequence".into()),allow_irreversible:false,is_irreversible:false,human_confirmed:true,
        effort_ratio:0.1,max_effort_ratio:0.5,max_duration_ms:500,abort_on_reflex:true,abort_policy:AbortPolicyMode::HaltImmediately }
}
fn permit()->ConsentMatrix {let mut c=ConsentMatrix::default();c.set(CapabilityKey::MouseKeyboard,ConsentDecision::Allow);c}
#[test]
fn failed_group_stays_blocked_after_restart() {
    let store=Store::new();let mut runner=store.runner();
    let first=runner.execute(&command("first"),&permit(), |_|Err("operation failed".into()),||None).unwrap();
    assert_eq!(first.execution_status,"Failed");drop(runner);
    let marker=store.0.join("should-not-exist");
    let next=store.runner().execute(&command("next"),&permit(), |_|{fs::write(&marker,b"effect").unwrap();Ok(())},||None).unwrap();
    assert_eq!(next.execution_status,"Cancelled");assert!(!marker.exists());
}
#[test]
fn interrupted_group_requires_reconciliation() {
    let store=Store::new();let mut runner=store.runner();
    assert!(runner.begin_async_intent(&command("first"),&permit(),SenseContext::Office,None).unwrap().is_none());
    drop(runner);
    let next=store.runner().execute(&command("next"),&permit(), |_|panic!("unresolved prerequisite must block"),||None).unwrap();
    assert_eq!(next.execution_status,"Cancelled");
}
#[test]
fn verified_group_step_allows_next_step_after_restart() {
    let store=Store::new();
    let marker=store.0.join("effects");
    let first=store.runner().execute(&command("first"),&permit(),
        |_|{fs::write(&marker,b"first").unwrap();Ok(())},
        ||fs::read_to_string(&marker).ok()).unwrap();
    assert_eq!(first.execution_status,"ObservedEffect");
    let second=store.runner().execute(&command("second"),&permit(),
        |_|{fs::write(&marker,b"second").unwrap();Ok(())},
        ||fs::read_to_string(&marker).ok()).unwrap();
    assert_eq!(second.execution_status,"ObservedEffect");
    assert_eq!(fs::read(&marker).unwrap(),b"second");
}
#[test]
fn non_idempotent_reversible_command_never_double_executes_on_crash_recovery() {
    let store = Store::new();
    let counter_file = store.0.join("toggle_count");
    let mut single_cmd = command("rev-toggle-1");
    single_cmd.coordination_group_id = None;
    single_cmd.is_irreversible = false;

    let bump = |path: &PathBuf| {
        let cur: u64 = fs::read_to_string(path)
            .ok()
            .and_then(|s| s.trim().parse().ok())
            .unwrap_or(0);
        fs::write(path, (cur + 1).to_string()).unwrap();
    };

    // Execute once, then restart before HTTP outcome ack (`OutcomePendingAck` in WAL).
    let out1 = store
        .runner()
        .execute(
            &single_cmd,
            &permit(),
            |_| {
                bump(&counter_file);
                Ok(())
            },
            || fs::read_to_string(&counter_file).ok(),
        )
        .unwrap();
    assert_eq!(out1.execution_status, "ObservedEffect");
    assert_eq!(fs::read_to_string(&counter_file).unwrap(), "1");

    // Replay same `intent_id` after crash/restart -> MUST deduplicate from WAL (count stays 1, NOT 2!).
    let out2 = store
        .runner()
        .execute(
            &single_cmd,
            &permit(),
            |_| {
                bump(&counter_file);
                Ok(())
            },
            || fs::read_to_string(&counter_file).ok(),
        )
        .unwrap();
    assert!(out2.skipped_duplicate);
    assert_eq!(out2.execution_status, "ObservedEffect");
    assert_eq!(fs::read_to_string(&counter_file).unwrap(), "1");
}
