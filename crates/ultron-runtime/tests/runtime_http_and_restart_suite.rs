//! Real end-to-end TCP HTTP integration tests for `ultron-runtime` + `ultron-store`.
//!
//! Verifies live TCP requests, Bearer auth enforcement, `POST /capability`, `POST /observe`,
//! `POST /step`, `POST /checkpoint`, oversized body rejection, and exact `state_digest`
//! parity across full runtime shutdown and cold disk restart.

use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

use ultron_contracts::SelfId;
use ultron_core::InnatePriors;
use ultron_runtime::{MAX_HTTP_BODY_BYTES, UltronRuntime, handle_connection, json::parse_json};

static DIR_SEQ: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let id = DIR_SEQ.fetch_add(1, Ordering::Relaxed);
        let p = std::env::temp_dir().join(format!("ultron_rt_{}_{}_{}", name, std::process::id(), id));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).expect("create temp dir");
        Self(p)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn spawn_single_server(
    runtime: Arc<Mutex<UltronRuntime>>,
    token: Option<String>,
) -> (std::net::SocketAddr, thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
    let addr = listener.local_addr().expect("local addr");
    let handle = thread::spawn(move || {
        if let Ok((stream, _)) = listener.accept() {
            let _ = handle_connection(stream, &runtime, token.as_deref());
        }
    });
    (addr, handle)
}

fn send_http(
    addr: std::net::SocketAddr,
    method: &str,
    path: &str,
    auth: Option<&str>,
    body: &str,
) -> (u16, String) {
    let mut s = TcpStream::connect(addr).expect("connect test server");
    let auth_line = auth
        .map(|t| format!("Authorization: Bearer {}\r\n", t))
        .unwrap_or_default();
    let req = format!(
        "{} {} HTTP/1.1\r\nHost: localhost\r\n{}Content-Length: {}\r\nConnection: close\r\n\r\n{}",
        method,
        path,
        auth_line,
        body.len(),
        body
    );
    s.write_all(req.as_bytes()).expect("write request");
    let mut resp = String::new();
    s.read_to_string(&mut resp).expect("read response");
    let (head, body_out) = resp.split_once("\r\n\r\n").expect("split http response");
    let status: u16 = head
        .lines()
        .next()
        .expect("status line")
        .split_whitespace()
        .nth(1)
        .expect("status code")
        .parse()
        .expect("parse status");
    (status, body_out.to_string())
}

fn do_req(
    rt: &Arc<Mutex<UltronRuntime>>,
    token: Option<&str>,
    method: &str,
    path: &str,
    auth: Option<&str>,
    body: &str,
) -> (u16, String) {
    let (addr, h) = spawn_single_server(Arc::clone(rt), token.map(|s| s.to_string()));
    let res = send_http(addr, method, path, auth, body);
    h.join().expect("join server thread");
    res
}

#[test]
fn test_runtime_http_lifecycle_auth_and_restart_digest_parity() {
    let dir = TempDir::new("http_restart");
    let secret = "rt-test-bearer-secret";
    let digest_before_restart;

    {
        let rt = Arc::new(Mutex::new(
            UltronRuntime::open_or_genesis(&dir.0, SelfId::new("u-rt-1"), InnatePriors::genesis())
                .expect("open genesis runtime"),
        ));

        // 1. `/health` is accessible without Bearer token.
        let (st, health_body) = do_req(&rt, Some(secret), "GET", "/health", None, "");
        assert_eq!(st, 200);
        assert!(health_body.contains("\"status\":\"ok\""));

        // 2. `/state` and mutating endpoints reject missing/wrong Bearer token.
        let (st_unauth, _) = do_req(&rt, Some(secret), "GET", "/state", None, "");
        assert_eq!(st_unauth, 401);
        let (st_bad, _) = do_req(&rt, Some(secret), "GET", "/state", Some("wrong"), "");
        assert_eq!(st_bad, 401);

        // 3. Register capability -> observe (with typed bool/num/cat/null=Unknown) -> silent step -> checkpoint.
        let (st_cap, cap_body) = do_req(
            &rt,
            Some(secret),
            "POST",
            "/capability",
            Some(secret),
            r#"{"body_id":"colab_body","trust_tier":0.9,"channels":["vision"],"primitives":["probe"]}"#,
        );
        assert_eq!(st_cap, 200, "cap body: {}", cap_body);

        let (st_obs, obs_body) = do_req(
            &rt,
            Some(secret),
            "POST",
            "/observe",
            Some(secret),
            r#"{"body_id":"colab_body","channel":"vision","entity_id":"lamp_1","confidence":0.88,"features":{"on":true,"watts":12.5,"color":"warm","temp":null}}"#,
        );
        assert_eq!(st_obs, 200, "obs body: {}", obs_body);

        let (st_step, step_body) = do_req(&rt, Some(secret), "POST", "/step", Some(secret), "");
        assert_eq!(st_step, 200, "step body: {}", step_body);

        let (st_cp, cp_body) = do_req(&rt, Some(secret), "POST", "/checkpoint", Some(secret), "");
        assert_eq!(st_cp, 200, "cp body: {}", cp_body);

        // Post-checkpoint observation persisted onto compacted WAL.
        let (st_obs2, _) = do_req(
            &rt,
            Some(secret),
            "POST",
            "/observe",
            Some(secret),
            r#"{"body_id":"colab_body","channel":"vision","entity_id":"lamp_1","confidence":0.91,"features":{"on":false,"watts":0.0}}"#,
        );
        assert_eq!(st_obs2, 200);

        let (st_state, state_body) = do_req(&rt, Some(secret), "GET", "/state", Some(secret), "");
        assert_eq!(st_state, 200);
        let parsed = parse_json(&state_body).expect("parse state json");
        digest_before_restart = parsed
            .as_obj()
            .unwrap()
            .get("state_digest")
            .unwrap()
            .as_str()
            .unwrap()
            .to_string();

        // 4. Reject oversized HTTP body (`413 Payload Too Large`).
        let (addr, h) = spawn_single_server(Arc::clone(&rt), Some(secret.to_string()));
        let mut s = TcpStream::connect(addr).unwrap();
        let huge = format!(
            "POST /observe HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            secret,
            MAX_HTTP_BODY_BYTES + 1
        );
        s.write_all(huge.as_bytes()).unwrap();
        let mut resp = String::new();
        s.read_to_string(&mut resp).unwrap();
        h.join().unwrap();
        assert!(resp.starts_with("HTTP/1.1 413"), "expected 413, got {}", resp);
    }

    // 5. Cold restart from disk directory reproduces IDENTICAL `state_digest`!
    let restarted = UltronRuntime::open_or_genesis(&dir.0, SelfId::new("ignored"), InnatePriors::genesis())
        .expect("restart from disk");
    assert_eq!(restarted.brain().state_digest_hex(), digest_before_restart);
    assert_eq!(restarted.brain().self_id().as_str(), "u-rt-1");
}
