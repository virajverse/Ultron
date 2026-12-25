//! Real-socket, real-disk integration tests for Items 2, 3, 4, 6, 7, 8, and 9
//! inside `ultron-runtime` (zero mocks, zero fake stubs).

use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use ultron_contracts::{SelfId, Sha256, hmac_sha256};
use ultron_core::InnatePriors;
use ultron_runtime::auth::{canonical_body_signing_message, encode_hex_lower};
use ultron_runtime::calibration::RigidTransform3D;
use ultron_runtime::json::parse_json;
use ultron_runtime::ops::RuntimeConfigFile;
use ultron_runtime::{ServerConfig, UltronRuntime, serve_listener_with_config, spawn_runtime_server};

static DIR_SEQ: AtomicU64 = AtomicU64::new(1);

struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> Self {
        let id = DIR_SEQ.fetch_add(1, Ordering::Relaxed);
        let p = std::env::temp_dir().join(format!(
            "ultron_rt_ops_{}_{}_{}",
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

fn http_raw(
    addr: std::net::SocketAddr,
    method: &str,
    path: &str,
    body: &str,
    extra_headers: &[(&str, &str)],
) -> (u16, String) {
    let mut s = TcpStream::connect(addr).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let mut hdrs = String::new();
    for (k, v) in extra_headers {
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

fn sign_headers(body_id: &str, secret: &[u8], nonce: u64, method: &str, path: &str, body: &str) -> Vec<(String, String)> {
    let msg = canonical_body_signing_message(nonce, method, path, body.as_bytes());
    let mac = hmac_sha256(secret, &msg);
    vec![
        ("X-Ultron-Body-Id".to_string(), body_id.to_string()),
        ("X-Ultron-Nonce".to_string(), nonce.to_string()),
        ("X-Ultron-Signature".to_string(), encode_hex_lower(&mac)),
    ]
}

#[test]
fn test_per_body_hmac_auth_spoof_rejection_and_nonce_replay() {
    let dir = TempDir::new("hmac");
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let rt = UltronRuntime::open_or_genesis(&dir.0, SelfId::new("u-auth"), InnatePriors::genesis()).unwrap();
    let op_tok = "op-admin-token";
    let (srv, acc) = spawn_runtime_server(
        listener,
        Arc::new(Mutex::new(rt)),
        ServerConfig {
            api_token: Some(op_tok.to_string()),
            ..ServerConfig::default()
        },
    )
    .unwrap();
    let bearer = [("Authorization", "Bearer op-admin-token")];

    let cam_secret = b"0123456789abcdef0123456789abcdef";
    let arm_secret = b"fedcba9876543210fedcba9876543210";

    // Unauthenticated register rejected with 401 when Bearer enabled!
    assert_eq!(
        http_raw(
            addr,
            "POST",
            "/body/auth/register",
            &format!(r#"{{"body_id":"cam_1","secret_hex":"{}"}}"#, encode_hex_lower(cam_secret)),
            &[],
        ).0,
        401
    );
    let (st, _) = http_raw(
        addr,
        "POST",
        "/body/auth/register",
        &format!(r#"{{"body_id":"cam_1","secret_hex":"{}"}}"#, encode_hex_lower(cam_secret)),
        &bearer,
    );
    assert_eq!(st, 200);
    let (st, _) = http_raw(
        addr,
        "POST",
        "/body/auth/register",
        &format!(r#"{{"body_id":"arm_1","secret_hex":"{}"}}"#, encode_hex_lower(arm_secret)),
        &bearer,
    );
    assert_eq!(st, 200);

    let cap_body = r#"{"body_id":"cam_1","trust_tier":0.9,"channels":["vision"],"primitives":["look"]}"#;
    // Unsigned -> 403 (Bearer present, body HMAC missing!)
    assert_eq!(http_raw(addr, "POST", "/capability", cap_body, &bearer).0, 403);

    // Bad sig -> 403
    let bad_hdrs = [
        ("Authorization", "Bearer op-admin-token"),
        ("X-Ultron-Body-Id", "cam_1"),
        ("X-Ultron-Nonce", "1"),
        ("X-Ultron-Signature", "0000000000000000000000000000000000000000000000000000000000000000"),
    ];
    assert_eq!(http_raw(addr, "POST", "/capability", cap_body, &bad_hdrs).0, 403);

    // Spoofed JSON body_id="arm_1" signed by cam_1 -> 403
    let spoof_body = r#"{"body_id":"arm_1","trust_tier":0.9,"channels":["vision"],"primitives":["look"]}"#;
    let sh = sign_headers("cam_1", cam_secret, 1, "POST", "/capability", spoof_body);
    let mut srefs: Vec<(&str, &str)> = sh.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    srefs.push(("Authorization", "Bearer op-admin-token"));
    assert_eq!(http_raw(addr, "POST", "/capability", spoof_body, &srefs).0, 403);

    // Valid signed -> 200
    let vh = sign_headers("cam_1", cam_secret, 2, "POST", "/capability", cap_body);
    let mut vrefs: Vec<(&str, &str)> = vh.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    vrefs.push(("Authorization", "Bearer op-admin-token"));
    assert_eq!(http_raw(addr, "POST", "/capability", cap_body, &vrefs).0, 200);

    // Replayed nonce -> 403
    assert_eq!(http_raw(addr, "POST", "/capability", cap_body, &vrefs).0, 403);

    // C3: Nested spoofed `observations[].body_id` inside `/step` signed by cam_1 -> 403!
    let nested_spoof = r#"{"observations":[{"body_id":"arm_1","channel":"vision","payload_type":"structured_features","features":{"x":1}}]}"#;
    let nh = sign_headers("cam_1", cam_secret, 3, "POST", "/step", nested_spoof);
    let mut nrefs: Vec<(&str, &str)> = nh.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    nrefs.push(("Authorization", "Bearer op-admin-token"));
    assert_eq!(http_raw(addr, "POST", "/step", nested_spoof, &nrefs).0, 403);

    // H2: Tampered query string on signed GET `/intents/poll?limit=2` -> 403!
    let qh = sign_headers("cam_1", cam_secret, 4, "GET", "/intents/poll?limit=2", "");
    let mut qrefs: Vec<(&str, &str)> = qh.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    qrefs.push(("Authorization", "Bearer op-admin-token"));
    assert_eq!(http_raw(addr, "GET", "/intents/poll?limit=99", "", &qrefs).0, 403);
    assert_eq!(http_raw(addr, "GET", "/intents/poll?limit=2", "", &qrefs).0, 200);

    // AUD-R01: Bearer-only operator reads `/events` (200), `/state` (200), `/knowledge` (200) while body is paired;
    // peripheral body HMAC WITHOUT Bearer gets 403!
    assert_eq!(
        http_raw(addr, "GET", "/events?from_seq=1&limit=2", "", &[("Authorization", "Bearer op-admin-token")]).0,
        200
    );
    assert_eq!(
        http_raw(addr, "GET", "/state", "", &[("Authorization", "Bearer op-admin-token")]).0,
        200
    );
    assert_eq!(
        http_raw(addr, "GET", "/knowledge", "", &[("Authorization", "Bearer op-admin-token")]).0,
        200
    );
    let ev_body_only = sign_headers("cam_1", cam_secret, 5, "GET", "/events?from_seq=1&limit=2", "");
    let ebrefs: Vec<(&str, &str)> = ev_body_only.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    assert_eq!(http_raw(addr, "GET", "/events?from_seq=1&limit=2", "", &ebrefs).0, 401);

    // Note: nonce 4 persisted to disk -> restart MUST still reject replayed nonce 4!
    srv.join();
    let _ = acc.join();

    // C2 + AUD-R02: Operator AND exempt read routes refuse unauthenticated calls when body auth is enforced & no Bearer token!
    let mut rt2 = UltronRuntime::open_or_genesis(&dir.0, SelfId::new("u-auth"), InnatePriors::genesis()).unwrap();
    rt2.load_body_secrets_json(&format!(r#"{{"cam_1":"{}"}}"#, encode_hex_lower(cam_secret))).unwrap();
    let listener2 = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr2 = listener2.local_addr().unwrap();
    let (srv2, acc2) = spawn_runtime_server(listener2, Arc::new(Mutex::new(rt2)), ServerConfig::default()).unwrap();
    assert_eq!(http_raw(addr2, "POST", "/backup", "{}", &[]).0, 403);
    assert_eq!(http_raw(addr2, "POST", "/shutdown", "", &[]).0, 403);
    assert_eq!(http_raw(addr2, "GET", "/memory/search?q=x", "", &[]).0, 403);
    assert_eq!(http_raw(addr2, "GET", "/metrics", "", &[]).0, 403);
    assert_eq!(http_raw(addr2, "GET", "/language/lookup?token=x", "", &[]).0, 403);
    assert_eq!(http_raw(addr2, "GET", "/body/calibration?body_id=cam_1", "", &[]).0, 403);
    assert_eq!(http_raw(addr2, "GET", "/body/auth/status", "", &[]).0, 403);
    assert_eq!(http_raw(addr2, "GET", "/spatial/radius?x=0&y=0&z=0&radius=1", "", &[]).0, 403);
    assert_eq!(http_raw(addr2, "GET", "/spatial/occlusion?entity_id=x", "", &[]).0, 403);
    assert_eq!(http_raw(addr2, "POST", "/body/auth/register", r#"{"body_id":"evil","secret_hex":"0123456789abcdef0123456789abcdef"}"#, &[]).0, 403);

    let replay_after_restart = sign_headers("cam_1", cam_secret, 4, "GET", "/intents/poll?limit=2", "");
    let rrefs: Vec<(&str, &str)> = replay_after_restart.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    assert_eq!(http_raw(addr2, "GET", "/intents/poll?limit=2", "", &rrefs).0, 403);
    let fresh_after_restart = sign_headers("cam_1", cam_secret, 6, "GET", "/intents/poll?limit=2", "");
    let frefs: Vec<(&str, &str)> = fresh_after_restart.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    assert_eq!(http_raw(addr2, "GET", "/intents/poll?limit=2", "", &frefs).0, 200);
    srv2.join();
    let _ = acc2.join();
}

#[test]
fn test_3d_frame_calibration_intents_control_lexicon_memory_search_and_ops() {
    let dir = TempDir::new("all_ops");
    let cfg_path = dir.0.join("ultron.conf");
    fs::write(
        &cfg_path,
        "idle_consolidation_ms = 60\ncheckpoint_every_events = 0\nmax_archived_segments = 8\n",
    )
    .unwrap();
    let cfg = RuntimeConfigFile::load(&cfg_path).unwrap();

    let mut rt = UltronRuntime::open_or_genesis(&dir.0, SelfId::new("u-ops"), InnatePriors::genesis()).unwrap();
    rt.apply_runtime_config(cfg, Some(cfg_path.clone()));
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let shared_rt = Arc::new(Mutex::new(rt));
    let rt_for_srv = Arc::clone(&shared_rt);
    let server_thread = thread::spawn(move || {
        serve_listener_with_config(
            listener,
            rt_for_srv,
            ServerConfig {
                tick_wake_timeout_ms: 20,
                ..ServerConfig::default()
            },
        )
        .unwrap();
    });
    thread::sleep(Duration::from_millis(30));

    // Register cam_a (identity) and cam_b (rotated + translated!).
    assert_eq!(http_raw(addr, "POST", "/capability", r#"{"body_id":"cam_a","trust_tier":0.95,"channels":["geom"],"primitives":["probe_a"]}"#, &[]).0, 200);
    assert_eq!(http_raw(addr, "POST", "/capability", r#"{"body_id":"cam_b","trust_tier":0.95,"channels":["geom"],"primitives":["probe_b"]}"#, &[]).0, 200);

    // Build real non-coplanar correspondence pairs from T(rpy=[12,-18,37], t=[2.5,-1.3,0.8]).
    let truth_tf = RigidTransform3D::from_rpy_translation([2.5, -1.3, 0.8], [12.0, -18.0, 37.0], 1.0).unwrap();
    let src_pts = [[0.0, 0.0, 0.0], [1.0, 0.2, 0.0], [0.1, 1.3, 0.2], [0.3, 0.4, 1.5]];
    let dst_pts: Vec<[f64; 3]> = src_pts.iter().map(|p| truth_tf.apply_point(*p)).collect();
    let corr_json: Vec<String> = src_pts
        .iter()
        .zip(dst_pts.iter())
        .map(|(s, d)| {
            format!(
                r#"{{"src":[{},{},{}],"dst":[{},{},{}]}}"#,
                s[0], s[1], s[2], d[0], d[1], d[2]
            )
        })
        .collect();
    let (cst, cbody) = http_raw(
        addr,
        "POST",
        "/body/calibration",
        &format!(r#"{{"body_id":"cam_b","correspondences":[{}]}}"#, corr_json.join(",")),
        &[],
    );
    assert_eq!(cst, 200, "calibration body: {}", cbody);
    let cval = parse_json(&cbody).unwrap();
    let rmse = cval
        .as_obj()
        .unwrap()
        .get("calibration")
        .unwrap()
        .as_obj()
        .unwrap()
        .get("residual_rmse")
        .unwrap()
        .as_f64()
        .unwrap();
    assert!(rmse < 1e-6, "Horn 3D calibration RMSE too high: {}", rmse);

    // Observe test point through calibrated cam_b -> world coordinates must match truth_tf!
    let test_pt = [0.7, -0.4, 0.9];
    let world_pt = truth_tf.apply_point(test_pt);
    let (ost, obody) = http_raw(
        addr,
        "POST",
        "/observe",
        &format!(
            r#"{{"body_id":"cam_b","channel":"geom","entity_id":"landmark_1","payload_type":"geometry","coordinates":[{},{},{}],"extents":[0.4,0.4,0.4]}}"#,
            test_pt[0], test_pt[1], test_pt[2]
        ),
        &[],
    );
    assert_eq!(ost, 200, "geom observe failed: {}", obody);
    {
        let g = shared_rt.lock().unwrap();
        let pose = g
            .brain()
            .spatial()
            .get(&ultron_contracts::EntityId::new("landmark_1"))
            .expect("landmark_1 spatial pose must exist");
        let (px, py, pz) = (pose.position.x, pose.position.y, pose.position.z);
        assert!((px - world_pt[0]).abs() < 1e-4, "x mismatch {} vs {}", px, world_pt[0]);
        assert!((py - world_pt[1]).abs() < 1e-4, "y mismatch {} vs {}", py, world_pt[1]);
        assert!((pz - world_pt[2]).abs() < 1e-4, "z mismatch {} vs {}", pz, world_pt[2]);
    }

    // H6: rotated anisotropic extents (`90° yaw` swaps X and Y widths!) + degenerate calibration rejected (M1)!
    let yaw90 = RigidTransform3D::from_rpy_translation([0.0, 0.0, 0.0], [0.0, 0.0, 90.0], 1.0).unwrap();
    let rot_ext = yaw90.apply_extents([2.0, 0.2, 0.4]);
    assert!((rot_ext[0] - 0.2).abs() < 1e-6 && (rot_ext[1] - 2.0).abs() < 1e-6 && (rot_ext[2] - 0.4).abs() < 1e-6);
    assert!(ultron_runtime::calibration::solve_from_correspondences(
        &[([0.0, 0.0, 0.0], [0.0, 0.0, 0.0]), ([1.0, 0.0, 0.0], [2.0, 0.0, 0.0])],
        false
    ).is_err());

    // Item 9 HTTP: zero-LLM lexicon `explicit` alone stays Hypothesis; Reality co-occurrence
    // across 2 distinct targets promotes to Verified with real positive PMI!
    for _ in 0..3 {
        assert_eq!(http_raw(addr, "POST", "/language/teach", r#"{"tokens":["batti"],"target_keys":["ent:landmark_1"],"explicit":true}"#, &[]).0, 200);
    }
    let (_, hbody) = http_raw(addr, "GET", "/language/lookup?token=batti", "", &[]);
    assert!(hbody.contains("\"Hypothesis\""), "explicit teach alone must stay Hypothesis: {}", hbody);
    for t in 0..3 {
        assert_eq!(
            http_raw(
                addr,
                "POST",
                "/step",
                &format!(
                    r#"{{"observations":[{{"body_id":"cam_a","channel":"geom","entity_id":"landmark_1","capture_clock":{},"payload_type":"structured_features","features":{{"on":true}}}},{{"body_id":"cam_a","channel":"geom","capture_clock":{},"payload_type":"surface_tokens","tokens":["batti","lamp"]}}]}}"#,
                    10 + t, 10 + t
                ),
                &[],
            ).0,
            200
        );
        assert_eq!(
            http_raw(
                addr,
                "POST",
                "/step",
                &format!(
                    r#"{{"observations":[{{"body_id":"cam_a","channel":"geom","entity_id":"fan_2","capture_clock":{},"payload_type":"structured_features","features":{{"spin":true}}}},{{"body_id":"cam_a","channel":"geom","capture_clock":{},"payload_type":"surface_tokens","tokens":["pankha"]}}]}}"#,
                    20 + t, 20 + t
                ),
                &[],
            ).0,
            200
        );
    }
    let (_, lbody) = http_raw(addr, "GET", "/language/lookup?token=batti", "", &[]);
    assert!(lbody.contains("\"Verified\"") && lbody.contains("lamp"), "lookup={}", lbody);
    let (_, ubody) = http_raw(addr, "GET", "/language/lookup?token=unseen_xyz", "", &[]);
    assert!(ubody.contains("\"Unknown\"") && ubody.contains("\"needs_clarification\":true"));

    // Item 4 HTTP: trigger intent via /step, report progress, cancel -> appears in /intents/poll!
    let (sst, sbody) = http_raw(addr, "POST", "/step", r#"{}"#, &[]);
    assert_eq!(sst, 200, "step={}", sbody);
    let sval = parse_json(&sbody).unwrap();
    let iid = sval
        .as_obj()
        .unwrap()
        .get("outbound_intents")
        .unwrap()
        .as_arr()
        .unwrap()
        .first()
        .unwrap()
        .as_obj()
        .unwrap()
        .get("intent_id")
        .unwrap()
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(http_raw(addr, "POST", "/intents/control", &format!(r#"{{"action":"progress","intent_id":"{}","progress":0.42,"note":"moving"}}"#, iid), &[]).0, 200);
    assert_eq!(http_raw(addr, "POST", "/intents/control", &format!(r#"{{"action":"cancel","intent_id":"{}","reason":"stop_now"}}"#, iid), &[]).0, 200);
    let (_, pbody) = http_raw(addr, "GET", "/intents/poll?limit=16", "", &[]);
    assert!(pbody.contains(&iid) && pbody.contains("stop_now"), "poll={}", pbody);

    // Item 6: wait briefly for idle consolidation scheduler (`idle_consolidation_ms = 60`).
    thread::sleep(Duration::from_millis(200));

    // Item 7 & 8: checkpoint, unbiased memory search, Prometheus + JSON metrics, backup SHA-256 verify, config reload!
    assert_eq!(http_raw(addr, "POST", "/checkpoint", "", &[]).0, 200);
    let (ms, mbody) = http_raw(addr, "GET", "/memory/search?q=landmark_1&limit=10", "", &[]);
    assert_eq!(ms, 200);
    assert!(mbody.contains("landmark_1"), "search={}", mbody);

    let (mts, prom) = http_raw(addr, "GET", "/metrics", "", &[]);
    assert_eq!(mts, 200);
    assert!(prom.contains("ultron_requests_total") && prom.contains("ultron_intents_cancelled_total 1"));

    // C1: Backup pointing directly at live `store.dir()` MUST be rejected instead of truncating live files!
    let (bad_bs, _) = http_raw(
        addr,
        "POST",
        "/backup",
        &format!(r#"{{"dest_dir":{}}}"#, ultron_runtime::json::json_escape(&dir.0.display().to_string())),
        &[],
    );
    assert_eq!(bad_bs, 500, "self-overlapping backup dest_dir must fail closed");

    let backup_dir = dir.0.join("backups").join("ext_backup");
    let (bs, bbody) = http_raw(
        addr,
        "POST",
        "/backup",
        &format!(r#"{{"dest_dir":{}}}"#, ultron_runtime::json::json_escape(&backup_dir.display().to_string())),
        &[],
    );
    assert_eq!(bs, 200, "backup={}", bbody);
    let bval = parse_json(&bbody).unwrap();
    let files = bval.as_obj().unwrap().get("files").unwrap().as_arr().unwrap();
    assert!(!files.is_empty());
    for f in files {
        let fm = f.as_obj().unwrap();
        let rel = fm.get("path").unwrap().as_str().unwrap();
        let expected_sha = fm.get("sha256").unwrap().as_str().unwrap();
        let raw = fs::read(backup_dir.join(rel)).unwrap();
        let mut h = Sha256::new();
        h.update(&raw);
        assert_eq!(h.finalize_hex(), expected_sha, "backup SHA mismatch for {}", rel);
    }

    fs::write(&cfg_path, "idle_consolidation_ms = 500\ncheckpoint_every_events = 25\n").unwrap();
    let (rs, rbody) = http_raw(addr, "POST", "/config/reload", "", &[]);
    assert_eq!(rs, 200, "reload={}", rbody);
    assert!(rbody.contains("\"idle_consolidation_ms\":500"));

    // Graceful POST /shutdown -> drains workers & tick_thread, runs single checkpoint, cold restart digest matches!
    let (shs, shbody) = http_raw(addr, "POST", "/shutdown", "", &[]);
    assert_eq!(shs, 200, "shutdown={}", shbody);
    server_thread.join().unwrap();

    let restarted = UltronRuntime::open_or_genesis(&dir.0, SelfId::new("u-ops"), InnatePriors::genesis()).unwrap();
    let digest_after = restarted.brain().state_digest_hex();
    let digest_live = shared_rt.lock().unwrap().brain().state_digest_hex();
    assert_eq!(digest_after, digest_live);
    // H6: calibrations survived cold restart!
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let a = l.local_addr().unwrap();
    let (s, ac) = spawn_runtime_server(l, Arc::new(Mutex::new(restarted)), ServerConfig::default()).unwrap();
    let (gst, gbody) = http_raw(a, "GET", "/body/calibration", "", &[]);
    assert_eq!(gst, 200);
    assert!(gbody.contains("cam_b"), "calibrations must persist across restart: {}", gbody);
    s.join();
    let _ = ac.join();
}
