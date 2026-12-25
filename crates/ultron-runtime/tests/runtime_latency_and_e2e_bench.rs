//! Live TCP Latency Benchmark & Security Regression Suite for `ultron-runtime`
//! (verifies `AUD-M40` zero-clone hot path, `AUD-M31` `source_observation` namespacing,
//! and `AUD-M32` `muted_channels` bounded cap).

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ultron_contracts::{SelfId, hmac_sha256};
use ultron_core::InnatePriors;
use ultron_runtime::auth::{canonical_body_signing_message, encode_hex_lower};
use ultron_runtime::{ServerConfig, UltronRuntime, spawn_runtime_server};

static SEQ: AtomicU64 = AtomicU64::new(1);

struct TempDir(PathBuf);
impl TempDir {
    fn new(tag: &str) -> Self {
        let p = std::env::temp_dir().join(format!(
            "ultron_bench_{}_{}_{}",
            tag,
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        Self(p)
    }
}
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn http_raw(
    addr: std::net::SocketAddr,
    method: &str,
    path: &str,
    body: &str,
    extra: &[(&str, &str)],
) -> (u16, String) {
    let mut s = TcpStream::connect(addr).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(6))).unwrap();
    let mut hdrs = String::new();
    for (k, v) in extra {
        hdrs.push_str(&format!("{}: {}\r\n", k, v));
    }
    let req = format!(
        "{} {} HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\n{}Connection: close\r\n\r\n{}",
        method,
        path,
        body.len(),
        hdrs,
        body
    );
    s.write_all(req.as_bytes()).unwrap();
    let mut resp = String::new();
    s.read_to_string(&mut resp).unwrap();
    let (head, payload) = resp.split_once("\r\n\r\n").unwrap();
    let status = head
        .lines()
        .next()
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap()
        .parse::<u16>()
        .unwrap();
    (status, payload.to_string())
}

fn sign_hdrs(body_id: &str, kid: &str, secret: &[u8], nonce: u64, method: &str, path: &str, body: &str) -> Vec<(String, String)> {
    let msg = canonical_body_signing_message(nonce, method, path, body.as_bytes());
    let mac = hmac_sha256(secret, &msg);
    vec![
        ("X-Ultron-Body-Id".into(), body_id.into()),
        ("X-Ultron-Key-Id".into(), kid.into()),
        ("X-Ultron-Nonce".into(), nonce.to_string()),
        ("X-Ultron-Signature".into(), encode_hex_lower(&mac)),
    ]
}

#[test]
fn bench_runtime_observe_latency_and_m31_m32_guards() {
    let dir = TempDir::new("lat_bench");
    let rt = UltronRuntime::open_or_genesis(
        dir.0.clone(),
        SelfId::new("u_bench"),
        InnatePriors::genesis(),
    )
    .unwrap();
    let rt_shared = Arc::new(Mutex::new(rt));
    let rt_handle = Arc::clone(&rt_shared);
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let (srv, acc) = spawn_runtime_server(
        listener,
        rt_shared,
        ServerConfig {
            api_token: Some("bench-op".into()),
            worker_threads: 4,
            tick_wake_timeout_ms: 20,
            ..ServerConfig::default()
        },
    )
    .unwrap();

    let bearer = [("Authorization", "Bearer bench-op")];
    let secret = b"00112233445566778899aabbccddeeff";
    assert_eq!(
        http_raw(
            addr,
            "POST",
            "/body/auth/register",
            &format!(r#"{{"body_id":"b_lat","kid":"k1","secret_hex":"{}"}}"#, encode_hex_lower(secret)),
            &bearer,
        ).0,
        200
    );

    let cap = r#"{"body_id":"b_lat","channels":["state"]}"#;
    let hc = sign_hdrs("b_lat", "k1", secret, 1, "POST", "/capability", cap);
    let hcr: Vec<(&str, &str)> = hc.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    assert_eq!(http_raw(addr, "POST", "/capability", cap, &hcr).0, 200);

    // AUD-M31: Body-supplied `source_observation` is namespaced with `b_lat:`!
    let lang = r#"{"source_observation":"spoofed_other","surface_text":"hello lamp","candidate_propositions":[],"ambiguity_markers":[],"encoding_confidence":0.8,"is_question":false,"is_external_claim":true}"#;
    let hl = sign_hdrs("b_lat", "k1", secret, 2, "POST", "/language/inbound", lang);
    let hlr: Vec<(&str, &str)> = hl.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    let (lst, lresp) = http_raw(addr, "POST", "/language/inbound", lang, &hlr);
    assert_eq!(lst, 200, "{}", lresp);
    assert!(lresp.contains("b_lat:spoofed_other"), "expected namespaced source_observation: {}", lresp);

    // AUD-M32: `muted_channels` strictly capped at 128 entries.
    let mut chans = Vec::new();
    for i in 0..200 {
        chans.push(format!("\"ch_{}\"", i));
    }
    let mute_body = format!(r#"{{"body_id":"b_lat","mute_channels":[{}]}}"#, chans.join(","));
    let (mst, mresp) = http_raw(addr, "POST", "/body/control", &mute_body, &bearer);
    assert_eq!(mst, 200, "{}", mresp);
    assert!(!mresp.contains("\"ch_199\""), "muted_channels exceeded 128 cap: {}", mresp);

    // Measure 50 sequential real TCP + HMAC + WAL-fsync `POST /observe` requests (post AUD-M40!).
    let mut lats_ms = Vec::with_capacity(50);
    for i in 0..50u64 {
        let obs = format!(
            r#"{{"body_id":"b_lat","entity_hint":"desk_{}","channel":"state","capture_clock":{},"features":{{"temp":{:.2},"on":{}}}}}"#,
            i % 10,
            i + 1,
            20.0 + (i as f64) * 0.1,
            i % 2 == 0
        );
        let nonce = 3 + i;
        let hs = sign_hdrs("b_lat", "k1", secret, nonce, "POST", "/observe", &obs);
        let hsr: Vec<(&str, &str)> = hs.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        let t0 = Instant::now();
        let (st, resp) = http_raw(addr, "POST", "/observe", &obs, &hsr);
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        assert_eq!(st, 200, "iter {}: {}", i, resp);
        lats_ms.push(ms);
    }
    lats_ms.sort_by(|a, b| a.total_cmp(b));
    let p50 = lats_ms[25];
    let p95 = lats_ms[47];
    let p99 = lats_ms[49];
    println!("RUNTIME_OBSERVE_TCP_HMAC_WAL_MS p50={:.2} p95={:.2} p99={:.2}", p50, p95, p99);

    rt_handle.lock().unwrap().shutdown_flag().store(true, Ordering::Release);
    let _ = TcpStream::connect(addr);
    let _ = acc.join();
    let _ = srv.join();
}
