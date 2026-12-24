//! Blind, zero-spoon-feeding tests for the 6 pure-Brain upgrades:
//! 1. Self-supervised `diff_features` (no labels or `effect_deltas` supplied)
//! 2. Pure 2-feature XOR discovery (zero single-feature marginal IG!)
//! 3. Delayed 3-tick causal discovery via `EligibilityBuffer` cross-trial lift
//! 4. Cross-domain structural analogy hypotheses (zero overlapping names!)
//! 5. Unified autonomous `BrainKernel::step(...)` solving a 2-step causal world
//!    strictly from raw `ObservationEnvelope`s + `ActionOutcomeReport`s!
//! 6. Emergent `AffectModulation` behavior check.

use std::collections::BTreeMap;

use ultron_contracts::{
    ActionOutcomeReport, ActuationPrimitive, BodyHealth, BodyId, CapabilityAdvertisement,
    ChannelHealth, DynamicTelemetry, EntityId, EpistemicStatus, EpistemicValue, ExecutionStatus,
    FeatureEffect, FeatureMap, FeaturePredicate, FeatureValue, ModalitySpec, MonotonicTick,
    ObservationEnvelope, ObservationId, ProvenanceId, Reliability, ReliabilityOrUnknown,
    ReversibilityClass, SelfId, SignalPayload,
};
use ultron_core::autolearn::{EligibilityBuffer, diff_features};
use ultron_core::consciousness::AffectModulation;
use ultron_core::{BrainKernel, InnatePriors};

fn rel(v: f64) -> Reliability {
    Reliability::new(v).expect("valid reliability")
}

fn make_raw_obs(
    obs_id: &str,
    tick: u64,
    features: &[(&str, FeatureValue)],
) -> ObservationEnvelope {
    let mut map = BTreeMap::new();
    for (k, v) in features {
        map.insert(
            (*k).to_string(),
            EpistemicValue::known(
                v.clone(),
                EpistemicStatus::Observed,
                rel(0.9),
                ProvenanceId::new(obs_id),
                MonotonicTick(tick),
            )
            .unwrap(),
        );
    }
    ObservationEnvelope {
        observation_id: ObservationId::new(obs_id),
        body_identity: BodyId::new("env-body"),
        modality_channel: "raw".into(),
        monotonic_capture_clock: MonotonicTick(tick),
        delivery_latency_estimate: 0,
        raw_difference_payload: SignalPayload::StructuredFeatures {
            entity_hint: Some(EntityId::new("scene")),
            features: map,
        },
        measurement_confidence: ReliabilityOrUnknown::Calibrated(rel(0.9)),
        channel_health: ChannelHealth::Ok,
    }
}

#[test]
fn test_self_supervised_diff_features_all_types() {
    let mut before = FeatureMap::new();
    before.insert("flag".into(), FeatureValue::Bool(false));
    before.insert("mode".into(), FeatureValue::Cat("idle".into()));
    before.insert("pos".into(), FeatureValue::Num(10.0));
    before.insert("unchanged".into(), FeatureValue::Bool(true));
    before.insert("gone".into(), FeatureValue::Cat("x".into()));

    let mut after = FeatureMap::new();
    after.insert("flag".into(), FeatureValue::Bool(true));
    after.insert("mode".into(), FeatureValue::Cat("run".into()));
    after.insert("pos".into(), FeatureValue::Num(13.5));
    after.insert("unchanged".into(), FeatureValue::Bool(true));
    after.insert("born".into(), FeatureValue::Bool(false));

    let d = diff_features(&before, &after);
    assert!(!d.is_no_change);
    assert!(!d.changed_keys.iter().any(|k| k == "unchanged"));
    assert!(d.effects.contains(&FeatureEffect::SetBool {
        key: "flag".into(),
        value: true
    }));
    assert!(d.effects.contains(&FeatureEffect::SetCat {
        key: "mode".into(),
        value: "run".into()
    }));
    assert!(d.effects.iter().any(|e| match e {
        FeatureEffect::DeltaNum { key, delta } => key == "pos" && (*delta - 3.5).abs() < 1e-9,
        _ => false,
    }));
    assert!(d.effects.contains(&FeatureEffect::Clear { key: "gone".into() }));
    assert!(d.effects.contains(&FeatureEffect::SetBool {
        key: "born".into(),
        value: false
    }));

    let d_same = diff_features(&after, &after);
    assert!(d_same.is_no_change);
    assert_eq!(d_same.signature, "NO_CHANGE");
}

