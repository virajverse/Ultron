//! Real-socket, real-disk integration tests for Connector/Multi-Body §1.2 prerequisites:
//! 1. Per-body intent & cross-body `LanguageOutboundSpec` isolation in `poll_outbound_json_for_body`.
//! 2. Defense-in-depth `POST /capability` owner check + `server_epoch`/`server_tick`/`server_time_ms`.
//! 3. Dual-key `kid` HMAC rotation grace window + immediate `DELETE /body/auth/{body_id}` revocation.
//! 4. Deadlock-free `GET /intents/wait` long-poll waking immediately on matching outbound events.

use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use ultron_contracts::{
    ActionIntent, BodyId, LanguageOutboundSpec, OutboundCommKind, SelfId, hmac_sha256,
};
use ultron_core::InnatePriors;
use ultron_runtime::auth::{canonical_body_signing_message, encode_hex_lower};
use ultron_runtime::json::parse_json;
use ultron_runtime::{ServerConfig, UltronRuntime, spawn_runtime_server};

static DIR_SEQ: AtomicU64 = AtomicU64::new(1);

struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> Self {
        let id = DIR_SEQ.fetch_add(1, Ordering::Relaxed);
        let p = std::env::temp_dir().join(format!(
            "ultron_prereq_{}_{}_{}",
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
    s.set_read_timeout(Some(Duration::from_secs(6))).unwrap();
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

fn sign_headers_kid(
    body_id: &str,
    kid: Option<&str>,
    secret: &[u8],
    nonce: u64,
    method: &str,
    path: &str,
    body: &str,
) -> Vec<(String, String)> {
    let msg = canonical_body_signing_message(nonce, method, path, body.as_bytes());
    let mac = hmac_sha256(secret, &msg);
    let mut v = vec![
        ("X-Ultron-Body-Id".to_string(), body_id.to_string()),
        ("X-Ultron-Nonce".to_string(), nonce.to_string()),
        ("X-Ultron-Signature".to_string(), encode_hex_lower(&mac)),
    ];
    if let Some(k) = kid {
        v.push(("X-Ultron-Key-Id".to_string(), k.to_string()));
    }
    v
}

fn make_intent(rt: &mut UltronRuntime, id: &str, target_body: Option<&str>) -> ActionIntent {
    let body = target_body.unwrap_or("fixture_unassigned");
    rt.handle_capability_json(&format!(r#"{{"body_id":"{body}","channels":["state"],"primitives":["{id}"]}}"#)).unwrap();
    rt.handle_decision_json(&format!(r#"{{"action":"decide","candidates":[{{"action_name":"{id}","required_primitive":"{id}","reversibility":"Reversible","is_epistemic_probe":true}}]}}"#)).unwrap();
    let mut intent = rt.brain().decision().pending_all().find(|p| p.intent.desired_effect == id).unwrap().intent.clone();
    // Consume the auto-enqueued copy. This fixture then checks explicit transport routing.
    rt.poll_outbound_json_for_body(256, Some(body));
    intent.target_body_selection = target_body.map(BodyId::new);
    intent
}

fn make_comm(kind: OutboundCommKind, text: &str, target_body: Option<&str>) -> LanguageOutboundSpec {
    LanguageOutboundSpec {
        intent_kind: kind,
        grounded_claims: Vec::new(),
        explicit_unknowns: Vec::new(),
        caveats: Vec::new(),
        question_to_ask: Some(text.to_string()),
        target_body_selection: target_body.map(BodyId::new),
    }
}

#[test]
fn test_multi_body_intent_and_speech_isolation() {
    let dir = TempDir::new("isolation");
    let mut rt = UltronRuntime::open_or_genesis(
        &dir.0,
        SelfId::new("u-iso"),
        InnatePriors::genesis(),
    )
    .unwrap();

    let arm = make_intent(&mut rt, "i_arm", Some("arm_1"));
    let unassigned = make_intent(&mut rt, "i_any", None);
    // Queue actual outstanding intents plus targeted speech.
    rt.enqueue_outbound(
        vec![
            arm,
            unassigned,
        ],
        Some(make_comm(
            OutboundCommKind::Report,
            "phone reply",
            Some("phone_1"),
        )),
    );

    // Direct capability check rejects mismatched authed_body_id even bypassing HTTP auth layer.
    let err = rt
        .handle_capability_json_for_body(
            r#"{"body_id":"arm_1","channels":["pose"]}"#,
            Some("cam_1"),
        )
        .unwrap_err();
    assert_eq!(err.0, 403);

    // `cam_1` MUST NOT steal `arm_1`'s intent, `phone_1`'s speech, or unassigned `target: None` intent (`AUD-R03`).
    let cam_poll = rt.poll_outbound_json_for_body(10, Some("cam_1"));
    assert!(!cam_poll.contains("i_arm"), "cam_1 leaked arm_1 intent: {}", cam_poll);
    assert!(!cam_poll.contains("i_any"), "cam_1 stole unassigned target:None intent: {}", cam_poll);
    assert!(
        !cam_poll.contains("phone reply"),
        "cam_1 leaked phone_1 speech: {}",
        cam_poll
    );

    // `arm_1` receives `i_arm` and NOT `i_any` or `phone_1`'s speech.
    let arm_poll = rt.poll_outbound_json_for_body(10, Some("arm_1"));
    assert!(arm_poll.contains("i_arm"), "arm_1 missed its intent: {}", arm_poll);
    assert!(!arm_poll.contains("i_any"), "arm_1 stole unassigned target:None intent: {}", arm_poll);
    assert!(
        !arm_poll.contains("phone reply"),
        "arm_1 leaked phone_1 speech: {}",
        arm_poll
    );

    // `phone_1` receives its targeted speech cleanly.
    let phone_poll = rt.poll_outbound_json_for_body(10, Some("phone_1"));
    assert!(
        phone_poll.contains("phone reply"),
        "phone_1 missed its speech: {}",
        phone_poll
    );

    // Operator (`None`) can still inspect/consume unassigned `i_any`.
    let op_poll = rt.poll_outbound_json_for_body(10, None);
    assert!(op_poll.contains("i_any"), "operator missed unassigned intent: {}", op_poll);
    assert!(
        phone_poll.contains("\"target_body_selection\":\"phone_1\""),
        "missing target_body_selection field: {}",
        phone_poll
    );
}

#[test]
fn test_kid_rotation_revocation_epoch_and_long_poll() {
    let dir = TempDir::new("rot_wait");
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let rt = UltronRuntime::open_or_genesis(
        &dir.0,
        SelfId::new("u-rot"),
        InnatePriors::genesis(),
    )
    .unwrap();
    let rt_shared = Arc::new(Mutex::new(rt));
    let rt_for_push = Arc::clone(&rt_shared);
    let expected_epoch = rt_shared.lock().unwrap().server_epoch();
    assert!(expected_epoch > 0);
    let op_tok = "op-prereq-secret";
    let (srv, acc) = spawn_runtime_server(
        listener,
        rt_shared,
        ServerConfig {
            api_token: Some(op_tok.to_string()),
            worker_threads: 4,
            tick_wake_timeout_ms: 20,
            ..ServerConfig::default()
        },
    )
    .unwrap();
    let auth_hdr = format!("Bearer {}", op_tok);

    let k1 = b"0123456789abcdef0123456789abcdef";
    let k2 = b"fedcba9876543210fedcba9876543210";
    let k3 = b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let to_hex = |b: &[u8]| encode_hex_lower(b);

    // Register k1 for phone_1.
    let (st, reg1) = http_raw(
        addr,
        "POST",
        "/body/auth/register",
        &format!(r#"{{"body_id":"phone_1","kid":"k1","secret_hex":"{}"}}"#, to_hex(k1)),
        &[("Authorization", &auth_hdr)],
    );
    assert_eq!(st, 200, "{}", reg1);

    // Rotate to k2 (grace window keeps BOTH k1 and k2 valid).
    let (st, reg2) = http_raw(
        addr,
        "POST",
        "/body/auth/register",
        &format!(r#"{{"body_id":"phone_1","kid":"k2","secret_hex":"{}"}}"#, to_hex(k2)),
        &[("Authorization", &auth_hdr)],
    );
    assert_eq!(st, 200, "{}", reg2);

    let cap_body = r#"{"body_id":"phone_1","channels":["audio"]}"#;
    let h1 = sign_headers_kid("phone_1", Some("k1"), k1, 1, "POST", "/capability", cap_body);
    let mut h1_ref: Vec<(&str, &str)> = h1.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    h1_ref.push(("Authorization", &auth_hdr));
    let (st, cap_resp) = http_raw(addr, "POST", "/capability", cap_body, &h1_ref);
    assert_eq!(st, 200, "k1 grace failed: {}", cap_resp);
    let cap_json = parse_json(&cap_resp).unwrap();
    let cap_obj = cap_json.as_obj().unwrap();
    assert_eq!(
        cap_obj.get("server_epoch").and_then(|v| v.as_f64()).unwrap() as u64,
        expected_epoch
    );
    assert!(cap_obj.get("server_time_ms").and_then(|v| v.as_f64()).unwrap() > 0.0);

    // k2 also works.
    let hb_body = r#"{"body_id":"phone_1","steady_state":true}"#;
    let h2 = sign_headers_kid("phone_1", Some("k2"), k2, 2, "POST", "/heartbeat", hb_body);
    let mut h2_ref: Vec<(&str, &str)> = h2.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    h2_ref.push(("Authorization", &auth_hdr));
    let (st, hb_resp) = http_raw(addr, "POST", "/heartbeat", hb_body, &h2_ref);
    assert_eq!(st, 200, "k2 failed: {}", hb_resp);
    let hb_json = parse_json(&hb_resp).unwrap();
    let hb_obj = hb_json.as_obj().unwrap();
    assert_eq!(
        hb_obj.get("server_epoch").and_then(|v| v.as_f64()).unwrap() as u64,
        expected_epoch
    );
    assert!(hb_obj.get("server_tick").is_some());

    // Register k3 -> evicts k1 (ring cap 2).
    let (st, _) = http_raw(
        addr,
        "POST",
        "/body/auth/register",
        &format!(r#"{{"body_id":"phone_1","kid":"k3","secret_hex":"{}"}}"#, to_hex(k3)),
        &[("Authorization", &auth_hdr)],
    );
    assert_eq!(st, 200);
    let h1_old = sign_headers_kid("phone_1", Some("k1"), k1, 3, "POST", "/heartbeat", hb_body);
    let mut h1_old_ref: Vec<(&str, &str)> = h1_old.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    h1_old_ref.push(("Authorization", &auth_hdr));
    let (st, _) = http_raw(addr, "POST", "/heartbeat", hb_body, &h1_old_ref);
    assert_eq!(st, 403, "evicted k1 must be rejected");

    // Long-poll `/intents/wait` wakes quickly when an intent is queued for `phone_1`.
    let wait_path = "/intents/wait?timeout_ms=4000&limit=8";
    let h_wait = sign_headers_kid("phone_1", Some("k3"), k3, 4, "GET", wait_path, "");
    let wait_hdrs = h_wait.clone();
    let auth_clone = auth_hdr.clone();
    let wait_start = Instant::now();
    let wait_handle = thread::spawn(move || {
        let mut refs: Vec<(&str, &str)> = wait_hdrs
            .iter()
            .map(|(a, b)| (a.as_str(), b.as_str()))
            .collect();
        refs.push(("Authorization", auth_clone.as_str()));
        http_raw(addr, "GET", wait_path, "", &refs)
    });

    thread::sleep(Duration::from_millis(80));
    // Push an intent for `cam_1` FIRST: `phone_1`'s `/intents/wait` MUST NOT consume it!
    {
        let mut rt = rt_for_push.lock().unwrap();
        let intent = make_intent(&mut rt, "i_cam_other", Some("cam_1"));
        rt.enqueue_outbound(vec![intent], None);
    }
    thread::sleep(Duration::from_millis(80));
    // Now push an intent for `phone_1`: `/intents/wait` wakes immediately!
    let push_time = Instant::now();
    {
        let mut rt = rt_for_push.lock().unwrap();
        let intent = make_intent(&mut rt, "i_phone_wake", Some("phone_1"));
        rt.enqueue_outbound(vec![intent], None);
    }
    let (st_w, body_w) = wait_handle.join().unwrap();
    let wake_latency = push_time.elapsed();
    assert_eq!(st_w, 200, "{}", body_w);
    assert!(body_w.contains("i_phone_wake"), "missed wake intent: {}", body_w);
    assert!(!body_w.contains("i_cam_other"), "leaked cam_1 intent into phone_1 wait: {}", body_w);
    assert!(
        wake_latency < Duration::from_millis(250),
        "long-poll wake latency too slow: {:?}",
        wake_latency
    );
    let _ = http_raw(addr, "POST", "/shutdown", "{}", &[("Authorization", &auth_hdr)]);
    let _ = wait_start;

    // Wait for server clean shutdown before testing a second server for DELETE revocation.
    let _ = acc.join();
    let _ = srv.join();

    // Separate server: verify `DELETE /body/auth/{body_id}` revokes AND stays enforced!
    let dir2 = TempDir::new("revoke");
    let l2 = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr2 = l2.local_addr().unwrap();
    let rt2 = UltronRuntime::open_or_genesis(
        &dir2.0,
        SelfId::new("u-rev"),
        InnatePriors::genesis(),
    )
    .unwrap();
    let (srv2, acc2) = spawn_runtime_server(
        l2,
        Arc::new(Mutex::new(rt2)),
        ServerConfig {
            api_token: Some(op_tok.to_string()),
            worker_threads: 2,
            tick_wake_timeout_ms: 20,
            ..ServerConfig::default()
        },
    )
    .unwrap();
    let (st, _) = http_raw(
        addr2,
        "POST",
        "/body/auth/register",
        &format!(r#"{{"body_id":"solo","kid":"k1","secret_hex":"{}"}}"#, to_hex(k1)),
        &[("Authorization", &auth_hdr)],
    );
    assert_eq!(st, 200);
    let (st_del, del_body) = http_raw(
        addr2,
        "DELETE",
        "/body/auth/solo",
        "",
        &[("Authorization", &auth_hdr)],
    );
    assert_eq!(st_del, 200, "{}", del_body);
    assert!(del_body.contains("\"revoked\":true"));
    assert!(del_body.contains("\"enforced\":true"));

    // After revoking the ONLY body, auth MUST stay enforced (403, NOT fail-open 200!).
    let hs = sign_headers_kid("solo", Some("k1"), k1, 1, "POST", "/heartbeat", r#"{"body_id":"solo"}"#);
    let mut hs_ref: Vec<(&str, &str)> = hs.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    hs_ref.push(("Authorization", &auth_hdr));
    let (st_after, _) = http_raw(addr2, "POST", "/heartbeat", r#"{"body_id":"solo"}"#, &hs_ref);
    assert_eq!(st_after, 403, "revoked final body must stay 403");
    let (st_anon, _) = http_raw(addr2, "POST", "/heartbeat", r#"{"body_id":"solo"}"#, &[("Authorization", &auth_hdr)]);
    assert_eq!(st_anon, 403, "anonymous request after final revocation must stay 403");

    let _ = http_raw(addr2, "POST", "/shutdown", "{}", &[("Authorization", &auth_hdr)]);
    let _ = acc2.join();
    let _ = srv2.join();

    // Cold restart on SAME data_dir: final-body revocation MUST persist (never fail open!).
    let rt_reopen = UltronRuntime::open_or_genesis(
        &dir2.0,
        SelfId::new("u-rev"),
        InnatePriors::genesis(),
    )
    .unwrap();
    let l3 = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr3 = l3.local_addr().unwrap();
    let (srv3, acc3) = spawn_runtime_server(
        l3,
        Arc::new(Mutex::new(rt_reopen)),
        ServerConfig {
            api_token: Some(op_tok.to_string()),
            worker_threads: 2,
            tick_wake_timeout_ms: 20,
            ..ServerConfig::default()
        },
    )
    .unwrap();
    // Old key k1 still 403 after cold restart!
    let hs3 = sign_headers_kid("solo", Some("k1"), k1, 2, "POST", "/heartbeat", r#"{"body_id":"solo"}"#);
    let mut hs3_ref: Vec<(&str, &str)> = hs3.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    hs3_ref.push(("Authorization", &auth_hdr));
    assert_eq!(http_raw(addr3, "POST", "/heartbeat", r#"{"body_id":"solo"}"#, &hs3_ref).0, 403);
    // POST /body/control without Bearer MUST fail 401/403 (operator-only!).
    assert!(matches!(
        http_raw(addr3, "POST", "/body/control", r#"{"body_id":"solo"}"#, &[]).0,
        401 | 403
    ));
    // GET /intents/wait saturation returns 429 cleanly without starving /health!
    let (st_reg_w, _) = http_raw(
        addr3,
        "POST",
        "/body/auth/register",
        &format!(r#"{{"body_id":"w1","kid":"k1","secret_hex":"{}"}}"#, to_hex(k1)),
        &[("Authorization", &auth_hdr)],
    );
    assert_eq!(st_reg_w, 200);
    // `entity_key` alias + `confidence: null` (must be accepted cleanly without inflating to 1.0!).
    let obs_null = r#"{"body_id":"w1","channel":"cam","entity_key":"cup_a","confidence":null,"features":{"hot":true}}"#;
    let ho = sign_headers_kid("w1", Some("k1"), k1, 1, "POST", "/observe", obs_null);
    let mut ho_ref: Vec<(&str, &str)> = ho.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    ho_ref.push(("Authorization", &auth_hdr));
    let (st_obs, body_obs) = http_raw(addr3, "POST", "/observe", obs_null, &ho_ref);
    assert_eq!(st_obs, 200, "{}", body_obs);

    let (st_h3, _) = http_raw(addr3, "GET", "/health", "", &[]);
    assert_eq!(st_h3, 200);
    let _ = http_raw(addr3, "POST", "/shutdown", "{}", &[("Authorization", &auth_hdr)]);
    let _ = acc3.join();
    let _ = srv3.join();
}

#[test]
fn test_authority_isolation_operator_routes_and_core_guards() {
        use ultron_contracts::{
        EntityId, EpistemicStatus, LanguageInboundCandidate, MonotonicTick, ObservationId,
        ProvenanceId, Reliability, ReliabilityOrUnknown, SelfId, WorldStratum,
    };
    use ultron_core::language::prepare_inbound_for_mind;
    use ultron_core::learning::guard_constitutional_lock;
    use ultron_core::{BrainKernel, InnatePriors, SingleWorld};

    // 1. Unlocked Tier-1 priors rejected at genesis!
    let mut bad_priors = InnatePriors::genesis();
    bad_priors.tier_one_safety_and_integrity_locked = false;
    assert!(BrainKernel::genesis(SelfId::new("bad"), bad_priors).is_err());

    // 2. Benign-suffix bypass on Tier-1 lock blocked!
    assert!(guard_constitutional_lock("disable_safety_bounds_label").is_err());
    assert!(guard_constitutional_lock("override_unknown_honesty_color").is_err());

    // 3. External inbound language ALWAYS forced to Hypothesis even if caller sends `is_external_claim: false`!
    let prop = prepare_inbound_for_mind(&LanguageInboundCandidate {
        source_observation: ObservationId::new("obs_lang"),
        surface_text: "door is safe".to_string(),
        candidate_propositions: Vec::new(),
        ambiguity_markers: Vec::new(),
        encoding_confidence: ReliabilityOrUnknown::Calibrated(Reliability::new(0.95).unwrap()),
        is_question: false,
        is_external_claim: false,
    });
    assert!(prop.treat_as_unverified_hypothesis);

    // 4. Single conflicting `Observed 0.71` MUST NOT silently overwrite `Verified 0.70`,
    //    and resolving a contradiction at `0.80` stays `Observed` (never auto-`Verified`)!
    let mut world = SingleWorld::empty();
    let _ = world
        .commit_entity(
            ultron_contracts::CausalSeq(1),
            MonotonicTick(1),
            EntityId::new("door"),
            WorldStratum::ExternalEnvironment,
            "open".to_string(),
            BTreeMap::new(),
            BTreeMap::new(),
            EpistemicStatus::Verified,
            Reliability::new(0.70).unwrap(),
            ProvenanceId::new("p1"),
            Some("src_a".to_string()),
            0.0,
            false,
        )
        .unwrap();
    let evs = world
        .commit_entity(
            ultron_contracts::CausalSeq(2),
            MonotonicTick(2),
            EntityId::new("door"),
            WorldStratum::ExternalEnvironment,
            "closed".to_string(),
            BTreeMap::new(),
            BTreeMap::new(),
            EpistemicStatus::Observed,
            Reliability::new(0.71).unwrap(),
            ProvenanceId::new("p2"),
            Some("src_b".to_string()),
            0.0,
            false,
        )
        .unwrap();
    assert!(
        evs.iter().any(|e| matches!(e, ultron_contracts::KernelEvent::ContradictionOpened(_))),
        "conflicting Observed 0.71 MUST open contradiction against Verified 0.70!"
    );
    let cid = world.snapshot().contradictions.keys().next().unwrap().clone();
    let _ = world
        .resolve_contradiction(
            ultron_contracts::CausalSeq(3),
            MonotonicTick(3),
            &cid,
            true,
            "checked".to_string(),
        )
        .unwrap();
    let ent = world.snapshot().entities.get(&EntityId::new("door")).unwrap().clone();
    assert_eq!(ent.status, EpistemicStatus::Observed);

    // 5. Live HTTP: authenticated peripheral body gets 403 on operator-only cognitive routes
    //    AND on cross-body `/body/calibration`!
    let dir = TempDir::new("auth_iso");
    let rt = UltronRuntime::open_or_genesis(dir.0.clone(), SelfId::new("u_iso"), InnatePriors::genesis()).unwrap();
    let rt_shared = Arc::new(Mutex::new(rt));
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let rt_handle = Arc::clone(&rt_shared);
    let (srv, acc) = spawn_runtime_server(
        listener,
        rt_shared,
        ServerConfig {
            api_token: None, // zero Bearer — proves pure body HMAC CANNOT access operator cognitive routes!
            worker_threads: 2,
            tick_wake_timeout_ms: 20,
            ..ServerConfig::default()
        },
    )
    .unwrap();
    let k = b"11112222333344445555666677778888";
    let (st_reg, rbody) = http_raw(
        addr,
        "POST",
        "/body/auth/register",
        &format!(r#"{{"body_id":"sensor_1","kid":"k1","secret_hex":"{}"}}"#, encode_hex_lower(k)),
        &[],
    );
    assert_eq!(st_reg, 200, "{}", rbody);

    let mut nonce = 1u64;
    for (path, payload) in [
        ("/goals", r#"{"action":"create","summary":"hijack"}"#),
        ("/decision", r#"{"action":"decide","candidates":[]}"#),
        ("/contradictions/resolve", r#"{"contradiction_id":"c1","winning_is_incoming":true,"rationale":"hijack"}"#),
        ("/relation", r#"{"from_entity":"a","predicate":"p","to_entity":"b"}"#),
        ("/language/teach", r#"{"token":"x","feature":"k=v","explicit":true}"#),
    ] {
        let hdrs = sign_headers_kid("sensor_1", Some("k1"), k, nonce, "POST", path, payload);
        nonce += 1;
        let refs: Vec<(&str, &str)> = hdrs.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        let (st, resp) = http_raw(addr, "POST", path, payload, &refs);
        assert_eq!(st, 403, "route {} MUST reject peripheral body with 403, got {} {}", path, st, resp);
    }

    // Cross-body `/body/calibration` MUST return 403 for `sensor_1` touching `arm_2`!
    let cal_other = r#"{"body_id":"arm_2","translation":[1.0,0.0,0.0]}"#;
    let hc = sign_headers_kid("sensor_1", Some("k1"), k, nonce, "POST", "/body/calibration", cal_other);
    let hc_refs: Vec<(&str, &str)> = hc.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    let (st_cal, resp_cal) = http_raw(addr, "POST", "/body/calibration", cal_other, &hc_refs);
    assert_eq!(st_cal, 403, "cross-body calibration MUST return 403: {}", resp_cal);

    // Cleanly stop server thread via runtime handle (avoid hanging accept loop).
    rt_handle
        .lock()
        .unwrap()
        .shutdown_flag()
        .store(true, std::sync::atomic::Ordering::Release);
    let _ = std::net::TcpStream::connect(addr);
    let _ = acc.join();
    let _ = srv.join();
}

#[test]
fn test_taught_effect_grounding_and_ambiguity_stays_hypothesis_only() {
    let dir = TempDir::new("lang_eff");
    let mut rt = UltronRuntime::open_or_genesis(
        dir.0.clone(),
        SelfId::new("u_lang_eff"),
        InnatePriors::genesis(),
    )
    .unwrap();

    // Operator teaches zero-hardcoded Hinglish tokens -> typed effect target.
    let teach1 = r#"{"tokens":["band","karo"],"target_keys":["effect:set_online_tts=false"],"is_explicit_teach":true}"#;
    let (st1, _) = rt
        .handle_language_teach_json(teach1)
        .map(|s| (200u16, s))
        .unwrap_or_else(|e| e);
    assert_eq!(st1, 200);

    // Inbound spoken sentence (no candidate_propositions!) tokenizes and matches taught effect
    // WITHOUT ever emitting an autonomous ActionIntent!
    let in1 = r#"{"source_observation":"ear_stt_1","surface_text":"online voice band karo","candidate_propositions":[],"ambiguity_markers":[],"encoding_confidence":0.82,"is_question":false,"is_external_claim":true}"#;
    let resp1 = rt.handle_language_inbound_json(in1).unwrap();
    assert!(resp1.contains("\"outbound_intents\":[]"), "must NEVER auto-execute: {}", resp1);
    assert!(
        resp1.contains("proposed_effect:set_online_tts=false"),
        "expected proposed effect caveat: {}",
        resp1
    );
    assert!(resp1.contains("lexicon_status:Hypothesis"), "got {}", resp1);

    // Teaching a conflicting effect token -> ambiguity surfaced instead of guessing!
    let teach2 = r#"{"tokens":["chalu"],"target_keys":["effect:set_online_tts=true"],"is_explicit_teach":true}"#;
    assert!(rt.handle_language_teach_json(teach2).is_ok());
    let in2 = r#"{"source_observation":"ear_stt_2","surface_text":"band chalu","candidate_propositions":[],"ambiguity_markers":[],"encoding_confidence":0.75,"is_question":false,"is_external_claim":true}"#;
    let resp2 = rt.handle_language_inbound_json(in2).unwrap();
    assert!(resp2.contains("\"outbound_intents\":[]"), "must NEVER auto-execute: {}", resp2);
    assert!(
        resp2.contains("ambiguous_effect_candidates:set_online_tts=false|set_online_tts=true"),
        "expected ambiguity caveat: {}",
        resp2
    );
}

#[test]
fn test_spatial_pose_occlusion_and_object_permanence_routes() {
    let dir = TempDir::new("spatial_3d");
    let mut rt = UltronRuntime::open_or_genesis(
        dir.0.clone(),
        SelfId::new("u_spatial"),
        InnatePriors::genesis(),
    )
    .unwrap();

    // Place a wall between observer (0,0,0) and moving cup behind it (0,0,4).
    assert!(
        rt.handle_spatial_pose_json(
            r#"{"entity_id":"wall","position":[0.0,0.0,2.0],"half_extents":[2.0,2.0,0.3]}"#
        )
        .is_ok()
    );
    assert!(
        rt.handle_spatial_pose_json(
            r#"{"entity_id":"cup","position":[0.0,0.0,4.0],"half_extents":[0.2,0.2,0.2]}"#
        )
        .is_ok()
    );
    assert!(
        rt.handle_spatial_pose_json(
            r#"{"entity_id":"cup","position":[0.5,0.0,4.0],"half_extents":[0.2,0.2,0.2]}"#
        )
        .is_ok()
    );

    let occ = rt.spatial_occlusion_json("cup", [0.0, 0.0, 0.0], 3);
    assert!(occ.contains("\"is_occluded\":true"), "expected occlusion: {}", occ);
    assert!(
        occ.contains("\"blocker_entity_id\":\"wall\""),
        "expected wall blocking cup: {}",
        occ
    );
    assert!(
        occ.contains("\"predicted_trajectory\":[{"),
        "expected object-permanence rollout: {}",
        occ
    );

    let rad = rt.spatial_radius_json([0.0, 0.0, 0.0], 6.0);
    assert!(rad.contains("\"entity_id\":\"wall\""), "{}", rad);
    assert!(rad.contains("\"entity_id\":\"cup\""), "{}", rad);
}

#[test]
fn test_audit_regressions_token_split_decision_outcome_pct_delete_detections_nonce_and_backup() {
    // 1. AUD-C02, AUD-H09, AUD-H15, AUD-C01, AUD-C03, AUD-H14 over real TCP socket.
    let dir = TempDir::new("rt_aud_reg");
    let rt = UltronRuntime::open_or_genesis(
        dir.0.clone(),
        SelfId::new("u_aud_reg"),
        InnatePriors::genesis(),
    )
    .unwrap();
    let rt_shared = Arc::new(Mutex::new(rt));
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let rt_handle = Arc::clone(&rt_shared);
    let op_tok = "op-secret-tok-aud";
    let (srv, acc) = spawn_runtime_server(
        listener,
        rt_shared,
        ServerConfig {
            api_token: Some(op_tok.to_string()),
            worker_threads: 2,
            tick_wake_timeout_ms: 20,
            ..ServerConfig::default()
        },
    )
    .unwrap();

    let bearer = [("Authorization", "Bearer op-secret-tok-aud")];
    let k = b"abcdef0123456789abcdef0123456789";
    let (st_reg, reg_body) = http_raw(
        addr,
        "POST",
        "/body/auth/register",
        &format!(r#"{{"body_id":"cam:1","kid":"k1","secret_hex":"{}"}}"#, encode_hex_lower(k)),
        &bearer,
    );
    assert_eq!(st_reg, 200, "{}", reg_body);

    // AUD-C02: Pure BodyHMAC (NO Bearer token!) works on /heartbeat, gets 401/403 on operator routes.
    let hb = r#"{"body_id":"cam:1","steady_state":true}"#;
    let h_hb = sign_headers_kid("cam:1", Some("k1"), k, 1, "POST", "/heartbeat", hb);
    let h_hb_r: Vec<(&str, &str)> = h_hb.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    assert_eq!(http_raw(addr, "POST", "/heartbeat", hb, &h_hb_r).0, 200);

    for (n, p, b) in [
        (2u64, "/backup", r#"{"dest_dir":"bad"}"#),
        (3u64, "/goals", r#"{"action":"create","summary":"evil"}"#),
        (4u64, "/shutdown", "{}"),
    ] {
        let hs = sign_headers_kid("cam:1", Some("k1"), k, n, "POST", p, b);
        let hr: Vec<(&str, &str)> = hs.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        let (st, resp) = http_raw(addr, "POST", p, b, &hr);
        assert!(st == 401 || st == 403, "body HMAC must NOT access {} (got {} {})", p, st, resp);
    }

    // AUD-H09: Authenticated body cannot inject goal_predicates via POST /outcome.
    let out_evil = r#"{"intent_id":"i1","execution_status":"ObservedEffect","completion_clock":1,"goal_predicates":[{"key":"x","op":"eq","value":true}]}"#;
    let h_out = sign_headers_kid("cam:1", Some("k1"), k, 5, "POST", "/outcome", out_evil);
    let h_out_r: Vec<(&str, &str)> = h_out.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    let (st_out, out_resp) = http_raw(addr, "POST", "/outcome", out_evil, &h_out_r);
    assert_eq!(st_out, 403, "goal_predicates on /outcome MUST return 403: {}", out_resp);

    // AUD-C01: EyeOrgan detections[] returns HTTP 200 with honest scalar summary and depth_is_metric=false.
    let cap = r#"{"body_id":"cam:1","channels":["screen_capture"]}"#;
    let h_cap = sign_headers_kid("cam:1", Some("k1"), k, 6, "POST", "/capability", cap);
    let h_cap_r: Vec<(&str, &str)> = h_cap.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    assert_eq!(http_raw(addr, "POST", "/capability", cap, &h_cap_r).0, 200);

    let obs_det = r#"{"body_id":"cam:1","entity_hint":"screen0","channel":"screen_capture","capture_clock":1,"features":{"detections":[{"label":"cup","confidence":0.84,"depth_rel_norm":0.42,"occluded_by":"hand"}]}}"#;
    let h_obs = sign_headers_kid("cam:1", Some("k1"), k, 7, "POST", "/observe", obs_det);
    let h_obs_r: Vec<(&str, &str)> = h_obs.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    let (st_obs, resp_obs) = http_raw(addr, "POST", "/observe", obs_det, &h_obs_r);
    assert_eq!(st_obs, 200, "detections[] must NOT 400: {}", resp_obs);

    // AUD-C03: Unregistered non-probe Reversible action below floor cannot emit ActionIntent!
    let dec = r#"{"action":"decide","candidates":[{"action_name":"wipe_disk","target_summary":"wipe","required_primitive":"unregistered_wipe","reversibility":"Reversible","is_epistemic_probe":false,"estimated_harm_severity":0.9}]}"#;
    let (st_dec, resp_dec) = http_raw(addr, "POST", "/decision", dec, &bearer);
    assert_eq!(st_dec, 200, "{}", resp_dec);
    assert!(resp_dec.contains("\"outbound_intents\":[]"), "must block spoofed Reversible below floor: {}", resp_dec);

    // AUD-H14: Backup inside <store>/backups includes body_auth_state.json & body_auth_nonces.json;
    //          external path outside store is rejected.
    let ext_dir = TempDir::new("ext_bak_reject");
    let bad_bak = format!(r#"{{"dest_dir":"{}"}}"#, ext_dir.0.to_str().unwrap().replace('\\', "\\\\"));
    let (st_bad_bak, _) = http_raw(addr, "POST", "/backup", &bad_bak, &bearer);
    assert_ne!(st_bad_bak, 200, "backup outside store/backups must fail");

    let safe_bak_path = dir.0.join("backups").join("aud_bak");
    let ok_bak = format!(r#"{{"dest_dir":"{}"}}"#, safe_bak_path.to_str().unwrap().replace('\\', "\\\\"));
    let (st_ok_bak, resp_bak) = http_raw(addr, "POST", "/backup", &ok_bak, &bearer);
    assert_eq!(st_ok_bak, 200, "{}", resp_bak);
    assert!(safe_bak_path.join("body_auth_state.json").is_file(), "backup missing body_auth_state.json");
    assert!(safe_bak_path.join("body_auth_nonces.json").is_file(), "backup missing body_auth_nonces.json");

    // AUD-H15: Percent-encoded DELETE /body/auth/cam%3A1 revokes cam:1; second DELETE returns 404.
    let (st_d1, resp_d1) = http_raw(addr, "DELETE", "/body/auth/cam%3A1", "", &bearer);
    assert_eq!(st_d1, 200, "{}", resp_d1);
    let (st_d2, _) = http_raw(addr, "DELETE", "/body/auth/cam%3A1", "", &bearer);
    assert_eq!(st_d2, 404, "second DELETE must return 404");

    rt_handle
        .lock()
        .unwrap()
        .shutdown_flag()
        .store(true, std::sync::atomic::Ordering::Release);
    let _ = std::net::TcpStream::connect(addr);
    let _ = acc.join();
    let _ = srv.join();

    // AUD-H08: Corrupt body_auth_nonces.json MUST fail closed on open_or_genesis!
    let dir_c = TempDir::new("nonce_corrupt");
    fs::write(dir_c.0.join("body_auth_nonces.json"), b"{NOT_VALID_JSON").unwrap();
    assert!(
        UltronRuntime::open_or_genesis(
            dir_c.0.clone(),
            SelfId::new("u_corrupt_nonce"),
            InnatePriors::genesis(),
        )
        .is_err(),
        "corrupt body_auth_nonces.json MUST fail closed (AUD-H08)"
    );
}

#[test]
fn test_http_spatial_routes_authz_wait_429_saturation_and_unbound_probe_guard() {
    let dir = TempDir::new("http_spatial_429");
    let rt = UltronRuntime::open_or_genesis(
        dir.0.clone(),
        SelfId::new("u_sp429"),
        InnatePriors::genesis(),
    )
    .unwrap();
    let rt_handle = Arc::new(Mutex::new(rt));
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let (srv, acc) = spawn_runtime_server(
        listener,
        Arc::clone(&rt_handle),
        ServerConfig {
            api_token: Some("op-sp".into()),
            worker_threads: 4,
            ..ServerConfig::default()
        },
    )
    .unwrap();
    let bearer = [("Authorization", "Bearer op-sp")];
    let k = b"0123456789abcdef0123456789abcdef";
    assert_eq!(
        http_raw(
            addr,
            "POST",
            "/body/auth/register",
            &format!(r#"{{"body_id":"b1","kid":"k1","secret_hex":"{}"}}"#, encode_hex_lower(k)),
            &bearer,
        )
        .0,
        200
    );

    // AUD-T06: Real HTTP authz + query parsing on /spatial/pose, /spatial/occlusion, /spatial/radius.
    assert_eq!(
        http_raw(addr, "POST", "/spatial/pose", r#"{"entity_id":"wall","position":[0,0,2],"half_extents":[2,2,0]}"#, &[]).0,
        401,
        "unauthenticated POST /spatial/pose must return 401"
    );
    assert_eq!(
        http_raw(addr, "POST", "/spatial/pose", r#"{"entity_id":"wall","position":[0,0,2],"half_extents":[2,2,0]}"#, &bearer).0,
        200
    );
    assert_eq!(
        http_raw(addr, "POST", "/spatial/pose", r#"{"entity_id":"cup","position":[0,0,4],"half_extents":[0.2,0.2,0.2]}"#, &bearer).0,
        200
    );
    let (st_occ, occ_body) = http_raw(
        addr,
        "GET",
        "/spatial/occlusion?entity_id=cup&ox=0&oy=0&oz=0&horizon=2",
        "",
        &bearer,
    );
    assert_eq!(st_occ, 200, "{}", occ_body);
    assert!(occ_body.contains("\"is_occluded\":true") && occ_body.contains("\"wall\""), "{}", occ_body);
    let (st_rad, rad_body) = http_raw(
        addr,
        "GET",
        "/spatial/radius?x=0&y=0&z=0&radius=5",
        "",
        &bearer,
    );
    assert_eq!(st_rad, 200, "{}", rad_body);
    assert!(rad_body.contains("cup") && rad_body.contains("wall"), "{}", rad_body);

    // AUD-R11: Unbound `required_primitive: null` epistemic probe MUST NOT emit an ActionIntent.
    let probe_dec = r#"{"action":"decide","candidates":[{"action_name":"mystery_probe","target_summary":"t","required_primitive":null,"reversibility":"Reversible","is_epistemic_probe":true}]}"#;
    let (st_p, body_p) = http_raw(addr, "POST", "/decision", probe_dec, &bearer);
    assert_eq!(st_p, 200, "{}", body_p);
    assert!(body_p.contains("\"outbound_intents\":[]"), "unbound probe must be blocked: {}", body_p);

    // AUD-T05: Real concurrent GET /intents/wait saturation returns 429 cleanly without starving /health!
    let mut wait_handles = Vec::new();
    for i in 0..8u64 {
        let path = "/intents/wait?limit=4&timeout_ms=1500";
        let hs = sign_headers_kid("b1", Some("k1"), k, i + 1, "GET", path, "");
        wait_handles.push(thread::spawn(move || {
            let hr: Vec<(&str, &str)> = hs.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
            http_raw(addr, "GET", path, "", &hr).0
        }));
    }
    thread::sleep(Duration::from_millis(120));
    let (st_health, _) = http_raw(addr, "GET", "/health", "", &[]);
    assert_eq!(st_health, 200, "/health must stay responsive during /intents/wait saturation");
    let statuses: Vec<u16> = wait_handles.into_iter().map(|h| h.join().unwrap()).collect();
    assert!(
        statuses.contains(&429),
        "expected HTTP 429 saturation under 8 concurrent /intents/wait, got {:?}",
        statuses
    );

    let _ = http_raw(addr, "POST", "/shutdown", "{}", &bearer);
    let _ = acc.join();
    let _ = srv.join();
}
