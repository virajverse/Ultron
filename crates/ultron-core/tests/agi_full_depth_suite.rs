//! Exhaustive zero-cheat, zero-mock adversarial test suite verifying ALL remaining
//! cognitive & mathematical depth capabilities inside pure `#![no_std]` Rust:
//! 1. 3D Spatial voxel index, AABB occlusion, teleport anomaly, & kinematic rollout
//! 2. Pearl 3-level SCM (`do()` surgery, exact additive-noise abduction counterfactuals, multi-var Ridge/OLS)
//! 3. Theory of Mind (multi-agent beliefs, engagement, false-belief & 2nd-order belief)
//! 4. Attention effort budget (`<= 1.0`), context-switch cost, & checkpoint stack restore
//! 5. Nested `GoalStack`, resource-contention `GoalArbiter`, & Pareto dominance front
//! 6. TMS cycle-safe downstream belief retraction cascade
//! 7. Per-topic `KnowledgeBoundaryModel` & weighted provenance ranker
//! 8. Exact RFC 4231 HMAC-SHA256 vectors + constant-time nonce-guarded Creator Auth + Dialogue Continuity
//! 9. 3-bit parity (`a ^ b ^ c`) discovery under exact MDL/BIC + Layer-2 Meta-Concepts
//! 10. Full cross-engine bit-exact SHA-256 event-log replay parity.

use std::collections::BTreeMap;

use ultron_contracts::{
    AgentEngagementState, EntityId, EpistemicStatus, FeatureMap, FeatureValue, GoalId, GoalOrigin,
    GoalState, IdentityComponentKind, MonotonicTick, ProvenanceId, Reliability,
    ReliabilityOrUnknown, ChannelHealth, ScmEquationKind, SelfId, WorldStratum, hmac_sha256,
};
use ultron_core::attention::{AttentionDrivers, AttentionSystem};
use ultron_core::goals::ResourceClaim;
use ultron_core::metacognition::MetacognitionEngine;
use ultron_core::mind::CognitiveRef;
use ultron_core::scm::{StructuralEquation, fit_multivariate_linear};
use ultron_core::spatial::Vec3;
use ultron_core::value::{CandidateObjectives, compute_pareto_front};
use ultron_core::{BrainKernel, InnatePriors};