#[test]
fn test_pure_xor_two_feature_interaction_discovery_zero_single_ig() {
    let (mut brain, _ev0) =
        BrainKernel::genesis(SelfId::new("self-xor"), InnatePriors::genesis()).unwrap();

    // Exact balanced XOR table repeated 4 times (with alternating distractor!).
    // Single-feature marginal IG for `sw_a` = 0.0, for `sw_b` = 0.0, for `noise` = 0.0!
    let cases = [
        (false, false, "off"),
        (false, true, "on"),
        (true, false, "on"),
        (true, true, "off"),
    ];
    let mut tick = 1u64;
    for rep in 0..4u64 {
        for (idx, &(a, b, out)) in cases.iter().enumerate() {
            let mut f = FeatureMap::new();
            f.insert("sw_a".into(), FeatureValue::Bool(a));
            f.insert("sw_b".into(), FeatureValue::Bool(b));
            f.insert("noise_d".into(), FeatureValue::Bool(((rep + idx as u64) & 1) == 0));
            brain.record_causal_experience(
                MonotonicTick(tick),
                "logic",
                "flip_check",
                f,
                Some("off"),
                Some(out),
                vec![],
                ReliabilityOrUnknown::Calibrated(rel(0.6)),
                ChannelHealth::Ok,
                true,
                ProvenanceId::new(format!("xor-{}", tick)),
            );
            tick += 1;
        }
    }

    // Blind evaluation with flipped distractor values!
    for &(a, b, expected) in &cases {
        let mut q = FeatureMap::new();
        q.insert("sw_a".into(), FeatureValue::Bool(a));
        q.insert("sw_b".into(), FeatureValue::Bool(b));
        q.insert("noise_d".into(), FeatureValue::Bool(true));
        let hits = brain.knowledge().match_by_features("flip_check", &q);
        assert!(!hits.is_empty(), "missing XOR rule for ({}, {})", a, b);
        assert_eq!(
            hits[0].expected_effect, expected,
            "XOR failed for ({}, {}): preds={:?}",
            a, b, hits[0].predicates
        );
        assert!(
            hits[0].predicates.iter().all(|p| p.key() != "noise_d"),
            "distractor leaked into XOR rule: {:?}",
            hits[0].predicates
        );
    }
}

#[test]
fn test_delayed_3_tick_cause_discovered_via_eligibility_trace_lift() {
    let mut buf = EligibilityBuffer::new(6);
    let mut t = 1u64;

    // 6 trials where `btn_b` triggers `lamp=true` 3 ticks later amidst varying distractors.
    for trial in 0..6u64 {
        let distractor = if trial % 2 == 0 { "tap_x" } else { "poke_y" };
        buf.push_action(None, distractor.into(), MonotonicTick(t), FeatureMap::new());
        buf.record_observation_outcome(MonotonicTick(t), None);
        t += 1;
        buf.push_action(None, "btn_b".into(), MonotonicTick(t), FeatureMap::new());
        buf.record_observation_outcome(MonotonicTick(t), None);
        t += 1;
        buf.record_observation_outcome(MonotonicTick(t), None);
        t += 1;
        // 3 ticks after btn_b -> NO immediate action, yet lamp flips!
        let est = buf.record_observation_outcome(MonotonicTick(t), Some("lamp=true"));
        if trial >= 2 {
            let e = est.expect("must infer delayed cause after repeated trials");
            assert_eq!(e.action, "btn_b", "must separate btn_b from distractor");
            assert!(e.causal_lift > 0.15);
            assert!(e.estimated_delay_ticks >= 1 && e.estimated_delay_ticks <= 3);
        }
        // Gap > window so next trial stays cleanly separated.
        t += 10;
    }

    // Negative control: distractor trials without `btn_b` produce NO_CHANGE.
    for trial in 0..4u64 {
        let distractor = if trial % 2 == 0 { "tap_x" } else { "poke_y" };
        buf.push_action(None, distractor.into(), MonotonicTick(t), FeatureMap::new());
        buf.record_observation_outcome(MonotonicTick(t + 2), None);
        t += 10;
    }
    let final_est = buf.infer_best_cause("lamp=true").expect("btn_b stays winner");
    assert_eq!(final_est.action, "btn_b");
}

