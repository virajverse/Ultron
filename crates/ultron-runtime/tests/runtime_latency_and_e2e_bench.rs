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

#[test]
fn visual_object_tracker_live_observe_occlusion_and_restart_parity() {
    let dir = TempDir::new("vis_track_e2e");
    let secret = b"fedcba98765432100123456789abcdef";
    let digest_before_restart: String;
    {
        let rt = UltronRuntime::open_or_genesis(
            dir.0.clone(),
            SelfId::new("u_vis"),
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
                api_token: Some("vis-op".into()),
                worker_threads: 2,
                tick_wake_timeout_ms: 20,
                ..ServerConfig::default()
            },
        )
        .unwrap();

        let bearer = [("Authorization", "Bearer vis-op")];
        assert_eq!(
            http_raw(
                addr,
                "POST",
                "/body/auth/register",
                &format!(
                    r#"{{"body_id":"eye_cam","kid":"k1","secret_hex":"{}"}}"#,
                    encode_hex_lower(secret)
                ),
                &bearer,
            )
            .0,
            200
        );
        let cap = r#"{"body_id":"eye_cam","channels":["vision"]}"#;
        let hc = sign_hdrs("eye_cam", "k1", secret, 1, "POST", "/capability", cap);
        let hcr: Vec<(&str, &str)> = hc.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        assert_eq!(http_raw(addr, "POST", "/capability", cap, &hcr).0, 200);

        // Frame 1: cup detected clearly with relative non-metric depth.
        let f1 = r#"{"body_id":"eye_cam","entity_hint":"eye_frame","channel":"vision","capture_clock":1,"features":{"detections":[{"label":"cup","confidence":0.88,"bbox_norm":[0.10,0.40,0.20,0.55],"depth_rel_norm":0.45,"depth_is_metric":false,"occluded_by":null}]}}"#;
        let h1 = sign_hdrs("eye_cam", "k1", secret, 2, "POST", "/observe", f1);
        let h1r: Vec<(&str, &str)> = h1.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        let (s1, r1) = http_raw(addr, "POST", "/observe", f1, &h1r);
        assert_eq!(s1, 200, "frame1 failed: {}", r1);

        // Frame 2: same cup shifted slightly right (should stay vis_track:1!).
        let f2 = r#"{"body_id":"eye_cam","entity_hint":"eye_frame","channel":"vision","capture_clock":2,"features":{"detections":[{"label":"cup","confidence":0.91,"bbox_norm":[0.13,0.40,0.23,0.55],"depth_rel_norm":0.43,"depth_is_metric":false,"occluded_by":null}]}}"#;
        let h2 = sign_hdrs("eye_cam", "k1", secret, 3, "POST", "/observe", f2);
        let h2r: Vec<(&str, &str)> = h2.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        let (s2, r2) = http_raw(addr, "POST", "/observe", f2, &h2r);
        assert_eq!(s2, 200, "frame2 failed: {}", r2);

        // Frame 3: cup occluded by person (object permanence!).
        let f3 = r#"{"body_id":"eye_cam","entity_hint":"eye_frame","channel":"vision","capture_clock":3,"features":{"detections":[{"label":"cup","confidence":0.72,"bbox_norm":[0.14,0.40,0.24,0.55],"depth_rel_norm":0.43,"depth_is_metric":false,"occluded_by":"person"}]}}"#;
        let h3 = sign_hdrs("eye_cam", "k1", secret, 4, "POST", "/observe", f3);
        let h3r: Vec<(&str, &str)> = h3.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        let (s3, r3) = http_raw(addr, "POST", "/observe", f3, &h3r);
        assert_eq!(s3, 200, "frame3 failed: {}", r3);

        // Frame 4: cup completely absent on empty frame (object permanence keeps vis_track:1 alive!).
        let f4 = r#"{"body_id":"eye_cam","entity_hint":"eye_frame","channel":"vision","capture_clock":4,"features":{"detections":[]}}"#;
        let h4 = sign_hdrs("eye_cam", "k1", secret, 5, "POST", "/observe", f4);
        let h4r: Vec<(&str, &str)> = h4.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        let (s4, r4) = http_raw(addr, "POST", "/observe", f4, &h4r);
        assert_eq!(s4, 200, "frame4 failed: {}", r4);

        let (st, state_json) = http_raw(addr, "GET", "/state", "", &bearer);
        assert_eq!(st, 200, "state failed: {}", state_json);
        let (st_body_only, _) = {
            let hs = sign_hdrs("eye_cam", "k1", secret, 6, "GET", "/state", "");
            let hsr: Vec<(&str, &str)> = hs.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
            http_raw(addr, "GET", "/state", "", &hsr)
        };
        assert_eq!(st_body_only, 401, "peripheral body must NOT dump global /state");
        assert!(state_json.contains("vis_track:1"), "missing vis_track:1: {}", state_json);
        assert!(!state_json.contains("vis_track:2"), "cup spawned duplicate track: {}", state_json);
        assert!(state_json.contains("\"vis_depth_is_metric\":false"), "missing non-metric flag: {}", state_json);
        assert!(state_json.contains("\"vis_occluded\":true"), "missing occluded flag: {}", state_json);
        assert!(state_json.contains("\"vis_occluded_by\":\"person\""), "missing occluder label: {}", state_json);

        // Frame 5: Unknown-confidence detection creates vis_track:2 as Hypothesis with conf 0.0.
        let f5 = r#"{"body_id":"eye_cam","entity_hint":"eye_frame","channel":"vision","capture_clock":5,"features":{"detections":[{"label":"bottle","confidence":null,"bbox_norm":[0.70,0.30,0.82,0.65],"depth_rel_norm":null,"depth_is_metric":false,"occluded_by":null}]}}"#;
        let h5 = sign_hdrs("eye_cam", "k1", secret, 7, "POST", "/observe", f5);
        let h5r: Vec<(&str, &str)> = h5.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        let (s5, r5) = http_raw(addr, "POST", "/observe", f5, &h5r);
        assert_eq!(s5, 200, "frame5 failed: {}", r5);

        {
            let rt = rt_handle.lock().unwrap();
            let tr1 = rt.brain().visual_tracker().get(1).expect("track 1 persisted");
            assert_eq!(tr1.hits, 3);
            assert_eq!(tr1.missed_ticks, 2); // frame 4 empty + frame 5 only bottle
            assert!(tr1.is_occluded);
            let tr2 = rt.brain().visual_tracker().get(2).expect("track 2 created");
            assert_eq!(tr2.confidence, None);
            assert_eq!(tr2.depth_rel_norm, None);
            let e2 = rt.brain().world_snapshot().entities.get(&tr2.entity_id()).cloned().expect("vis_track:2 in world");
            assert_eq!(e2.confidence.get(), 0.0);
            assert_eq!(e2.status, ultron_contracts::EpistemicStatus::Hypothesis);
            digest_before_restart = rt.brain().state_digest_hex();
        }

        rt_handle.lock().unwrap().shutdown_flag().store(true, Ordering::Release);
        let _ = TcpStream::connect(addr);
        let _ = acc.join();
        let _ = srv.join();
    }

    // Reopen from WAL/snapshot and assert bit-exact digest AND VisualObjectTracker reconstruction!
    let rt2 = UltronRuntime::open_or_genesis(
        dir.0.clone(),
        SelfId::new("u_vis"),
        InnatePriors::genesis(),
    )
    .unwrap();
    assert_eq!(rt2.brain().state_digest_hex(), digest_before_restart);
    let tr1 = rt2.brain().visual_tracker().get(1).expect("track 1 restored");
    assert_eq!(tr1.hits, 3);
    assert_eq!(tr1.missed_ticks, 2);
    assert!(tr1.is_occluded);
    assert_eq!(tr1.occluded_by.as_deref(), Some("person"));
    let tr2 = rt2.brain().visual_tracker().get(2).expect("track 2 restored");
    assert_eq!(tr2.confidence, None);
    assert_eq!(tr2.depth_rel_norm, None);
}
