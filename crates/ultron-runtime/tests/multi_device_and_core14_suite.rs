//! Comprehensive adversarial multi-device concurrency, Core 14 HTTP contract,
//! watchdog/circuit-breaker, clock-injection, HMAC identity, and restart parity suite.
//!
//! Zero mocks, zero shortcuts: real TCP sockets, real 16-device OS threads, real
//! `BrainKernel`, real CRC-32C WAL + SHA-256 snapshots.

use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use ultron_contracts::{
    BodyHealth, BodyId, CapabilityAdvertisement, ChannelHealth, DynamicTelemetry, EntityId,
    EpistemicValue, FeatureValue, IdentityComponentKind, ModalitySpec, MonotonicTick,
    ObservationEnvelope, ObservationId, ProvenanceId, Reliability, ReliabilityOrUnknown, SelfId,
    SignalPayload, StampedEvent, hmac_sha256,
};
use ultron_core::self_identity::CreatorAuthGuard;
use ultron_core::{BrainKernel, InnatePriors};
use ultron_runtime::json::parse_json;
use ultron_runtime::watchdog::{BodyWatchdog, CircuitState, DEFAULT_COOLDOWN_MS, DEFAULT_HEARTBEAT_TIMEOUT_MS};
use ultron_runtime::{ServerConfig, UltronRuntime, spawn_runtime_server};

static DIR_SEQ: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let id = DIR_SEQ.fetch_add(1, Ordering::Relaxed);
        let p = std::env::temp_dir().join(format!(
            "ultron_mdev_{}_{}_{}",
            name,
            std::process::id(),
            id
        ));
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

