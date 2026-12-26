//! Real end-to-end integration tests for `ultron_ctl` CLI binary (`AUD-T02`).
//!
//! Spawns a real ephemeral `ultron-runtime` TCP server and executes the compiled
//! `ultron_ctl` executable across operator auth, lexicon teach/lookup, 3D spatial
//! routes, percent-encoded `cam:1` revocation, error exit codes, and clean shutdown.

use std::fs;
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use ultron_contracts::SelfId;
use ultron_core::InnatePriors;
use ultron_runtime::{ServerConfig, UltronRuntime, spawn_runtime_server};

static CTL_DIR_SEQ: AtomicU64 = AtomicU64::new(1);

struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> Self {
        let id = CTL_DIR_SEQ.fetch_add(1, Ordering::Relaxed);
        let p = std::env::temp_dir().join(format!(
            "ultron_ctl_suite_{}_{}_{}",
            tag,
            std::process::id(),
            id
        ));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        Self(p)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn run_ctl(args: &[&str], token: Option<&str>) -> (Option<i32>, String, String) {
    let bin = env!("CARGO_BIN_EXE_ultron_ctl");
    let mut cmd = Command::new(bin);
    cmd.args(args);
    cmd.env_remove("ULTRON_API_TOKEN");
    if let Some(t) = token {
        cmd.env("ULTRON_API_TOKEN", t);
    }
    let out = cmd.output().expect("spawn ultron_ctl");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

#[test]
fn test_ultron_ctl_end_to_end_auth_routes_spatial_revoke_and_bad_args() {
    // 1. Bad CLI flags / missing values / out-of-range --harm -> exit code 2.
    assert_eq!(run_ctl(&[], None).0, Some(2));
    assert_eq!(run_ctl(&["nonexistent-cmd"], None).0, Some(2));
    assert_eq!(run_ctl(&["confirm-effect", "--effect", "a=1", "--harm", "1.5"], None).0, Some(2));
    assert_eq!(run_ctl(&["spatial-pose", "--entity-id", "x", "--pos", "1,2"], None).0, Some(2));
    assert_eq!(run_ctl(&["lookup"], None).0, Some(2));

    // 2. Start real ephemeral `ultron-runtime` server.
    let dir = TempDir::new("e2e");
    let mut rt = UltronRuntime::open_or_genesis(
        dir.0.clone(),
        SelfId::new("u_ctl_e2e"),
        InnatePriors::genesis(),
    )
    .unwrap();
    let secret_hex = "3031323334353637383961626364656630313233343536373839616263646566";
    rt.load_body_secrets_json(&format!(r#"{{"cam:1":"{}"}}"#, secret_hex))
        .unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    let (srv, acc) = spawn_runtime_server(
        listener,
        Arc::new(Mutex::new(rt)),
        ServerConfig {
            api_token: Some("ctl-op-secret".into()),
            worker_threads: 2,
            ..ServerConfig::default()
        },
    )
    .unwrap();

    // 3. Open health works without token; protected routes fail exit 1 without Bearer.
    let (c_h, out_h, _) = run_ctl(&["--endpoint", &addr, "health"], None);
    assert_eq!(c_h, Some(0), "{}", out_h);
    assert!(out_h.contains("HTTP 200"));

    for protected in ["state", "events", "knowledge", "auth-status", "metrics"] {
        let (code, out, _) = run_ctl(&["--endpoint", &addr, protected], None);
        assert_eq!(code, Some(1), "{} should fail without token: {}", protected, out);
        assert!(out.contains("HTTP 401") || out.contains("HTTP 403"), "{}", out);
    }

    // 4. Operator token via env var works cleanly across read + write routes (and empty `--token ""` doesn't wipe env!).
    let tok = Some("ctl-op-secret");
    for ok_cmd in ["state", "events", "knowledge", "auth-status", "metrics"] {
        let (code, out, _) = run_ctl(&["--endpoint", &addr, "--token", "", ok_cmd], tok);
        assert_eq!(code, Some(0), "{} failed: {}", ok_cmd, out);
        assert!(out.contains("HTTP 200"), "{}", out);
    }

    // 5. Lexicon teach + lookup roundtrip.
    let (c_t, out_t, _) = run_ctl(
        &[
            "--endpoint",
            &addr,
            "teach",
            "--tokens",
            "band,karo",
            "--targets",
            "effect:set_online_tts=false",
        ],
        tok,
    );
    assert_eq!(c_t, Some(0), "{}", out_t);
    let (c_l, out_l, _) = run_ctl(&["--endpoint", &addr, "lookup", "--word", "band"], tok);
    assert_eq!(c_l, Some(0), "{}", out_l);
    assert!(out_l.contains("Hypothesis") && out_l.contains("set_online_tts=false"), "{}", out_l);

    // 6. 3D spatial pose + occlusion + radius over real HTTP.
    let (c_w, out_w, _) = run_ctl(
        &[
            "--endpoint",
            &addr,
            "spatial-pose",
            "--entity-id",
            "wall",
            "--pos",
            "0,0,2",
            "--ext",
            "2,2,0",
        ],
        tok,
    );
    assert_eq!(c_w, Some(0), "{}", out_w);
    let (c_c, out_c, _) = run_ctl(
        &[
            "--endpoint",
            &addr,
            "spatial-pose",
            "--entity-id",
            "cup",
            "--pos",
            "0,0,4",
            "--ext",
            "0.2,0.2,0.2",
        ],
        tok,
    );
    assert_eq!(c_c, Some(0), "{}", out_c);
    let (c_o, out_o, _) = run_ctl(
        &[
            "--endpoint",
            &addr,
            "spatial-occlusion",
            "--entity-id",
            "cup",
            "--obs",
            "0,0,0",
            "--steps",
            "2",
        ],
        tok,
    );
    assert_eq!(c_o, Some(0), "{}", out_o);
    assert!(out_o.contains("\"is_occluded\":true") && out_o.contains("wall"), "{}", out_o);
    let (c_r, out_r, _) = run_ctl(
        &[
            "--endpoint",
            &addr,
            "spatial-radius",
            "--center",
            "0,0,0",
            "--radius",
            "5",
        ],
        tok,
    );
    assert_eq!(c_r, Some(0), "{}", out_r);
    assert!(out_r.contains("wall") && out_r.contains("cup"), "{}", out_r);

    // 7. confirm-effect route succeeds cleanly; colon-containing `cam:1` revokes once (200), second returns 404 (exit 1).
    let (c_ce, out_ce, _) = run_ctl(
        &[
            "--endpoint",
            &addr,
            "confirm-effect",
            "--effect",
            "set_online_tts=false",
            "--body-id",
            "cam:1",
            "--harm",
            "0.05",
        ],
        tok,
    );
    assert_eq!(c_ce, Some(0), "{}", out_ce);

    let (c_rv1, out_rv1, _) = run_ctl(&["--endpoint", &addr, "revoke", "--body-id", "cam:1"], tok);
    assert_eq!(c_rv1, Some(0), "{}", out_rv1);
    let (c_rv2, out_rv2, _) = run_ctl(&["--endpoint", &addr, "revoke", "--body-id", "cam:1"], tok);
    assert_eq!(c_rv2, Some(1), "second revoke must exit 1: {}", out_rv2);
    assert!(out_rv2.contains("HTTP 404"), "{}", out_rv2);

    // 8. Clean shutdown via CLI.
    let (c_sd, out_sd, _) = run_ctl(&["--endpoint", &addr, "shutdown"], tok);
    assert_eq!(c_sd, Some(0), "{}", out_sd);
    let _ = acc.join();
    let _ = srv.join();
}