fn rel(v: f64) -> Reliability {
    Reliability::new(v).unwrap()
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

#[test]
fn test_3d_spatial_voxel_occlusion_teleport_and_kinematics() {
    let (mut brain, ev0) =
        BrainKernel::genesis(SelfId::new("self-sp"), InnatePriors::genesis()).unwrap();
    let mut log = vec![ev0];

    let (_, e1) = brain
        .update_spatial_pose(
            MonotonicTick(1),
            EntityId::new("wall"),
            Vec3 { x: 2.0, y: 0.0, z: 0.0 },
            Vec3 { x: 0.3, y: 2.0, z: 2.0 },
        )
        .unwrap();
    log.extend(e1);
    let (_, e2) = brain
        .update_spatial_pose(
            MonotonicTick(1),
            EntityId::new("target"),
            Vec3 { x: 5.0, y: 0.0, z: 0.0 },
            Vec3 { x: 0.5, y: 0.5, z: 0.5 },
        )
        .unwrap();
    log.extend(e2);

    // Line-of-sight from origin -> target MUST be blocked by wall!
    let (occ, blocker, _ratio) = brain
        .spatial()
        .is_occluded_from(Vec3::ZERO, &EntityId::new("target"));
    assert!(occ);
    assert_eq!(blocker, Some(EntityId::new("wall")));

    // Voxel radius query locates wall within 3m, excludes target at 5m.
    let near = brain.spatial().query_radius(Vec3::ZERO, 3.0);
    assert_eq!(near.len(), 1);
    assert_eq!(near[0].0, EntityId::new("wall"));

    // Normal motion updates velocity (`+1.0` per tick along Y).
    let (p_move, e3) = brain
        .update_spatial_pose(
            MonotonicTick(2),
            EntityId::new("target"),
            Vec3 { x: 5.0, y: 1.0, z: 0.0 },
            Vec3 { x: 0.5, y: 0.5, z: 0.5 },
        )
        .unwrap();
    log.extend(e3);
    assert!(!p_move.teleport_detected);
    assert!((p_move.velocity.y - 1.0).abs() < 1e-9);

    // Impossible jump (100m in 1 tick) MUST flag teleport fault AND preserve smooth velocity!
    let (p_tp, e4) = brain
        .update_spatial_pose(
            MonotonicTick(3),
            EntityId::new("target"),
            Vec3 { x: 105.0, y: 1.0, z: 0.0 },
            Vec3 { x: 0.5, y: 0.5, z: 0.5 },
        )
        .unwrap();
    assert!(p_tp.teleport_detected);
    assert!((p_tp.velocity.y - 1.0).abs() < 1e-9);
    assert!(e4.len() == 2); // pose + HealthFault
    log.extend(e4);

    // Kinematic rollout decays confidence over horizon.
    let traj = brain
        .spatial()
        .predict_motion_trajectory(&EntityId::new("target"), 3, rel(0.9), 0.1);
    assert_eq!(traj.len(), 3);
    assert!(traj[0].confidence.get() > traj[2].confidence.get());
    assert!(traj[2].position.y > traj[0].position.y);

    let replayed = BrainKernel::replay_from_log(InnatePriors::genesis(), &log).unwrap();
    assert_eq!(replayed.state_digest_hex(), brain.state_digest_hex());
}

#[test]
fn test_pearl_scm_do_surgery_counterfactual_abduction_and_multivariate_ols() {
    let (mut brain, ev0) =
        BrainKernel::genesis(SelfId::new("self-scm"), InnatePriors::genesis()).unwrap();
    let mut log = vec![ev0];

    // Structural equations:
    //   X = 2*Z + U_x
    //   Y = 3*X + 1.5*Z + U_y
    log.extend(brain.register_scm_equation(
        MonotonicTick(1),
        StructuralEquation {
            variable: "X".into(),
            kind: ScmEquationKind::Linear,
            parents: vec!["Z".into()],
            weights: vec![2.0],
            intercept: 0.0,
            threshold: 0.0,
        },
    ));
    log.extend(brain.register_scm_equation(
        MonotonicTick(1),
        StructuralEquation {
            variable: "Y".into(),
            kind: ScmEquationKind::Linear,
            parents: vec!["X".into(), "Z".into()],
            weights: vec![3.0, 1.5],
            intercept: 0.0,
            threshold: 0.0,
        },
    ));

    // Level 1 transitive causal path Z -> X -> Y.
    let path = brain.scm().find_transitive_path("Z", "Y", 10).unwrap();
    assert_eq!(path.first().unwrap(), "Z");
    assert_eq!(path.last().unwrap(), "Y");

    // Level 2 `do(X = 10)` severs Z -> X; Z=4 still affects Y via direct edge Z -> Y:
    // Y = 3*10 + 1.5*4 = 36.0 (NOT overwritten by X = 2*4!).
    let base = BTreeMap::from([("Z".into(), 4.0)]);
    let iv = brain.scm_intervene(&base, &BTreeMap::from([("X".into(), 10.0)]));
    assert!((iv["X"] - 10.0).abs() < 1e-9);
    assert!((iv["Y"] - 36.0).abs() < 1e-9);

    // Level 3 exact counterfactual abduction:
    // Factual: Z=2, X=5 (so U_x = +1), Y=20 (3*5 + 1.5*2 = 18 => U_y = +2).
    // Counterfactual: "had we set do(X=10)?" => Y_cf = 3*10 + 1.5*2 + U_y(2) = 35.0!
    let obs = BTreeMap::from([("Z".into(), 2.0), ("X".into(), 5.0), ("Y".into(), 20.0)]);
    let cf = brain.scm_counterfactual(&obs, &BTreeMap::from([("X".into(), 10.0)]));
    assert!((cf["X"] - 10.0).abs() < 1e-9);
    assert!((cf["Y"] - 35.0).abs() < 1e-9);

    // Pure #![no_std] multivariate Ridge/OLS: y = 4*a - 2*b + 3*c + 5.
    let xs: Vec<Vec<f64>> = (0..16)
        .map(|i| {
            let a = (i as f64) * 0.7;
            let b = ((i * 3) % 7) as f64;
            let c = ((i * 5) % 11) as f64;
            vec![a, b, c]
        })
        .collect();
    let ys: Vec<f64> = xs
        .iter()
        .map(|r| 4.0 * r[0] - 2.0 * r[1] + 3.0 * r[2] + 5.0)
        .collect();
    let fit = fit_multivariate_linear(&xs, &ys, 1e-6).expect("multivariate fit");
    assert!((fit.weights[0] - 4.0).abs() < 1e-3);
    assert!((fit.weights[1] + 2.0).abs() < 1e-3);
    assert!((fit.weights[2] - 3.0).abs() < 1e-3);
    assert!((fit.intercept - 5.0).abs() < 1e-3);
    assert!(fit.r_squared > 0.9999);

    let replayed = BrainKernel::replay_from_log(InnatePriors::genesis(), &log).unwrap();
    assert_eq!(replayed.state_digest_hex(), brain.state_digest_hex());
}

#[test]
fn test_theory_of_mind_false_belief_engagement_and_dialogue_continuity() {
    let (mut brain, ev0) =
        BrainKernel::genesis(SelfId::new("self-tom"), InnatePriors::genesis()).unwrap();
    let mut log = vec![ev0];

    // External agent saw door=open at tick 1, then ticks rapidly at tick 2 (overloaded)
    // and holds 2nd-order belief about agent_b.
    log.push(
        brain
            .record_agent_belief(
                MonotonicTick(1),
                "alice",
                "door".into(),
                Some(FeatureValue::Cat("open".into())),
                EpistemicStatus::Observed,
                rel(0.9),
            )
            .unwrap(),
    );
    log.push(
        brain
            .record_agent_belief(
                MonotonicTick(2),
                "alice",
                "tom:bob:key".into(),
                Some(FeatureValue::Bool(true)),
                EpistemicStatus::Hypothesis,
                rel(0.6),
            )
            .unwrap(),
    );
    assert_eq!(
        brain.tom().agent("alice").unwrap().engagement,
        AgentEngagementState::Overloaded
    );
    assert!(brain.tom().second_order_belief("alice", "bob", "key").is_some());

    // Reality in Brain's own World: door=locked & code=99 (unseen by Alice!).
    let mut reality = FeatureMap::new();
    reality.insert("door".into(), FeatureValue::Cat("locked".into()));
    reality.insert("code".into(), FeatureValue::Num(99.0));
    let asym = brain.detect_agent_asymmetries("alice", &reality);
    assert!(asym.iter().any(|a| a.key == "door" && a.is_false_belief));
    assert!(asym.iter().any(|a| a.key == "code" && !a.is_false_belief && a.agent_belief.is_none()));

    // Mind-side multi-turn dialogue state: referent carryover + open/resolved clarification loop!
    log.push(brain.record_dialogue_turn(
        MonotonicTick(3),
        "alice".into(),
        vec![EntityId::new("ent_door")],
        Some("clr-1".into()),
        None,
        Some("security".into()),
    ));
    assert_eq!(brain.dialogue().open_clarification_count(), 1);
    assert_eq!(brain.dialogue().current_topic(), Some("security"));
    assert_eq!(
        brain.dialogue().recent_referents("alice", 2),
        vec![EntityId::new("ent_door")]
    );
    log.push(brain.record_dialogue_turn(
        MonotonicTick(4),
        "alice".into(),
        vec![],
        None,
        Some("clr-1".into()),
        None,
    ));
    assert_eq!(brain.dialogue().open_clarification_count(), 0);

    let replayed = BrainKernel::replay_from_log(InnatePriors::genesis(), &log).unwrap();
    assert_eq!(replayed.state_digest_hex(), brain.state_digest_hex());
}

#[test]
fn test_attention_budget_checkpoint_goal_stack_arbiter_and_pareto_front() {
    // 1. Attention effort budget (<= 1.0) & checkpoint stack save/restore!
    let mut att = AttentionSystem::new(4, 0.05, 10);
    let mut efforts = BTreeMap::new();
    let r1 = CognitiveRef::Entity(EntityId::new("e1"));
    let r2 = CognitiveRef::Entity(EntityId::new("e2"));
    efforts.insert(r1.clone(), 0.7);
    efforts.insert(r2.clone(), 0.6);
    let d = AttentionDrivers {
        prediction_error_or_contradiction: 0.8,
        safety_anomaly: 0.0,
        goal_stakes_urgency: 0.7,
        epistemic_info_gain: 0.5,
        coherence_backlog: 0.2,
    };
    att.submit(r1.clone(), d, MonotonicTick(1), 0.7);
    att.submit(r2.clone(), d, MonotonicTick(1), 0.7);
    let (sel, def) = att.select_focus_with_budget(MonotonicTick(1), 0.2, &efforts);
    assert_eq!(sel.len(), 1); // 0.7 + 0.6 = 1.3 > 1.0 budget!
    assert_eq!(def, 1);

    att.push_checkpoint();
    assert_eq!(att.checkpoint_depth(), 1);
    att.submit(CognitiveRef::Entity(EntityId::new("interrupt")), d, MonotonicTick(2), 0.7);
    assert_eq!(att.active_count(), 3);
    assert!(att.restore_checkpoint());
    assert_eq!(att.active_count(), 2);

    // 2. Nested GoalStack preemption & Resource-Contention GoalArbiter!
    let (mut brain, ev0) =
        BrainKernel::genesis(SelfId::new("self-goal"), InnatePriors::genesis()).unwrap();
    let mut log = vec![ev0];
    let g_main = GoalId::new("g-main");
    let g_int = GoalId::new("g-int");
    let g_other = GoalId::new("g-other");
    for (gid, sum) in [(&g_main, "main task"), (&g_int, "urgent fix"), (&g_other, "competing arm")] {
        log.push(
            brain
                .propose_goal(
                    MonotonicTick(1),
                    gid.clone(),
                    GoalOrigin::ExtrinsicDirective,
                    sum.into(),
                    "test".into(),
                    "verified".into(),
                    vec![],
                    "test".into(),
                )
                .unwrap(),
        );
    }
    log.push(
        brain
            .transition_goal(MonotonicTick(1), &g_main, GoalState::Active, "go".into(), None)
            .unwrap(),
    );
    log.extend(brain.push_interrupt_goal(MonotonicTick(2), &g_main, &g_int).unwrap());
    assert_eq!(brain.goals().get(&g_main).unwrap().state, GoalState::Suspended);
    assert_eq!(brain.goals().get(&g_int).unwrap().state, GoalState::Active);
    assert_eq!(brain.goals().stack_depth(), 1);
    // Arbiter blocks lower-priority contender on exclusive `arm_0` resource.
    log.push(
        brain
            .transition_goal(MonotonicTick(2), &g_other, GoalState::Active, "go".into(), None)
            .unwrap(),
    );
    log.extend(brain.arbitrate_goal_resources(
        MonotonicTick(3),
        &[
            ResourceClaim {
                goal_id: g_int.clone(),
                resource_key: "arm_0".into(),
                priority: 0.9,
            },
            ResourceClaim {
                goal_id: g_other.clone(),
                resource_key: "arm_0".into(),
                priority: 0.3,
            },
        ],
    ));
    assert_eq!(brain.goals().get(&g_other).unwrap().state, GoalState::Blocked);
    log.extend(brain.pop_and_resume_goal(MonotonicTick(4)).unwrap());
    assert_eq!(brain.goals().get(&g_main).unwrap().state, GoalState::Active);

    let replayed = BrainKernel::replay_from_log(InnatePriors::genesis(), &log).unwrap();
    assert_eq!(replayed.state_digest_hex(), brain.state_digest_hex());

    // 3. Exact Pareto dominance front!
    let front = compute_pareto_front(&[
        CandidateObjectives {
            action_name: "fast_risky".into(),
            goal_progress: 0.9,
            info_gain: 0.2,
            safety_margin: 0.4,
            efficiency: 0.9,
        },
        CandidateObjectives {
            action_name: "safe_slow".into(),
            goal_progress: 0.6,
            info_gain: 0.8,
            safety_margin: 0.95,
            efficiency: 0.5,
        },
        CandidateObjectives {
            action_name: "strictly_worse".into(),
            goal_progress: 0.5,
            info_gain: 0.1,
            safety_margin: 0.3,
            efficiency: 0.4,
        },
    ]);
    assert_eq!(front, vec![0, 1]); // index 2 strictly dominated!
}

#[test]
fn test_tms_retraction_cascade_and_topic_knowledge_boundary() {
    let (mut brain, ev0) =
        BrainKernel::genesis(SelfId::new("self-tms"), InnatePriors::genesis()).unwrap();
    let mut log = vec![ev0];

    let p0 = EntityId::new("prem_0");
    let i1 = EntityId::new("inf_1");
    let i2 = EntityId::new("inf_2");
    let obs_keep = EntityId::new("obs_independent");

    for (eid, status) in [
        (&p0, EpistemicStatus::Observed),
        (&i1, EpistemicStatus::Inferred),
        (&i2, EpistemicStatus::Inferred),
        (&obs_keep, EpistemicStatus::Observed),
    ] {
        log.extend(
            brain
                .commit_world_entity(
                    MonotonicTick(1),
                    eid.clone(),
                    WorldStratum::ExternalEnvironment,
                    eid.as_str().into(),
                    BTreeMap::new(),
                    status,
                    rel(0.85),
                    ProvenanceId::new("tms"),
                    0.0,
                    false,
                )
                .unwrap(),
        );
    }
    log.push(brain.link_premise_dependency(MonotonicTick(2), p0.clone(), i1.clone()).unwrap());
    log.push(brain.link_premise_dependency(MonotonicTick(2), i1.clone(), i2.clone()).unwrap());
    // Cyclic back-edge must NOT infinite-loop!
    log.push(brain.link_premise_dependency(MonotonicTick(2), i2.clone(), i1.clone()).unwrap());
    // Observed independent node must NOT be retracted even if linked!
    log.push(brain.link_premise_dependency(MonotonicTick(2), i1.clone(), obs_keep.clone()).unwrap());

    let ret_evs = brain.retract_belief_cascade(MonotonicTick(3), &p0, "premise_invalidated");
    assert_eq!(ret_evs.len(), 2);
    log.extend(ret_evs);
    assert_eq!(brain.world_snapshot().entities.get(&i1).unwrap().status, EpistemicStatus::Stale);
    assert_eq!(brain.world_snapshot().entities.get(&i2).unwrap().status, EpistemicStatus::Stale);
    assert_eq!(
        brain.world_snapshot().entities.get(&obs_keep).unwrap().status,
        EpistemicStatus::Observed
    );

    // Per-topic KnowledgeBoundaryModel + provenance scorer.
    assert!(!brain.is_within_knowledge_boundary("quantum", 2, 0.35));
    for t in 4..8u64 {
        log.push(brain.record_topic_encounter(MonotonicTick(t), "optics", false));
    }
    assert!(brain.is_within_knowledge_boundary("optics", 2, 0.35));
    log.push(brain.record_topic_encounter(MonotonicTick(8), "unknown_x", true));
    assert!(!brain.is_within_knowledge_boundary("unknown_x", 2, 0.35));
    assert!(
        MetacognitionEngine::rank_epistemic_source(EpistemicStatus::Verified, rel(0.9), rel(0.9))
            > MetacognitionEngine::rank_epistemic_source(EpistemicStatus::Hypothesis, rel(0.9), rel(0.9))
    );

    let replayed = BrainKernel::replay_from_log(InnatePriors::genesis(), &log).unwrap();
    assert_eq!(replayed.state_digest_hex(), brain.state_digest_hex());
}

#[test]
fn test_rfc4231_hmac_sha256_creator_auth_replay_protection() {
    // Exact RFC 4231 Test Case 2: key = "Jefe", data = "what do ya want for nothing?"
    let mac = hmac_sha256(b"Jefe", b"what do ya want for nothing?");
    assert_eq!(
        hex(&mac),
        "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
    );

    // Creator Auth guard: bad MAC rejected, valid MAC accepted, nonce replay blocked!
    let (mut brain, ev0) =
        BrainKernel::genesis(SelfId::new("self-auth"), InnatePriors::genesis()).unwrap();
    let secret = b"external-host-injected-key-material".to_vec();
    brain.configure_creator_secret(secret.clone());
    let mut log = vec![ev0];

    let bad = [0xAAu8; 32];
    assert!(
        brain
            .update_identity_authenticated(
                MonotonicTick(1),
                1,
                &bad,
                IdentityComponentKind::CoreCommitment,
                "style".into(),
                "concise".into(),
                3,
                rel(0.9),
                ProvenanceId::new("auth-bad"),
            )
            .is_err()
    );

    let payload = ultron_core::self_identity::CreatorAuthGuard::canonical_identity_payload(
        brain.self_id(),
        IdentityComponentKind::CoreCommitment,
        "style",
        "concise",
        3,
        rel(0.9),
        &ProvenanceId::new("auth-ok"),
    );
    let mut msg = Vec::with_capacity(8 + payload.len());
    msg.extend_from_slice(&1u64.to_le_bytes());
    msg.extend_from_slice(&payload);
    let good_mac = hmac_sha256(&secret, &msg);
    let ok_evs = brain
        .update_identity_authenticated(
            MonotonicTick(2),
            1,
            &good_mac,
            IdentityComponentKind::CoreCommitment,
            "style".into(),
            "concise".into(),
            3,
            rel(0.9),
            ProvenanceId::new("auth-ok"),
        )
        .unwrap();
    log.extend(ok_evs);
    assert_eq!(brain.creator_auth().last_nonce(), 1);

    // Replaying exact same nonce=1 MUST be rejected!
    assert!(
        brain
            .update_identity_authenticated(
                MonotonicTick(3),
                1,
                &good_mac,
                IdentityComponentKind::CoreCommitment,
                "style".into(),
                "concise".into(),
                3,
                rel(0.9),
                ProvenanceId::new("auth-replay"),
            )
            .is_err()
    );

    let replayed = BrainKernel::replay_from_log(InnatePriors::genesis(), &log).unwrap();
    assert_eq!(replayed.state_digest_hex(), brain.state_digest_hex());
}

#[test]
fn test_three_way_parity_mdl_discovery_and_layer2_meta_concepts() {
    let (mut brain, ev0) =
        BrainKernel::genesis(SelfId::new("self-p3"), InnatePriors::genesis()).unwrap();
    let mut log = vec![ev0];

    // 3-bit parity `a ^ b ^ c` repeated 12x (96 samples):
    // Single-feature IG = 0.0 AND 2-feature pair IG = 0.0!
    // Must be discovered strictly by depth-3 MDL/BIC triple search!
    let mut tick = 1u64;
    for _rep in 0..12u64 {
        for a in [false, true] {
            for b in [false, true] {
                for c in [false, true] {
                    let y = if a ^ b ^ c { "odd" } else { "even" };
                    let mut f = FeatureMap::new();
                    f.insert("a".into(), FeatureValue::Bool(a));
                    f.insert("b".into(), FeatureValue::Bool(b));
                    f.insert("c".into(), FeatureValue::Bool(c));
                    f.insert("d_noise".into(), FeatureValue::Bool(((tick / 3) & 1) == 0));
                    log.extend(brain.record_causal_experience(
                        MonotonicTick(tick),
                        "parity3",
                        "eval3",
                        f,
                        Some("even"),
                        Some(y),
                        vec![],
                        ReliabilityOrUnknown::Calibrated(rel(0.55)),
                        ChannelHealth::Ok,
                        true,
                        ProvenanceId::new(format!("p3-{}", tick)),
                    ));
                    tick += 1;
                }
            }
        }
    }

    // Verify all 8 truth-table rows predict accurately with zero distractor leakage!
    for a in [false, true] {
        for b in [false, true] {
            for c in [false, true] {
                let expected = if a ^ b ^ c { "odd" } else { "even" };
                let mut q = FeatureMap::new();
                q.insert("a".into(), FeatureValue::Bool(a));
                q.insert("b".into(), FeatureValue::Bool(b));
                q.insert("c".into(), FeatureValue::Bool(c));
                q.insert("d_noise".into(), FeatureValue::Bool(true));
                let hits = brain.knowledge().match_by_features("eval3", &q);
                assert!(!hits.is_empty(), "missing 3-bit parity rule for ({},{},{})", a, b, c);
                assert_eq!(
                    hits[0].expected_effect, expected,
                    "wrong parity ({},{},{}): preds={:?}",
                    a, b, c, hits[0].predicates
                );
                assert!(hits[0].predicates.iter().all(|p| p.key() != "d_noise"));
            }
        }
    }

    // Layer-2 Meta-Concept composition from two disjoint genuinely co-occurring Layer-1 pairs:
    // Interleave `on` and `!on` so Layer-1 concepts form mid-stream and then genuinely co-activate >= 4x!
    let mut c_eng = ultron_core::concepts::LatentConceptEngine::new();
    for i in 0..24u64 {
        let on = (i % 2) == 0;
        let mut f = FeatureMap::new();
        f.insert("p1".into(), FeatureValue::Bool(on));
        f.insert("p2".into(), FeatureValue::Bool(on));
        f.insert("q1".into(), FeatureValue::Bool(on));
        f.insert("q2".into(), FeatureValue::Bool(on));
        c_eng.observe(&f);
    }
    let has_meta = c_eng.all().any(|c| c.id.starts_with("meta_") && c.member_predicates.len() == 4);
    assert!(has_meta, "must compose disjoint Layer-1 concepts into a Layer-2 meta-concept!");

    let replayed = BrainKernel::replay_from_log(InnatePriors::genesis(), &log).unwrap();
    assert_eq!(replayed.state_digest_hex(), brain.state_digest_hex());
}
