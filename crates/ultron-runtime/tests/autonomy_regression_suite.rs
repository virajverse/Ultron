//! End-to-end zero-mock regression suite proving architectural fixes across `F01`–`F11`:
//! - `F01`: Fabricated or unsatisfied-criterion goal completion references rejected (`400`).
//! - `F02`: All `8/8` body/candidate/poll permutations route strictly to the capable device.
//! - `F03` & `F07`: Synchronous `/observe` enqueues to unified delivery queue, pending intents
//!   survive cold runtime restarts, and expired/settled intents are never delivered.
//! - `F04`: Generated `obs-*` / `rel-*` IDs stay monotonic across restarts and duplicate
//!   `relation_id`s with conflicting edges return `409` without overwriting World relations.
//! - `F08`: Grounded `target_x`/`target_y` and `vis_track` coordinates flow as typed `x`/`y`
//!   parameters into `ActionIntent.parameters` without fabricating missing values.
//! - `F09`: Stale `completion_clock < issued_at_tick`, already-settled retries, and unmatched
//!   outcomes return distinct `409` dispositions.
//! - `F10`: Predicate-bound goals persist across cold restarts without caller `goal_predicates`,
//!   auto-transition to `Achieved` on verified post-action Reality, emit `0` extra post-goal
//!   exploratory probes, and sequential contradictions spawn & auto-close distinct inquiries.
//! - `F11`: Reality-grounded lexicon utterances (`ent:` + `op:negate` + `feat:`) activate
//!   predicate-bound directive goals while emitting `0` direct actuation intents on `/language/inbound`.

use std::{
    collections::BTreeSet,
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};
use ultron_contracts::{GoalId, GoalState, SelfId};
use ultron_core::InnatePriors;
use ultron_runtime::{UltronRuntime, json::parse_json};

static SEQ: AtomicU64 = AtomicU64::new(0);

struct Store(PathBuf);

impl Store {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "ultron_upgrade_{}_{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        Self(p)
    }

    fn open(&self) -> UltronRuntime {
        UltronRuntime::open_or_genesis(&self.0, SelfId::new("test"), InnatePriors::genesis())
            .unwrap()
    }
}