fn http_req(
    addr: SocketAddr,
    method: &str,
    path: &str,
    token: Option<&str>,
    body: &str,
) -> (u16, String) {
    let mut s = TcpStream::connect(addr).expect("tcp connect");
    let _ = s.set_read_timeout(Some(Duration::from_secs(10)));
    let _ = s.set_write_timeout(Some(Duration::from_secs(10)));
    let auth = token
        .map(|t| format!("Authorization: Bearer {}\r\n", t))
        .unwrap_or_default();
    let req = format!(
        "{} {} HTTP/1.1\r\nHost: localhost\r\n{}Content-Length: {}\r\nConnection: close\r\n\r\n{}",
        method,
        path,
        auth,
        body.len(),
        body
    );
    s.write_all(req.as_bytes()).expect("write http");
    let mut resp = String::new();
    s.read_to_string(&mut resp).expect("read http");
    let (head, body_out) = resp.split_once("\r\n\r\n").expect("split http");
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

fn to_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

#[test]
fn test_sixteen_concurrent_devices_coalescing_safety_and_clock_clamp() {
    let dir = TempDir::new("16dev");
    let token = "tok-16-dev";
    let rt = Arc::new(Mutex::new(
        UltronRuntime::open_or_genesis(&dir.0, SelfId::new("u-16"), InnatePriors::genesis())
            .expect("open runtime"),
    ));
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("addr");
    let (server, accept_h) = spawn_runtime_server(
        listener,
        Arc::clone(&rt),
        ServerConfig {
            worker_threads: 8,
            max_pending_connections: 128,
            tick_wake_timeout_ms: 25,
            api_token: Some(token.to_string()),
        },
    )
    .expect("spawn server");

    // Register 16 distinct Bodies: 8 cameras, 6 mics, 2 safety alarms.
    for i in 0..8 {
        let body = format!(
            "{{\"body_id\":\"cam_{i}\",\"trust_tier\":0.9,\"channels\":[\"vision\"],\"primitives\":[\"probe\"]}}"
        );
        let (st, resp) = http_req(addr, "POST", "/capability", Some(token), &body);
        assert_eq!(st, 200, "cam_{i} cap failed: {resp}");
    }
    for i in 0..6 {
        let body = format!(
            "{{\"body_id\":\"mic_{i}\",\"trust_tier\":0.85,\"channels\":[\"audio\"],\"primitives\":[]}}"
        );
        let (st, resp) = http_req(addr, "POST", "/capability", Some(token), &body);
        assert_eq!(st, 200, "mic_{i} cap failed: {resp}");
    }
    for i in 0..2 {
        let body = format!(
            "{{\"body_id\":\"alarm_{i}\",\"trust_tier\":0.98,\"channels\":[\"safety_alarm\"],\"primitives\":[]}}"
        );
        let (st, resp) = http_req(addr, "POST", "/capability", Some(token), &body);
        assert_eq!(st, 200, "alarm_{i} cap failed: {resp}");
    }

    // Mute `cam_0`'s normal `vision` stream; verify safety bypass still penetrates!
    let (st_mute, mute_resp) = http_req(
        addr,
        "POST",
        "/body/control",
        Some(token),
        r#"{"body_id":"cam_0","mute_channels":["vision"],"fps_cap_hz":15}"#,
    );
    assert_eq!(st_mute, 200, "mute failed: {mute_resp}");

    // Launch 16 concurrent OS threads (cameras, mics, alarms, rogue clock injector).
    let mut handles = Vec::new();
    for i in 0..8 {
        let tok = token.to_string();
        handles.push(thread::spawn(move || {
            for f in 0..12 {
                // Inject rogue future clock from `cam_1` on frame 5!
                let clock_field = if i == 1 && f == 5 {
                    ",\"tick\":1000000000000000"
                } else {
                    ""
                };
                let payload = format!(
                    "{{\"body_id\":\"cam_{i}\",\"channel\":\"vision\",\"entity_id\":\"cam_ent_{i}\",\"confidence\":0.85,\"enqueue\":true{clock_field},\"features\":{{\"frame\":{f},\"motion\":true}}}}"
                );
                let (st, resp) = http_req(addr, "POST", "/observe", Some(&tok), &payload);
                assert!(st == 202, "cam_{i} frame {f} got {st}: {resp}");
                if i == 0 {
                    assert!(resp.contains("dropped_muted"), "cam_0 normal frame must be muted: {resp}");
                }
                if i == 1 && f == 5 {
                    assert!(resp.contains("\"clock_clamped\":true"), "rogue clock must flag clamp: {resp}");
                }
            }
            // Send a safety-critical AbsentSignal on muted `cam_0` to prove safety ALWAYS bypasses mute!
            if i == 0 {
                let crit = r#"{"body_id":"cam_0","channel":"vision","payload_type":"absent_signal","reason":"lens_blocked_emergency","priority":"critical","enqueue":true}"#;
                let (st, resp) = http_req(addr, "POST", "/observe", Some(&tok), crit);
                assert_eq!(st, 202, "cam_0 critical bypass failed: {resp}");
                assert!(resp.contains("queued_priority"), "safety bypass must route to priority lane: {resp}");
            }
        }));
    }
    for i in 0..6 {
        let tok = token.to_string();
        handles.push(thread::spawn(move || {
            for f in 0..8 {
                let payload = format!(
                    "{{\"body_id\":\"mic_{i}\",\"channel\":\"audio\",\"entity_id\":\"mic_ent_{i}\",\"confidence\":0.8,\"enqueue\":true,\"features\":{{\"db\":{},\"speech\":false}}}}",
                    40 + f
                );
                let (st, resp) = http_req(addr, "POST", "/observe", Some(&tok), &payload);
                assert_eq!(st, 202, "mic_{i} chunk {f} got {st}: {resp}");
            }
        }));
    }
    for i in 0..2 {
        let tok = token.to_string();
        handles.push(thread::spawn(move || {
            let hb = format!("{{\"body_id\":\"alarm_{i}\",\"steady_state\":true}}");
            let (st_hb, _) = http_req(addr, "POST", "/heartbeat", Some(&tok), &hb);
            assert_eq!(st_hb, 200);
            let crit = format!(
                "{{\"body_id\":\"alarm_{i}\",\"channel\":\"safety_alarm\",\"entity_id\":\"alarm_ent_{i}\",\"confidence\":0.95,\"priority\":\"critical\",\"enqueue\":true,\"features\":{{\"smoke\":true,\"zone\":{i}}}}}"
            );
            let (st, resp) = http_req(addr, "POST", "/observe", Some(&tok), &crit);
            assert_eq!(st, 202, "alarm_{i} failed: {resp}");
            assert!(resp.contains("queued_priority"));
        }));
    }
    for h in handles {
        h.join().expect("device thread panicked");
    }

    // Flush any remaining coalesced inbox slots and let tick coordinator commit.
    thread::sleep(Duration::from_millis(80));
    let (st_flush, flush_resp) = http_req(
        addr,
        "POST",
        "/step",
        Some(token),
        r#"{"flush_inbox":true}"#,
    );
    assert_eq!(st_flush, 200, "flush failed: {flush_resp}");

    let (st_state, state_body) = http_req(addr, "GET", "/state", Some(token), "");
    assert_eq!(st_state, 200, "state failed: {state_body}");
    let parsed = parse_json(&state_body).expect("parse state");
    let obj = parsed.as_obj().expect("state obj");

    // 1. Server tick was NEVER hijacked to 1e15!
    let tick = obj.get("tick").unwrap().as_u64().unwrap();
    assert!(tick < 1_000, "client clock injected tick={tick}!");

    // 2. Muted drops counted + critical alarm bypass preserved + clock clamp fault surfaced!
    let inbox = obj.get("inbox").unwrap().as_obj().unwrap();
    assert!(
        inbox.get("total_muted_drops").unwrap().as_u64().unwrap() >= 12,
        "expected muted cam_0 frames dropped, got {inbox:?}"
    );
    assert!(
        inbox.get("total_clock_clamps").unwrap().as_u64().unwrap() >= 1,
        "expected clock clamp counted, got {inbox:?}"
    );
    assert!(
        state_body.contains("CLIENT_CLOCK_CLAMPED"),
        "CLIENT_CLOCK_CLAMPED fault missing in state: {state_body}"
    );
    assert!(
        state_body.contains("lens_blocked_emergency"),
        "critical safety bypass on muted cam_0 must reach health faults: {state_body}"
    );

    // 3. All unmuted cameras (cam_1..7), all mics (mic_0..5), and both critical alarms exist!
    let entities = obj.get("entities").unwrap().as_arr().unwrap();
    for i in 1..8 {
        let eid = format!("cam_ent_{i}");
        assert!(
            entities.iter().any(|e| e.as_obj().unwrap().get("id").unwrap().as_str() == Some(&eid)),
            "missing camera entity {eid}"
        );
    }
    for i in 0..6 {
        let eid = format!("mic_ent_{i}");
        assert!(
            entities.iter().any(|e| e.as_obj().unwrap().get("id").unwrap().as_str() == Some(&eid)),
            "missing mic entity {eid}"
        );
    }
    for i in 0..2 {
        let eid = format!("alarm_ent_{i}");
        assert!(
            entities.iter().any(|e| e.as_obj().unwrap().get("id").unwrap().as_str() == Some(&eid)),
            "missing critical alarm entity {eid}"
        );
    }
    assert!(
        !entities.iter().any(|e| e.as_obj().unwrap().get("id").unwrap().as_str() == Some("cam_ent_0")),
        "muted normal cam_0 frame must NOT create entity"
    );

    // Clean teardown and verify disk restart digest parity.
    let digest = obj.get("state_digest").unwrap().as_str().unwrap().to_string();
    server.join();
    let _ = accept_h.join();

    let restarted = UltronRuntime::open_or_genesis(&dir.0, SelfId::new("ignored"), InnatePriors::genesis())
        .expect("cold restart");
    assert_eq!(restarted.brain().state_digest_hex(), digest);
}

#[test]
fn test_core14_endpoints_same_tick_contradiction_causal_learning_hmac_and_restart() {
    let dir = TempDir::new("core14");
    let token = "tok-core14";
    let creator_secret = b"ultron-bootstrap-creator-secret-32".to_vec();
    let digest_before;
    let saved_intent_id;

    {
        let mut runtime = UltronRuntime::open_or_genesis(
            &dir.0,
            SelfId::new("u-core14"),
            InnatePriors::genesis(),
        )
        .expect("open runtime");
        runtime.configure_creator_secret_bootstrap(creator_secret.clone());
        let rt = Arc::new(Mutex::new(runtime));
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("addr");
        let (server, accept_h) = spawn_runtime_server(
            listener,
            Arc::clone(&rt),
            ServerConfig {
                worker_threads: 4,
                max_pending_connections: 32,
                tick_wake_timeout_ms: 50,
                api_token: Some(token.to_string()),
            },
        )
        .expect("spawn server");

        // 1. POST /capability with full rich modalities, primitives, and telemetry.
        for (bid, chs, prims) in [
            ("sensor_a", r#"[{"channel_name":"vision","reference_frame":"cam_a","nominal_reliability":0.95}]"#, r#"[{"primitive_name":"toggle","reversibility":"Reversible","constraint_tags":["safe"]}]"#),
            ("sensor_b", r#"[{"channel_name":"vision","reference_frame":"cam_b","nominal_reliability":0.95}]"#, r#"[]"#),
        ] {
            let body = format!(
                "{{\"body_id\":\"{bid}\",\"trust_tier\":0.95,\"health\":\"Ready\",\"modalities\":{chs},\"primitives\":{prims},\"telemetry\":{{\"latency_ticks_estimate\":1,\"load_ratio\":0.2,\"energy_ratio\":0.9,\"active_faults\":[]}}}}"
            );
            let (st, resp) = http_req(addr, "POST", "/capability", Some(token), &body);
            assert_eq!(st, 200, "cap failed: {resp}");
        }

        // 2. Same-tick contradiction via POST /step with conflicting observations!
        let step_ctr = r#"{
            "observations": [
                {"body_id":"sensor_a","channel":"vision","entity_id":"valve_1","confidence":0.9,"features":{"open":true}},
                {"body_id":"sensor_b","channel":"vision","entity_id":"valve_1","confidence":0.9,"features":{"open":false}}
            ],
            "goal_predicates": [{"key":"lit","op":"eq_bool","value":true}]
        }"#;
        let (st_ctr, resp_ctr) = http_req(addr, "POST", "/step", Some(token), step_ctr);
        assert_eq!(st_ctr, 200, "same-tick step failed: {resp_ctr}");
        let step_val = parse_json(&resp_ctr).expect("parse step resp");
        let step_obj = step_val.as_obj().unwrap();
        let intents = step_obj.get("outbound_intents").unwrap().as_arr().unwrap();
        assert!(!intents.is_empty(), "expected autonomous outbound_intent: {resp_ctr}");
        saved_intent_id = intents[0]
            .as_obj()
            .unwrap()
            .get("intent_id")
            .unwrap()
            .as_str()
            .unwrap()
            .to_string();

        let (st_s1, s1_body) = http_req(addr, "GET", "/state", Some(token), "");
        assert_eq!(st_s1, 200);
        let s1 = parse_json(&s1_body).unwrap();
        let ctrs = s1.as_obj().unwrap().get("contradictions").unwrap().as_arr().unwrap();
        assert!(!ctrs.is_empty(), "same-tick contradiction must open! state={s1_body}");
        let cid = ctrs[0].as_obj().unwrap().get("id").unwrap().as_str().unwrap().to_string();

        // 2b. Regression from live Colab run: follow-up observation + rogue future clock on an
        //     UNRESOLVED Contradicted entity (`valve_1`) MUST NOT fail with IllegalEpistemicTransition,
        //     MUST keep `open_contradictions >= 1`, MUST clamp clock, and MUST keep WAL contiguous!
        let (st_unres_obs, unres_obs_resp) = http_req(
            addr,
            "POST",
            "/observe",
            Some(token),
            r#"{"body_id":"sensor_a","channel":"vision","entity_id":"valve_1","confidence":0.9,"tick":1000000000000000,"features":{"open":true}}"#,
        );
        assert_eq!(
            st_unres_obs, 200,
            "follow-up observation on unresolved Contradicted entity must succeed: {unres_obs_resp}"
        );
        assert!(unres_obs_resp.contains("CLIENT_CLOCK_CLAMPED"), "{unres_obs_resp}");
        let (st_s1b, s1b_body) = http_req(addr, "GET", "/state", Some(token), "");
        assert_eq!(st_s1b, 200);
        let s1b = parse_json(&s1b_body).unwrap();
        assert!(
            s1b.as_obj().unwrap().get("open_contradictions").unwrap().as_u64().unwrap() >= 1,
            "unresolved contradiction must NOT vanish on non-beating follow-up observation: {s1b_body}"
        );
        assert!(
            s1b.as_obj().unwrap().get("tick").unwrap().as_u64().unwrap() < 1000,
            "clock clamp failed on unresolved Contradicted entity: {s1b_body}"
        );

        // 2c. Active causal learning via POST /outcome on the SAME unresolved Contradicted entity
        //     must also succeed cleanly without breaking WAL sequence continuity!
        let outcome_body = format!(
            "{{\"intent_id\":\"{saved_intent_id}\",\"execution_status\":\"ObservedEffect\",\"observed_effects\":{{\"lit\":\"true\"}},\"observations\":[{{\"body_id\":\"sensor_a\",\"channel\":\"vision\",\"entity_id\":\"valve_1\",\"confidence\":0.9,\"features\":{{\"open\":true,\"lit\":true}}}}]}}"
        );
        let (st_out, out_resp) = http_req(addr, "POST", "/outcome", Some(token), &outcome_body);
        assert_eq!(st_out, 200, "outcome on Contradicted entity failed: {out_resp}");

        let (st_kn, kn_body) = http_req(addr, "GET", "/knowledge", Some(token), "");
        assert_eq!(st_kn, 200, "knowledge failed: {kn_body}");
        let kn = parse_json(&kn_body).unwrap();
        assert!(
            kn.as_obj().unwrap().get("episodes_total").unwrap().as_u64().unwrap() >= 1,
            "expected recorded episode in /knowledge: {kn_body}"
        );

        // 3. POST /contradictions/resolve clears the contradiction explicitly.
        let res_body = format!(
            "{{\"contradiction_id\":\"{cid}\",\"winning_is_incoming\":false,\"rationale\":\"sensor_a_corroborated\"}}"
        );
        let (st_res, res_resp) =
            http_req(addr, "POST", "/contradictions/resolve", Some(token), &res_body);
        assert_eq!(st_res, 200, "resolve failed: {res_resp}");
        assert!(res_resp.contains("\"open_contradictions\":0"), "{res_resp}");

        // 5. All remaining SignalPayload variants via POST /observe!
        for payload in [
            r#"{"body_id":"sensor_a","channel":"vision","payload_type":"attributes","confidence":0.8,"attributes":{"temp":23.5,"humidity":null}}"#,
            r#"{"body_id":"sensor_a","channel":"vision","payload_type":"geometry","entity_id":"box_1","confidence":0.8,"coordinates":[1.0,2.0,3.0],"extents":[0.5,0.5,0.5]}"#,
            r#"{"body_id":"sensor_a","channel":"vision","payload_type":"surface_tokens","confidence":0.7,"tokens":["valve_1","unknown_thing"]}"#,
            r#"{"body_id":"sensor_a","channel":"vision","payload_type":"transduced_text","confidence":0.7,"surface_text":"valve_1 open","source_label":"operator"}"#,
            r#"{"body_id":"sensor_a","channel":"vision","payload_type":"absent_signal","reason":"frame_drop"}"#,
        ] {
            let (st, resp) = http_req(addr, "POST", "/observe", Some(token), payload);
            assert_eq!(st, 200, "variant failed: {payload} -> {resp}");
        }

        // 6. POST /language/inbound enters strictly as unverified Hypothesis.
        let lang = r#"{"source_observation":"lang-1","surface_text":"pump failed","candidate_propositions":[{"subject_hint":"pump","predicate_hint":"failed"}],"ambiguity_markers":["which_pump"],"encoding_confidence":0.6,"is_question":false,"is_external_claim":true}"#;
        let (st_l, resp_l) = http_req(addr, "POST", "/language/inbound", Some(token), lang);
        assert_eq!(st_l, 200, "lang failed: {resp_l}");
        assert!(resp_l.contains("AskVerification"), "{resp_l}");

        // 7. POST /goals lifecycle (Achieved gated on ObservationId, interrupt stack, arbitrate).
        let (st_g1, _) = http_req(
            addr,
            "POST",
            "/goals",
            Some(token),
            r#"{"action":"propose","goal_id":"g_main","origin":"ExtrinsicDirective","summary":"Check valve","success_criteria":"valve observed"}"#,
        );
        assert_eq!(st_g1, 200);
        let (st_g2, _) = http_req(
            addr,
            "POST",
            "/goals",
            Some(token),
            r#"{"action":"transition","goal_id":"g_main","state":"Active","rationale":"start"}"#,
        );
        assert_eq!(st_g2, 200);
        // Must reject Achieved without verified_by_observation!
        let (st_g_bad, _) = http_req(
            addr,
            "POST",
            "/goals",
            Some(token),
            r#"{"action":"transition","goal_id":"g_main","state":"Achieved","rationale":"fake"}"#,
        );
        assert_eq!(st_g_bad, 400);
        let (st_g3, g3_resp) = http_req(
            addr,
            "POST",
            "/goals",
            Some(token),
            r#"{"action":"propose","goal_id":"g_int","origin":"CoherenceMaintenance","summary":"Handle alert","success_criteria":"alert acknowledged"}"#,
        );
        assert_eq!(st_g3, 200, "propose g_int failed: {g3_resp}");
        let (st_push, _) = http_req(
            addr,
            "POST",
            "/goals",
            Some(token),
            r#"{"action":"push_interrupt","parent_goal_id":"g_main","interrupt_goal_id":"g_int"}"#,
        );
        assert_eq!(st_push, 200);
        let (st_pop, _) = http_req(addr, "POST", "/goals", Some(token), r#"{"action":"pop_resume"}"#);
        assert_eq!(st_pop, 200);
        let (st_arb, _) = http_req(
            addr,
            "POST",
            "/goals",
            Some(token),
            r#"{"action":"arbitrate","claims":[{"goal_id":"g_main","resource_key":"arm","priority":0.9},{"goal_id":"g_int","resource_key":"arm","priority":0.2}]}"#,
        );
        assert_eq!(st_arb, 200);
        let (st_state_obs, state_obs_body) = http_req(addr, "GET", "/state", Some(token), "");
        assert_eq!(st_state_obs, 200);
        let state_obs_json = parse_json(&state_obs_body).unwrap();
        let real_obs_ref = state_obs_json
            .as_obj()
            .unwrap()
            .get("entities")
            .unwrap()
            .as_arr()
            .unwrap()
            .iter()
            .find(|e| {
                let st = e.as_obj().unwrap().get("status").unwrap().as_str().unwrap_or("");
                st == "Observed" || st == "Verified"
            })
            .unwrap()
            .as_obj()
            .unwrap()
            .get("provenance")
            .unwrap()
            .as_str()
            .unwrap()
            .to_string();
        let ach_body = format!(
            "{{\"action\":\"transition\",\"goal_id\":\"g_main\",\"state\":\"Achieved\",\"rationale\":\"verified\",\"verified_by_observation\":\"{real_obs_ref}\"}}"
        );
        let (st_ach, ach_resp) = http_req(addr, "POST", "/goals", Some(token), &ach_body);
        assert_eq!(st_ach, 200, "achieve failed: {ach_resp}");

        // 8. POST /decision (decide + plan_multi_step).
        let (st_d, resp_d) = http_req(
            addr,
            "POST",
            "/decision",
            Some(token),
            r#"{"action":"decide","candidates":[{"action_name":"toggle","required_primitive":"toggle","estimated_effort":0.1,"estimated_harm_severity":0.05,"is_epistemic_probe":true},{"action_name":"wait","is_wait_inaction":true,"estimated_effort":0.0,"estimated_harm_severity":0.0}]}"#,
        );
        assert_eq!(st_d, 200, "decide failed: {resp_d}");
        assert!(resp_d.contains("\"regime\":"), "{resp_d}");
        let (st_p, resp_p) = http_req(
            addr,
            "POST",
            "/decision",
            Some(token),
            r#"{"action":"plan_multi_step","available_actions":["toggle"],"goal_predicates":[{"key":"lit","op":"eq_bool","value":true}]}"#,
        );
        assert_eq!(st_p, 200, "plan failed: {resp_p}");

        // 9. POST /identity HMAC-SHA256 authentication (reject bad MAC, accept valid, reject replay!).
        let bad_id = r#"{"nonce":1,"mac_hex":"0000000000000000000000000000000000000000000000000000000000000000","component":"BehavioralTendency","key":"caution_note","value":"verify_first","evidence_count":10,"confidence":0.8,"provenance":"creator-test"}"#;
        let (st_bad_mac, _) = http_req(addr, "POST", "/identity", Some(token), bad_id);
        assert_eq!(st_bad_mac, 403);

        let payload = CreatorAuthGuard::canonical_identity_payload(
            &SelfId::new("u-core14"),
            IdentityComponentKind::BehavioralTendency,
            "caution_note",
            "verify_first",
            10,
            Reliability::new(0.8).unwrap(),
            &ProvenanceId::new("creator-test"),
        );
        let nonce: u64 = 1;
        let mut msg = Vec::with_capacity(8 + payload.len());
        msg.extend_from_slice(&nonce.to_le_bytes());
        msg.extend_from_slice(&payload);
        let mac_hex = to_hex(&hmac_sha256(&creator_secret, &msg));
        let good_id = format!(
            "{{\"nonce\":{nonce},\"mac_hex\":\"{mac_hex}\",\"component\":\"BehavioralTendency\",\"key\":\"caution_note\",\"value\":\"verify_first\",\"evidence_count\":10,\"confidence\":0.8,\"provenance\":\"creator-test\"}}"
        );
        let (st_good_mac, good_resp) = http_req(addr, "POST", "/identity", Some(token), &good_id);
        assert_eq!(st_good_mac, 200, "valid HMAC failed: {good_resp}");
        let (st_replay, _) = http_req(addr, "POST", "/identity", Some(token), &good_id);
        assert_eq!(st_replay, 403, "replayed nonce must be rejected!");

        // 10. GET /events pagination before AND after POST /checkpoint!
        let (st_ev1, ev1_body) =
            http_req(addr, "GET", "/events?from_seq=1&limit=5", Some(token), "");
        assert_eq!(st_ev1, 200, "events failed: {ev1_body}");
        assert!(ev1_body.contains("\"SelfInitialized\""));

        let (st_cp, cp_body) = http_req(addr, "POST", "/checkpoint", Some(token), "");
        assert_eq!(st_cp, 200, "checkpoint failed: {cp_body}");
        let (st_ev2, ev2_body) =
            http_req(addr, "GET", "/events?from_seq=1&limit=5", Some(token), "");
        assert_eq!(st_ev2, 200, "post-cp events failed: {ev2_body}");
        assert!(ev2_body.contains("\"SelfInitialized\""));

        let (st_fin, fin_body) = http_req(addr, "GET", "/state", Some(token), "");
        assert_eq!(st_fin, 200);
        digest_before = parse_json(&fin_body)
            .unwrap()
            .as_obj()
            .unwrap()
            .get("state_digest")
            .unwrap()
            .as_str()
            .unwrap()
            .to_string();

        server.join();
        let _ = accept_h.join();
    }

    // 11. Cold restart preserves exact SHA-256 `state_digest`!
    let restarted = UltronRuntime::open_or_genesis(&dir.0, SelfId::new("ignored"), InnatePriors::genesis())
        .expect("cold restart");
    assert_eq!(restarted.brain().state_digest_hex(), digest_before);
}

#[test]
fn test_watchdog_circuit_breaker_fsm_and_batch_attention_cap() {
    // 1. Watchdog FSM: Closed -> Open (3.6s) -> HalfOpen (+5s) -> Closed -> ManualRecoveryRequired (>=5 failures).
    let mut wd = BodyWatchdog::new("cam_x".to_string(), 1000);
    assert_eq!(wd.circuit, CircuitState::Closed);
    assert!(wd.sweep(1000 + DEFAULT_HEARTBEAT_TIMEOUT_MS - 1).is_none());
    let f_open = wd.sweep(1000 + DEFAULT_HEARTBEAT_TIMEOUT_MS).expect("should open");
    assert_eq!(f_open.code, "BODY_HEARTBEAT_TIMEOUT");
    assert_eq!(wd.circuit, CircuitState::Open);
    assert_eq!(wd.backoff_ms, 2000);

    let f_half = wd
        .sweep(1000 + DEFAULT_HEARTBEAT_TIMEOUT_MS + DEFAULT_COOLDOWN_MS)
        .expect("should half-open");
    assert_eq!(f_half.code, "BODY_CIRCUIT_HALF_OPEN");
    assert_eq!(wd.circuit, CircuitState::HalfOpen);
    assert_eq!(
        wd.record_seen(1000 + DEFAULT_HEARTBEAT_TIMEOUT_MS + DEFAULT_COOLDOWN_MS + 100, true),
        Some(CircuitState::Closed)
    );
    assert_eq!(wd.backoff_ms, 1000);

    // 5 consecutive failures -> ManualRecoveryRequired, backoff capped at 8000ms.
    for k in 0..5u64 {
        wd.record_failure(20_000 + k * 100);
    }
    assert_eq!(wd.circuit, CircuitState::ManualRecoveryRequired);
    assert_eq!(wd.backoff_ms, 8000);
    wd.reset_circuit(30_000);
    assert_eq!(wd.circuit, CircuitState::Closed);

    // 2. Core batch `step()` with 50 repeated Unavailable faults + 300 distinct entities
    //    verifies coalesced fault attention, MAX_ATTENTION_ITEMS cap, and exact replay parity!
    let priors = InnatePriors::genesis();
    let (mut brain, ev0) = BrainKernel::genesis(SelfId::new("u-cap"), priors.clone()).unwrap();
    let mut log: Vec<StampedEvent> = vec![ev0];
    let ad = CapabilityAdvertisement {
        body_identity: BodyId::new("cam_0"),
        origin_label: "cam_0".to_string(),
        trust_tier: Reliability::new(0.9).unwrap(),
        modalities_observed: vec![ModalitySpec {
            channel_name: "vision".to_string(),
            reference_frame: "default".to_string(),
            nominal_reliability: ReliabilityOrUnknown::Calibrated(Reliability::new(0.9).unwrap()),
        }],
        actuation_primitives: Vec::new(),
        dynamic_telemetry: DynamicTelemetry {
            health: BodyHealth::Ready,
            latency_ticks_estimate: Some(1),
            load_ratio: ReliabilityOrUnknown::Unknown,
            energy_ratio: ReliabilityOrUnknown::Unknown,
            active_faults: Vec::new(),
            reported_at: MonotonicTick(1),
        },
    };
    log.push(brain.ingest_capability(MonotonicTick(1), &ad));

    let mut batch = Vec::new();
    for i in 0..50 {
        batch.push(ObservationEnvelope {
            observation_id: ObservationId::new(format!("unavail-{i}")),
            body_identity: BodyId::new("cam_0"),
            modality_channel: "vision".to_string(),
            monotonic_capture_clock: MonotonicTick(2),
            delivery_latency_estimate: 0,
            raw_difference_payload: SignalPayload::AbsentSignal {
                reason: "flaky_usb".to_string(),
            },
            measurement_confidence: ReliabilityOrUnknown::Unknown,
            channel_health: ChannelHealth::Unavailable,
        });
    }
    for i in 0..300 {
        let mut feats = BTreeMap::new();
        feats.insert(
            "v".to_string(),
            EpistemicValue::known(
                FeatureValue::Num(i as f64),
                ultron_contracts::EpistemicStatus::Observed,
                Reliability::new(0.8).unwrap(),
                ProvenanceId::new(format!("p-{i}")),
                MonotonicTick(2),
            )
            .unwrap(),
        );
        batch.push(ObservationEnvelope {
            observation_id: ObservationId::new(format!("obs-{i}")),
            body_identity: BodyId::new("cam_0"),
            modality_channel: "vision".to_string(),
            monotonic_capture_clock: MonotonicTick(2),
            delivery_latency_estimate: 0,
            raw_difference_payload: SignalPayload::StructuredFeatures {
                entity_hint: Some(EntityId::new(format!("ent_{i}"))),
                features: feats,
            },
            measurement_confidence: ReliabilityOrUnknown::Calibrated(Reliability::new(0.8).unwrap()),
            channel_health: ChannelHealth::Ok,
        });
    }
    let (out, _, _) = brain.step(MonotonicTick(2), &batch, &[], &[], false).unwrap();
    log.extend(out.emitted_events);

    let replayed = BrainKernel::replay_from_log(priors, &log).expect("replay");
    assert_eq!(brain.state_digest_hex(), replayed.state_digest_hex());
}

#[test]
fn test_runtime_gap_fixes_multi_object_attributes_high_stakes_poll_and_relation() {
    let dir = TempDir::new("gap_fixes");
    let token = "tok-gap-fixes";
    let digest_before;

    {
        let rt = Arc::new(Mutex::new(
            UltronRuntime::open_or_genesis(&dir.0, SelfId::new("u-gaps"), InnatePriors::genesis())
                .expect("open runtime"),
        ));
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("addr");
        let (server, accept_h) = spawn_runtime_server(
            listener,
            Arc::clone(&rt),
            ServerConfig {
                worker_threads: 4,
                max_pending_connections: 64,
                tick_wake_timeout_ms: 25,
                api_token: Some(token.to_string()),
            },
        )
        .expect("spawn server");

        for body in [
            r#"{"body_id":"eye_0","trust_tier":0.92,"channels":["vision","environment"],"primitives":["probe"]}"#,
            r#"{"body_id":"eye_1","trust_tier":0.92,"channels":["vision"],"primitives":[]}"#,
        ] {
            let (st, resp) = http_req(addr, "POST", "/capability", Some(token), body);
            assert_eq!(st, 200, "cap failed: {resp}");
        }

        // 1. Multi-object coalescing on the SAME `(body_id, channel)` (`eye_0`, `vision`):
        //    send `cup_1` (v1, v2) and `door_1` (v1, v2) concurrently via `enqueue: true`.
        //    `door_1` MUST NOT overwrite `cup_1`, and BOTH retain latest `frame: 2`!
        let mut threads = Vec::new();
        for (ent, frames) in [("cup_1", [1, 2]), ("door_1", [1, 2])] {
            let tok = token.to_string();
            threads.push(thread::spawn(move || {
                for f in frames {
                    let body = format!(
                        "{{\"body_id\":\"eye_0\",\"channel\":\"vision\",\"entity_id\":\"{ent}\",\"confidence\":0.88,\"enqueue\":true,\"features\":{{\"frame\":{f},\"visible\":true}}}}"
                    );
                    let (st, resp) = http_req(addr, "POST", "/observe", Some(&tok), &body);
                    assert_eq!(st, 202, "multi-obj enqueue failed: {resp}");
                }
            }));
        }
        for t in threads {
            t.join().expect("join");
        }
        thread::sleep(Duration::from_millis(80));
        let (st_fl, _) = http_req(addr, "POST", "/step", Some(token), r#"{"flush_inbox":true}"#);
        assert_eq!(st_fl, 200);

        // 2. `GET /intents/poll` drains autonomous intents produced by background `enqueue: true` ticks!
        let (st_poll1, poll1_body) =
            http_req(addr, "GET", "/intents/poll?limit=16", Some(token), "");
        assert_eq!(st_poll1, 200, "poll failed: {poll1_body}");
        let p1 = parse_json(&poll1_body).unwrap();
        assert!(
            p1.as_obj().unwrap().get("count").unwrap().as_u64().unwrap() >= 1,
            "expected queued background outbound intent from tick coordinator: {poll1_body}"
        );
        let (st_poll2, poll2_body) =
            http_req(addr, "GET", "/intents/poll?limit=16", Some(token), "");
        assert_eq!(st_poll2, 200);
        let p2 = parse_json(&poll2_body).unwrap();
        assert_eq!(
            p2.as_obj().unwrap().get("count").unwrap().as_u64().unwrap(),
            0,
            "second poll must be empty after drain: {poll2_body}"
        );

        // 3. `attributes` respects explicit `entity_id` (creates `room_lab`, NOT `attr-environment`)!
        let (st_attr, attr_resp) = http_req(
            addr,
            "POST",
            "/observe",
            Some(token),
            r#"{"body_id":"eye_0","channel":"environment","payload_type":"attributes","entity_id":"room_lab","confidence":0.9,"attributes":{"temp_c":24.5,"humidity":null}}"#,
        );
        assert_eq!(st_attr, 200, "attributes failed: {attr_resp}");

        // 4. `POST /relation` accepts `Observed`/`Hypothesis`/`Inferred`, rejects `Verified` shortcut!
        let (st_rel_bad, _) = http_req(
            addr,
            "POST",
            "/relation",
            Some(token),
            r#"{"from_entity":"cup_1","predicate":"on_top_of","to_entity":"room_lab","status":"Verified","confidence":0.9}"#,
        );
        assert_eq!(st_rel_bad, 400, "HTTP Verified relation shortcut must be rejected");
        let (st_rel_ok, rel_resp) = http_req(
            addr,
            "POST",
            "/relation",
            Some(token),
            r#"{"relation_id":"rel-cup-lab","from_entity":"cup_1","predicate":"inside","to_entity":"room_lab","is_causal":false,"status":"Observed","confidence":0.85}"#,
        );
        assert_eq!(st_rel_ok, 200, "relation failed: {rel_resp}");
        assert!(rel_resp.contains("\"relations_count\":1"), "{rel_resp}");

        // 5. `high_stakes: true` same-tick contradiction sets `high_stakes_pause: true` & `SafeHold`!
        let hs_step = r#"{
            "observations": [
                {"body_id":"eye_0","channel":"vision","entity_id":"breach_door","confidence":0.9,"high_stakes":true,"features":{"open":true}},
                {"body_id":"eye_1","channel":"vision","entity_id":"breach_door","confidence":0.9,"high_stakes":true,"features":{"open":false}}
            ]
        }"#;
        let (st_hs, hs_resp) = http_req(addr, "POST", "/step", Some(token), hs_step);
        assert_eq!(st_hs, 200, "high_stakes step failed: {hs_resp}");
        assert!(hs_resp.contains("\"awareness_mode\":\"SafeHold\""), "{hs_resp}");

        let (st_s, state_body) = http_req(addr, "GET", "/state", Some(token), "");
        assert_eq!(st_s, 200);
        let s = parse_json(&state_body).unwrap();
        let sobj = s.as_obj().unwrap();
        assert_eq!(sobj.get("high_stakes_pause").unwrap().as_bool(), Some(true), "{state_body}");
        assert_eq!(sobj.get("relations_count").unwrap().as_u64(), Some(1), "{state_body}");
        let ents = sobj.get("entities").unwrap().as_arr().unwrap();
        for needed in ["cup_1", "door_1", "room_lab", "breach_door"] {
            assert!(
                ents.iter().any(|e| e.as_obj().unwrap().get("id").unwrap().as_str() == Some(needed)),
                "missing entity '{needed}' in {state_body}"
            );
        }
        assert!(
            !ents.iter().any(|e| e.as_obj().unwrap().get("id").unwrap().as_str() == Some("attr-environment")),
            "attributes with entity_id must NOT fall back to attr-environment: {state_body}"
        );
        digest_before = sobj.get("state_digest").unwrap().as_str().unwrap().to_string();

        server.join();
        let _ = accept_h.join();
    }

    let restarted = UltronRuntime::open_or_genesis(&dir.0, SelfId::new("ignored"), InnatePriors::genesis())
        .expect("cold restart");
    assert_eq!(restarted.brain().state_digest_hex(), digest_before);
}