#[test]
fn test_cross_domain_structural_analogy_proposes_hypothesis_never_verified() {
    let (mut brain, _ev0) =
        BrainKernel::genesis(SelfId::new("self-analogy"), InnatePriors::genesis()).unwrap();

    // Domain A: verify `unlock_latch` flips one bool `true -> false`.
    for i in 0..3 {
        let mut f = FeatureMap::new();
        f.insert("latch_locked".into(), FeatureValue::Bool(true));
        brain.record_causal_experience(
            MonotonicTick(i + 1),
            "dom_a",
            "unlock_latch",
            f,
            Some("latch_locked=false"),
            Some("latch_locked=false"),
            vec![FeatureEffect::SetBool {
                key: "latch_locked".into(),
                value: false,
            }],
            ReliabilityOrUnknown::Calibrated(rel(0.9)),
            ChannelHealth::Ok,
            true,
            ProvenanceId::new(format!("a-{}", i)),
        );
    }

    // Domain B: completely DIFFERENT action & feature names (`release_seal`, `hatch_sealed`).
    brain.ingest_capability(
        MonotonicTick(10),
        &CapabilityAdvertisement {
            body_identity: BodyId::new("env-body"),
            origin_label: "domain-b".into(),
            trust_tier: rel(0.9),
            modalities_observed: vec![ModalitySpec {
                channel_name: "raw".into(),
                reference_frame: "norm".into(),
                nominal_reliability: ReliabilityOrUnknown::Calibrated(rel(0.9)),
            }],
            actuation_primitives: vec![ActuationPrimitive {
                primitive_name: "release_seal".into(),
                reversibility: ReversibilityClass::Reversible,
                constraint_tags: vec![],
            }],
            dynamic_telemetry: DynamicTelemetry {
                health: BodyHealth::Ready,
                latency_ticks_estimate: Some(1),
                load_ratio: ReliabilityOrUnknown::Unknown,
                energy_ratio: ReliabilityOrUnknown::Unknown,
                active_faults: vec![],
                reported_at: MonotonicTick(10),
            },
        },
    );

    // Seed initial Domain B observation (`hatch_sealed = true`).
    let obs0 = make_raw_obs("b-0", 11, &[("hatch_sealed", FeatureValue::Bool(true))]);
    let (step0, _, _) = brain.step(MonotonicTick(11), &[obs0], &[], &[], false).unwrap();
    let intent = step0.outbound_intents[0].clone();
    assert_eq!(intent.desired_effect, "release_seal");

    // Observe Domain B raw after-state (`hatch_sealed = false`) — NO labels, NO effect_deltas!
    let obs1 = make_raw_obs("b-1", 12, &[("hatch_sealed", FeatureValue::Bool(false))]);
    let rep = ActionOutcomeReport {
        intent_id: intent.intent_id,
        execution_status: ExecutionStatus::ObservedEffect,
        observed_post_state_ref: Some(ObservationId::new("b-1")),
        observed_effects: BTreeMap::new(),
        monotonic_completion_clock: MonotonicTick(12),
        reflex_reason: None,
    };
    let (_step1, delta_opt, _) = brain.step(MonotonicTick(12), &[obs1], &[rep], &[], false).unwrap();
    let delta = delta_opt.expect("auto state diff computed");
    assert_eq!(delta.signature, "hatch_sealed=false");

    // Must emit an unverified analogy Hypothesis referencing `unlock_latch -> release_seal`!
    let snap = brain.world_snapshot();
    let analogy_hyps: Vec<_> = snap
        .hypotheses
        .values()
        .filter(|h| h.statement.contains("analogy:unlock_latch->release_seal"))
        .collect();
    assert!(!analogy_hyps.is_empty(), "must propose structural analogy hypothesis");
    assert_eq!(analogy_hyps[0].status, EpistemicStatus::Hypothesis);
    assert!(analogy_hyps[0].confidence.get() < 0.50);
}