impl Drop for Store {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn cap(rt: &mut UltronRuntime, body: &str, primitives: &[&str]) {
    let prims = primitives
        .iter()
        .map(|p| format!(r#"{{"primitive_name":"{p}","reversibility":"Reversible"}}"#))
        .collect::<Vec<_>>()
        .join(",");
    rt.handle_capability_json(&format!(
        r#"{{"body_id":"{body}","channels":["state","speech"],"trust_tier":0.98,"primitives":[{prims}]}}"#
    ))
    .unwrap();
}

fn step_lit(rt: &mut UltronRuntime, body: &str, entity: &str, lit: bool) -> String {
    rt.handle_step_json(
        &format!(
            r#"{{"observations":[{{"body_id":"{body}","channel":"state","entity_id":"{entity}","confidence":0.95,"features":{{"lit":{lit}}}}}]}}"#
        ),
        vec![],
        vec![],
        vec![],
        vec![],
    )
    .unwrap()
}

fn issue_probe(rt: &mut UltronRuntime, prim: &str) -> String {
    let result = rt
        .handle_decision_json(&format!(
            r#"{{"action":"decide","candidates":[{{"action_name":"{prim}","required_primitive":"{prim}","is_epistemic_probe":true,"reversibility":"Reversible"}}]}}"#
        ))
        .unwrap();
    parse_json(&result).unwrap().as_obj().unwrap()["outbound_intents"]
        .as_arr()
        .unwrap()[0]
        .as_obj()
        .unwrap()["intent_id"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[test]
fn restart_preserves_distinct_ids_and_rejects_conflicting_duplicate_relation_id() {
    let store = Store::new();
    let mut provenance = BTreeSet::new();
    for index in 0..3 {
        let mut rt = store.open();
        cap(&mut rt, "box", &["check"]);
        let a = format!("a{index}");
        let b = format!("b{index}");
        step_lit(&mut rt, "box", &a, true);
        step_lit(&mut rt, "box", &b, true);
        for key in [&a, &b] {
            let snap = rt.brain().world_snapshot();
            let entity = snap
                .entities
                .values()
                .find(|e| e.id.as_str() == key)
                .unwrap();
            assert!(provenance.insert(entity.provenance.as_str().to_owned()));
        }
        rt.handle_relation_json(&format!(
            r#"{{"from_entity":"{a}","to_entity":"{b}","predicate":"linked","status":"Observed"}}"#
        ))
        .unwrap();
        assert_eq!(rt.brain().world_snapshot().relations.len(), index + 1);
    }

    let mut rt = store.open();
    assert_eq!(rt.brain().world_snapshot().relations.len(), 3);
    rt.handle_relation_json(
        r#"{"relation_id":"explicit-rel-1","from_entity":"a0","to_entity":"b0","predicate":"powers","status":"Observed"}"#,
    )
    .unwrap();
    let dup_err = rt
        .handle_relation_json(
            r#"{"relation_id":"explicit-rel-1","from_entity":"a0","to_entity":"b2","predicate":"powers","status":"Observed"}"#,
        )
        .unwrap_err();
    assert_eq!(dup_err.0, 409, "conflicting duplicate relation_id must 409: {}", dup_err.1);
    let kept = rt
        .brain()
        .world_snapshot()
        .relations
        .get(&ultron_contracts::RelationId::new("explicit-rel-1"))
        .unwrap()
        .clone();
    assert_eq!(kept.to_entity.as_str(), "b0");
}

#[test]
fn all_eight_permutations_route_selected_action_strictly_to_capable_body() {
    for rev_caps in [false, true] {
        for rev_cands in [false, true] {
            for rev_poll in [false, true] {
                let store = Store::new();
                let mut rt = store.open();
                let caps = if rev_caps {
                    [("right", "record"), ("left", "inspect")]
                } else {
                    [("left", "inspect"), ("right", "record")]
                };
                for (body, action) in caps {
                    cap(&mut rt, body, &[action]);
                }
                let cands_json = if rev_cands {
                    r#"{"action":"decide","candidates":[{"action_name":"record","required_primitive":"record","is_epistemic_probe":true,"reversibility":"Reversible"},{"action_name":"inspect","required_primitive":"inspect","is_epistemic_probe":true,"reversibility":"Reversible"}]}"#
                } else {
                    r#"{"action":"decide","candidates":[{"action_name":"inspect","required_primitive":"inspect","is_epistemic_probe":true,"reversibility":"Reversible"},{"action_name":"record","required_primitive":"record","is_epistemic_probe":true,"reversibility":"Reversible"}]}"#
                };
                rt.handle_decision_json(cands_json).unwrap();
                let (left, right) = if rev_poll {
                    let r = rt.poll_outbound_json_for_body(10, Some("right"));
                    let l = rt.poll_outbound_json_for_body(10, Some("left"));
                    (l, r)
                } else {
                    let l = rt.poll_outbound_json_for_body(10, Some("left"));
                    let r = rt.poll_outbound_json_for_body(10, Some("right"));
                    (l, r)
                };
                assert!(
                    left.contains("\"desired_effect\":\"inspect\""),
                    "perm ({rev_caps},{rev_cands},{rev_poll}) left={left}"
                );
                assert!(
                    !right.contains("\"desired_effect\":\"inspect\""),
                    "perm ({rev_caps},{rev_cands},{rev_poll}) right={right}"
                );
            }
        }
    }
}

#[test]
fn sync_observe_enqueues_typed_xy_survives_restart_and_prunes_expired_or_settled() {
    let store = Store::new();
    let issued_id;
    {
        let mut rt = store.open();
        cap(&mut rt, "laptop_main", &["mouse_move"]);
        let obs = ultron_contracts::ObservationEnvelope {
            observation_id: ultron_contracts::ObservationId::new("obs-xy-1"),
            body_identity: ultron_contracts::BodyId::new("laptop_main"),
            modality_channel: "state".to_string(),
            monotonic_capture_clock: ultron_contracts::MonotonicTick(1),
            delivery_latency_estimate: 1,
            raw_difference_payload: ultron_contracts::SignalPayload::StructuredFeatures {
                entity_hint: Some(ultron_contracts::EntityId::new("cursor_target")),
                features: [
                    (
                        "target_x".to_string(),
                        ultron_contracts::FeatureValue::Num(340.0),
                    ),
                    (
                        "target_y".to_string(),
                        ultron_contracts::FeatureValue::Num(250.0),
                    ),
                    (
                        "coords_physical".to_string(),
                        ultron_contracts::FeatureValue::Bool(false),
                    ),
                ]
                .into_iter()
                .map(|(k, value)| {
                    (
                        k,
                        ultron_contracts::EpistemicValue::Known {
                            value,
                            status: ultron_contracts::EpistemicStatus::Observed,
                            confidence: ultron_contracts::Reliability::new(0.95).unwrap(),
                            provenance: ultron_contracts::ProvenanceId::new("obs-xy-1"),
                            observed_at: ultron_contracts::MonotonicTick(1),
                        },
                    )
                })
                .collect(),
            },
            measurement_confidence: ultron_contracts::ReliabilityOrUnknown::Calibrated(
                ultron_contracts::Reliability::new(0.95).unwrap(),
            ),
            channel_health: ultron_contracts::ChannelHealth::Ok,
        };
        let sync_resp = rt.handle_observe_sync(obs, false, false, 10, false).unwrap();
        let parsed = parse_json(&sync_resp).unwrap();
        let arr = parsed.as_obj().unwrap()["outbound_intents"].as_arr().unwrap();
        assert_eq!(arr.len(), 1, "sync observe must emit mouse_move probe: {sync_resp}");
        issued_id = arr[0].as_obj().unwrap()["intent_id"]
            .as_str()
            .unwrap()
            .to_string();
        assert!(
            rt.has_pending_outbound_for_body(Some("laptop_main")),
            "sync /observe must enqueue into unified outbound wait queue (F07)"
        );
        // Simulate process restart BEFORE the body polls `/intents` (`F03`)!
    }

    let mut restarted = store.open();
    assert!(
        restarted.has_pending_outbound_for_body(Some("laptop_main")),
        "pending intent must be restored into delivery queue on cold restart (F03)"
    );
    let delivered = restarted.poll_outbound_json_for_body(10, Some("laptop_main"));
    assert!(delivered.contains(&format!("\"intent_id\":\"{issued_id}\"")), "{delivered}");
    assert!(delivered.contains("\"x\":\"340.00\""), "missing typed x parameter: {delivered}");
    assert!(delivered.contains("\"y\":\"250.00\""), "missing typed y parameter: {delivered}");
    assert!(
        delivered.contains("\"coords_physical\":\"false\""),
        "missing coords_physical parameter: {delivered}"
    );
    assert!(
        delivered.contains("\"issued_at_tick\":"),
        "missing issued_at_tick correlation field: {delivered}"
    );

    // Expired and settled commands are never delivered.
    for expire in [false, true] {
        let s2 = Store::new();
        let mut rt2 = s2.open();
        cap(&mut rt2, "box", &["check"]);
        let id = issue_probe(&mut rt2, "check");
        if expire {
            for _ in 0..22 {
                rt2.handle_silent_step().unwrap();
            }
        } else {
            rt2.handle_outcome_json(&format!(
                r#"{{"intent_id":"{id}","execution_status":"NoObservableChange"}}"#
            ))
            .unwrap();
        }
        assert!(
            !rt2.poll_outbound_json_for_body(256, Some("box"))
                .contains(&format!("\"intent_id\":\"{id}\""))
        );
    }
}

#[test]
fn stale_duplicate_and_unmatched_outcomes_return_distinct_409_dispositions() {
    let store = Store::new();
    let mut rt = store.open();
    cap(&mut rt, "box", &["check"]);
    let id = issue_probe(&mut rt, "check");

    let stale = rt
        .handle_outcome_json(&format!(
            r#"{{"intent_id":"{id}","execution_status":"NoObservableChange","completion_clock":0}}"#
        ))
        .unwrap_err();
    assert_eq!(stale.0, 409);
    assert!(stale.1.contains("rejected_stale_tick"), "{}", stale.1);
    assert!(
        rt.brain()
            .decision()
            .pending_all()
            .any(|p| p.intent.intent_id.as_str() == id)
    );

    rt.handle_outcome_json(&format!(
        r#"{{"intent_id":"{id}","execution_status":"NoObservableChange"}}"#
    ))
    .unwrap();
    assert!(
        !rt.brain()
            .decision()
            .pending_all()
            .any(|p| p.intent.intent_id.as_str() == id)
    );

    let dup = rt
        .handle_outcome_json(&format!(
            r#"{{"intent_id":"{id}","execution_status":"NoObservableChange"}}"#
        ))
        .unwrap_err();
    assert_eq!(dup.0, 409);
    assert!(dup.1.contains("duplicate_already_settled"), "{}", dup.1);

    let bogus = rt
        .handle_outcome_json(
            r#"{"intent_id":"int-never-existed","execution_status":"NoObservableChange"}"#,
        )
        .unwrap_err();
    assert_eq!(bogus.0, 409);
    assert!(bogus.1.contains("rejected_unmatched_or_expired"), "{}", bogus.1);
}

#[test]
fn fabricated_or_unsatisfied_goal_rejected_and_persisted_goal_auto_achieves_and_stops() {
    let store = Store::new();
    {
        let mut rt = store.open();
        cap(&mut rt, "box", &["toggle_light", "probe_zone"]);
        rt.handle_goals_json(
            r#"{"action":"propose","goal_id":"g_light","summary":"Light zone_a","predicates":[{"entity_id":"zone_a","key":"lit","op":"eq_bool","value":true}]}"#,
        )
        .unwrap();
        rt.handle_goals_json(r#"{"action":"transition","goal_id":"g_light","state":"Active"}"#)
            .unwrap();

        // 1. Nonexistent observation ID rejected (`F01`).
        assert!(
            rt.handle_goals_json(
                r#"{"action":"transition","goal_id":"g_light","state":"Achieved","verified_by_observation":"nonexistent"}"#
            )
            .is_err()
        );

        // 2. Real observation where `zone_a.lit == false` MUST ALSO be rejected because predicate is unsatisfied (`F01`)!
        step_lit(&mut rt, "box", "zone_a", false);
        let dark_prov = rt
            .brain()
            .world_snapshot()
            .entities
            .get(&ultron_contracts::EntityId::new("zone_a"))
            .unwrap()
            .provenance
            .as_str()
            .to_string();
        assert!(
            rt.handle_goals_json(&format!(
                r#"{{"action":"transition","goal_id":"g_light","state":"Achieved","verified_by_observation":"{dark_prov}"}}"#
            ))
            .is_err(),
            "must reject Achieved when zone_a.lit is still false!"
        );
        assert_eq!(
            rt.brain().goals().get(&GoalId::new("g_light")).unwrap().state,
            GoalState::Active
        );

        // Settle any probe emitted during initial dark observation before testing restart persistence.
        let _ = rt.poll_outbound_json_for_body(16, Some("box"));
        for iid in rt
            .brain()
            .decision()
            .pending_all()
            .map(|p| p.intent.intent_id.as_str().to_string())
            .collect::<Vec<_>>()
        {
            rt.handle_outcome_json(&format!(
                r#"{{"intent_id":"{iid}","execution_status":"ObservedEffect","observations":[{{"body_id":"box","channel":"state","entity_id":"zone_a","confidence":0.95,"features":{{"lit":false}}}}]}}"#
            ))
            .unwrap();
        }
    }

    // 3. Cold restart with ZERO caller `goal_predicates` (`T4`): active goal criterion persists!
    let mut rt = store.open();
    assert_eq!(
        rt.brain().goals().get(&GoalId::new("g_light")).unwrap().state,
        GoalState::Active
    );
    let completion_resp = rt
        .handle_step_json(
            r#"{"observations":[{"body_id":"box","channel":"state","entity_id":"zone_a","observation_id":"obs-lit-true","confidence":0.97,"features":{"lit":true}}]}"#,
            vec![],
            vec![],
            vec![],
            vec![],
        )
        .unwrap();
    let rec = rt.brain().goals().get(&GoalId::new("g_light")).unwrap();
    assert_eq!(rec.state, GoalState::Achieved, "goal must auto-achieve when Reality satisfies predicate");
    assert_eq!(
        rec.verified_by_observation.as_ref().map(|o| o.as_str()),
        Some("obs-lit-true")
    );
    assert!(
        completion_resp.contains("\"outbound_intents\":[]"),
        "must emit ZERO redundant probe_zone actions once goal is satisfied (F10): {completion_resp}"
    );

    // Subsequent tick with `lit=true` must ALSO stay at `NoActionWait` (`0` extra actions!).
    let post_resp = step_lit(&mut rt, "box", "zone_a", true);
    assert!(
        post_resp.contains("\"outbound_intents\":[]"),
        "must remain quiet after directive completion: {post_resp}"
    );
}

#[test]
fn sequential_contradictions_spawn_distinct_inquiries_and_auto_close_on_witness() {
    let store = Store::new();
    let mut rt = store.open();
    for b in ["s_a", "s_b", "s_c", "s_d", "s_e", "s_f"] {
        cap(&mut rt, b, &[]);
    }

    // Contradiction #1 on `valve_1`.
    rt.handle_step_json(
        r#"{"observations":[
            {"body_id":"s_a","channel":"state","entity_id":"valve_1","confidence":0.90,"features":{"open":true}},
            {"body_id":"s_b","channel":"state","entity_id":"valve_1","confidence":0.90,"features":{"open":false}}
        ]}"#,
        vec![],
        vec![],
        vec![],
        vec![],
    )
    .unwrap();
    assert_eq!(rt.brain().world_snapshot().open_contradiction_count(), 1);
    let active_1: Vec<_> = rt
        .brain()
        .goals()
        .all()
        .filter(|g| g.state == GoalState::Active && g.id.as_str().starts_with("epistemic-resolve-ctr:"))
        .map(|g| g.id.clone())
        .collect();
    assert_eq!(active_1.len(), 1);

    // Independent witnesses `s_c` and `s_d` corroborate `open=true` -> resolves contradiction #1 & auto-closes inquiry #1!
    rt.handle_step_json(
        r#"{"observations":[
            {"body_id":"s_c","channel":"state","entity_id":"valve_1","confidence":0.95,"features":{"open":true}},
            {"body_id":"s_d","channel":"state","entity_id":"valve_1","confidence":0.95,"features":{"open":true}}
        ]}"#,
        vec![],
        vec![],
        vec![],
        vec![],
    )
    .unwrap();
    // Run one cognitive step after resolution if resolution occurred on second observation so Step 6 closes inquiry #1.
    if rt.brain().goals().get(&active_1[0]).unwrap().state == GoalState::Active {
        rt.handle_silent_step().unwrap();
    }
    assert_eq!(rt.brain().world_snapshot().open_contradiction_count(), 0);
    assert_eq!(
        rt.brain().goals().get(&active_1[0]).unwrap().state,
        GoalState::Achieved,
        "inquiry goal #1 must auto-close once witness evidence resolves contradiction #1"
    );

    // Contradiction #2 on `valve_2` MUST spawn a fresh active inquiry goal (never blocked by terminal #1)!
    rt.handle_step_json(
        r#"{"observations":[
            {"body_id":"s_a","channel":"state","entity_id":"valve_2","confidence":0.90,"features":{"open":true}},
            {"body_id":"s_e","channel":"state","entity_id":"valve_2","confidence":0.90,"features":{"open":false}}
        ]}"#,
        vec![],
        vec![],
        vec![],
        vec![],
    )
    .unwrap();
    let active_2: Vec<_> = rt
        .brain()
        .goals()
        .all()
        .filter(|g| g.state == GoalState::Active && g.id.as_str().starts_with("epistemic-resolve-ctr:"))
        .map(|g| g.id.clone())
        .collect();
    assert_eq!(active_2.len(), 1);
    assert_ne!(active_2[0], active_1[0]);

