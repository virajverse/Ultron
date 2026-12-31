//! Real unit + subprocess CLI tests for `ultron_connectord` (`AUD-T01`).

use std::process::Command;

use ultron_connector::command_runner::AbortPolicyMode;
use ultron_connector::registry::SenseContext;
use ultron_organ_mouth::SpeechPriority;
use ultron_win32_bridge::daemon_proto::{
    DownlinkMsg, decode_hex, parse_abort_policy_mode, parse_downlink_messages,
    parse_sense_context, validate_body_id,
};

#[test]
fn test_decode_hex_and_validate_body_id_guards() {
    assert_eq!(decode_hex("0aFF"), Some(vec![0x0A, 0xFF]));
    assert_eq!(decode_hex("  deadbeef  "), Some(vec![0xDE, 0xAD, 0xBE, 0xEF]));
    assert_eq!(decode_hex(""), None);
    assert_eq!(decode_hex("abc"), None);
    assert_eq!(decode_hex("zz"), None);

    assert!(validate_body_id("laptop_main-1"));
    assert!(!validate_body_id(""));
    assert!(!validate_body_id("../evil"));
    assert!(!validate_body_id("cam:1"));
    assert!(!validate_body_id(&"a".repeat(65)));
}

#[test]
fn test_parse_context_and_abort_policy_fail_conservatively() {
    assert_eq!(parse_sense_context("BEDROOM"), SenseContext::Bedroom);
    assert_eq!(parse_sense_context("office"), SenseContext::Office);
    assert_eq!(parse_sense_context("public"), SenseContext::Public);
    assert_eq!(parse_sense_context("transit"), SenseContext::Transit);
    assert_eq!(parse_sense_context("industrial"), SenseContext::Industrial);
    assert_eq!(parse_sense_context("payment"), SenseContext::Payment);
    assert_eq!(parse_sense_context("simulation"), SenseContext::Simulation);
    assert_eq!(parse_sense_context("unknown_room"), SenseContext::Public);

    assert_eq!(
        parse_abort_policy_mode(Some("ReturnToSafeState")),
        AbortPolicyMode::ReturnToSafeState
    );
    assert_eq!(
        parse_abort_policy_mode(Some("PauseAndReport")),
        AbortPolicyMode::PauseAndReport
    );
    assert_eq!(
        parse_abort_policy_mode(Some("bogus")),
        AbortPolicyMode::HaltImmediately
    );
    assert_eq!(parse_abort_policy_mode(None), AbortPolicyMode::HaltImmediately);
}

#[test]
fn test_parse_downlink_messages_enforces_fail_closed_reversibility_and_priority() {
    assert!(parse_downlink_messages("{BAD_JSON").is_empty());

    let payload = r#"{
        "aborted_intents": [{"intent_id": "int-abort-1"}],
        "outbound_comm": [{
            "intent_kind": "RefuseSafeHold",
            "target_body_selection": "laptop_1",
            "question_to_ask": "Stop?",
            "grounded_claims": [
                {"statement": "Door locked", "status": "Verified"},
                {"statement": "Temp hot", "status": "Hypothesis"}
            ],
            "explicit_unknowns": ["battery"],
            "caveats": ["low_conf"]
        }],
        "outbound_intents": [
            {
                "intent_id": "int-move-1",
                "desired_effect": "mouse_move",
                "parameters": {"x": "100.5", "y": 200, "coord_space": "physical"},
                "safety_bounds": {"max_duration_ticks": 1000, "abort_on_reflex": true},
                "abort_policy": "ReturnToSafeState",
                "target_body_selection": "laptop_1"
            },
            {
                "intent_id": "int-click-2",
                "desired_effect": "mouse_click",
                "issued_at_tick": 17,
                "reversibility_class": "PartiallyReversible",
                "parameters": {"x": 340, "y": 250, "coords_physical": true, "button": "right"},
                "safety_bounds": {"max_duration_ticks": 8, "max_effort_ratio": 0.5, "abort_on_reflex": true},
                "abort_policy": "PauseAndReport",
                "target_body_selection": "laptop_1"
            }
        ]
    }"#;
    let msgs = parse_downlink_messages(payload);
    assert_eq!(msgs.len(), 4);
    assert_eq!(msgs[0], DownlinkMsg::AbortIntent("int-abort-1".into()));
    match &msgs[1] {
        DownlinkMsg::Speak {
            text,
            priority,
            target_body_id,
            ..
        } => {
            assert_eq!(*priority, SpeechPriority::SafetyCritical);
            assert_eq!(target_body_id.as_deref(), Some("laptop_1"));
            assert!(text.contains("Stop?"));
            assert!(text.contains("Door locked"));
            assert!(text.contains("[Hypothesis] Temp hot"));
            assert!(text.contains("Unknown: battery"));
            assert!(text.contains("Caveat: low_conf"));
        }
        other => panic!("expected Speak, got {:?}", other),
    }
    match &msgs[2] {
        DownlinkMsg::Action {
            intent_id,
            effect,
            x,
            y,
            coords_physical,
            is_irreversible,
            allow_irreversible,
            max_effort,
            max_duration_ms,
            abort_policy,
            ..
        } => {
            assert_eq!(intent_id, "int-move-1");
            assert_eq!(effect, "mouse_move");
            assert_eq!(*x, Some(100.5));
            assert_eq!(*y, Some(200.0));
            assert!(*coords_physical);
            // Missing `reversibility_class` MUST fail closed to irreversible!
            assert!(*is_irreversible);
            assert!(!*allow_irreversible);
            // Missing `max_effort_ratio` MUST stay `None` (never defaulted silently).
            assert_eq!(*max_effort, None);
            assert_eq!(*max_duration_ms, 30_000);
            assert_eq!(*abort_policy, AbortPolicyMode::ReturnToSafeState);
        }
        other => panic!("expected Action, got {:?}", other),
    }
    match &msgs[3] {
        DownlinkMsg::Action {
            intent_id,
            effect,
            x,
            y,
            coords_physical,
            button,
            issued_at_tick,
            is_irreversible,
            max_effort,
            abort_policy,
            ..
        } => {
            assert_eq!(intent_id, "int-click-2");
            assert_eq!(effect, "mouse_click");
            assert_eq!(*x, Some(340.0));
            assert_eq!(*y, Some(250.0));
            assert!(*coords_physical);
            assert_eq!(button.as_deref(), Some("right"));
            assert_eq!(*issued_at_tick, Some(17));
            assert!(!*is_irreversible);
            assert_eq!(*max_effort, Some(0.5));
            assert_eq!(*abort_policy, AbortPolicyMode::PauseAndReport);
        }
        other => panic!("expected click Action, got {:?}", other),
    }
}

#[test]
fn test_connectord_binary_rejects_bad_flags_and_body_id() {
    let bin = env!("CARGO_BIN_EXE_ultron_connectord");
    let st_bad = Command::new(bin).arg("--no-such-flag").status().unwrap();
    assert_eq!(st_bad.code(), Some(2));

    let st_id = Command::new(bin)
        .args(["--body-id", "../escape"])
        .status()
        .unwrap();
    assert_eq!(st_id.code(), Some(2));

    let st_prof = Command::new(bin)
        .args(["--body-id", "ok_body", "--profile", "missing_profile_file.json"])
        .status()
        .unwrap();
    assert_eq!(st_prof.code(), Some(2));
}