#[test]
fn test_autonomous_step_loop_learns_and_solves_2_step_world_without_spoon_feeding() {
    // Hidden external world (Brain knows NOTHING about these rules at Day 0!).
    let mut armed = false;
    let mut done = false;

    let (mut brain, _ev0) =
        BrainKernel::genesis(SelfId::new("self-auto"), InnatePriors::genesis()).unwrap();
    brain.ingest_capability(
        MonotonicTick(0),
        &CapabilityAdvertisement {
            body_identity: BodyId::new("env-body"),
            origin_label: "sim".into(),
            trust_tier: rel(0.9),
            modalities_observed: vec![ModalitySpec {
                channel_name: "raw".into(),
                reference_frame: "norm".into(),
                nominal_reliability: ReliabilityOrUnknown::Calibrated(rel(0.95)),
            }],
            actuation_primitives: vec![
                ActuationPrimitive {
                    primitive_name: "prim_arm".into(),
                    reversibility: ReversibilityClass::Reversible,
                    constraint_tags: vec![],
                },
                ActuationPrimitive {
                    primitive_name: "prim_fire".into(),
                    reversibility: ReversibilityClass::Reversible,
                    constraint_tags: vec![],
                },
            ],
            dynamic_telemetry: DynamicTelemetry {
                health: BodyHealth::Ready,
                latency_ticks_estimate: Some(1),
                load_ratio: ReliabilityOrUnknown::Unknown,
                energy_ratio: ReliabilityOrUnknown::Unknown,
                active_faults: vec![],
                reported_at: MonotonicTick(0),
            },
        },
    );

    let goal = vec![FeaturePredicate::EqBool {
        key: "done".into(),
        expected: true,
    }];

    let mut pending_report: Option<ActionOutcomeReport> = None;
    let mut solved_after_reset = false;
    let mut reset_done = false;
    let mut tick = 1u64;

    for _round in 0..16 {
        // After Brain solves once autonomously, let it honestly observe `done=true`
        // paired with the action's real report FIRST, then reset world WITHOUT wiping
        // Brain knowledge to verify true multi-step autonomous control from learned model!
        if done && !reset_done {
            let obs_done = make_raw_obs(
                &format!("o-done-{}", tick),
                tick,
                &[
                    ("armed", FeatureValue::Bool(armed)),
                    ("done", FeatureValue::Bool(done)),
                ],
            );
            let reports: Vec<ActionOutcomeReport> = pending_report.take().into_iter().collect();
            let _ = brain
                .step(MonotonicTick(tick), &[obs_done], &reports, &goal, false)
                .unwrap();
            tick += 1;

            armed = false;
            done = false;
            reset_done = true;
            // Now let Brain observe the reset state with NO fake action report.
            let obs_reset = make_raw_obs(
                &format!("o-reset-{}", tick),
                tick,
                &[
                    ("armed", FeatureValue::Bool(armed)),
                    ("done", FeatureValue::Bool(done)),
                ],
            );
            let (out, _, _) = brain
                .step(MonotonicTick(tick), &[obs_reset], &[], &goal, false)
                .unwrap();
            tick += 1;
            if let Some(intent) = out.outbound_intents.first() {
                let status = match intent.desired_effect.as_str() {
                    "prim_arm" if !armed => {
                        armed = true;
                        ExecutionStatus::ObservedEffect
                    }
                    "prim_fire" if armed => {
                        done = true;
                        ExecutionStatus::ObservedEffect
                    }
                    _ => ExecutionStatus::NoObservableChange,
                };
                pending_report = Some(ActionOutcomeReport {
                    intent_id: intent.intent_id.clone(),
                    execution_status: status,
                    observed_post_state_ref: None,
                    observed_effects: BTreeMap::new(),
                    monotonic_completion_clock: MonotonicTick(tick),
                    reflex_reason: None,
                });
            }
            continue;
        }

        let obs = make_raw_obs(
            &format!("o-{}", tick),
            tick,
            &[
                ("armed", FeatureValue::Bool(armed)),
                ("done", FeatureValue::Bool(done)),
            ],
        );
        let reports: Vec<ActionOutcomeReport> = pending_report.take().into_iter().collect();
        let (out, _, _) = brain
            .step(MonotonicTick(tick), &[obs], &reports, &goal, false)
            .unwrap();
        tick += 1;

        if reset_done && done {
            solved_after_reset = true;
            break;
        }

        if let Some(intent) = out.outbound_intents.first() {
            let status = match intent.desired_effect.as_str() {
                "prim_arm" => {
                    if !armed {
                        armed = true;
                        ExecutionStatus::ObservedEffect
                    } else {
                        ExecutionStatus::NoObservableChange
                    }
                }
                "prim_fire" => {
                    if armed {
                        done = true;
                        ExecutionStatus::ObservedEffect
                    } else {
                        ExecutionStatus::NoObservableChange
                    }
                }
                _ => ExecutionStatus::Unknown,
            };
            pending_report = Some(ActionOutcomeReport {
                intent_id: intent.intent_id.clone(),
                execution_status: status,
                observed_post_state_ref: None,
                observed_effects: BTreeMap::new(),
                monotonic_completion_clock: MonotonicTick(tick),
                reflex_reason: None,
            });
        }
    }

    assert!(
        reset_done && solved_after_reset,
        "Brain must autonomously explore, self-diff deltas, learn rules, and re-solve after reset!"
    );

    // Check emergent affect responds cleanly to contradiction/error load.
    let calm = AffectModulation::emerge(0.0, 0.1, false);
    let alert = AffectModulation::emerge(0.8, 0.9, true);
    assert!(alert.caution_bias > calm.caution_bias + 0.5);
    assert!(alert.arousal > calm.arousal + 0.5);
}