    // Witnesses `s_c` and `s_f` resolve contradiction #2 -> inquiry #2 also auto-closes!
    rt.handle_step_json(
        r#"{"observations":[
            {"body_id":"s_c","channel":"state","entity_id":"valve_2","confidence":0.96,"features":{"open":false}},
            {"body_id":"s_f","channel":"state","entity_id":"valve_2","confidence":0.96,"features":{"open":false}}
        ]}"#,
        vec![],
        vec![],
        vec![],
        vec![],
    )
    .unwrap();
    assert_eq!(rt.brain().world_snapshot().open_contradiction_count(), 0);
    assert_eq!(
        rt.brain().goals().get(&active_2[0]).unwrap().state,
        GoalState::Achieved
    );
}

#[test]
fn reality_grounded_language_directive_activates_negated_predicate_goal_without_direct_actuation() {
    let store = Store::new();
    let mut rt = store.open();
    cap(&mut rt, "room_body", &["toggle_lamp"]);

    // Ground vocabulary ("chirag" -> ent:lamp_1, "roshan" -> feat:lit=b:1) via real co-occurrence
    // observations (`ChannelHealth::Ok`, zero hardcoded dictionary!), plus contrastive background
    // observations so PMI > 0, and ground "band" -> op:negate!
    for clock in 1..=4 {
        rt.handle_step_json(
            &format!(
                r#"{{"observations":[
                    {{"body_id":"room_body","channel":"state","entity_id":"lamp_1","tick":{clock},"confidence":0.95,"features":{{"lit":true}}}},
                    {{"body_id":"room_body","channel":"speech","payload_type":"surface_tokens","tick":{clock},"confidence":0.95,"tokens":["chirag","roshan"]}}
                ]}}"#
            ),
            vec![],
            vec![],
            vec![],
            vec![],
        )
        .unwrap();
    }
    for clock in 5..=8 {
        rt.handle_step_json(
            &format!(
                r#"{{"observations":[
                    {{"body_id":"room_body","channel":"state","entity_id":"fan_1","tick":{clock},"confidence":0.95,"features":{{"spinning":true}}}},
                    {{"body_id":"room_body","channel":"speech","payload_type":"surface_tokens","tick":{clock},"confidence":0.95,"tokens":["pankha"]}}
                ]}}"#
            ),
            vec![],
            vec![],
            vec![],
            vec![],
        )
        .unwrap();
    }
    rt.handle_language_teach_json(
        r#"{"tokens":["mat"],"target_keys":["op:negate"],"is_explicit_teach":false}"#,
    )
    .unwrap();
    rt.handle_language_teach_json(
        r#"{"tokens":["mat"],"target_keys":["op:negate"],"is_explicit_teach":false}"#,
    )
    .unwrap();

    // Inbound directive "chirag mat roshan" -> grounds `ent:lamp_1` + `op:negate` + `feat:lit=b:1`
    // => activates GoalRecord `lang-goal-utt_1` with `ent:lamp_1|lit==false` while emitting 0 direct intents!
    let lang_resp = rt
        .handle_language_inbound_json(
            r#"{"source_observation":"utt_1","surface_text":"chirag mat roshan","candidate_propositions":[],"ambiguity_markers":[],"encoding_confidence":0.91,"is_question":false,"is_external_claim":true}"#,
        )
        .unwrap();
    assert!(
        lang_resp.contains("\"outbound_intents\":[]"),
        "language boundary must NEVER directly emit physical actuation: {lang_resp}"
    );
    assert!(
        lang_resp.contains("activated_goal:lang-goal-utt_1"),
        "expected activated grounded goal caveat: {lang_resp}"
    );
    let goal = rt
        .brain()
        .goals()
        .get(&GoalId::new("lang-goal-utt_1"))
        .expect("grounded language goal created");
    assert_eq!(goal.state, GoalState::Active);
    assert_eq!(goal.success_criteria, "ent:lamp_1|lit==false");

    // Once Reality shows `lamp_1.lit == false`, the grounded language goal auto-achieves!
    rt.handle_step_json(
        r#"{"observations":[{"body_id":"room_body","channel":"state","entity_id":"lamp_1","observation_id":"obs-lamp-off","confidence":0.96,"features":{"lit":false}}]}"#,
        vec![],
        vec![],
        vec![],
        vec![],
    )
    .unwrap();
    let done_goal = rt
        .brain()
        .goals()
        .get(&GoalId::new("lang-goal-utt_1"))
        .unwrap();
    assert_eq!(done_goal.state, GoalState::Achieved);
    assert_eq!(
        done_goal
            .verified_by_observation
            .as_ref()
            .map(|o| o.as_str()),
        Some("obs-lamp-off")
    );
}
