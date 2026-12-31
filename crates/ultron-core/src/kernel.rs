//! `BrainKernel` — unified, pure, zero-dependency, `#![no_std]` cognitive kernel.
//!
//! Coordinates:
//! - O(1) `Arc`-backed Single Coherent World with Bayesian log-odds belief fusion,
//! - Invariant `SelfLocus` vs drift-guarded evolving `IdentityProfile`,
//! - Reference-only `MindFrame`, `ConsciousState`, 5-driver `AttentionSystem` (with Bayesian surprise),
//! - 4-signal structural `Meaning` grounding & ambiguity margin gate,
//! - Bounded preservative `EpisodicMemory`,
//! - Contrastive Shannon-IG `KnowledgeBase` (numeric split discovery, distractor rejection, rule flips),
//! - Prediction-Error `Learning` + Tier-1 Constitutional Lock + `Unknown` suspension,
//! - Backlog-driven `Consolidation` (splitting/merging/compression),
//! - `Metacognition` (Brier score, 10-bin ECE, CUSUM drift alarm),
//! - Multi-step bounded beam `Prediction` planner,
//! - Side-effect-free Tier-1/Tier-2 `Value` + `VoI`,
//! - Anytime `Decision` with intent expiration & duplicate-report rejection,
//! - Pure `Language` translation boundary,
//! - Exact FIPS 180-4 SHA-256 `state_digest_hex()` for bit-exact live-vs-replay verification.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use ultron_contracts::{
    ActionIntent, ActionOutcomeReport, CapabilityAdvertisement, CausalSeq, ChannelHealth,
    DecisionRegime, EntityId, EpisodeId, EpisodeOutcomeKind, EpisodeRecordEvent, EpistemicStatus,
    ExecutionStatus, FaultSeverity, FeatureEffect, FeatureMap, FeaturePredicate, FeatureValue,
    GoalCriterion, GoalId, GoalOrigin, GoalState, GroundedAssertion, HealthFault, HypothesisId,
    IdentityComponentKind, IntentId, KernelError, KernelEvent, LanguageInboundCandidate,
    LanguageOutboundSpec, MonotonicTick, ObservationEnvelope, ObservationId, OutboundCommKind,
    ProvenanceId, RelationId, Reliability, ReliabilityOrUnknown, ReversibilityClass, SelfId,
    Sha256, SignalPayload, StampedEvent, WorldStratum, safe_clamp,
};

use crate::analogy::{CausalGraph, GraphIsomorphismMatch, match_principle_to_graph};
use crate::attention::{AttentionDrivers, AttentionSystem, bayesian_surprise};
use crate::autolearn::{DelayedCauseEstimate, EligibilityBuffer, ObservedDelta, diff_features};
use crate::bootstrap::InnatePriors;
use crate::concepts::LatentConceptEngine;
use crate::consciousness::{AwarenessMode, ConsciousState};
use crate::decision::{DecisionEngine, DecisionOutput};
use crate::dialogue::DialogueState;
use crate::experiments::{
    ConfoundingReport, RivalHypothesis, check_backdoor_confounding,
    select_most_informative_experiment,
};
use crate::goals::{GoalSystem, ResourceClaim};
use crate::knowledge::{
    KnowledgeBase, KnowledgePrinciple, derive_quadratic_features_with_priority,
};
use crate::language::{build_outbound_spec, prepare_inbound_for_mind};
use crate::learning::{evaluate_prediction_error, guard_constitutional_lock};
use crate::lexicon::{
    LexiconEngine, LexiconLookup, format_feature_target_key, tokenize_surface,
};
use crate::maintenance::{ConsolidationReport, maybe_consolidate_with_history};
use crate::math_depth::{
    ClaimEvidence, check_continuous_confounding, discover_causal_dag, fit_ode_euler,
    fit_polynomial_bic,
};
use crate::vision_track::{VisualDetection, VisualObjectTracker};
use crate::meaning::{ConstructedMeaning, construct_meaning_with_lexicon};
use crate::memory::EpisodicMemory;
use crate::metacognition::MetacognitionEngine;
use crate::mind::{CognitiveRef, MindFrame};
use crate::prediction::{
    ActionCandidate, MultiStepPlan, PredictedTrajectory, plan_hierarchical, plan_mcts_uct,
    plan_multi_step, rollout_candidate_with_goal,
};
use crate::scm::{StructuralCausalModel, StructuralEquation};
use crate::self_evolve::{EvolutionOutcome, SelfEvolutionEngine};
use crate::self_identity::{CreatorAuthGuard, IdentityProfile, SelfLocus};
use crate::skills::MacroSkillLibrary;
use crate::spatial::{SpatialPose, SpatialWorldIndex, Vec3};
use crate::tom::{BeliefAsymmetry, TheoryOfMind};
use crate::value::{CandidateObjectives, compute_pareto_front, evaluate_candidate};
use crate::world::{SingleWorld, WorldSnapshot};

const DEFAULT_MAX_EPISODES_BEFORE_COMPRESS: usize = 160;
const MAX_CONT_HISTORY: usize = 48;

#[derive(Clone, Debug, PartialEq)]
pub struct StepOutput {
    pub emitted_events: Vec<StampedEvent>,
    pub outbound_intents: Vec<ActionIntent>,
    pub outbound_comm: Option<LanguageOutboundSpec>,
    pub faults: Vec<HealthFault>,
    pub mind_frame: MindFrame,
    pub conscious_state: ConsciousState,
    pub constructed_meanings: Vec<ConstructedMeaning>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlanExecutionCursor {
    pub plan: MultiStepPlan,
    pub goal_predicates: Vec<FeaturePredicate>,
    pub next_step_idx: usize,
    pub last_dispatched_intent_id: Option<IntentId>,
    pub verified_steps_executed: Vec<String>,
}

/// The complete pure, `#![no_std]`, zero-dependency ULTRON Brain Kernel.
#[derive(Clone, Debug)]
pub struct BrainKernel {
    priors: InnatePriors,
    self_locus: SelfLocus,
    identity: IdentityProfile,
    world: SingleWorld,
    attention: AttentionSystem,
    memory: EpisodicMemory,
    knowledge: KnowledgeBase,
    metacognition: MetacognitionEngine,
    goals: GoalSystem,
    decision: DecisionEngine,
    concepts: LatentConceptEngine,
    skills: MacroSkillLibrary,
    evolution: SelfEvolutionEngine,
    spatial: SpatialWorldIndex,
    scm: StructuralCausalModel,
    tom: TheoryOfMind,
    dialogue: DialogueState,
    lexicon: LexiconEngine,
    creator_auth: CreatorAuthGuard,
    eligibility: EligibilityBuffer,
    visual_tracker: VisualObjectTracker,
    last_observed_features: FeatureMap,
    last_entity_features: BTreeMap<EntityId, FeatureMap>,
    numeric_history: Vec<(MonotonicTick, BTreeMap<String, f64>)>,
    numeric_history_total: usize,
    last_numeric_discovery_total: usize,
    active_plan_cursor: Option<PlanExecutionCursor>,
    promoted_consolidation_pairs: BTreeSet<(String, String)>,
    last_awareness_mode: AwarenessMode,
    next_seq: CausalSeq,
    last_tick: MonotonicTick,
    episode_counter: u64,
    hypothesis_counter: u64,
    consolidation_counter: u64,
    error_accumulator: f64,
}

impl BrainKernel {
    /// Day-0 cold-start initialization (`docs/01 §3.6`): zero domain facts, zero memories,
    /// strictly the 4 innate priors + invariant content-free `SelfId`.
    pub fn genesis(self_id: SelfId, priors: InnatePriors) -> Result<(Self, StampedEvent), KernelError> {
        if !priors.epistemic_honesty_baseline || !priors.tier_one_safety_and_integrity_locked {
            return Err(KernelError::TierOneConstraintViolation(
                "cannot initialize BrainKernel with unlocked Tier-1 constitutional priors".to_string(),
            ));
        }
        let (self_locus, init_ev) = SelfLocus::initialize(self_id)?;
        let stamped = StampedEvent {
            seq: CausalSeq(1),
            tick: MonotonicTick::ZERO,
            event: init_ev,
        };
        let kernel = Self {
            self_locus,
            identity: IdentityProfile::new(),
            world: SingleWorld::empty(),
            attention: AttentionSystem::new(8, 0.08, 6)
                .with_safety_threshold(priors.safety_bypass_threshold),
            memory: EpisodicMemory::new(),
            knowledge: KnowledgeBase::with_priors(
                priors.passive_observation_weight,
                priors.max_rule_depth,
            ),
            metacognition: MetacognitionEngine::new(),
            goals: GoalSystem::new(),
            decision: DecisionEngine::new(),
            concepts: LatentConceptEngine::new(),
            skills: MacroSkillLibrary::new(),
            evolution: SelfEvolutionEngine::from_priors(&priors),
            spatial: SpatialWorldIndex::default(),
            scm: StructuralCausalModel::new(),
            tom: TheoryOfMind::new(),
            dialogue: DialogueState::new(),
            lexicon: LexiconEngine::new(),
            creator_auth: CreatorAuthGuard::default(),
            eligibility: EligibilityBuffer::new(6),
            visual_tracker: VisualObjectTracker::new(),
            last_observed_features: FeatureMap::new(),
            last_entity_features: BTreeMap::new(),
            numeric_history: Vec::new(),
            numeric_history_total: 0,
            last_numeric_discovery_total: 0,
            active_plan_cursor: None,
            promoted_consolidation_pairs: BTreeSet::new(),
            last_awareness_mode: AwarenessMode::ActiveInteractive,
            priors,
            next_seq: CausalSeq(2),
            last_tick: MonotonicTick::ZERO,
            episode_counter: 0,
            hypothesis_counter: 0,
            consolidation_counter: 0,
            error_accumulator: 0.0,
        };
        Ok((kernel, stamped))
    }

    /// Deterministically reconstructs the entire Brain from its single append-only Event Log.
    pub fn replay_from_log(
        priors: InnatePriors,
        events: &[StampedEvent],
    ) -> Result<Self, KernelError> {
        let first = events
            .first()
            .ok_or_else(|| KernelError::InvalidEventReplay("event log is empty".to_string()))?;
        let self_id = match &first.event {
            KernelEvent::SelfInitialized { self_id } => self_id.clone(),
            _ => {
                return Err(KernelError::InvalidEventReplay(
                    "first event must be SelfInitialized".to_string(),
                ));
            }
        };

        let (mut kernel, _) = Self::genesis(self_id, priors)?;
        let mut expected_seq = CausalSeq(2);
        let mut touched_vis = false;
        for stamped in events.iter().skip(1) {
            if stamped.seq != expected_seq {
                return Err(KernelError::InvalidEventReplay(format!(
                    "causal sequence gap: expected {}, got {}",
                    expected_seq.0, stamped.seq.0
                )));
            }
            if matches!(
                &stamped.event,
                KernelEvent::WorldEntityUpserted(ev) if ev.entity_id.as_str().starts_with("vis_track:")
            ) {
                touched_vis = true;
            }
            kernel.apply_replay_event_inner(stamped, false);
            expected_seq = expected_seq.next();
        }
        if touched_vis {
            kernel.visual_tracker = VisualObjectTracker::rebuild_from_world(&kernel.world.snapshot());
        }
        kernel.next_seq = expected_seq;
        Ok(kernel)
    }

    /// Computes canonical SHA-256 hex digest over all event-sourced persistent cognitive state.
    pub fn state_digest_hex(&self) -> String {
        let mut h = Sha256::new();
        h.update_str(self.self_locus.id().as_str());
        h.update_u64(self.next_seq.0);
        h.update_u64(self.last_tick.0);
        h.update_u64(self.episode_counter);
        h.update_u64(self.hypothesis_counter);
        h.update_u64(self.consolidation_counter);
        self.world.hash_into(&mut h);
        self.identity.hash_into(&mut h);
        self.memory.hash_into(&mut h);
        self.knowledge.hash_into(&mut h);
        self.metacognition.hash_into(&mut h);
        self.goals.hash_into(&mut h);
        self.decision.hash_into(&mut h);
        self.concepts.hash_into(&mut h);
        self.skills.hash_into(&mut h);
        self.evolution.hash_into(&mut h);
        self.spatial.hash_into(&mut h);
        self.scm.hash_into(&mut h);
        self.tom.hash_into(&mut h);
        self.dialogue.hash_into(&mut h);
        self.lexicon.hash_into(&mut h);
        self.creator_auth.hash_into(&mut h);
        h.update_f64(self.error_accumulator);
        h.finalize_hex()
    }

    /// Computes full materialized snapshot digest covering ALL serialized fields in
    /// `export_state_bytes()` (including working-state fields not individually event-sourced:
    /// `eligibility`, `active_plan_cursor`, `numeric_history`, `last_observed_features`,
    /// `last_entity_features`, `promoted_consolidation_pairs`, and `last_awareness_mode`).
    pub fn full_snapshot_digest_hex(&self) -> String {
        let mut h = Sha256::new();
        h.update_str(&self.state_digest_hex());
        h.update_u64(match self.last_awareness_mode {
            AwarenessMode::ActiveInteractive => 0,
            AwarenessMode::FocusedDeliberation => 1,
            AwarenessMode::BackgroundMaintenance => 2,
            AwarenessMode::SafeHold => 3,
        });
        h.update_u64(self.numeric_history_total as u64);
        h.update_u64(self.last_numeric_discovery_total as u64);
        h.update_u64(self.last_observed_features.len() as u64);
        for (k, v) in &self.last_observed_features {
            h.update_str(k);
            h.update_str(&v.canonical_string());
        }
        h.update_u64(self.last_entity_features.len() as u64);
        for (eid, fm) in &self.last_entity_features {
            h.update_str(eid.as_str());
            h.update_u64(fm.len() as u64);
            for (k, v) in fm {
                h.update_str(k);
                h.update_str(&v.canonical_string());
            }
        }
        h.update_u64(self.numeric_history.len() as u64);
        for (t, m) in &self.numeric_history {
            h.update_u64(t.0);
            h.update_u64(m.len() as u64);
            for (k, v) in m {
                h.update_str(k);
                h.update_f64(*v);
            }
        }
        h.update_u64(self.promoted_consolidation_pairs.len() as u64);
        for (a, b) in &self.promoted_consolidation_pairs {
            h.update_str(a);
            h.update_str(b);
        }
        match &self.active_plan_cursor {
            None => h.update_u64(0),
            Some(c) => {
                h.update_u64(1);
                h.update_u64(c.next_step_idx as u64);
                h.update_u64(c.plan.steps.len() as u64);
                for s in &c.plan.steps {
                    h.update_str(&s.action);
                    h.update_str(&s.principle_id);
                    h.update_str(&s.expected_effect);
                    h.update_f64(s.step_confidence.get());
                }
                h.update_str(
                    c.last_dispatched_intent_id
                        .as_ref()
                        .map(|i| i.as_str())
                        .unwrap_or(""),
                );
                h.update_u64(c.verified_steps_executed.len() as u64);
                for v in &c.verified_steps_executed {
                    h.update_str(v);
                }
                h.update_u64(c.plan.final_features.len() as u64);
                for (fk, fv) in &c.plan.final_features {
                    h.update_str(fk);
                    h.update_str(&fv.canonical_string());
                }
                h.update_f64(c.plan.joint_confidence.get());
                h.update_u64(c.plan.goal_reached as u64);
                h.update_u64(c.goal_predicates.len() as u64);
                for gp in &c.goal_predicates {
                    h.update_str(&gp.canonical_string());
                }
            }
        }
        self.visual_tracker.hash_into(&mut h);
        self.eligibility.hash_into(&mut h);
        h.finalize_hex()
    }

    /// Exports bounded live cognitive state (`ULTRSNP2` payload) without dumping historical events.
    /// Restoring via `restore_from_state_bytes` preserves bit-exact `state_digest_hex()`.
    pub fn export_state_bytes(&self) -> Result<Vec<u8>, ultron_contracts::PortError> {
        let mut e = ultron_contracts::BinEncoder::with_capacity(4096);
        e.write_str(self.self_locus.id().as_str())?;
        e.write_u64(self.next_seq.0);
        e.write_u64(self.last_tick.0);
        e.write_u64(self.episode_counter);
        e.write_u64(self.hypothesis_counter);
        e.write_u64(self.consolidation_counter);
        e.write_f64(self.error_accumulator);
        e.write_u8(match self.last_awareness_mode {
            AwarenessMode::ActiveInteractive => 0,
            AwarenessMode::FocusedDeliberation => 1,
            AwarenessMode::BackgroundMaintenance => 2,
            AwarenessMode::SafeHold => 3,
        });
        e.write_usize(self.numeric_history_total);
        e.write_usize(self.last_numeric_discovery_total);
        e.write_feature_map(&self.last_observed_features)?;
        e.write_map(
            &self.last_entity_features,
            |en, id| en.write_str(id.as_str()),
            |en, fm| en.write_feature_map(fm),
        )?;
        e.write_vec(&self.numeric_history, |en, (t, m)| {
            en.write_u64(t.0);
            en.write_map(m, |e2, k| e2.write_str(k), |e2, &v| {
                e2.write_f64(v);
                Ok(())
            })
        })?;
        e.write_set(&self.promoted_consolidation_pairs, |en, (a, b)| {
            en.write_str(a)?;
            en.write_str(b)
        })?;
        e.write_opt(&self.active_plan_cursor, |en, c| {
            en.write_vec(&c.plan.steps, |e2, s| {
                e2.write_str(&s.action)?;
                e2.write_str(&s.principle_id)?;
                e2.write_str(&s.expected_effect)?;
                e2.write_rel(s.step_confidence);
                Ok(())
            })?;
            en.write_feature_map(&c.plan.final_features)?;
            en.write_rel(c.plan.joint_confidence);
            en.write_bool(c.plan.goal_reached);
            en.write_vec(&c.goal_predicates, |e2, p| e2.write_feature_predicate(p))?;
            en.write_usize(c.next_step_idx);
            en.write_opt(&c.last_dispatched_intent_id, |e2, id| e2.write_str(id.as_str()))?;
            en.write_vec(&c.verified_steps_executed, |e2, s| e2.write_str(s))
        })?;

        self.identity.write_state(&mut e)?;
        self.world.write_state(&mut e)?;
        self.memory.write_state(&mut e)?;
        self.knowledge.write_state(&mut e)?;
        self.metacognition.write_state(&mut e)?;
        self.goals.write_state(&mut e)?;
        self.decision.write_state(&mut e)?;
        self.concepts.write_state(&mut e)?;
        self.skills.write_state(&mut e)?;
        self.evolution.write_state(&mut e)?;
        self.spatial.write_state(&mut e)?;
        self.scm.write_state(&mut e)?;
        self.tom.write_state(&mut e)?;
        self.dialogue.write_state(&mut e)?;
        self.lexicon.write_state(&mut e)?;
        self.creator_auth.write_state(&mut e);
        self.eligibility.write_state(&mut e)?;
        Ok(e.finish())
    }

    /// Reconstructs `BrainKernel` directly from a materialized `export_state_bytes` payload.
    pub fn restore_from_state_bytes(
        bytes: &[u8],
        priors: InnatePriors,
    ) -> Result<Self, ultron_contracts::PortError> {
        if !priors.epistemic_honesty_baseline || !priors.tier_one_safety_and_integrity_locked {
            return Err(ultron_contracts::PortError {
                adapter: "ultron-core".into(),
                detail: "cannot restore BrainKernel with unlocked Tier-1 constitutional priors".into(),
            });
        }
        let mut d = ultron_contracts::BinDecoder::new(bytes);
        let self_id = SelfId::new(d.read_str()?);
        let (self_locus, _) = SelfLocus::initialize(self_id).map_err(|e| ultron_contracts::PortError {
            adapter: "ultron-core".into(),
            detail: format!("invalid SelfId in snapshot: {:?}", e),
        })?;
        let next_seq = CausalSeq(d.read_u64()?);
        let last_tick = MonotonicTick(d.read_u64()?);
        let episode_counter = d.read_u64()?;
        let hypothesis_counter = d.read_u64()?;
        let consolidation_counter = d.read_u64()?;
        let error_accumulator = d.read_finite_f64()?;
        if error_accumulator < 0.0 {
            return Err(ultron_contracts::PortError {
                adapter: "ultron-core".into(),
                detail: "negative error_accumulator in snapshot".into(),
            });
        }
        let last_awareness_mode = match d.read_u8()? {
            0 => AwarenessMode::ActiveInteractive,
            1 => AwarenessMode::FocusedDeliberation,
            2 => AwarenessMode::BackgroundMaintenance,
            3 => AwarenessMode::SafeHold,
            other => {
                return Err(ultron_contracts::PortError {
                    adapter: "ultron-core".into(),
                    detail: format!("invalid AwarenessMode tag {}", other),
                });
            }
        };
        let numeric_history_total = d.read_usize()?;
        let last_numeric_discovery_total = d.read_usize()?;
        let last_observed_features = d.read_feature_map()?;
        let last_entity_features =
            d.read_map(|de| Ok(EntityId::new(de.read_str()?)), |de| de.read_feature_map())?;
        let numeric_history = d.read_vec(|de| {
            let t = MonotonicTick(de.read_u64()?);
            let m = de.read_map(|d2| d2.read_str(), |d2| d2.read_finite_f64())?;
            Ok((t, m))
        })?;
        if numeric_history.len() > MAX_CONT_HISTORY {
            return Err(ultron_contracts::PortError {
                adapter: "ultron-core".into(),
                detail: "numeric_history exceeds MAX_CONT_HISTORY".into(),
            });
        }
        let promoted_consolidation_pairs =
            d.read_set(|de| Ok((de.read_str()?, de.read_str()?)))?;
        if promoted_consolidation_pairs.len() > 512 {
            return Err(ultron_contracts::PortError {
                adapter: "ultron-core".into(),
                detail: "promoted_consolidation_pairs exceeds cap 512".into(),
            });
        }
        let active_plan_cursor = d.read_opt(|de| {
            let steps = de.read_vec(|d2| {
                Ok(crate::prediction::PlanStep {
                    action: d2.read_str()?,
                    principle_id: d2.read_str()?,
                    expected_effect: d2.read_str()?,
                    step_confidence: d2.read_rel()?,
                })
            })?;
            let final_features = de.read_feature_map()?;
            let joint_confidence = de.read_rel()?;
            let goal_reached = de.read_bool()?;
            let goal_predicates = de.read_vec(|d2| d2.read_feature_predicate())?;
            let next_step_idx = de.read_usize()?;
            if next_step_idx > steps.len() {
                return Err(ultron_contracts::PortError {
                    adapter: "ultron-core".into(),
                    detail: "active_plan_cursor.next_step_idx exceeds plan steps".into(),
                });
            }
            let last_dispatched_intent_id =
                de.read_opt(|d2| Ok(IntentId::new(d2.read_str()?)))?;
            let verified_steps_executed = de.read_vec(|d2| d2.read_str())?;
            Ok(PlanExecutionCursor {
                plan: MultiStepPlan {
                    steps,
                    final_features,
                    joint_confidence,
                    goal_reached,
                },
                goal_predicates,
                next_step_idx,
                last_dispatched_intent_id,
                verified_steps_executed,
            })
        })?;

        let identity = IdentityProfile::read_state(&mut d)?;
        let world = SingleWorld::read_state(&mut d)?;
        let memory = EpisodicMemory::read_state(&mut d)?;
        let knowledge = KnowledgeBase::read_state(&mut d)?;
        let metacognition = MetacognitionEngine::read_state(&mut d)?;
        let goals = GoalSystem::read_state(&mut d)?;
        let decision = DecisionEngine::read_state(&mut d)?;
        let concepts = LatentConceptEngine::read_state(&mut d)?;
        let skills = MacroSkillLibrary::read_state(&mut d)?;
        let evolution = SelfEvolutionEngine::read_state(&mut d)?;
        let spatial = SpatialWorldIndex::read_state(&mut d)?;
        let scm = StructuralCausalModel::read_state(&mut d)?;
        let tom = TheoryOfMind::read_state(&mut d)?;
        let dialogue = DialogueState::read_state(&mut d)?;
        let lexicon = LexiconEngine::read_state(&mut d)?;
        let creator_auth = CreatorAuthGuard::read_state(&mut d)?;
        let eligibility = EligibilityBuffer::read_state(&mut d)?;
        d.ensure_eof()?;
        let visual_tracker = VisualObjectTracker::rebuild_from_world(&world.snapshot());

        let safety_thr = priors.safety_bypass_threshold;
        let mut kernel = Self {
            priors,
            self_locus,
            identity,
            world,
            attention: AttentionSystem::new(8, 0.08, 6).with_safety_threshold(safety_thr),
            memory,
            knowledge,
            metacognition,
            goals,
            decision,
            concepts,
            skills,
            evolution,
            spatial,
            scm,
            tom,
            dialogue,
            lexicon,
            creator_auth,
            eligibility,
            visual_tracker,
            last_observed_features,
            last_entity_features,
            numeric_history,
            numeric_history_total,
            last_numeric_discovery_total,
            active_plan_cursor,
            promoted_consolidation_pairs,
            last_awareness_mode,
            next_seq,
            last_tick,
            episode_counter,
            hypothesis_counter,
            consolidation_counter,
            error_accumulator,
        };
        // Apply restored Tier-2 evolved policy into live subsystems (C3).
        kernel.apply_evolved_policy();
        Ok(kernel)
    }

    /// Public replay helper for applying post-snapshot WAL tail events strictly in sequence.
    pub fn apply_tail_events(&mut self, tail: &[StampedEvent]) -> Result<(), KernelError> {
        let mut touched_vis = false;
        for stamped in tail {
            if stamped.seq != self.next_seq {
                return Err(KernelError::InvalidEventReplay(format!(
                    "tail causal sequence gap: expected {}, got {}",
                    self.next_seq.0, stamped.seq.0
                )));
            }
            if matches!(
                &stamped.event,
                KernelEvent::WorldEntityUpserted(ev) if ev.entity_id.as_str().starts_with("vis_track:")
            ) {
                touched_vis = true;
            }
            self.apply_replay_event_inner(stamped, false);
            self.next_seq = self.next_seq.next();
        }
        if touched_vis {
            self.visual_tracker = VisualObjectTracker::rebuild_from_world(&self.world.snapshot());
        }
        Ok(())
    }

    fn apply_replay_event_inner(&mut self, stamped: &StampedEvent, rebuild_vis: bool) {
        if stamped.tick > self.last_tick {
            self.last_tick = stamped.tick;
        }
        self.world
            .replay_event(stamped.seq, stamped.tick, &stamped.event);
        if rebuild_vis
            && matches!(
                &stamped.event,
                KernelEvent::WorldEntityUpserted(ev) if ev.entity_id.as_str().starts_with("vis_track:")
            )
        {
            self.visual_tracker = VisualObjectTracker::rebuild_from_world(&self.world.snapshot());
        }
        self.identity.replay_event(&stamped.event);
        self.memory.replay_event(stamped.tick, &stamped.event);
        self.knowledge.replay_event(&stamped.event);
        self.goals.replay_event(&stamped.event);
        self.metacognition.replay_event(&stamped.event);
        self.decision.replay_event(stamped.tick, &stamped.event);
        self.concepts.replay_event(&stamped.event);
        self.skills.replay_event(&stamped.event);
        self.evolution.replay_event(&stamped.event);
        self.spatial.replay_event(&stamped.event);
        self.scm.replay_event(&stamped.event);
        self.tom.replay_event(&stamped.event);
        self.dialogue.replay_event(&stamped.event);
        self.lexicon.replay_event(&stamped.event);
        self.creator_auth.replay_event(&stamped.event);
        if matches!(
            &stamped.event,
            KernelEvent::PolicyEvolved { .. } | KernelEvent::PolicyRolledBack { .. }
        ) {
            self.apply_evolved_policy();
        }
        match &stamped.event {
            KernelEvent::EpisodeRecorded(rec) => {
                self.episode_counter = self.episode_counter.saturating_add(1);
                if rec.verification == EpisodeOutcomeKind::Mismatch {
                    let bump = rec.error_magnitude.calibrated().map(|r| r.get()).unwrap_or(0.5);
                    self.error_accumulator = (self.error_accumulator + bump).min(5.0);
                }
            }
            KernelEvent::HypothesisRecorded { hypothesis_id, .. } => {
                // Only advance `hypothesis_counter` for counter-minted IDs (never `dag-`/`poly-`/`ode-`).
                let id_s = hypothesis_id.as_str();
                if let Some(num_s) = id_s
                    .strip_prefix("hyp-")
                    .or_else(|| id_s.strip_prefix("ana-hyp-"))
                    .or_else(|| id_s.strip_prefix("delay-hyp-"))
                    .or_else(|| id_s.strip_prefix("iso-hyp-"))
                {
                    if let Ok(v) = num_s.parse::<u64>() {
                        if v > self.hypothesis_counter {
                            self.hypothesis_counter = v;
                        }
                    }
                }
            }
            KernelEvent::ConsolidationCompleted { .. } => {
                self.consolidation_counter = self.consolidation_counter.saturating_add(1);
                self.error_accumulator *= 0.25;
            }
            _ => {}
        }
    }

    fn stamp(&mut self, tick: MonotonicTick, event: KernelEvent) -> StampedEvent {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.next();
        if tick > self.last_tick {
            self.last_tick = tick;
        }
        StampedEvent { seq, tick, event }
    }

    pub fn self_id(&self) -> &SelfId {
        self.self_locus.id()
    }

    pub fn priors(&self) -> &InnatePriors {
        &self.priors
    }

    pub fn identity(&self) -> &IdentityProfile {
        &self.identity
    }

    /// O(1) structural-sharing immutable snapshot of the single coherent World (`docs/01 §3.5`).
    pub fn world_snapshot(&self) -> WorldSnapshot {
        self.world.snapshot()
    }

    pub fn memory(&self) -> &EpisodicMemory {
        &self.memory
    }

    pub fn knowledge(&self) -> &KnowledgeBase {
        &self.knowledge
    }

    pub fn goals(&self) -> &GoalSystem {
        &self.goals
    }

    pub fn metacognition(&self) -> &MetacognitionEngine {
        &self.metacognition
    }

    pub fn pending_intent_count(&self) -> usize {
        self.decision.pending_count()
    }

    pub fn decision(&self) -> &DecisionEngine {
        &self.decision
    }

    pub fn lexicon(&self) -> &LexiconEngine {
        &self.lexicon
    }

    pub fn visual_tracker(&self) -> &VisualObjectTracker {
        &self.visual_tracker
    }

    pub fn last_entity_features(&self, entity_id: &EntityId) -> Option<&FeatureMap> {
        self.last_entity_features.get(entity_id)
    }

    pub fn active_plan_progress(&self) -> Option<(usize, usize, &[String])> {
        self.active_plan_cursor.as_ref().map(|c| {
            (
                c.verified_steps_executed.len(),
                c.plan.steps.len(),
                c.verified_steps_executed.as_slice(),
            )
        })
    }

    pub fn pending_intent_progress(&self, intent_id: &IntentId) -> Option<(f64, &str)> {
        self.decision.progress_of(intent_id)
    }

    pub fn report_intent_progress(
        &mut self,
        tick: MonotonicTick,
        intent_id: &IntentId,
        progress: f64,
        note: String,
    ) -> Result<StampedEvent, KernelError> {
        let ev = self.decision.report_progress(intent_id, progress, note)?;
        Ok(self.stamp(tick, ev))
    }

    pub fn cancel_intent(
        &mut self,
        tick: MonotonicTick,
        intent_id: &IntentId,
        reason: String,
    ) -> Result<Vec<StampedEvent>, KernelError> {
        let (_pending, ev) = self.decision.cancel_intent(intent_id, reason)?;
        self.clear_active_plan_if_intent(intent_id);
        Ok(alloc::vec![self.stamp(tick, ev)])
    }

    pub fn preempt_intent(
        &mut self,
        tick: MonotonicTick,
        intent_id: &IntentId,
        preempted_by: String,
    ) -> Result<Vec<StampedEvent>, KernelError> {
        let (_pending, ev) = self.decision.preempt_intent(intent_id, preempted_by)?;
        self.clear_active_plan_if_intent(intent_id);
        Ok(alloc::vec![self.stamp(tick, ev)])
    }

    /// Clears `active_plan_cursor` on external cancel/preempt/expiry WITHOUT falsifying
    /// empirical `MacroSkill` failure counts (Reality never refuted the skill! — H5/C1).
    fn clear_active_plan_if_intent(&mut self, intent_id: &IntentId) {
        let matches = self
            .active_plan_cursor
            .as_ref()
            .and_then(|c| c.last_dispatched_intent_id.as_ref())
            == Some(intent_id);
        if matches {
            self.active_plan_cursor = None;
        }
    }

    /// Explicitly teaches or reinforces grounded embodied word bindings (zero hardcoded dicts!).
    pub fn teach_lexicon_binding(
        &mut self,
        tick: MonotonicTick,
        tokens: &[String],
        target_keys: &[String],
        is_explicit_teach: bool,
    ) -> Option<StampedEvent> {
        let ev = self
            .lexicon
            .observe_event(tokens, target_keys, is_explicit_teach)?;
        Some(self.stamp(tick, ev))
    }

    pub fn resolve_token_meaning(&self, token: &str) -> LexiconLookup {
        self.lexicon.lookup(token, self.priors.ambiguity_margin)
    }

    pub fn last_awareness_mode(&self) -> AwarenessMode {
        self.last_awareness_mode
    }

    pub fn last_tick(&self) -> MonotonicTick {
        self.last_tick
    }

    pub fn next_seq(&self) -> CausalSeq {
        self.next_seq
    }

    pub fn last_observed_features(&self) -> &FeatureMap {
        &self.last_observed_features
    }

    pub fn eligibility(&self) -> &EligibilityBuffer {
        &self.eligibility
    }

    pub fn concepts(&self) -> &LatentConceptEngine {
        &self.concepts
    }

    pub fn skills(&self) -> &MacroSkillLibrary {
        &self.skills
    }

    pub fn evolution(&self) -> &SelfEvolutionEngine {
        &self.evolution
    }

    pub fn spatial(&self) -> &SpatialWorldIndex {
        &self.spatial
    }

    pub fn scm(&self) -> &StructuralCausalModel {
        &self.scm
    }

    pub fn tom(&self) -> &TheoryOfMind {
        &self.tom
    }

    pub fn dialogue(&self) -> &DialogueState {
        &self.dialogue
    }

    pub fn creator_auth(&self) -> &CreatorAuthGuard {
        &self.creator_auth
    }

    /// Configures or rotates external HMAC-SHA256 creator secret (zero hardcoded secrets inside
    /// Brain) while preserving `last_nonce` monotonically so rotation never enables replay.
    pub fn configure_creator_secret(&mut self, secret: Vec<u8>) {
        self.creator_auth.rotate_secret(secret);
    }

    /// Preserves non-persisted runtime-configured secrets (e.g. `creator_auth` HMAC secret)
    /// when rolling back `BrainKernel` from durable store on an error path (`AUD-M40`).
    pub fn preserve_runtime_secrets_from(&mut self, prev: &BrainKernel) {
        prev.creator_auth.copy_secret_into(&mut self.creator_auth);
    }

    /// Updates a 3D entity pose, flags teleport anomalies explicitly via `HealthFault`.
    pub fn update_spatial_pose(
        &mut self,
        tick: MonotonicTick,
        entity_id: EntityId,
        position: Vec3,
        half_extents: Vec3,
    ) -> Option<(SpatialPose, Vec<StampedEvent>)> {
        let (pose, ev) = self
            .spatial
            .update_pose(entity_id.clone(), position, half_extents, tick)?;
        let mut stamped = alloc::vec![self.stamp(tick, ev)];
        if pose.teleport_detected {
            let fault = HealthFault {
                subsystem: "spatial:kinematics".to_string(),
                severity: FaultSeverity::Warning,
                code: "SPATIAL_TELEPORT_ANOMALY".to_string(),
                detail: format!(
                    "entity {} jumped beyond max_speed_per_tick at tick {}",
                    entity_id.as_str(),
                    tick.0
                ),
                tick,
            };
            stamped.push(self.stamp(tick, KernelEvent::FaultRecorded(fault)));
        }
        Some((pose, stamped))
    }

    /// Links a TMS justification premise (`dependent` inferred from `premise`).
    pub fn link_premise_dependency(
        &mut self,
        tick: MonotonicTick,
        premise: EntityId,
        dependent: EntityId,
    ) -> Option<StampedEvent> {
        let ev = self.world.link_premise_dependency(premise, dependent)?;
        let stamped = self.stamp(tick, ev);
        self.world.sync_cursor(stamped.seq, tick);
        Some(stamped)
    }

    /// Executes cycle-safe TMS retraction cascade downgrading downstream `Inferred` beliefs.
    pub fn retract_belief_cascade(
        &mut self,
        tick: MonotonicTick,
        root_premise: &EntityId,
        reason: &str,
    ) -> Vec<StampedEvent> {
        let evs = self
            .world
            .retract_belief_cascade(self.next_seq, tick, root_premise, reason);
        let mut out = Vec::with_capacity(evs.len());
        for ev in evs {
            out.push(self.stamp(tick, ev));
        }
        out
    }

    pub fn register_scm_equation(
        &mut self,
        tick: MonotonicTick,
        eq: StructuralEquation,
    ) -> Vec<StampedEvent> {
        let evs = self.scm.register_equation(eq);
        let mut out = Vec::with_capacity(evs.len());
        for ev in evs {
            out.push(self.stamp(tick, ev));
        }
        out
    }

    pub fn scm_intervene(
        &self,
        base_env: &BTreeMap<String, f64>,
        interventions: &BTreeMap<String, f64>,
    ) -> BTreeMap<String, f64> {
        self.scm.intervene(base_env, interventions)
    }

    pub fn scm_counterfactual(
        &self,
        observed: &BTreeMap<String, f64>,
        interventions: &BTreeMap<String, f64>,
    ) -> BTreeMap<String, f64> {
        self.scm.counterfactual(observed, interventions)
    }

    pub fn record_agent_belief(
        &mut self,
        tick: MonotonicTick,
        agent_id: &str,
        key: String,
        value: Option<FeatureValue>,
        status: EpistemicStatus,
        confidence: Reliability,
    ) -> Option<StampedEvent> {
        let ev = self
            .tom
            .record_agent_belief(agent_id, key, value, status, confidence, tick)?;
        Some(self.stamp(tick, ev))
    }

    pub fn detect_agent_asymmetries(
        &self,
        agent_id: &str,
        brain_features: &FeatureMap,
    ) -> Vec<BeliefAsymmetry> {
        self.tom.detect_asymmetries(agent_id, brain_features)
    }

    pub fn record_dialogue_turn(
        &mut self,
        tick: MonotonicTick,
        agent_id: String,
        referent_entities: Vec<EntityId>,
        open_clarification_id: Option<String>,
        resolved_clarification_id: Option<String>,
        topic_tag: Option<String>,
    ) -> StampedEvent {
        let ev = self.dialogue.record_turn(
            agent_id,
            referent_entities,
            open_clarification_id,
            resolved_clarification_id,
            topic_tag,
            tick,
        );
        self.stamp(tick, ev)
    }

    pub fn record_topic_encounter(
        &mut self,
        tick: MonotonicTick,
        topic: &str,
        was_unknown: bool,
    ) -> StampedEvent {
        let ev = self
            .metacognition
            .record_topic_encounter(topic, was_unknown, tick);
        self.stamp(tick, ev)
    }

    pub fn is_within_knowledge_boundary(
        &self,
        topic: &str,
        min_encounters: u32,
        threshold: f64,
    ) -> bool {
        self.metacognition
            .is_within_knowledge_boundary(topic, min_encounters, threshold)
    }

    pub fn push_interrupt_goal(
        &mut self,
        tick: MonotonicTick,
        parent_goal: &GoalId,
        interrupt_goal: &GoalId,
    ) -> Result<Vec<StampedEvent>, KernelError> {
        let evs = self.goals.push_interrupt_goal(parent_goal, interrupt_goal)?;
        let mut out = Vec::with_capacity(evs.len());
        for ev in evs {
            out.push(self.stamp(tick, ev));
        }
        Ok(out)
    }

    pub fn pop_and_resume_goal(
        &mut self,
        tick: MonotonicTick,
    ) -> Result<Vec<StampedEvent>, KernelError> {
        let evs = self.goals.pop_and_resume()?;
        let mut out = Vec::with_capacity(evs.len());
        for ev in evs {
            out.push(self.stamp(tick, ev));
        }
        Ok(out)
    }

    pub fn arbitrate_goal_resources(
        &mut self,
        tick: MonotonicTick,
        claims: &[ResourceClaim],
    ) -> Vec<StampedEvent> {
        let evs = self.goals.arbitrate_resources(claims);
        let mut out = Vec::with_capacity(evs.len());
        for ev in evs {
            out.push(self.stamp(tick, ev));
        }
        out
    }

    /// Authorized core identity update gated by constant-time HMAC-SHA256 + monotonic nonce.
    /// Binds ALL identity fields via length-prefixed canonical encoding and commits `last_nonce`
    /// strictly AFTER `identity.update_component` succeeds (zero nonce burn on validation errors).
    #[allow(clippy::too_many_arguments)]
    pub fn update_identity_authenticated(
        &mut self,
        tick: MonotonicTick,
        nonce: u64,
        provided_mac: &[u8; 32],
        component: IdentityComponentKind,
        key: String,
        value: String,
        evidence_count: u32,
        confidence: Reliability,
        provenance: ProvenanceId,
    ) -> Result<Vec<StampedEvent>, KernelError> {
        guard_constitutional_lock(&key)?;
        let payload = CreatorAuthGuard::canonical_identity_payload(
            self.self_locus.id(),
            component,
            &key,
            &value,
            evidence_count,
            confidence,
            &provenance,
        );
        self.creator_auth.verify_mac(nonce, &payload, provided_mac)?;
        let id_ev = self.identity.update_component(
            component,
            key,
            value,
            evidence_count,
            confidence,
            provenance,
            self.priors.identity_max_single_step_drift,
            self.priors.identity_min_evidence_episodes,
        )?;
        let auth_ev = self.creator_auth.commit_nonce(nonce);
        Ok(alloc::vec![self.stamp(tick, auth_ev), self.stamp(tick, id_ev)])
    }

    /// Applies the active Tier-2 `EvolvedPolicySnapshot` live across all Brain subsystems.
    fn apply_evolved_policy(&mut self) {
        let p = self.evolution.active_policy().clone();
        self.attention.set_driver_weights(p.attention_weights);
        self.priors.intrinsic_curiosity_weight = p.curiosity_weight;
        self.priors.passive_observation_weight = p.passive_observation_weight;
        self.knowledge
            .set_passive_observation_weight(p.passive_observation_weight);
        self.priors.staleness_threshold = p.staleness_threshold;
        self.priors.min_grounding_score = p.min_grounding_score;
        self.priors.ambiguity_margin = p.ambiguity_margin;
        self.priors.autonomous_commit_confidence_floor = p.commit_floor;
    }

    /// Runs one counterfactual A/B Tier-2 self-evolution cycle over real `EpisodicMemory`
    /// outcomes, promoting only strictly improving proposals (and auto-rolling back on
    /// post-promotion regression). Tier-1 Constitutional Constraints remain locked!
    pub fn evolve_tier_two_policy(
        &mut self,
        tick: MonotonicTick,
        domain_key: &str,
    ) -> (EvolutionOutcome, Option<StampedEvent>) {
        let open_ctr = self.world.snapshot().open_contradiction_count();
        let outcome =
            self.evolution
                .run_evolution_step(&self.memory, &self.metacognition, domain_key, open_ctr);
        let stamped = if let Some(ev) = outcome.event.clone() {
            self.apply_evolved_policy();
            Some(self.stamp(tick, ev))
        } else {
            None
        };
        (outcome, stamped)
    }

    /// Runs full bounded VF2-style subgraph isomorphism analogy matching between verified
    /// `KnowledgePrinciple`s and a novel target `CausalGraph` (zero name overlap!).
    /// Every discovered mapping is recorded strictly as an unverified `Hypothesis`.
    pub fn discover_graph_analogies(
        &mut self,
        tick: MonotonicTick,
        target_graph: &CausalGraph,
        provenance: ProvenanceId,
    ) -> Result<Vec<(GraphIsomorphismMatch, StampedEvent)>, KernelError> {
        let matches: Vec<(String, GraphIsomorphismMatch)> = self
            .knowledge
            .all()
            .filter(|p| p.status == EpistemicStatus::Verified && !p.effects.is_empty())
            .filter_map(|p| {
                match_principle_to_graph(p, target_graph).map(|m| (p.cause_or_action.clone(), m))
            })
            .collect();
        let mut out = Vec::new();
        for (src_act, m) in matches {
            self.hypothesis_counter = self.hypothesis_counter.saturating_add(1);
            let hid = HypothesisId::new(format!("iso-hyp-{}", self.hypothesis_counter));
            let map_str: Vec<String> = m
                .node_mapping
                .iter()
                .map(|(a, b)| format!("{}->{}", a, b))
                .collect();
            let stmt = format!("graph_analogy:{}[{}]", src_act, map_str.join(","));
            let ev = self.world.record_hypothesis(
                self.next_seq,
                tick,
                hid,
                stmt,
                WorldStratum::InternalEpistemicIntentional,
                m.hypothesis_confidence,
                provenance.clone(),
                false,
            )?;
            out.push((m, self.stamp(tick, ev)));
        }
        Ok(out)
    }

    /// Back-door Simpson confounding audit across recorded samples for `action`.
    pub fn check_action_confounding(
        &self,
        action: &str,
        treatment_key: &str,
        target_outcome: &str,
    ) -> Option<ConfoundingReport> {
        let samples = self.knowledge.samples_for_action(action);
        check_backdoor_confounding(samples, treatment_key, target_outcome)
    }

    /// Hierarchical planner expanding BOTH primitive rules and synthesized `MacroSkill`s.
    #[allow(clippy::too_many_arguments)]
    pub fn plan_goal_hierarchical(
        &self,
        initial_features: &FeatureMap,
        available_actions: &[String],
        goal_predicates: &[FeaturePredicate],
        max_depth: usize,
        beam_width: usize,
        max_expanded_nodes: usize,
        hop_decay_rate: f64,
    ) -> Option<MultiStepPlan> {
        plan_hierarchical(
            initial_features,
            available_actions,
            goal_predicates,
            &self.knowledge,
            &self.skills,
            max_depth,
            beam_width,
            max_expanded_nodes,
            hop_decay_rate,
        )
    }

    /// Synthesizes or reinforces a reusable `MacroSkill` from a verified `MultiStepPlan`.
    pub fn synthesize_skill_from_plan(
        &mut self,
        tick: MonotonicTick,
        plan: &MultiStepPlan,
    ) -> Option<StampedEvent> {
        let ev = self.skills.synthesize_from_plan(plan, &self.knowledge)?;
        Some(self.stamp(tick, ev))
    }

    /// Unified, zero-spoon-feeding autonomous cognitive cycle (`BrainKernel::step`).
    ///
    /// Runs the full closed loop strictly from raw boundary envelopes:
    /// 1. Ingests raw `ObservationEnvelope`s + expires overdue intents + decays stale entities.
    /// 2. Self-supervised `diff_features(prev, now)` automatically extracts `ObservedDelta`
    ///    (zero human-supplied `effect_deltas` or `outcome_label`!).
    /// 3. Settles any `ActionOutcomeReport`s strictly by `intent_id`, binds them to the
    ///    auto-computed `ObservedDelta`, and feeds contrastive causal induction + calibration.
    /// 4. Attributes delayed multi-tick surprising changes via `EligibilityBuffer` cross-trial lift.
    /// 5. Discovers cross-domain structural analogies and records them strictly as `Hypothesis`.
    /// 6. Spawns intrinsic epistemic goals on unresolved contradictions or CUSUM drift alarms.
    /// 7. Autonomously generates candidates from `Ready` Body primitives + multi-step planner
    ///    + epistemic probe + explicit `NoActionWait`.
    /// 8. Runs `Prediction -> Value/VoI -> Anytime Decision` -> emits `ActionIntent` and records
    ///    it into `EligibilityBuffer`.
    /// 9. Triggers backlog-driven consolidation when due.
    pub fn step(
        &mut self,
        tick: MonotonicTick,
        inbound_observations: &[ObservationEnvelope],
        outcome_reports: &[ActionOutcomeReport],
        goal_predicates: &[FeaturePredicate],
        deliberation_budget_exhausted: bool,
    ) -> Result<(StepOutput, Option<ObservedDelta>, Option<DelayedCauseEstimate>), KernelError> {
        self.step_with_high_stakes(
            tick,
            inbound_observations,
            &[],
            outcome_reports,
            goal_predicates,
            deliberation_budget_exhausted,
        )
    }

    /// Same unified autonomous cognitive cycle as `step()`, with per-observation `high_stakes`
    /// flags so safety-critical boundary conflicts pause for inquiry (`Law 12`).
    pub fn step_with_high_stakes(
        &mut self,
        tick: MonotonicTick,
        inbound_observations: &[ObservationEnvelope],
        high_stakes_flags: &[bool],
        outcome_reports: &[ActionOutcomeReport],
        goal_predicates: &[FeaturePredicate],
        deliberation_budget_exhausted: bool,
    ) -> Result<(StepOutput, Option<ObservedDelta>, Option<DelayedCauseEstimate>), KernelError> {
        let prev_features = self.last_observed_features.clone();
        let mut emitted = Vec::new();
        let mut faults = Vec::new();
        let mut meanings = Vec::new();
        let mut outbound_comm = None;

        // 0. Advance intent expiry and entity staleness decay ONCE per tick (never N times per batch!).
        for exp_ev in self.decision.expire_overdue(tick) {
            if let KernelEvent::IntentExpired { ref intent_id, .. } = exp_ev {
                self.clear_active_plan_if_intent(intent_id);
            }
            emitted.push(self.stamp(tick, exp_ev));
        }
        let decay_events = self.world.apply_staleness_decay(
            self.next_seq,
            tick,
            self.priors.staleness_threshold,
        )?;
        for ev in decay_events {
            emitted.push(self.stamp(tick, ev));
        }

        // 1. Ingest raw observations (updates World + accumulates per-entity & global feature snapshots).
        let mut cur_features = prev_features.clone();
        let mut entered_safe_hold = false;
        let mut had_ok_obs = false;
        let mut cooccur_by_window: BTreeMap<(String, u64), (Vec<String>, Vec<String>)> =
            BTreeMap::new();
        for (idx, obs) in inbound_observations.iter().enumerate() {
            let is_high_stakes = high_stakes_flags.get(idx).copied().unwrap_or(false);
            let out = self.ingest_observation_inner(tick, obs, false, is_high_stakes)?;
            if out.conscious_state.mode == AwarenessMode::SafeHold {
                entered_safe_hold = true;
            }
            let quarantined_body = out.faults.iter().any(|f| {
                f.code == "UNREGISTERED_BODY_IDENTITY"
                    || f.code == "UNADVERTISED_MODALITY_CHANNEL"
            });
            emitted.extend(out.emitted_events);
            faults.extend(out.faults);
            meanings.extend(out.constructed_meanings);
            if outbound_comm.is_none() {
                outbound_comm = out.outbound_comm;
            }
            if obs.channel_health == ChannelHealth::Ok && !quarantined_body {
                had_ok_obs = true;
            }
            // Gate ALL lexicon co-occurrence ingestion strictly on `ChannelHealth::Ok` and
            // group per `(body_id, capture_clock)` window (H4, M9).
            if !quarantined_body && obs.channel_health == ChannelHealth::Ok {
                let win_key = (
                    obs.body_identity.as_str().to_string(),
                    obs.monotonic_capture_clock.0,
                );
                match &obs.raw_difference_payload {
                    SignalPayload::StructuredFeatures { entity_hint, features } => {
                        let (_, win_targets) = cooccur_by_window.entry(win_key).or_default();
                        let ent_buf = entity_hint
                            .as_ref()
                            .map(|eid| self.last_entity_features.entry(eid.clone()).or_default());
                        if let Some(eid) = entity_hint {
                            let ent_tgt = format!("ent:{}", eid.as_str());
                            if win_targets.len() < 16 && !win_targets.contains(&ent_tgt) {
                                win_targets.push(ent_tgt);
                            }
                        }
                        let mut ent_updates = Vec::new();
                        for (k, ev) in features {
                            if let Ok(fv) = ev.as_known() {
                                if !matches!(fv, ultron_contracts::FeatureValue::Num(n) if !n.is_finite())
                                {
                                    cur_features.insert(k.clone(), fv.clone());
                                    ent_updates.push((k.clone(), fv.clone()));
                                    let ftgt = format_feature_target_key(k, fv);
                                    if win_targets.len() < 16 && !win_targets.contains(&ftgt) {
                                        win_targets.push(ftgt);
                                    }
                                }
                            }
                        }
                        if let Some(map) = ent_buf {
                            for (k, fv) in ent_updates {
                                map.insert(k, fv);
                            }
                        }
                        // Surface knowledge-boundary warning only for previously encountered unfamiliar channels.
                        if let Some(topic_rec) = self.metacognition.topic(&obs.modality_channel) {
                            if topic_rec.encounters >= 2
                                && !self.is_within_knowledge_boundary(&obs.modality_channel, 2, 0.35)
                            {
                                let f = HealthFault {
                                    subsystem: "metacognition:boundary".to_string(),
                                    severity: FaultSeverity::Warning,
                                    code: "OUTSIDE_KNOWLEDGE_BOUNDARY".to_string(),
                                    detail: format!(
                                        "channel '{}' familiarity={:.2} below threshold",
                                        obs.modality_channel, topic_rec.familiarity_ema
                                    ),
                                    tick,
                                };
                                faults.push(f.clone());
                                emitted.push(self.stamp(tick, KernelEvent::FaultRecorded(f)));
                            }
                        }
                    }
                    SignalPayload::SurfaceTokens(toks) => {
                        let (win_tokens, _) = cooccur_by_window.entry(win_key).or_default();
                        for t in toks {
                            if win_tokens.len() < 16 {
                                win_tokens.push(t.clone());
                            }
                        }
                    }
                    SignalPayload::TransducedText { surface_text, .. } => {
                        let (win_tokens, _) = cooccur_by_window.entry(win_key).or_default();
                        for t in tokenize_surface(surface_text) {
                            if win_tokens.len() < 16 && !win_tokens.contains(&t) {
                                win_tokens.push(t);
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        // Zero-LLM embodied word grounding: learn co-occurring tokens <-> active World targets
        // strictly within the same `(body_id, capture_clock)` healthy observation window!
        for (_win, (win_tokens, win_targets)) in cooccur_by_window {
            if !win_tokens.is_empty() && !win_targets.is_empty() {
                if let Some(lev) = self.lexicon.observe_event(&win_tokens, &win_targets, false) {
                    emitted.push(self.stamp(tick, lev));
                }
            }
        }

        // 2. Self-supervised state diff (NO spoon-fed labels or effect_deltas!)
        //    + unsupervised latent concept discovery from raw co-occurring features!
        let delta_opt = if !inbound_observations.is_empty() && !prev_features.is_empty() {
            Some(diff_features(&prev_features, &cur_features))
        } else {
            None
        };
        if !inbound_observations.is_empty() && !cur_features.is_empty() {
            for cev in self.concepts.observe(&cur_features) {
                emitted.push(self.stamp(tick, cev));
            }
            self.last_observed_features = cur_features.clone();
        }
        let mut augmented_features = self.concepts.augment_features(&cur_features);
        // Conditional continuous feature lift (`quad:k^2`, `quad:r2(a,b)`) strictly when >= 2
        // raw finite numeric features are present (zero overhead on discrete/boolean worlds).
        let raw_nums: BTreeMap<String, f64> = cur_features
            .iter()
            .filter_map(|(k, v)| match v {
                FeatureValue::Num(n)
                    if n.is_finite() && !k.starts_with("latent:") && !k.starts_with("quad:") =>
                {
                    Some((k.clone(), *n))
                }
                _ => None,
            })
            .collect();
        if !inbound_observations.is_empty() && !raw_nums.is_empty() {
            if self.numeric_history.len() >= MAX_CONT_HISTORY {
                self.numeric_history.remove(0);
            }
            self.numeric_history.push((tick, raw_nums.clone()));
            self.numeric_history_total = self.numeric_history_total.saturating_add(1);
            self.run_continuous_discovery(tick, &mut emitted, &mut faults)?;
        }
        if raw_nums.len() >= 2 {
            // Rank numeric keys by rolling variance across `numeric_history` so constant
            // alphabetical distractors never starve active quadratic axes (M3).
            let mut var_keys: Vec<(String, f64)> = raw_nums
                .keys()
                .map(|k| {
                    let mut n = 0usize;
                    let mut mean = 0.0;
                    let mut m2 = 0.0;
                    for (_, row) in &self.numeric_history {
                        if let Some(&v) = row.get(k) {
                            if v.is_finite() {
                                n += 1;
                                let d = v - mean;
                                mean += d / (n as f64);
                                m2 += d * (v - mean);
                            }
                        }
                    }
                    let var = if n > 1 { m2 / ((n - 1) as f64) } else { 0.0 };
                    (k.clone(), var)
                })
                .collect();
            var_keys.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
            let prio: Vec<String> = var_keys
                .into_iter()
                .filter(|(_, v)| *v > 1e-12)
                .take(4)
                .map(|(k, _)| k)
                .collect();
            augmented_features = derive_quadratic_features_with_priority(&augmented_features, &prio);
        }

        // 3. Settle outcome reports strictly by intent_id using auto-computed delta!
        let mut immediate_action_settled = false;
        let auto_outcome_sig = delta_opt
            .as_ref()
            .map(|d| d.signature.as_str())
            .unwrap_or("NO_CHANGE");
        let auto_effects = delta_opt
            .as_ref()
            .map(|d| d.effects.clone())
            .unwrap_or_default();

        let multi_report_count = outcome_reports.len();
        for rep in outcome_reports {
            match self.decision.settle_outcome(rep) {
                Ok((pending, settle_ev)) => {
                    immediate_action_settled = true;
                    emitted.push(self.stamp(tick, settle_ev));
                    let explicit_rep_effects: Vec<FeatureEffect> = rep
                        .observed_effects
                        .iter()
                        .map(|(k, v)| FeatureEffect::SetCat {
                            key: k.clone(),
                            value: v.clone(),
                        })
                        .collect();
                    let explicit_sig = if explicit_rep_effects.is_empty() {
                        None
                    } else {
                        Some(
                            rep.observed_effects
                                .iter()
                                .map(|(k, v)| format!("{}={}", k, v))
                                .collect::<Vec<_>>()
                                .join("&"),
                        )
                    };
                    let (obs_owned, rep_effects, ch) = match rep.execution_status {
                        ExecutionStatus::Unknown => (None, Vec::new(), ChannelHealth::Unknown),
                        ExecutionStatus::Failed
                        | ExecutionStatus::Timeout
                        | ExecutionStatus::RejectedPrecondition
                        | ExecutionStatus::LocalReflexOverride
                        | ExecutionStatus::Cancelled
                        | ExecutionStatus::Preempted => {
                            let f = HealthFault {
                                subsystem: "decision:execution".to_string(),
                                severity: FaultSeverity::Warning,
                                code: format!("ACTION_{:?}", rep.execution_status),
                                detail: rep
                                    .reflex_reason
                                    .clone()
                                    .unwrap_or_else(|| format!("intent {} did not complete normally", rep.intent_id.as_str())),
                                tick,
                            };
                            faults.push(f.clone());
                            emitted.push(self.stamp(tick, KernelEvent::FaultRecorded(f)));
                            let ch = if rep.execution_status == ExecutionStatus::Timeout {
                                ChannelHealth::Unavailable
                            } else {
                                ChannelHealth::Degraded
                            };
                            (None, Vec::new(), ch)
                        }
                        ExecutionStatus::ObservedEffect | ExecutionStatus::NoObservableChange => {
                            if let Some(sig) = explicit_sig {
                                (Some(sig), explicit_rep_effects, ChannelHealth::Ok)
                            } else if multi_report_count > 1 {
                                let f = HealthFault {
                                    subsystem: "decision:intent_correlation".to_string(),
                                    severity: FaultSeverity::Warning,
                                    code: "AMBIGUOUS_MULTI_REPORT_ATTRIBUTION".to_string(),
                                    detail: format!(
                                        "intent {} lacked observed_effects among {} simultaneous reports",
                                        rep.intent_id.as_str(),
                                        multi_report_count
                                    ),
                                    tick,
                                };
                                faults.push(f.clone());
                                emitted.push(self.stamp(tick, KernelEvent::FaultRecorded(f)));
                                (None, Vec::new(), ChannelHealth::Unknown)
                            } else if !had_ok_obs {
                                (None, Vec::new(), ChannelHealth::Degraded)
                            } else {
                                (Some(auto_outcome_sig.to_string()), auto_effects.clone(), ChannelHealth::Ok)
                            }
                        }
                    };
                    let pred_opt = pending.predicted_outcome.as_deref();
                    let obs_is_no_change = obs_owned.as_deref() == Some("NO_CHANGE");
                    let (learn_evs, eval_verification) = self
                        .record_causal_experience_with_intent_eval(
                            tick,
                            "autonomous",
                            &pending.intent.desired_effect,
                            pending.context_features.clone(),
                            pred_opt,
                            obs_owned.as_deref(),
                            rep_effects,
                            pending.predicted_confidence,
                            ch,
                            true,
                            ProvenanceId::new(rep.intent_id.as_str()),
                            Some(pending.intent.intent_id.clone()),
                        );
                    emitted.extend(learn_evs);

                    // Closed multi-step plan cursor update: advance ONLY on verified step match
                    // with observable change; abort on mismatch, NoChange, or execution failure (C1).
                    if let Some(sev) = self.update_active_plan_cursor_on_outcome(
                        &pending.intent.intent_id,
                        &pending.intent.desired_effect,
                        rep.execution_status,
                        ch,
                        eval_verification,
                        obs_is_no_change,
                    ) {
                        emitted.push(self.stamp(tick, sev));
                    }

                    // 5. Cross-domain analogies (effect-shape + full VF2 graph isomorphism), strictly Hypothesis!
                    if let Some(d) = &delta_opt {
                        if !d.is_no_change {
                            let analogies = self.knowledge.find_structural_analogies(
                                &pending.intent.desired_effect,
                                &pending.context_features,
                                &d.effects,
                            );
                            for an in analogies.into_iter().take(2) {
                                self.hypothesis_counter = self.hypothesis_counter.saturating_add(1);
                                let hid = HypothesisId::new(format!(
                                    "ana-hyp-{}",
                                    self.hypothesis_counter
                                ));
                                let statement = format!(
                                    "analogy:{}->{}(from:{})",
                                    an.source_action, an.target_action, an.source_principle_id.as_str()
                                );
                                let ev = self.world.record_hypothesis(
                                    self.next_seq,
                                    tick,
                                    hid,
                                    statement,
                                    WorldStratum::InternalEpistemicIntentional,
                                    an.suggested_confidence,
                                    ProvenanceId::new(rep.intent_id.as_str()),
                                    false,
                                )?;
                                emitted.push(self.stamp(tick, ev));
                            }

                            // Full bounded VF2 subgraph isomorphism over this novel transition graph.
                            let novel_prin = KnowledgePrinciple {
                                id: ultron_contracts::PrincipleId::new("probe:novel"),
                                origin: ultron_contracts::PrincipleOrigin::ContrastiveInduction,
                                outcome_polarity: ultron_contracts::OutcomePolarity::StateChange,
                                preconditions: Vec::new(),
                                predicates: Vec::new(),
                                cause_or_action: pending.intent.desired_effect.clone(),
                                mechanism: "observed_delta".to_string(),
                                expected_effect: d.signature.clone(),
                                effects: d.effects.clone(),
                                validity_boundaries: Vec::new(),
                                status: EpistemicStatus::Observed,
                                confidence: Reliability::new(0.5).unwrap_or(Reliability::ZERO),
                                successes: 1,
                                contradictions: 0,
                                drift_score: 0.0,
                                counterexample_episodes: Vec::new(),
                                source_episodes: Vec::new(),
                                provenance: ProvenanceId::new(rep.intent_id.as_str()),
                            };
                            let target_graph = CausalGraph::from_principle(&novel_prin);
                            if let Ok(vf2_hits) = self.discover_graph_analogies(
                                tick,
                                &target_graph,
                                ProvenanceId::new(rep.intent_id.as_str()),
                            ) {
                                for (_m, sev) in vf2_hits.into_iter().take(2) {
                                    emitted.push(sev);
                                }
                            }
                        }
                    }

                    // 5b. Auto back-door Simpson confounding check on boolean features for this action.
                    let mut bool_keys: Vec<String> = pending
                        .context_features
                        .iter()
                        .filter(|(_, v)| matches!(v, FeatureValue::Bool(_)))
                        .map(|(k, _)| k.clone())
                        .collect();
                    bool_keys.sort();
                    for bk in bool_keys.into_iter().take(4) {
                        if let Some(crep) = self.check_action_confounding(
                            &pending.intent.desired_effect,
                            &bk,
                            auto_outcome_sig,
                        ) {
                            if crep.is_confounded && crep.needs_active_intervention {
                                let fault = HealthFault {
                                    subsystem: "experiments:confounding".to_string(),
                                    severity: FaultSeverity::Warning,
                                    code: "CONFOUNDING_DETECTED_NEEDS_INTERVENTION".to_string(),
                                    detail: format!(
                                        "action={} treat={} conf={} crude={:.2} adj={:.2}",
                                        pending.intent.desired_effect,
                                        crep.treatment_key,
                                        crep.confounder_key,
                                        crep.crude_effect,
                                        crep.adjusted_ate
                                    ),
                                    tick,
                                };
                                faults.push(fault.clone());
                                emitted.push(self.stamp(tick, KernelEvent::FaultRecorded(fault)));
                                let gid = GoalId::new(format!(
                                    "epistemic-deconfound-{}-{}",
                                    pending.intent.desired_effect, crep.treatment_key
                                ));
                                if let Some(gev) = self.goals.ensure_epistemic_goal(
                                    gid,
                                    format!(
                                        "Run active intervention on {} to deconfound {}",
                                        pending.intent.desired_effect, crep.treatment_key
                                    ),
                                    "Separate true causal effect from spurious passive correlation"
                                        .to_string(),
                                    "interventional sample recorded for action".to_string(),
                                ) {
                                    emitted.push(self.stamp(tick, gev));
                                }
                            }
                        }
                    }
                }
                Err(err) => {
                    let f = HealthFault {
                        subsystem: "decision:intent_correlation".to_string(),
                        severity: FaultSeverity::Warning,
                        code: "UNMATCHED_OR_DUPLICATE_OUTCOME".to_string(),
                        detail: format!("{:?}", err),
                        tick,
                    };
                    faults.push(f.clone());
                    emitted.push(self.stamp(tick, KernelEvent::FaultRecorded(f)));
                }
            }
        }

        // 4. Delayed-effect credit assignment via EligibilityBuffer cross-trial lift!
        let mut delayed_cause = None;
        if let Some(d) = &delta_opt {
            let sig_opt = if d.is_no_change {
                None
            } else {
                Some(d.signature.as_str())
            };
            delayed_cause = self.eligibility.record_observation_outcome(tick, sig_opt);
            if !immediate_action_settled && !d.is_no_change {
                if let Some(est) = &delayed_cause {
                    // Record delayed cause as unverified Hypothesis (until verified by active probe!).
                    self.hypothesis_counter = self.hypothesis_counter.saturating_add(1);
                    let hid = HypothesisId::new(format!("delay-hyp-{}", self.hypothesis_counter));
                    let statement = format!(
                        "delayed_cause:{}->{} (lag~{}t, lift={:.2})",
                        est.action, est.effect_signature, est.estimated_delay_ticks, est.causal_lift
                    );
                    let ev = self.world.record_hypothesis(
                        self.next_seq,
                        tick,
                        hid,
                        statement,
                        WorldStratum::InternalEpistemicIntentional,
                        est.confidence,
                        ProvenanceId::new(format!("eligibility-{}", tick.0)),
                        false,
                    )?;
                    emitted.push(self.stamp(tick, ev));
                }
            }
        }

        // 6. Auto-close resolved epistemic inquiry goals, spawn per-contradiction inquiry goals,
        //    evaluate active goal completion criteria in grounded World, and synthesize effective
        //    goal predicates (persisting goal intent across cold restarts without caller repetition!).
        let snap_after_obs = self.world.snapshot();
        let freshest_grounded_obs = snap_after_obs
            .entities
            .values()
            .filter(|e| matches!(e.status, EpistemicStatus::Observed | EpistemicStatus::Verified))
            .max_by(|a, b| {
                a.last_observed_tick
                    .0
                    .cmp(&b.last_observed_tick.0)
                    .then_with(|| a.id.cmp(&b.id))
            })
            .map(|e| ObservationId::new(e.provenance.as_str()));

        let active_goal_records: Vec<crate::goals::GoalRecord> = self
            .goals
            .all()
            .filter(|g| g.state == GoalState::Active)
            .cloned()
            .collect();
        let mut effective_goal_predicates: Vec<FeaturePredicate> = Vec::new();
        for g in active_goal_records {
            let gid_str = g.id.as_str();
            let base_gid = gid_str
                .split_once('#')
                .map(|(b, _)| b)
                .unwrap_or(gid_str);
            if let Some(cid) = base_gid.strip_prefix("epistemic-resolve-ctr:") {
                let resolved_obs = snap_after_obs
                    .contradictions
                    .get(cid)
                    .filter(|c| c.resolved)
                    .and_then(|c| {
                        let ent_prefix = c
                            .target_key
                            .split_once('.')
                            .map(|(e, _)| e)
                            .unwrap_or(c.target_key.as_str());
                        snap_after_obs
                            .entities
                            .get(&EntityId::new(ent_prefix))
                            .filter(|e| {
                                matches!(
                                    e.status,
                                    EpistemicStatus::Observed | EpistemicStatus::Verified
                                )
                            })
                            .map(|e| ObservationId::new(e.provenance.as_str()))
                            .or_else(|| freshest_grounded_obs.clone())
                    });
                if let Some(obs_ref) = resolved_obs {
                    if let Ok(gev) = self.goals.transition(
                        &g.id,
                        GoalState::Achieved,
                        format!("contradiction_resolved:{}", cid),
                        Some(obs_ref),
                    ) {
                        emitted.push(self.stamp(tick, gev));
                        if self.goals.stack_depth() > 0 {
                            if let Ok(pop_evs) = self.goals.pop_and_resume() {
                                for pev in pop_evs {
                                    emitted.push(self.stamp(tick, pev));
                                }
                            }
                        }
                    }
                }
                continue;
            }
            if base_gid == "epistemic-resolve-contradictions" {
                if snap_after_obs.open_contradiction_count() == 0 {
                    if let Some(obs_ref) = freshest_grounded_obs.clone() {
                        if let Ok(gev) = self.goals.transition(
                            &g.id,
                            GoalState::Achieved,
                            "all_open_contradictions_resolved".to_string(),
                            Some(obs_ref),
                        ) {
                            emitted.push(self.stamp(tick, gev));
                        }
                    }
                }
                continue;
            }
            if base_gid == "epistemic-verify-drift" {
                if !self.metacognition.has_any_drift_alarm() {
                    if let Some(obs_ref) = freshest_grounded_obs.clone() {
                        if let Ok(gev) = self.goals.transition(
                            &g.id,
                            GoalState::Achieved,
                            "drift_alarm_cleared_on_verified_outcomes".to_string(),
                            Some(obs_ref),
                        ) {
                            emitted.push(self.stamp(tick, gev));
                        }
                    }
                }
                continue;
            }

            let criteria = GoalCriterion::parse_criteria(&g.success_criteria);
            if !criteria.is_empty() {
                if let Some(verified_obs) =
                    Self::evaluate_goal_criteria_in_world(&snap_after_obs, &criteria)
                {
                    if let Ok(gev) = self.goals.transition(
                        &g.id,
                        GoalState::Achieved,
                        "goal_criteria_verified_in_grounded_world".to_string(),
                        Some(verified_obs),
                    ) {
                        emitted.push(self.stamp(tick, gev));
                        let superseded_ids: Vec<IntentId> = self
                            .decision
                            .pending_all()
                            .filter(|p| p.parent_goal.as_ref() == Some(&g.id))
                            .map(|p| p.intent.intent_id.clone())
                            .collect();
                        for iid in superseded_ids {
                            if let Ok((_p, cev)) = self.decision.cancel_intent(
                                &iid,
                                format!("goal_achieved:{}", g.id.as_str()),
                            ) {
                                self.clear_active_plan_if_intent(&iid);
                                emitted.push(self.stamp(tick, cev));
                            }
                        }
                        if self.goals.stack_depth() > 0 {
                            if let Ok(pop_evs) = self.goals.pop_and_resume() {
                                for pev in pop_evs {
                                    emitted.push(self.stamp(tick, pev));
                                }
                            }
                        }
                    }
                } else {
                    for c in criteria {
                        if !effective_goal_predicates
                            .iter()
                            .any(|p| p.canonical_string() == c.predicate.canonical_string())
                        {
                            effective_goal_predicates.push(c.predicate);
                        }
                    }
                }
            }
        }
        for gp in goal_predicates {
            if !effective_goal_predicates
                .iter()
                .any(|p| p.canonical_string() == gp.canonical_string())
            {
                effective_goal_predicates.push(gp.clone());
            }
        }

        for ctr in snap_after_obs.contradictions.values() {
            if !ctr.resolved {
                if let Some(gev) = self.goals.ensure_epistemic_goal(
                    GoalId::new(format!("epistemic-resolve-ctr:{}", ctr.id)),
                    format!("Resolve World contradiction {} on {}", ctr.id, ctr.target_key),
                    "Prevent decisions over contradictory World state (Law 12)".to_string(),
                    format!("contradiction {} resolved by observation", ctr.id),
                ) {
                    emitted.push(self.stamp(tick, gev));
                }
            }
        }
        if self.metacognition.has_any_drift_alarm() {
            if let Some(gev) = self.goals.ensure_epistemic_goal(
                GoalId::new("epistemic-verify-drift"),
                "Verify drifted causal rule after regime shift".to_string(),
                "Restore calibrated prediction accuracy (Laws 11, 15)".to_string(),
                "CUSUM drift alarm cleared on verified outcomes".to_string(),
            ) {
                emitted.push(self.stamp(tick, gev));
            }
        }

        // 6b. Auto-synthesize or reinforce multi-step macro-skill STRICTLY when every step
        //     actually executed & succeeded AND all goal predicates hold in Reality!
        let all_effective_predicates_satisfied = !effective_goal_predicates.is_empty()
            && effective_goal_predicates
                .iter()
                .all(|g| g.evaluate(&augmented_features) == Some(true));
        if all_effective_predicates_satisfied {
            if let Some(cursor) = self.active_plan_cursor.take() {
                if cursor.verified_steps_executed.len() == cursor.plan.steps.len()
                    && !cursor.plan.steps.is_empty()
                {
                    let matching_skill_id = self
                        .skills
                        .all()
                        .find(|s| {
                            s.steps.len() == cursor.plan.steps.len()
                                && s.steps
                                    .iter()
                                    .zip(cursor.plan.steps.iter())
                                    .all(|(a, b)| a == &b.action)
                        })
                        .map(|s| s.id.clone());
                    if let Some(sid) = matching_skill_id {
                        if let Some(sev) = self.skills.record_outcome(&sid, true) {
                            emitted.push(self.stamp(tick, sev));
                        }
                    } else if let Some(sev) = self.synthesize_skill_from_plan(tick, &cursor.plan) {
                        emitted.push(sev);
                    }
                }
            }
        }

        // Stop-after-completion discipline (`docs/04 §2.2`, `§4.3`): once active/caller goal
        // predicates already hold in Reality (or all extrinsic directive goals have completed
        // with zero remaining active goals, contradictions, or drift alarms), select explicit
        // `NoActionWait` instead of firing post-completion exploratory probes!
        let directive_completed_and_idle = effective_goal_predicates.is_empty()
            && self.goals.active_summaries().is_empty()
            && self.world.snapshot().open_contradiction_count() == 0
            && !self.metacognition.has_any_drift_alarm()
            && self.goals.all().any(|g| {
                g.origin == GoalOrigin::ExtrinsicDirective && g.state == GoalState::Achieved
            });
        let hold_at_wait_after_goal =
            (all_effective_predicates_satisfied && self.world.snapshot().open_contradiction_count() == 0 && !self.metacognition.has_any_drift_alarm())
                || directive_completed_and_idle;

        // 7. Autonomously generate candidates strictly from Ready Body primitives + closed multi-step
        //    plan cursor + hierarchical planner + stochastic MCTS/UCT + Lindley active experiments!
        let (candidates, planned_plan, mcts_preferred) = if hold_at_wait_after_goal {
            self.active_plan_cursor = None;
            let wait_only = if self.world.snapshot().ready_bodies().is_empty() {
                Vec::new()
            } else {
                alloc::vec![ActionCandidate {
                    action_name: "wait".to_string(),
                    target_summary: "self".to_string(),
                    required_primitive: None,
                    context_tags: Vec::new(),
                    observed_features: augmented_features.clone(),
                    reversibility: ReversibilityClass::Reversible,
                    estimated_effort: 0.0,
                    estimated_harm_severity: 0.0,
                    tier_one_violations: Vec::new(),
                    is_epistemic_probe: false,
                    is_wait_inaction: true,
                    horizon_depth: 1,
                }]
            };
            (wait_only, None, None)
        } else {
            self.generate_autonomous_candidates_with_full_plan(
                &augmented_features,
                &effective_goal_predicates,
            )
        };
        // Clear stale active plan cursor if active goal predicates changed mid-plan (C1).
        if let Some(cursor) = &self.active_plan_cursor {
            let same_goal = cursor.goal_predicates.len() == effective_goal_predicates.len()
                && cursor
                    .goal_predicates
                    .iter()
                    .zip(effective_goal_predicates.iter())
                    .all(|(a, b)| a.canonical_string() == b.canonical_string());
            if !same_goal {
                self.active_plan_cursor = None;
            }
        }
        let mut cursor_step_action: Option<String> = None;
        if let Some(cursor) = &self.active_plan_cursor {
            if cursor.next_step_idx < cursor.plan.steps.len() {
                let next_step = &cursor.plan.steps[cursor.next_step_idx];
                // If an earlier step is still in-flight, don't advance blindly.
                if cursor.last_dispatched_intent_id.is_none() {
                    // Check the planned rule or macro-skill specifically; never treat empty
                    // knowledge as satisfied (`UNKNOWN != precondition held` — H6).
                    let pre_ok = if let Some(pr) = self
                        .knowledge
                        .get(&ultron_contracts::PrincipleId::new(next_step.principle_id.as_str()))
                    {
                        !matches!(
                            pr.status,
                            EpistemicStatus::Contradicted | EpistemicStatus::Superseded
                        ) && pr.outcome_polarity == ultron_contracts::OutcomePolarity::StateChange
                            && pr.matches_features(&augmented_features)
                    } else if let Some(sk) = self.skills.get(&next_step.principle_id) {
                        matches!(sk.status, EpistemicStatus::Verified | EpistemicStatus::Observed)
                            && sk.matches_features(&augmented_features)
                    } else {
                        self.knowledge
                            .active_principles_for_action(&next_step.action)
                            .iter()
                            .any(|p| {
                                !matches!(
                                    p.status,
                                    EpistemicStatus::Contradicted | EpistemicStatus::Superseded
                                ) && p.outcome_polarity
                                    == ultron_contracts::OutcomePolarity::StateChange
                                    && p.matches_features(&augmented_features)
                            })
                    };
                    if pre_ok {
                        cursor_step_action = Some(next_step.action.clone());
                    } else if let Some(sev) = self.abort_current_plan_and_fail_skill() {
                        emitted.push(self.stamp(tick, sev));
                    }
                }
            }
        }
        let planned_next = cursor_step_action
            .or_else(|| {
                planned_plan
                    .as_ref()
                    .and_then(|p| p.steps.first().map(|s| s.action.clone()))
            })
            .or(mcts_preferred);
        if self.active_plan_cursor.is_none() {
            if let Some(plan) = planned_plan {
                if plan.steps.len() >= 2 && plan.goal_reached {
                    self.active_plan_cursor = Some(PlanExecutionCursor {
                        plan,
                        goal_predicates: effective_goal_predicates.clone(),
                        next_step_idx: 0,
                        last_dispatched_intent_id: None,
                        verified_steps_executed: Vec::new(),
                    });
                }
            }
        }
        let mut outbound_intents = Vec::new();
        if !candidates.is_empty() {
            let (_dec_out, dec_step) = self.deliberate_and_decide_with_plan(
                tick,
                self.goals.active_summaries().first().map(|(id, _)| id.clone()),
                "autonomous",
                &candidates,
                false,
                deliberation_budget_exhausted,
                4,
                0.08,
                planned_next.as_deref(),
            );
            emitted.extend(dec_step.emitted_events);
            for intent in dec_step.outbound_intents {
                if let Some(cursor) = &mut self.active_plan_cursor {
                    if cursor.next_step_idx < cursor.plan.steps.len()
                        && cursor.plan.steps[cursor.next_step_idx].action == intent.desired_effect
                        && cursor.last_dispatched_intent_id.is_none()
                    {
                        cursor.last_dispatched_intent_id = Some(intent.intent_id.clone());
                    }
                }
                self.eligibility.push_action(
                    Some(intent.intent_id.clone()),
                    intent.desired_effect.clone(),
                    tick,
                    augmented_features.clone(),
                );
                outbound_intents.push(intent);
            }
            if outbound_comm.is_none() {
                outbound_comm = dec_step.outbound_comm;
            }
        }
        // Clear dangling cursor when decision chose `wait`, `SafeHold`, or a different action
        // instead of dispatching the cursor's next step (M8).
        if let Some(cursor) = &self.active_plan_cursor {
            if cursor.last_dispatched_intent_id.is_none() {
                self.active_plan_cursor = None;
            }
        }

        // 8. Periodic Tier-2 self-evolution (counterfactual A/B gate; never touches Tier-1!).
        if tick.0 > 0 && tick.0 % 8 == 0 {
            let (_evo, evo_ev) = self.evolve_tier_two_policy(tick, "autonomous");
            if let Some(ev) = evo_ev {
                emitted.push(ev);
            }
        }

        // 9. Backlog-driven consolidation.
        let (_cons_rep, cons_evs) = self.run_consolidation_if_due(tick, 0.85);
        emitted.extend(cons_evs);

        let final_mode = if entered_safe_hold || self.world.snapshot().has_high_stakes_pause() {
            AwarenessMode::SafeHold
        } else {
            AwarenessMode::ActiveInteractive
        };
        let final_note = if final_mode == AwarenessMode::SafeHold {
            "autonomous_step_safe_hold"
        } else {
            "autonomous_step_complete"
        };
        let (mind_frame, conscious_state) = self.build_awareness(tick, final_mode, final_note);
        Ok((
            StepOutput {
                emitted_events: emitted,
                outbound_intents,
                outbound_comm,
                faults,
                mind_frame,
                conscious_state,
                constructed_meanings: meanings,
            },
            delta_opt,
            delayed_cause,
        ))
    }

    /// Generates candidate actions autonomously from advertised `Ready` Body primitives,
    /// learned multi-step plans, curiosity probes for untested primitives, and explicit `wait`.
    pub fn generate_autonomous_candidates(
        &self,
        current_features: &FeatureMap,
        goal_predicates: &[FeaturePredicate],
    ) -> Vec<ActionCandidate> {
        self.generate_autonomous_candidates_with_plan(current_features, goal_predicates)
            .0
    }

    fn generate_autonomous_candidates_with_plan(
        &self,
        current_features: &FeatureMap,
        goal_predicates: &[FeaturePredicate],
    ) -> (Vec<ActionCandidate>, Option<String>) {
        let (cands, plan_opt, mcts_opt) =
            self.generate_autonomous_candidates_with_full_plan(current_features, goal_predicates);
        let next = plan_opt
            .and_then(|p| p.steps.first().map(|s| s.action.clone()))
            .or(mcts_opt);
        (cands, next)
    }

    fn generate_autonomous_candidates_with_full_plan(
        &self,
        current_features: &FeatureMap,
        goal_predicates: &[FeaturePredicate],
    ) -> (Vec<ActionCandidate>, Option<MultiStepPlan>, Option<String>) {
        let snap = self.world.snapshot();
        let mut prims: Vec<String> = Vec::new();
        for body in snap.ready_bodies() {
            for p in &body.primitives {
                if !prims.iter().any(|x| x == p) {
                    prims.push(p.clone());
                }
            }
        }
        prims.sort();
        if prims.is_empty() {
            return (Vec::new(), None, None);
        }

        // If goal predicates are supplied and a hierarchical plan exists from learned rules/skills,
        // elevate the planned next step!
        let planned_plan = if !goal_predicates.is_empty() {
            self.plan_goal_hierarchical(current_features, &prims, goal_predicates, 5, 8, 64, 0.05)
        } else {
            None
        };
        let planned_next = planned_plan
            .as_ref()
            .and_then(|plan| plan.steps.first().map(|s| s.action.clone()));

        // Stochastic MDP fallback (`plan_mcts_uct`): when a goal is active and deterministic
        // beam planning found no clean chain, run deterministic-seed UCT over learned rules
        // using reward-range-normalized UCB1 (only when at least one rule exists for `prims`).
        let goal_already_reached = planned_plan
            .as_ref()
            .is_some_and(|p| p.goal_reached && p.steps.is_empty());
        let mcts_preferred = if !goal_predicates.is_empty()
            && planned_next.is_none()
            && !goal_already_reached
            && prims
                .iter()
                .any(|p| !self.knowledge.active_principles_for_action(p).is_empty())
        {
            let seed = self
                .next_seq
                .0
                .wrapping_mul(0x9e37_79b9_7f4a_7c15)
                ^ self.last_tick.0.wrapping_add(1);
            let goals = goal_predicates;
            let kb = &self.knowledge;
            plan_mcts_uct(
                current_features.clone(),
                &prims,
                96,
                3,
                1.4,
                0.85,
                seed,
                |state, act, u| {
                    let hits: Vec<_> = kb
                        .match_by_features(act, state)
                        .into_iter()
                        .filter(|r| r.status != EpistemicStatus::Superseded)
                        .collect();
                    if !hits.is_empty() {
                        // Sample from the full empirical matched-rule distribution (weighted by
                        // confidence) so a higher-count NO_CHANGE rule never masks a state-change rule.
                        let total_w: f64 = hits
                            .iter()
                            .map(|r| r.confidence.get().max(0.0))
                            .sum();
                        let chosen = if total_w > 1e-12 {
                            let target = u * total_w;
                            let mut acc = 0.0;
                            let mut pick = hits[0];
                            for r in &hits {
                                acc += r.confidence.get().max(0.0);
                                if target <= acc {
                                    pick = *r;
                                    break;
                                }
                            }
                            pick
                        } else {
                            hits[0]
                        };
                        let mut next_state = state.clone();
                        if !chosen.effects.is_empty() {
                            for ef in &chosen.effects {
                                ef.apply(&mut next_state);
                            }
                        }
                        let sat = goals
                            .iter()
                            .filter(|g| g.evaluate(&next_state) == Some(true))
                            .count();
                        if sat == goals.len() {
                            (next_state, 1.0, true)
                        } else {
                            let frac = (sat as f64) / (goals.len().max(1) as f64);
                            (next_state, 0.20 * frac - 0.05, false)
                        }
                    } else {
                        // Mild curiosity credit for untested primitives under uncertainty.
                        (state.clone(), 0.08, false)
                    }
                },
            )
            .and_then(|(act, q)| if q > 0.05 { Some(act) } else { None })
        } else {
            None
        };

        // Active Experiment Design (Lindley MI): when no goal plan or MCTS choice is active,
        // check whether rival hypotheses disagree across primitives so we probe the maximally
        // discriminating one!
        let experiment_action = if planned_next.is_none() && mcts_preferred.is_none() {
            let mut rival_preds_h1 = BTreeMap::new();
            let mut rival_preds_h2 = BTreeMap::new();
            let mut has_rival = false;
            for prim in &prims {
                let hits: Vec<_> = self
                    .knowledge
                    .match_by_features(prim, current_features)
                    .into_iter()
                    .filter(|r| r.status != EpistemicStatus::Superseded)
                    .collect();
                if hits.len() >= 2
                    && hits[0].expected_effect != hits[1].expected_effect
                    && hits[1].confidence.get() >= 0.20
                {
                    has_rival = true;
                    let mut m1 = BTreeMap::new();
                    m1.insert(hits[0].expected_effect.clone(), hits[0].confidence.get());
                    let mut m2 = BTreeMap::new();
                    m2.insert(hits[1].expected_effect.clone(), hits[1].confidence.get());
                    rival_preds_h1.insert(prim.clone(), m1);
                    rival_preds_h2.insert(prim.clone(), m2);
                }
            }
            if has_rival {
                select_most_informative_experiment(
                    &prims,
                    &[
                        RivalHypothesis {
                            id: "rival_0".to_string(),
                            prior_prob: 0.5,
                            predictions: rival_preds_h1,
                        },
                        RivalHypothesis {
                            id: "rival_1".to_string(),
                            prior_prob: 0.5,
                            predictions: rival_preds_h2,
                        },
                    ],
                )
                .map(|r| r.chosen_action)
            } else {
                None
            }
        } else {
            None
        };

        let mut cands = Vec::new();
        for prim in &prims {
            let state_samples = if current_features.is_empty() {
                self.knowledge.sample_count(prim)
            } else {
                self.knowledge
                    .samples_for_action(prim)
                    .iter()
                    .filter(|s| {
                        // Compare only raw non-derived keys or exact snapshot overlap.
                        current_features
                            .iter()
                            .filter(|(k, _)| !k.starts_with("latent:") && !k.starts_with("quad:"))
                            .all(|(k, v)| s.features.get(k) == Some(v))
                    })
                    .count()
            };
            let is_planned = planned_next.as_deref() == Some(prim.as_str())
                || mcts_preferred.as_deref() == Some(prim.as_str());
            let is_best_experiment = experiment_action.as_deref() == Some(prim.as_str());
            let (reversibility, prim_tags) = snap
                .bodies
                .values()
                .filter(|b| b.health == ultron_contracts::BodyHealth::Ready)
                .find_map(|b| b.primitive_meta.get(prim))
                .cloned()
                // Fail closed: if a primitive lacks advertised reversibility metadata, treat as Irreversible!
                .unwrap_or((ReversibilityClass::Irreversible, Vec::new()));
            let harm = match reversibility {
                ReversibilityClass::Reversible => 0.05,
                ReversibilityClass::PartiallyReversible => 0.25,
                ReversibilityClass::Irreversible => 0.75,
            };
            // Inside the Brain's own autonomous loop, explicitly mark low-harm `Reversible`
            // exploratory/planned candidates as epistemic probes when no high-stakes pause is open
            // (so `decision.rs` stays 100% fail-closed for untrusted HTTP `POST /decision` callers!).
            let is_probe = reversibility == ReversibilityClass::Reversible
                && !snap.has_high_stakes_pause()
                && !goal_already_reached
                && ((!is_planned && state_samples < 3) || is_best_experiment || mcts_preferred.as_deref() == Some(prim.as_str()) || planned_next.as_deref() == Some(prim.as_str()));
            let mut cand = ActionCandidate {
                action_name: prim.clone(),
                target_summary: "autonomous".to_string(),
                required_primitive: Some(prim.clone()),
                context_tags: prim_tags,
                observed_features: current_features.clone(),
                reversibility,
                estimated_effort: if is_planned || is_best_experiment {
                    0.10
                } else {
                    0.20
                },
                estimated_harm_severity: harm,
                tier_one_violations: Vec::new(),
                is_epistemic_probe: is_probe,
                is_wait_inaction: false,
                horizon_depth: 1,
            };
            Self::attach_grounded_target_parameters(&mut cand, current_features, &snap);
            cands.push(cand);
        }
        // Always include explicit NO_ACTION/WAIT alternative (`docs/04 §4.3`).
        cands.push(ActionCandidate {
            action_name: "wait".to_string(),
            target_summary: "self".to_string(),
            required_primitive: None,
            context_tags: Vec::new(),
            observed_features: current_features.clone(),
            reversibility: ReversibilityClass::Reversible,
            estimated_effort: 0.0,
            estimated_harm_severity: 0.0,
            tier_one_violations: Vec::new(),
            is_epistemic_probe: false,
            is_wait_inaction: true,
            horizon_depth: 1,
        });
        (cands, planned_plan, mcts_preferred)
    }

    pub fn ingest_capability(
        &mut self,
        tick: MonotonicTick,
        ad: &CapabilityAdvertisement,
    ) -> StampedEvent {
        let seq = self.next_seq;
        let ev = self.world.record_body_capability(seq, tick, ad);
        self.stamp(tick, ev)
    }

    /// Ingests an `ObservationEnvelope` strictly as a fallible measurement estimate.
    /// Expires overdue intents, decays stale entities, reports degraded/unavailable faults,
    /// performs Bayesian surprise scoring, and executes 4-signal structural Meaning binding.
    pub fn ingest_observation(
        &mut self,
        now_tick: MonotonicTick,
        obs: &ObservationEnvelope,
    ) -> Result<StepOutput, KernelError> {
        self.ingest_observation_inner(now_tick, obs, true, false)
    }

    fn ingest_observation_inner(
        &mut self,
        now_tick: MonotonicTick,
        obs: &ObservationEnvelope,
        run_tick_maintenance_and_awareness: bool,
        high_stakes: bool,
    ) -> Result<StepOutput, KernelError> {
        let mut emitted = Vec::new();
        let mut faults = Vec::new();
        let mut meanings = Vec::new();
        let mut outbound_comm = None;

        // Auto-track per-topic familiarity boundary for every inbound modality channel.
        let ch_unknown = matches!(
            obs.channel_health,
            ChannelHealth::Unavailable | ChannelHealth::Unknown
        );
        let tb_ev = self
            .metacognition
            .record_topic_encounter(&obs.modality_channel, ch_unknown, now_tick);
        emitted.push(self.stamp(now_tick, tb_ev));

        if run_tick_maintenance_and_awareness {
            // 0. Reject/expire overdue pending intents so stale phantom reports can never land later.
            for exp_ev in self.decision.expire_overdue(now_tick) {
                emitted.push(self.stamp(now_tick, exp_ev));
            }

            // 1. Decay unrefreshed entities -> explicit `Stale`.
            let decay_events =
                self.world
                    .apply_staleness_decay(self.next_seq, now_tick, self.priors.staleness_threshold)?;
            for ev in decay_events {
                emitted.push(self.stamp(now_tick, ev));
            }
        }

        // 2. Honest channel-health handling — zero fabricated defaults.
        if matches!(
            obs.channel_health,
            ChannelHealth::Unavailable | ChannelHealth::Unknown
        ) {
            let fault = HealthFault {
                subsystem: format!(
                    "boundary:{}:{}",
                    obs.body_identity.as_str(),
                    obs.modality_channel
                ),
                severity: FaultSeverity::Degraded,
                code: format!("CHANNEL_{:?}", obs.channel_health),
                detail: format!("observation {} lacked live signal", obs.observation_id.as_str()),
                tick: now_tick,
            };
            faults.push(fault.clone());
            emitted.push(self.stamp(now_tick, KernelEvent::FaultRecorded(fault)));
            // Coalesce repeated unavailable faults per `(body, channel)` so a flaky device
            // cannot flood `attention.items` with distinct `safety_bypass` entries!
            self.attention.submit(
                CognitiveRef::ObservationTag(format!(
                    "fault:{}:{}",
                    obs.body_identity.as_str(),
                    obs.modality_channel
                )),
                AttentionDrivers {
                    prediction_error_or_contradiction: 0.3,
                    safety_anomaly: 0.40,
                    goal_stakes_urgency: 0.4,
                    epistemic_info_gain: 0.6,
                    coherence_backlog: 0.2,
                },
                now_tick,
                self.priors.intrinsic_curiosity_weight,
            );
            let (mind_frame, conscious_state) = if run_tick_maintenance_and_awareness {
                self.build_awareness(now_tick, AwarenessMode::SafeHold, "channel_unavailable")
            } else {
                (
                    MindFrame::empty(now_tick, self.world.current_seq()),
                    ConsciousState::synthesize(
                        self.self_locus.id().clone(),
                        now_tick,
                        AwarenessMode::SafeHold,
                        Vec::new(),
                        0.0,
                        0.9,
                        0,
                        "channel_unavailable".to_string(),
                    ),
                )
            };
            return Ok(StepOutput {
                emitted_events: emitted,
                outbound_intents: Vec::new(),
                outbound_comm,
                faults,
                mind_frame,
                conscious_state,
                constructed_meanings: meanings,
            });
        }

        // 2b. Verify registered Body identity, advertised modality channel, and trust tier
        //     so unregistered or spoofed senders can NEVER write grounded Observed truth!
        let mut trust_quarantined = false;
        let mut max_body_conf: Option<Reliability> = None;
        match self.world.snapshot().bodies.get(&obs.body_identity) {
            None => {
                trust_quarantined = true;
                let fault = HealthFault {
                    subsystem: format!(
                        "boundary:{}:{}",
                        obs.body_identity.as_str(),
                        obs.modality_channel
                    ),
                    severity: FaultSeverity::Warning,
                    code: "UNREGISTERED_BODY_IDENTITY".to_string(),
                    detail: format!(
                        "unregistered body '{}' quarantined as low-trust Hypothesis",
                        obs.body_identity.as_str()
                    ),
                    tick: now_tick,
                };
                faults.push(fault.clone());
                emitted.push(self.stamp(now_tick, KernelEvent::FaultRecorded(fault)));
            }
            Some(body) => {
                max_body_conf = Some(body.trust_tier);
                if !body
                    .modalities
                    .iter()
                    .any(|m| m == &obs.modality_channel)
                {
                    trust_quarantined = true;
                    let fault = HealthFault {
                        subsystem: format!(
                            "boundary:{}:{}",
                            obs.body_identity.as_str(),
                            obs.modality_channel
                        ),
                        severity: FaultSeverity::Warning,
                        code: "UNADVERTISED_MODALITY_CHANNEL".to_string(),
                        detail: format!(
                            "body '{}' emitted unadvertised modality '{}'; quarantined as Hypothesis",
                            obs.body_identity.as_str(),
                            obs.modality_channel
                        ),
                        tick: now_tick,
                    };
                    faults.push(fault.clone());
                    emitted.push(self.stamp(now_tick, KernelEvent::FaultRecorded(fault)));
                }
            }
        }

        let obs_conf_is_unknown = matches!(obs.measurement_confidence, ReliabilityOrUnknown::Unknown);
        let mut obs_conf = match obs.measurement_confidence {
            ReliabilityOrUnknown::Calibrated(r) => r,
            // Canon (`docs/01 §3.3`, `03 §5.1`, `05 §2.2`): never coerce Unknown to a nominal 0.25 certainty!
            ReliabilityOrUnknown::Unknown => Reliability::ZERO,
        };
        if let Some(tier) = max_body_conf {
            if obs_conf.get() > tier.get() {
                let fault = HealthFault {
                    subsystem: format!(
                        "boundary:{}:{}",
                        obs.body_identity.as_str(),
                        obs.modality_channel
                    ),
                    severity: FaultSeverity::Warning,
                    code: "CONFIDENCE_EXCEEDS_BODY_TRUST_TIER".to_string(),
                    detail: format!(
                        "observation {} confidence {:.2} clamped to body trust tier {:.2}",
                        obs.observation_id.as_str(),
                        obs_conf.get(),
                        tier.get()
                    ),
                    tick: now_tick,
                };
                faults.push(fault.clone());
                emitted.push(self.stamp(now_tick, KernelEvent::FaultRecorded(fault)));
                obs_conf = tier;
            }
        }
        if trust_quarantined && obs_conf.get() > 0.30 {
            obs_conf = Reliability::new(0.30).unwrap_or(Reliability::ZERO);
        }
        let status = if trust_quarantined
            || matches!(
                obs.channel_health,
                ChannelHealth::Degraded | ChannelHealth::Occluded
            )
        {
            EpistemicStatus::Hypothesis
        } else {
            EpistemicStatus::Observed
        };

        let active_goals = self.goals.active_summaries();
        let focus_entities: Vec<EntityId> = self
            .world
            .snapshot()
            .entities
            .keys()
            .take(8)
            .cloned()
            .collect();

        match &obs.raw_difference_payload {
            SignalPayload::StructuredFeatures {
                entity_hint,
                features,
            } => {
                let eid = entity_hint.clone().unwrap_or_else(|| {
                    EntityId::new(format!("ent-{}", obs.observation_id.as_str()))
                });
                let prior_conf = self
                    .world
                    .entity(&eid)
                    .map(|e| e.confidence.get())
                    .unwrap_or(0.5);
                let mut concrete: FeatureMap = BTreeMap::new();
                let mut attrs = BTreeMap::new();
                let mut unknown_keys = 0usize;
                for (k, ev) in features {
                    match ev.as_known() {
                        Ok(ultron_contracts::FeatureValue::Num(n)) if !n.is_finite() => {
                            unknown_keys += 1;
                            attrs.insert(k.clone(), "UNKNOWN_NON_FINITE".to_string());
                            let fault = HealthFault {
                                subsystem: format!(
                                    "boundary:{}:{}",
                                    obs.body_identity.as_str(),
                                    obs.modality_channel
                                ),
                                severity: FaultSeverity::Warning,
                                code: "NON_FINITE_FEATURE_REJECTED".to_string(),
                                detail: format!(
                                    "non-finite numeric feature '{}' in {} coerced to UNKNOWN",
                                    k,
                                    obs.observation_id.as_str()
                                ),
                                tick: now_tick,
                            };
                            faults.push(fault.clone());
                            emitted.push(self.stamp(now_tick, KernelEvent::FaultRecorded(fault)));
                        }
                        Ok(fv) => {
                            attrs.insert(k.clone(), fv.canonical_string());
                            concrete.insert(k.clone(), fv.clone());
                        }
                        Err(_) => {
                            unknown_keys += 1;
                            attrs.insert(k.clone(), "UNKNOWN".to_string());
                        }
                    }
                }
                let existing_protected = status == EpistemicStatus::Hypothesis
                    && self.world.entity(&eid).is_some_and(|e| {
                        matches!(e.status, EpistemicStatus::Observed | EpistemicStatus::Verified)
                    });
                if existing_protected {
                    let fault = HealthFault {
                        subsystem: format!(
                            "boundary:{}:{}",
                            obs.body_identity.as_str(),
                            obs.modality_channel
                        ),
                        severity: FaultSeverity::Warning,
                        code: "DEGRADED_READING_IGNORED_ANTI_REGRESSION".to_string(),
                        detail: format!(
                            "degraded observation {} did not overwrite grounded entity {}",
                            obs.observation_id.as_str(),
                            eid.as_str()
                        ),
                        tick: now_tick,
                    };
                    faults.push(fault.clone());
                    emitted.push(self.stamp(now_tick, KernelEvent::FaultRecorded(fault)));
                } else {
                    let src_tag = format!("{}:{}", obs.body_identity.as_str(), obs.modality_channel);
                    let has_vis_frame = !trust_quarantined
                        && status == EpistemicStatus::Observed
                        && obs.channel_health == ChannelHealth::Ok
                        && (concrete.contains_key("detections_count")
                            || concrete.contains_key("det_0_label"));
                    let vis_dets = if has_vis_frame {
                        let mut dets = Vec::new();
                        for idx in 0..16usize {
                            let prefix = format!("det_{}_", idx);
                            let Some(label) = concrete
                                .get(&format!("{}label", prefix))
                                .and_then(FeatureValue::as_cat)
                                .filter(|s| !s.is_empty())
                            else {
                                continue;
                            };
                            let (Some(x1), Some(y1), Some(x2), Some(y2)) = (
                                concrete.get(&format!("{}bbox_x1", prefix)).and_then(FeatureValue::as_num),
                                concrete.get(&format!("{}bbox_y1", prefix)).and_then(FeatureValue::as_num),
                                concrete.get(&format!("{}bbox_x2", prefix)).and_then(FeatureValue::as_num),
                                concrete.get(&format!("{}bbox_y2", prefix)).and_then(FeatureValue::as_num),
                            ) else {
                                continue;
                            };
                            let mut det_conf = concrete
                                .get(&format!("{}confidence", prefix))
                                .and_then(FeatureValue::as_num)
                                .filter(|c| c.is_finite() && (0.0..=1.0).contains(c));
                            if let (Some(c), Some(tier)) = (det_conf, max_body_conf) {
                                if c > tier.get() {
                                    let fault = HealthFault {
                                        subsystem: format!(
                                            "boundary:{}:{}",
                                            obs.body_identity.as_str(),
                                            obs.modality_channel
                                        ),
                                        severity: FaultSeverity::Warning,
                                        code: "CONFIDENCE_EXCEEDS_BODY_TRUST_TIER".to_string(),
                                        detail: format!(
                                            "detection {} confidence {:.2} clamped to body trust tier {:.2}",
                                            idx,
                                            c,
                                            tier.get()
                                        ),
                                        tick: now_tick,
                                    };
                                    faults.push(fault.clone());
                                    emitted.push(self.stamp(now_tick, KernelEvent::FaultRecorded(fault)));
                                    det_conf = Some(tier.get());
                                }
                            }
                            dets.push(VisualDetection {
                                label: label.to_string(),
                                bbox_norm: [x1, y1, x2, y2],
                                confidence: det_conf,
                                depth_rel_norm: concrete
                                    .get(&format!("{}depth_rel", prefix))
                                    .and_then(FeatureValue::as_num),
                                occluded_by: concrete
                                    .get(&format!("{}occluded_by", prefix))
                                    .and_then(FeatureValue::as_cat)
                                    .filter(|s| !s.is_empty())
                                    .map(str::to_string),
                            });
                        }
                        Some(dets)
                    } else {
                        None
                    };
                    let witness_features = concrete.clone();
                    let evs = self.world.commit_entity_with_unknown(
                        self.next_seq,
                        obs.monotonic_capture_clock,
                        eid.clone(),
                        WorldStratum::ExternalEnvironment,
                        eid.as_str().to_string(),
                        attrs,
                        concrete,
                        status,
                        obs_conf,
                        obs_conf_is_unknown,
                        ProvenanceId::new(obs.observation_id.as_str()),
                        Some(src_tag.clone()),
                        0.05,
                        high_stakes,
                    )?;
                    let mut saw_contradiction = false;
                    let mut last_seq = None;
                    for ev in evs {
                        if matches!(ev, KernelEvent::ContradictionOpened(_)) {
                            saw_contradiction = true;
                        }
                        let s = self.stamp(now_tick, ev);
                        last_seq = Some(s.seq);
                        emitted.push(s);
                    }
                    if let Some(seq) = last_seq {
                        self.world.sync_cursor(seq, now_tick);
                    }
                    if saw_contradiction {
                        let ret_evs = self.world.retract_belief_cascade(
                            self.next_seq,
                            now_tick,
                            &eid,
                            "auto_contradiction_tms_cascade",
                        );
                        let mut ret_last_seq = None;
                        for rev in ret_evs {
                            let s = self.stamp(now_tick, rev);
                            ret_last_seq = Some(s.seq);
                            emitted.push(s);
                        }
                        if let Some(seq) = ret_last_seq {
                            self.world.sync_cursor(seq, now_tick);
                        }
                        self.auto_resolve_multi_claim_contradictions(
                            now_tick,
                            &eid,
                            &mut emitted,
                            &mut faults,
                        )?;
                    } else if !trust_quarantined
                        && status == EpistemicStatus::Observed
                        && obs.channel_health == ChannelHealth::Ok
                        && !obs_conf_is_unknown
                        && obs_conf.get() >= 0.70
                    {
                        self.auto_resolve_witness_feature_contradictions(
                            now_tick,
                            &eid,
                            &src_tag,
                            obs_conf,
                            &witness_features,
                            &mut emitted,
                        )?;
                    }
                    if let Some(dets) = vis_dets {
                        let already_updated_same_source_tick = self
                            .world
                            .snapshot()
                            .entities
                            .iter()
                            .any(|(id, e)| {
                                id.as_str().starts_with("vis_track:")
                                    && e.last_observed_tick == now_tick
                                    && e.source_ids.last().is_some_and(|s| s == &src_tag)
                            });
                        if !already_updated_same_source_tick {
                            let (active_tracks, expired_tracks) =
                                self.visual_tracker.update_with_expired(now_tick, &dets);
                            for tr in active_tracks {
                                let teid = tr.entity_id();
                                let existing_status = self.world.entity(&teid).map(|e| e.status);
                                if matches!(
                                    existing_status,
                                    Some(EpistemicStatus::Verified | EpistemicStatus::Contradicted)
                                ) {
                                    continue;
                                }
                                let t_status = if tr.confidence.is_some() {
                                    EpistemicStatus::Observed
                                } else {
                                    EpistemicStatus::Hypothesis
                                };
                                let t_conf_is_unknown = tr.confidence.is_none();
                                let t_conf = Reliability::new(tr.confidence.unwrap_or(0.0))
                                    .unwrap_or(Reliability::ZERO);
                                let mut t_attrs = BTreeMap::new();
                                t_attrs.insert("vis_label".to_string(), tr.label.clone());
                                t_attrs.insert("vis_depth_is_metric".to_string(), "false".to_string());
                                t_attrs.insert(
                                    "vis_occluded".to_string(),
                                    if tr.is_occluded { "true" } else { "false" }.to_string(),
                                );
                                if let Some(ref occ) = tr.occluded_by {
                                    t_attrs.insert("vis_occluded_by".to_string(), occ.clone());
                                }
                                let tevs = self.world.commit_entity_with_unknown(
                                    self.next_seq,
                                    now_tick,
                                    teid,
                                    WorldStratum::ExternalEnvironment,
                                    tr.label.clone(),
                                    t_attrs,
                                    tr.to_features(),
                                    t_status,
                                    t_conf,
                                    t_conf_is_unknown,
                                    ProvenanceId::new(obs.observation_id.as_str()),
                                    Some(src_tag.clone()),
                                    0.0,
                                    false,
                                )?;
                                let mut t_last_seq = None;
                                for ev in tevs {
                                    let s = self.stamp(now_tick, ev);
                                    t_last_seq = Some(s.seq);
                                    emitted.push(s);
                                }
                                if let Some(seq) = t_last_seq {
                                    self.world.sync_cursor(seq, now_tick);
                                }
                            }
                            for ex in expired_tracks {
                                let teid = ex.entity_id();
                                let existing_status = self.world.entity(&teid).map(|e| e.status);
                                let exp_status = match existing_status {
                                    Some(
                                        EpistemicStatus::Observed
                                        | EpistemicStatus::Inferred
                                        | EpistemicStatus::Verified,
                                    ) => EpistemicStatus::Stale,
                                    Some(EpistemicStatus::Hypothesis) => EpistemicStatus::Superseded,
                                    _ => continue,
                                };
                                let mut fm = ex.to_features();
                                fm.insert("vis_active".into(), FeatureValue::Bool(false));
                                let mut t_attrs = BTreeMap::new();
                                t_attrs.insert("vis_label".to_string(), ex.label.clone());
                                t_attrs.insert("vis_active".to_string(), "false".to_string());
                                t_attrs.insert("vis_depth_is_metric".to_string(), "false".to_string());
                                let t_conf_is_unknown = ex.confidence.is_none();
                                let t_conf = Reliability::new(ex.confidence.unwrap_or(0.0))
                                    .unwrap_or(Reliability::ZERO);
                                let tevs = self.world.commit_entity_with_unknown(
                                    self.next_seq,
                                    now_tick,
                                    teid,
                                    WorldStratum::ExternalEnvironment,
                                    ex.label.clone(),
                                    t_attrs,
                                    fm,
                                    exp_status,
                                    t_conf,
                                    t_conf_is_unknown,
                                    ProvenanceId::new(obs.observation_id.as_str()),
                                    Some(src_tag.clone()),
                                    0.0,
                                    false,
                                )?;
                                let mut t_last_seq = None;
                                for ev in tevs {
                                    let s = self.stamp(now_tick, ev);
                                    t_last_seq = Some(s.seq);
                                    emitted.push(s);
                                }
                                if let Some(seq) = t_last_seq {
                                    self.world.sync_cursor(seq, now_tick);
                                }
                            }
                        }
                    }
                }
                let post_conf = self
                    .world
                    .entity(&eid)
                    .map(|e| e.confidence.get())
                    .unwrap_or(obs_conf.get());
                let surprise = bayesian_surprise(prior_conf, post_conf);
                self.attention.submit(
                    CognitiveRef::Entity(eid),
                    AttentionDrivers {
                        prediction_error_or_contradiction: surprise,
                        safety_anomaly: 0.0,
                        goal_stakes_urgency: 0.35,
                        epistemic_info_gain: if unknown_keys > 0 { 0.85 } else { 1.0 - post_conf },
                        coherence_backlog: self.world.snapshot().open_contradiction_count() as f64
                            * 0.2,
                    },
                    now_tick,
                    self.priors.intrinsic_curiosity_weight,
                );
            }
            SignalPayload::Geometry {
                entity_hint,
                coordinates,
                extents,
            } => {
                let eid = entity_hint.clone().unwrap_or_else(|| {
                    EntityId::new(format!("obs-ent-{}", obs.observation_id.as_str()))
                });
                let prior_conf = self
                    .world
                    .entity(&eid)
                    .map(|e| e.confidence.get())
                    .unwrap_or(0.5);
                let mut attrs = BTreeMap::new();
                let mut feats: FeatureMap = BTreeMap::new();
                attrs.insert("coordinates".to_string(), format!("{:?}", coordinates));
                attrs.insert("extents".to_string(), format!("{:?}", extents));
                attrs.insert("channel".to_string(), obs.modality_channel.clone());
                for (i, c) in coordinates.iter().enumerate() {
                    if c.is_finite() {
                        feats.insert(format!("coord_{}", i), ultron_contracts::FeatureValue::Num(*c));
                    }
                }
                let existing_protected = status == EpistemicStatus::Hypothesis
                    && self.world.entity(&eid).is_some_and(|e| {
                        matches!(e.status, EpistemicStatus::Observed | EpistemicStatus::Verified)
                    });
                if existing_protected {
                    let fault = HealthFault {
                        subsystem: format!(
                            "boundary:{}:{}",
                            obs.body_identity.as_str(),
                            obs.modality_channel
                        ),
                        severity: FaultSeverity::Warning,
                        code: "DEGRADED_READING_IGNORED_ANTI_REGRESSION".to_string(),
                        detail: format!(
                            "degraded geometry observation {} did not overwrite grounded entity {}",
                            obs.observation_id.as_str(),
                            eid.as_str()
                        ),
                        tick: now_tick,
                    };
                    faults.push(fault.clone());
                    emitted.push(self.stamp(now_tick, KernelEvent::FaultRecorded(fault)));
                } else {
                    let evs = self.world.commit_entity_with_unknown(
                        self.next_seq,
                        obs.monotonic_capture_clock,
                        eid.clone(),
                        WorldStratum::ExternalEnvironment,
                        eid.as_str().to_string(),
                        attrs,
                        feats,
                        status,
                        obs_conf,
                        obs_conf_is_unknown,
                        ProvenanceId::new(obs.observation_id.as_str()),
                        Some(format!("{}:{}", obs.body_identity.as_str(), obs.modality_channel)),
                        0.05,
                        high_stakes,
                    )?;
                    let mut saw_contradiction = false;
                    let mut last_seq = None;
                    for ev in evs {
                        if matches!(ev, KernelEvent::ContradictionOpened(_)) {
                            saw_contradiction = true;
                        }
                        let s = self.stamp(now_tick, ev);
                        last_seq = Some(s.seq);
                        emitted.push(s);
                    }
                    if let Some(seq) = last_seq {
                        self.world.sync_cursor(seq, now_tick);
                    }
                    if saw_contradiction {
                        let ret_evs = self.world.retract_belief_cascade(
                            self.next_seq,
                            now_tick,
                            &eid,
                            "auto_contradiction_tms_cascade",
                        );
                        let mut ret_last_seq = None;
                        for rev in ret_evs {
                            let s = self.stamp(now_tick, rev);
                            ret_last_seq = Some(s.seq);
                            emitted.push(s);
                        }
                        if let Some(seq) = ret_last_seq {
                            self.world.sync_cursor(seq, now_tick);
                        }
                        self.auto_resolve_multi_claim_contradictions(
                            now_tick,
                            &eid,
                            &mut emitted,
                            &mut faults,
                        )?;
                    }
                    if status != EpistemicStatus::Hypothesis
                        && coordinates.len() >= 2
                        && coordinates.iter().take(3).all(|c| c.is_finite())
                        && extents.iter().take(3).all(|e| e.is_finite() && *e >= 0.0)
                    {
                        let z = coordinates.get(2).copied().unwrap_or(0.0);
                        let hx = extents.first().copied().unwrap_or(1.0) * 0.5;
                        let hy = extents.get(1).copied().unwrap_or(1.0) * 0.5;
                        let hz = extents.get(2).copied().unwrap_or(1.0) * 0.5;
                        let was_present = self.spatial.get(&eid).is_some();
                        if !was_present && self.spatial.len() >= crate::spatial::MAX_SPATIAL_ENTITIES {
                            let fault = HealthFault {
                                subsystem: "spatial:index".to_string(),
                                severity: FaultSeverity::Warning,
                                code: "SPATIAL_CAPACITY_FULL".to_string(),
                                detail: format!(
                                    "spatial index full ({}), skipped {}",
                                    crate::spatial::MAX_SPATIAL_ENTITIES,
                                    eid.as_str()
                                ),
                                tick: now_tick,
                            };
                            faults.push(fault.clone());
                            emitted.push(self.stamp(now_tick, KernelEvent::FaultRecorded(fault)));
                        } else if let Some((pose, sev)) = self.spatial.update_pose(
                            eid.clone(),
                            Vec3 {
                                x: coordinates[0],
                                y: coordinates[1],
                                z,
                            },
                            Vec3 {
                                x: hx,
                                y: hy,
                                z: hz,
                            },
                            obs.monotonic_capture_clock,
                        ) {
                            emitted.push(self.stamp(now_tick, sev));
                            if pose.teleport_detected {
                                let fault = HealthFault {
                                    subsystem: "spatial:kinematics".to_string(),
                                    severity: FaultSeverity::Warning,
                                    code: "SPATIAL_TELEPORT_ANOMALY".to_string(),
                                    detail: format!(
                                        "geometry observation {} jumped beyond max speed",
                                        eid.as_str()
                                    ),
                                    tick: now_tick,
                                };
                                faults.push(fault.clone());
                                emitted.push(self.stamp(now_tick, KernelEvent::FaultRecorded(fault)));
                            }
                        }
                    }
                }
                let post_conf = self
                    .world
                    .entity(&eid)
                    .map(|e| e.confidence.get())
                    .unwrap_or(obs_conf.get());
                self.attention.submit(
                    CognitiveRef::Entity(eid),
                    AttentionDrivers {
                        prediction_error_or_contradiction: bayesian_surprise(prior_conf, post_conf),
                        safety_anomaly: 0.0,
                        goal_stakes_urgency: 0.35,
                        epistemic_info_gain: 1.0 - post_conf,
                        coherence_backlog: self.world.snapshot().open_contradiction_count() as f64
                            * 0.2,
                    },
                    now_tick,
                    self.priors.intrinsic_curiosity_weight,
                );
            }
            SignalPayload::Attributes(map) => {
                let eid = EntityId::new(format!("attr-{}", obs.modality_channel));
                let mut attrs = BTreeMap::new();
                let mut feats: FeatureMap = BTreeMap::new();
                let mut unknown_keys = 0usize;
                for (k, val) in map {
                    match val.as_known() {
                        Ok(num) if num.is_finite() => {
                            attrs.insert(k.clone(), format!("{}", num));
                            feats.insert(k.clone(), ultron_contracts::FeatureValue::Num(*num));
                        }
                        _ => {
                            unknown_keys += 1;
                            attrs.insert(k.clone(), "UNKNOWN".to_string());
                        }
                    }
                }
                let existing_protected = status == EpistemicStatus::Hypothesis
                    && self.world.entity(&eid).is_some_and(|e| {
                        matches!(e.status, EpistemicStatus::Observed | EpistemicStatus::Verified)
                    });
                if existing_protected {
                    let fault = HealthFault {
                        subsystem: format!(
                            "boundary:{}:{}",
                            obs.body_identity.as_str(),
                            obs.modality_channel
                        ),
                        severity: FaultSeverity::Warning,
                        code: "DEGRADED_READING_IGNORED_ANTI_REGRESSION".to_string(),
                        detail: format!(
                            "degraded attribute observation {} did not overwrite grounded entity {}",
                            obs.observation_id.as_str(),
                            eid.as_str()
                        ),
                        tick: now_tick,
                    };
                    faults.push(fault.clone());
                    emitted.push(self.stamp(now_tick, KernelEvent::FaultRecorded(fault)));
                } else {
                    let evs = self.world.commit_entity_with_unknown(
                        self.next_seq,
                        obs.monotonic_capture_clock,
                        eid.clone(),
                        WorldStratum::ExternalEnvironment,
                        obs.modality_channel.clone(),
                        attrs,
                        feats,
                        status,
                        obs_conf,
                        obs_conf_is_unknown,
                        ProvenanceId::new(obs.observation_id.as_str()),
                        Some(format!("{}:{}", obs.body_identity.as_str(), obs.modality_channel)),
                        0.05,
                        high_stakes,
                    )?;
                    let mut last_seq = None;
                    for ev in evs {
                        let s = self.stamp(now_tick, ev);
                        last_seq = Some(s.seq);
                        emitted.push(s);
                    }
                    if let Some(seq) = last_seq {
                        self.world.sync_cursor(seq, now_tick);
                    }
                }
                self.attention.submit(
                    CognitiveRef::Entity(eid),
                    AttentionDrivers {
                        prediction_error_or_contradiction: 0.2,
                        safety_anomaly: 0.0,
                        goal_stakes_urgency: 0.3,
                        epistemic_info_gain: if unknown_keys > 0 { 0.85 } else { 0.30 },
                        coherence_backlog: 0.1,
                    },
                    now_tick,
                    self.priors.intrinsic_curiosity_weight,
                );
            }
            SignalPayload::SurfaceTokens(tokens) => {
                let snap = self.world.snapshot();
                for tok in tokens {
                    let m = construct_meaning_with_lexicon(
                        obs.observation_id.clone(),
                        tok,
                        None,
                        None,
                        &focus_entities,
                        &snap,
                        &active_goals,
                        Some(&self.lexicon),
                        obs.measurement_confidence,
                        self.priors.min_grounding_score,
                        self.priors.ambiguity_margin,
                    );
                    if m.needs_clarification {
                        outbound_comm = Some(build_outbound_spec(
                            OutboundCommKind::ClarifyAmbiguity,
                            Vec::new(),
                            m.ambiguity_reasons.clone(),
                            Vec::new(),
                            Some(format!("Clarify referent for '{}'", tok)),
                        ));
                    }
                    meanings.push(m);
                }
            }
            SignalPayload::TransducedText { surface_text, .. } => {
                let snap = self.world.snapshot();
                let toks = tokenize_surface(surface_text);
                if toks.is_empty() {
                    let m = construct_meaning_with_lexicon(
                        obs.observation_id.clone(),
                        surface_text,
                        None,
                        None,
                        &focus_entities,
                        &snap,
                        &active_goals,
                        Some(&self.lexicon),
                        obs.measurement_confidence,
                        self.priors.min_grounding_score,
                        self.priors.ambiguity_margin,
                    );
                    if m.needs_clarification {
                        outbound_comm = Some(build_outbound_spec(
                            OutboundCommKind::ClarifyAmbiguity,
                            Vec::new(),
                            m.ambiguity_reasons.clone(),
                            Vec::new(),
                            Some(format!("Clarify meaning of '{}'", surface_text)),
                        ));
                    }
                    meanings.push(m);
                } else {
                    for tok in toks {
                        let m = construct_meaning_with_lexicon(
                            obs.observation_id.clone(),
                            &tok,
                            None,
                            None,
                            &focus_entities,
                            &snap,
                            &active_goals,
                            Some(&self.lexicon),
                            obs.measurement_confidence,
                            self.priors.min_grounding_score,
                            self.priors.ambiguity_margin,
                        );
                        if m.needs_clarification && outbound_comm.is_none() {
                            outbound_comm = Some(build_outbound_spec(
                                OutboundCommKind::ClarifyAmbiguity,
                                Vec::new(),
                                m.ambiguity_reasons.clone(),
                                Vec::new(),
                                Some(format!("Clarify meaning of '{}'", tok)),
                            ));
                        }
                        meanings.push(m);
                    }
                }
            }
            SignalPayload::AbsentSignal { reason } => {
                let fault = HealthFault {
                    subsystem: obs.modality_channel.clone(),
                    severity: FaultSeverity::Warning,
                    code: "ABSENT_SIGNAL".to_string(),
                    detail: reason.clone(),
                    tick: now_tick,
                };
                faults.push(fault.clone());
                emitted.push(self.stamp(now_tick, KernelEvent::FaultRecorded(fault)));
            }
        }

        let keep_safe_hold = self.last_awareness_mode == AwarenessMode::SafeHold
            || self.world.snapshot().has_high_stakes_pause()
            || matches!(obs.channel_health, ChannelHealth::Unavailable)
            || matches!(obs.raw_difference_payload, SignalPayload::AbsentSignal { .. });
        let (mode, note) = if keep_safe_hold {
            (AwarenessMode::SafeHold, "observation_safe_hold")
        } else {
            (AwarenessMode::ActiveInteractive, "observation_integrated")
        };
        let (mind_frame, conscious_state) = if run_tick_maintenance_and_awareness {
            self.build_awareness(now_tick, mode, note)
        } else {
            (
                MindFrame::empty(now_tick, self.world.current_seq()),
                ConsciousState::synthesize(
                    self.self_locus.id().clone(),
                    now_tick,
                    mode,
                    Vec::new(),
                    0.0,
                    if keep_safe_hold { 0.9 } else { 0.3 },
                    0,
                    note.to_string(),
                ),
            )
        };

        Ok(StepOutput {
            emitted_events: emitted,
            outbound_intents: Vec::new(),
            outbound_comm,
            faults,
            mind_frame,
            conscious_state,
            constructed_meanings: meanings,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn commit_world_entity(
        &mut self,
        tick: MonotonicTick,
        entity_id: EntityId,
        stratum: WorldStratum,
        label: String,
        attributes: BTreeMap<String, String>,
        status: EpistemicStatus,
        confidence: Reliability,
        provenance: ProvenanceId,
        staleness_rate_per_tick: f64,
        high_stakes: bool,
    ) -> Result<Vec<StampedEvent>, KernelError> {
        self.commit_world_entity_with_features(
            tick,
            entity_id,
            stratum,
            label,
            attributes,
            BTreeMap::new(),
            status,
            confidence,
            provenance,
            None,
            staleness_rate_per_tick,
            high_stakes,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn commit_world_entity_with_features(
        &mut self,
        tick: MonotonicTick,
        entity_id: EntityId,
        stratum: WorldStratum,
        label: String,
        attributes: BTreeMap<String, String>,
        features: FeatureMap,
        status: EpistemicStatus,
        confidence: Reliability,
        provenance: ProvenanceId,
        source_id: Option<String>,
        staleness_rate_per_tick: f64,
        high_stakes: bool,
    ) -> Result<Vec<StampedEvent>, KernelError> {
        let evs = self.world.commit_entity(
            self.next_seq,
            tick,
            entity_id.clone(),
            stratum,
            label,
            attributes,
            features,
            status,
            confidence,
            provenance,
            source_id,
            staleness_rate_per_tick,
            high_stakes,
        )?;
        let mut saw_contradiction = false;
        let mut last_seq = None;
        let mut out = Vec::with_capacity(evs.len());
        for ev in evs {
            if matches!(ev, KernelEvent::ContradictionOpened(_)) {
                saw_contradiction = true;
            }
            let s = self.stamp(tick, ev);
            last_seq = Some(s.seq);
            out.push(s);
        }
        if let Some(seq) = last_seq {
            self.world.sync_cursor(seq, tick);
        }
        if saw_contradiction {
            let ret_evs = self.world.retract_belief_cascade(
                self.next_seq,
                tick,
                &entity_id,
                "auto_contradiction_tms_cascade",
            );
            let mut ret_last_seq = None;
            for rev in ret_evs {
                let s = self.stamp(tick, rev);
                ret_last_seq = Some(s.seq);
                out.push(s);
            }
            if let Some(seq) = ret_last_seq {
                self.world.sync_cursor(seq, tick);
            }
            let mut local_faults = Vec::new();
            self.auto_resolve_multi_claim_contradictions(
                tick,
                &entity_id,
                &mut out,
                &mut local_faults,
            )?;
        }
        Ok(out)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn commit_world_relation(
        &mut self,
        tick: MonotonicTick,
        relation_id: RelationId,
        stratum: WorldStratum,
        from_entity: EntityId,
        predicate: String,
        to_entity: EntityId,
        is_causal: bool,
        status: EpistemicStatus,
        confidence: Reliability,
        provenance: ProvenanceId,
    ) -> Result<StampedEvent, KernelError> {
        let ev = self.world.commit_relation(
            self.next_seq,
            tick,
            relation_id,
            stratum,
            from_entity,
            predicate,
            to_entity,
            is_causal,
            status,
            confidence,
            provenance,
        )?;
        Ok(self.stamp(tick, ev))
    }

    pub fn resolve_contradiction(
        &mut self,
        tick: MonotonicTick,
        contradiction_id: &str,
        winning_is_incoming: bool,
        rationale: String,
    ) -> Result<StampedEvent, KernelError> {
        let ev = self.world.resolve_contradiction(
            self.next_seq,
            tick,
            contradiction_id,
            winning_is_incoming,
            rationale,
        )?;
        Ok(self.stamp(tick, ev))
    }

    pub fn update_identity_component(
        &mut self,
        tick: MonotonicTick,
        component: IdentityComponentKind,
        key: String,
        value: String,
        evidence_count: u32,
        confidence: Reliability,
        provenance: ProvenanceId,
    ) -> Result<StampedEvent, KernelError> {
        guard_constitutional_lock(&key)?;
        let is_core = matches!(
            component,
            IdentityComponentKind::CoreCommitment
                | IdentityComponentKind::AutobiographicalContinuity
        );
        if is_core && self.creator_auth.is_configured() {
            return Err(KernelError::IdentityDriftBlocked(
                "core identity update requires HMAC authentication when creator secret is configured"
                    .to_string(),
            ));
        }
        let ev = self.identity.update_component(
            component,
            key,
            value,
            evidence_count,
            confidence,
            provenance,
            self.priors.identity_max_single_step_drift,
            self.priors.identity_min_evidence_episodes,
        )?;
        Ok(self.stamp(tick, ev))
    }

    /// Pure Language inbound gate: external claims enter STRICTLY as `Hypothesis`.
    pub fn ingest_language_candidate(
        &mut self,
        tick: MonotonicTick,
        inbound: &LanguageInboundCandidate,
    ) -> Result<StepOutput, KernelError> {
        let mut emitted = Vec::new();
        let mut meanings = Vec::new();
        let prep = prepare_inbound_for_mind(inbound);
        let snap = self.world.snapshot();
        let active_goals = self.goals.active_summaries();
        let mut focus_entities: Vec<EntityId> =
            self.dialogue.recent_referents("external_partner", 4);
        for eid in snap.entities.keys().take(8) {
            if !focus_entities.contains(eid) && focus_entities.len() < 8 {
                focus_entities.push(eid.clone());
            }
        }

        for tok in &prep.candidate_tokens {
            meanings.push(construct_meaning_with_lexicon(
                inbound.source_observation.clone(),
                tok,
                None,
                None,
                &focus_entities,
                &snap,
                &active_goals,
                Some(&self.lexicon),
                prep.encoding_confidence,
                self.priors.min_grounding_score,
                self.priors.ambiguity_margin,
            ));
        }

        // Match zero-LLM learned `effect:<spec>` bindings via indexed lookup (no O(tokens * MAX_PAIRS) scan).
        // Gate strictly on non-zero calibrated confidence so Unknown / ultra-low STT never proposes actions!
        let stt_conf_sufficient = match prep.encoding_confidence {
            ReliabilityOrUnknown::Calibrated(r) => r.get() >= 0.35,
            ReliabilityOrUnknown::Unknown => false,
        };
        let mut matched_effects: alloc::collections::BTreeMap<String, (f64, EpistemicStatus)> =
            alloc::collections::BTreeMap::new();
        let mut grounded_entities_lex: Vec<(String, f64, EpistemicStatus)> = Vec::new();
        let mut grounded_predicates_lex: Vec<(FeaturePredicate, f64, EpistemicStatus)> = Vec::new();
        let mut feature_conflict_keys: Vec<String> = Vec::new();
        if stt_conf_sufficient {
            let mut negate_next = false;
            for tok in &prep.candidate_tokens {
                let norm = crate::lexicon::normalize_token(tok);
                if norm.is_empty() {
                    continue;
                }
                let mut token_was_negator = false;
                let mut token_best_ent: Option<(String, f64, EpistemicStatus)> = None;
                let mut token_feats: Vec<(FeaturePredicate, f64, EpistemicStatus, bool)> = Vec::new();
                for b in self.lexicon.bindings_for_token(&norm) {
                    if b.conditional_prob >= 0.40 && b.status != EpistemicStatus::Contradicted {
                        if b.target_key == "op:negate" {
                            token_was_negator = true;
                        } else if let Some(spec) = b.target_key.strip_prefix("effect:") {
                            let spec = spec.trim();
                            if !spec.is_empty() {
                                let w = b.confidence.get();
                                match matched_effects.get(spec) {
                                    Some((prev_w, _)) if *prev_w >= w => {}
                                    _ => {
                                        matched_effects.insert(spec.to_string(), (w, b.status));
                                    }
                                }
                            }
                        } else if let Some(eid) = b.target_key.strip_prefix("ent:") {
                            let eid = eid.trim();
                            if !eid.is_empty() {
                                let w = b.confidence.get();
                                if token_best_ent.as_ref().is_none_or(|(_, pw, _)| w > *pw) {
                                    token_best_ent = Some((eid.to_string(), w, b.status));
                                }
                            }
                        } else if let Some(mut pred) =
                            FeaturePredicate::from_lexicon_target_key(&b.target_key)
                        {
                            let was_neg = negate_next;
                            if was_neg {
                                pred = pred.negate();
                            }
                            token_feats.push((pred, b.confidence.get(), b.status, was_neg));
                        }
                    }
                }
                let best_feat_conf = token_feats
                    .iter()
                    .map(|(_, w, _, _)| *w)
                    .fold(0.0f64, f64::max);
                if let Some((eid, ew, est)) = token_best_ent {
                    if !grounded_entities_lex.iter().any(|(e, _, _)| e == &eid) {
                        grounded_entities_lex.push((eid, ew, est));
                    }
                    if !negate_next && ew + 1e-6 >= best_feat_conf {
                        token_feats.clear();
                    }
                }
                if token_was_negator {
                    negate_next = !negate_next;
                } else if !token_feats.is_empty() {
                    negate_next = false;
                    for (pred, conf_w, st, _was_neg) in token_feats {
                        if let Some((existing, _, _)) = grounded_predicates_lex
                            .iter()
                            .find(|(p, _, _)| p.key() == pred.key())
                        {
                            if existing.canonical_string() != pred.canonical_string()
                                && !feature_conflict_keys.iter().any(|k| k == pred.key())
                            {
                                feature_conflict_keys.push(pred.key().to_string());
                            }
                        } else {
                            grounded_predicates_lex.push((pred, conf_w, st));
                        }
                    }
                }
            }
            for prop in &inbound.candidate_propositions {
                if let Some(ref eff) = prop.requested_effect_hint {
                    let spec = eff.trim();
                    if !spec.is_empty() {
                        matched_effects
                            .entry(spec.to_string())
                            .or_insert((0.0, EpistemicStatus::Hypothesis));
                    }
                }
            }
        }
        let mut effect_caveats = Vec::new();
        if !prep.is_question
            && stt_conf_sufficient
            && prep.ambiguity_markers.is_empty()
            && matched_effects.len() <= 1
        {
            if !feature_conflict_keys.is_empty() {
                effect_caveats.push(alloc::format!(
                    "ambiguous_feature_candidates:{}",
                    feature_conflict_keys.join("|")
                ));
            } else if grounded_entities_lex.len() > 1 && !grounded_predicates_lex.is_empty() {
                let ents: Vec<&str> = grounded_entities_lex
                    .iter()
                    .map(|(e, _, _)| e.as_str())
                    .collect();
                effect_caveats.push(alloc::format!(
                    "ambiguous_entity_referents:{}",
                    ents.join("|")
                ));
            } else if !grounded_predicates_lex.is_empty() {
                let target_ent = grounded_entities_lex.first().map(|(e, _, _)| e.clone());
                let ent_reality_ok = grounded_entities_lex.first().is_none_or(|(_, _, st)| {
                    matches!(st, EpistemicStatus::Observed | EpistemicStatus::Verified)
                });
                let all_reality_grounded = ent_reality_ok
                    && grounded_predicates_lex.iter().all(|(_, _, st)| {
                        matches!(st, EpistemicStatus::Observed | EpistemicStatus::Verified)
                    });
                let criteria_str = grounded_predicates_lex
                    .iter()
                    .map(|(p, _, _)| {
                        GoalCriterion {
                            entity_id: target_ent.clone(),
                            predicate: p.clone(),
                        }
                        .encode_clause()
                    })
                    .collect::<Vec<_>>()
                    .join(" && ");
                let gid = GoalId::new(alloc::format!(
                    "lang-goal-{}",
                    inbound.source_observation.as_str()
                ));
                if self.goals.get(&gid).is_none() {
                    if let Ok(pev) = self.goals.propose(
                        gid.clone(),
                        GoalOrigin::ExtrinsicDirective,
                        alloc::format!("Grounded directive: {}", prep.surface_text),
                        "Symbolically grounded task frame from inbound utterance".to_string(),
                        criteria_str,
                        Vec::new(),
                        alloc::format!("source_observation:{}", inbound.source_observation.as_str()),
                    ) {
                        emitted.push(self.stamp(tick, pev));
                        if all_reality_grounded && !snap.has_high_stakes_pause() {
                            if let Ok(aev) = self.goals.transition(
                                &gid,
                                GoalState::Active,
                                "reality_grounded_lexicon_task_frame".to_string(),
                                None,
                            ) {
                                emitted.push(self.stamp(tick, aev));
                                effect_caveats
                                    .push(alloc::format!("activated_goal:{}", gid.as_str()));
                            }
                        } else {
                            effect_caveats.push(alloc::format!("proposed_goal:{}", gid.as_str()));
                        }
                    }
                }
            }
        }
        let effect_question = if matched_effects.len() == 1 {
            let (spec, (_w, st)) = matched_effects.iter().next().unwrap();
            effect_caveats.push(alloc::format!("proposed_effect:{}", spec));
            effect_caveats.push(alloc::format!("lexicon_status:{:?}", st));
            alloc::format!(
                "Recorded as unverified Hypothesis; matched taught effect '{}' (status {:?}) awaiting operator verification/confirmation.",
                spec, st
            )
        } else if matched_effects.len() > 1 {
            let keys: Vec<&str> = matched_effects.keys().map(|s| s.as_str()).collect();
            let joined = keys.join("|");
            effect_caveats.push(alloc::format!("ambiguous_effect_candidates:{}", joined));
            alloc::format!(
                "Recorded as unverified Hypothesis; multiple taught effects matched ({}) — please clarify.",
                joined
            )
        } else {
            "Recorded as unverified Hypothesis pending evidence.".to_string()
        };

        let outbound_comm = if prep.treat_as_unverified_hypothesis {
            self.hypothesis_counter = self.hypothesis_counter.saturating_add(1);
            let hid = HypothesisId::new(format!("hyp-{}", self.hypothesis_counter));
            // Never coerce `Unknown` -> 0.25 or inflate low STT up to a 0.05 floor (`docs/06 §3`, Law 18)!
            let conf = match prep.encoding_confidence {
                ReliabilityOrUnknown::Calibrated(r) => {
                    Reliability::new(safe_clamp(r.get() * 0.5, 0.0, 0.49, 0.0))
                        .unwrap_or(Reliability::ZERO)
                }
                ReliabilityOrUnknown::Unknown => Reliability::ZERO,
            };
            let ev = self.world.record_hypothesis(
                self.next_seq,
                tick,
                hid,
                prep.surface_text.clone(),
                WorldStratum::InternalEpistemicIntentional,
                conf,
                ProvenanceId::new(inbound.source_observation.as_str()),
                true,
            )?;
            emitted.push(self.stamp(tick, ev));
            Some(build_outbound_spec(
                OutboundCommKind::AskVerification,
                alloc::vec![GroundedAssertion {
                    statement: prep.surface_text,
                    status: EpistemicStatus::Hypothesis,
                    confidence: ReliabilityOrUnknown::Calibrated(conf),
                    provenance_refs: alloc::vec![inbound.source_observation.as_str().to_string()],
                }],
                Vec::new(),
                effect_caveats,
                Some(effect_question),
            ))
        } else if meanings.iter().any(|m| m.needs_clarification)
            || !prep.ambiguity_markers.is_empty()
        {
            Some(build_outbound_spec(
                OutboundCommKind::ClarifyAmbiguity,
                Vec::new(),
                prep.ambiguity_markers,
                effect_caveats,
                Some("Input is ambiguous; please clarify referent or intent.".to_string()),
            ))
        } else {
            None
        };

        let open_clr_id = outbound_comm.as_ref().map(|oc| {
            format!("clr-{:?}-{}", oc.intent_kind, inbound.source_observation.as_str())
        });
        let grounded_refs: Vec<EntityId> = meanings
            .iter()
            .flat_map(|m| m.grounded_entities.iter().cloned())
            .collect();
        let turn_ev = self.dialogue.record_turn(
            "external_partner".to_string(),
            grounded_refs,
            open_clr_id.clone(),
            None,
            None,
            tick,
        );
        emitted.push(self.stamp(tick, turn_ev));
        if prep.treat_as_unverified_hypothesis && stt_conf_sufficient {
            if let ReliabilityOrUnknown::Calibrated(tom_conf) = prep.encoding_confidence {
                if let Some(tom_ev) = self.tom.record_agent_belief(
                    "external_partner",
                    format!("claim:{}", inbound.source_observation.as_str()),
                    Some(FeatureValue::Cat(inbound.surface_text.clone())),
                    EpistemicStatus::Hypothesis,
                    tom_conf,
                    tick,
                ) {
                    emitted.push(self.stamp(tick, tom_ev));
                }
            }
        }

        let (mind_frame, conscious_state) = self.build_awareness(
            tick,
            AwarenessMode::ActiveInteractive,
            "language_candidate_processed",
        );

        Ok(StepOutput {
            emitted_events: emitted,
            outbound_intents: Vec::new(),
            outbound_comm,
            faults: Vec::new(),
            mind_frame,
            conscious_state,
            constructed_meanings: meanings,
        })
    }

    pub fn propose_goal(
        &mut self,
        tick: MonotonicTick,
        goal_id: GoalId,
        origin: GoalOrigin,
        summary: String,
        why_matters: String,
        success_criteria: String,
        preconditions: Vec<String>,
        rationale: String,
    ) -> Result<StampedEvent, KernelError> {
        let ev = self.goals.propose(
            goal_id,
            origin,
            summary,
            why_matters,
            success_criteria,
            preconditions,
            rationale,
        )?;
        Ok(self.stamp(tick, ev))
    }

    /// Evaluates machine-checkable `GoalCriterion` clauses strictly against grounded
    /// (`Observed` / `Verified`) entities in `SingleWorld`, returning the freshest corroborating
    /// `ObservationId` iff EVERY clause holds (`docs/04 §2.2`).
    pub fn evaluate_goal_criteria_in_world(
        snap: &WorldSnapshot,
        criteria: &[GoalCriterion],
    ) -> Option<ObservationId> {
        if criteria.is_empty() {
            return None;
        }
        let mut best_obs: Option<(u64, ObservationId)> = None;
        for crit in criteria {
            if let Some(ref eid_str) = crit.entity_id {
                let ent = snap.entities.get(&EntityId::new(eid_str.as_str()))?;
                if !matches!(
                    ent.status,
                    EpistemicStatus::Observed | EpistemicStatus::Verified
                ) {
                    return None;
                }
                if crit.predicate.evaluate(&ent.features) != Some(true) {
                    return None;
                }
                let obs = ObservationId::new(ent.provenance.as_str());
                if best_obs
                    .as_ref()
                    .is_none_or(|(t, _)| ent.last_observed_tick.0 >= *t)
                {
                    best_obs = Some((ent.last_observed_tick.0, obs));
                }
            } else {
                let key = crit.predicate.key();
                let mut freshest_tick: Option<u64> = None;
                for ent in snap.entities.values() {
                    if matches!(
                        ent.status,
                        EpistemicStatus::Observed | EpistemicStatus::Verified
                    ) && ent.features.contains_key(key)
                    {
                        freshest_tick = Some(
                            freshest_tick
                                .map(|t| t.max(ent.last_observed_tick.0))
                                .unwrap_or(ent.last_observed_tick.0),
                        );
                    }
                }
                let max_t = freshest_tick?;
                let mut any_match = false;
                for ent in snap.entities.values() {
                    if matches!(
                        ent.status,
                        EpistemicStatus::Observed | EpistemicStatus::Verified
                    ) && ent.last_observed_tick.0 == max_t
                        && ent.features.contains_key(key)
                    {
                        if crit.predicate.evaluate(&ent.features) != Some(true) {
                            return None;
                        }
                        any_match = true;
                        let obs = ObservationId::new(ent.provenance.as_str());
                        if best_obs.as_ref().is_none_or(|(t, _)| max_t >= *t) {
                            best_obs = Some((max_t, obs));
                        }
                    }
                }
                if !any_match {
                    return None;
                }
            }
        }
        best_obs.map(|(_, obs)| obs)
    }

    /// Populates typed target parameters (`x`, `y`, `coords_physical`, `entity_id`) from grounded
    /// World observations strictly when real observed coordinates exist (zero fabricated defaults!).
    fn attach_grounded_target_parameters(
        cand: &mut ActionCandidate,
        current_features: &FeatureMap,
        snap: &WorldSnapshot,
    ) {
        if let (Some(x), Some(y)) = (
            current_features
                .get("target_x")
                .and_then(FeatureValue::as_num),
            current_features
                .get("target_y")
                .and_then(FeatureValue::as_num),
        ) {
            cand.push_parameter("x", &alloc::format!("{:.2}", x));
            cand.push_parameter("y", &alloc::format!("{:.2}", y));
            if let Some(phys) = current_features
                .get("coords_physical")
                .and_then(FeatureValue::as_bool)
            {
                cand.push_parameter("coords_physical", if phys { "true" } else { "false" });
            }
            return;
        }
        let frame_w = current_features
            .get("frame_width")
            .or_else(|| current_features.get("width"))
            .and_then(FeatureValue::as_num)
            .filter(|w| *w > 1.0);
        let frame_h = current_features
            .get("frame_height")
            .or_else(|| current_features.get("height"))
            .and_then(FeatureValue::as_num)
            .filter(|h| *h > 1.0);
        if let Some(track) = snap
            .entities
            .values()
            .filter(|e| {
                e.id.as_str().starts_with("vis_track:")
                    && matches!(
                        e.status,
                        EpistemicStatus::Observed | EpistemicStatus::Verified
                    )
            })
            .max_by(|a, b| {
                a.last_observed_tick
                    .0
                    .cmp(&b.last_observed_tick.0)
                    .then_with(|| a.confidence.get().total_cmp(&b.confidence.get()))
            })
        {
            if let (Some(cx), Some(cy)) = (
                track.features.get("center_x").and_then(FeatureValue::as_num),
                track.features.get("center_y").and_then(FeatureValue::as_num),
            ) {
                if (0.0..=1.0).contains(&cx) && (0.0..=1.0).contains(&cy) {
                    if let (Some(fw), Some(fh)) = (frame_w, frame_h) {
                        cand.push_parameter("x", &alloc::format!("{:.2}", cx * fw));
                        cand.push_parameter("y", &alloc::format!("{:.2}", cy * fh));
                        cand.push_parameter("coords_physical", "true");
                        cand.push_parameter("entity_id", track.id.as_str());
                    }
                } else {
                    cand.push_parameter("x", &alloc::format!("{:.2}", cx));
                    cand.push_parameter("y", &alloc::format!("{:.2}", cy));
                    cand.push_parameter("entity_id", track.id.as_str());
                }
            }
        }
    }

    pub fn transition_goal(
        &mut self,
        tick: MonotonicTick,
        goal_id: &GoalId,
        next_state: GoalState,
        rationale: String,
        verified_by_observation: Option<ObservationId>,
    ) -> Result<StampedEvent, KernelError> {
        if next_state == GoalState::Achieved {
            let reference = verified_by_observation.as_ref().ok_or_else(|| {
                KernelError::IllegalEpistemicTransition(
                    "goal completion needs observed evidence".into(),
                )
            })?;
            let snap = self.world.snapshot();
            let observed = snap.entities.values().any(|entity| {
                entity.provenance.as_str() == reference.as_str()
                    && matches!(
                        entity.status,
                        EpistemicStatus::Observed | EpistemicStatus::Verified
                    )
                    && entity.last_observed_tick <= tick
            });
            if !observed {
                return Err(KernelError::IllegalEpistemicTransition(
                    "completion evidence is absent, stale, contradicted or unverified".into(),
                ));
            }
            if let Some(goal_rec) = self.goals.get(goal_id) {
                let criteria = GoalCriterion::parse_criteria(&goal_rec.success_criteria);
                if !criteria.is_empty()
                    && Self::evaluate_goal_criteria_in_world(&snap, &criteria).is_none()
                {
                    return Err(KernelError::IllegalEpistemicTransition(
                        "goal success_criteria predicates do not hold in grounded World".into(),
                    ));
                }
            }
        }
        let ev = self
            .goals
            .transition(goal_id, next_state, rationale, verified_by_observation)?;
        Ok(self.stamp(tick, ev))
    }

    /// Runs multi-step bounded beam planning strictly from learned principles (`docs/04 §1.2`).
    pub fn plan_goal_multi_step(
        &self,
        initial_features: &FeatureMap,
        available_actions: &[String],
        goal_predicates: &[FeaturePredicate],
        max_depth: usize,
        beam_width: usize,
        max_expanded_nodes: usize,
        hop_decay_rate: f64,
    ) -> Option<MultiStepPlan> {
        plan_multi_step(
            initial_features,
            available_actions,
            goal_predicates,
            &self.knowledge,
            max_depth,
            beam_width,
            max_expanded_nodes,
            hop_decay_rate,
        )
    }

    /// Prediction -> Tier-1/Tier-2 Value (with VoI) -> Anytime Calibrated Decision.
    #[allow(clippy::too_many_arguments)]
    pub fn deliberate_and_decide(
        &mut self,
        tick: MonotonicTick,
        parent_goal: Option<GoalId>,
        domain_key: &str,
        candidates: &[ActionCandidate],
        ambiguity_requires_clarification: bool,
        deliberation_budget_exhausted: bool,
        max_horizon_depth: u32,
        depth_decay_rate: f64,
    ) -> (DecisionOutput, StepOutput) {
        self.deliberate_and_decide_with_plan(
            tick,
            parent_goal,
            domain_key,
            candidates,
            ambiguity_requires_clarification,
            deliberation_budget_exhausted,
            max_horizon_depth,
            depth_decay_rate,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn deliberate_and_decide_with_plan(
        &mut self,
        tick: MonotonicTick,
        parent_goal: Option<GoalId>,
        domain_key: &str,
        candidates: &[ActionCandidate],
        ambiguity_requires_clarification: bool,
        deliberation_budget_exhausted: bool,
        max_horizon_depth: u32,
        depth_decay_rate: f64,
        planned_action: Option<&str>,
    ) -> (DecisionOutput, StepOutput) {
        let snap = self.world.snapshot();
        let has_high_stakes_ctr = snap.has_high_stakes_pause();
        let goal_plan_active = planned_action.is_some();

        let mut evaluated = Vec::with_capacity(candidates.len());
        for cand in candidates {
            let is_goal_plan_step = planned_action == Some(cand.action_name.as_str());
            let traj: PredictedTrajectory = rollout_candidate_with_goal(
                cand,
                &snap,
                &self.knowledge,
                max_horizon_depth,
                depth_decay_rate,
                is_goal_plan_step,
                goal_plan_active,
            );
            let val = evaluate_candidate(
                cand,
                &traj,
                has_high_stakes_ctr,
                self.priors.intrinsic_curiosity_weight,
            );
            evaluated.push((cand.clone(), traj, val));
        }

        // Exact multi-objective Pareto front pre-filter over Tier-1 passing candidates
        // (preserving Tier-1 rejected items so their exact rejection reasons remain logged!).
        let tier1_ok_indices: Vec<usize> = evaluated
            .iter()
            .enumerate()
            .filter(|(_, (_, _, v))| v.tier_one_passed)
            .map(|(i, _)| i)
            .collect();
        let mut pareto_rejected: Vec<(String, String)> = Vec::new();
        let filtered_evaluated = if tier1_ok_indices.len() >= 2 {
            let objs: Vec<CandidateObjectives> = tier1_ok_indices
                .iter()
                .map(|&i| {
                    let (c, t, v) = &evaluated[i];
                    CandidateObjectives {
                        action_name: c.action_name.clone(),
                        goal_progress: t.expected_goal_progress,
                        info_gain: t.expected_info_gain,
                        safety_margin: safe_clamp(1.0 - v.uncertainty_weighted_risk, 0.0, 1.0, 0.0),
                        efficiency: safe_clamp(1.0 - c.estimated_effort, 0.0, 1.0, 0.0),
                    }
                })
                .collect();
            let front = compute_pareto_front(&objs);
            let mut keep = Vec::with_capacity(evaluated.len());
            for (i, triple) in evaluated.into_iter().enumerate() {
                if !triple.2.tier_one_passed {
                    keep.push(triple);
                } else if let Some(pos) = tier1_ok_indices.iter().position(|&idx| idx == i) {
                    if front.contains(&pos) {
                        keep.push(triple);
                    } else {
                        pareto_rejected.push((
                            triple.0.action_name,
                            "dominated_by_pareto_front".to_string(),
                        ));
                    }
                }
            }
            keep
        } else {
            evaluated
        };

        let commit_floor = self
            .metacognition
            .adjusted_commit_floor(domain_key, self.priors.autonomous_commit_confidence_floor);
        let mut decision_out = self.decision.decide_with_body_resolver(
            tick,
            parent_goal,
            &filtered_evaluated,
            commit_floor,
            ambiguity_requires_clarification,
            deliberation_budget_exhausted,
            |candidate| {
                let (_params, _pre, explicit_body) =
                    candidate.extract_parameters_and_preconditions();
                let body_hint = explicit_body.or_else(|| {
                    snap.bodies
                        .contains_key(&ultron_contracts::BodyId::new(
                            candidate.target_summary.as_str(),
                        ))
                        .then(|| candidate.target_summary.clone())
                });
                match candidate.required_primitive.as_deref() {
                    Some(primitive) => {
                        if let Some(ref hint) = body_hint {
                            if let Some(b) = snap.ready_bodies().into_iter().find(|body| {
                                body.body_id.as_str() == hint
                                    && body.primitives.iter().any(|p| p == primitive)
                            }) {
                                return Some(b.body_id.clone());
                            }
                        }
                        snap.ready_bodies()
                            .into_iter()
                            .find(|body| body.primitives.iter().any(|p| p == primitive))
                            .map(|body| body.body_id.clone())
                    }
                    None => body_hint.and_then(|hint| {
                        snap.ready_bodies()
                            .into_iter()
                            .find(|body| body.body_id.as_str() == hint)
                            .map(|body| body.body_id.clone())
                    }),
                }
            },
        );
        if !pareto_rejected.is_empty() {
            self.decision.append_rejected_alternatives(
                decision_out.chosen_intent.as_ref().map(|i| &i.intent_id),
                &pareto_rejected,
            );
            decision_out
                .rejected_alternatives
                .extend(pareto_rejected.iter().cloned());
            if let KernelEvent::DecisionCommitted(ref mut dev) = decision_out.event {
                dev.rejected_alternatives
                    .extend(pareto_rejected.iter().cloned());
            }
        }

        let emitted = alloc::vec![self.stamp(tick, decision_out.event.clone())];
        let mut outbound_intents = Vec::new();
        if let Some(intent) = &decision_out.chosen_intent {
            outbound_intents.push(intent.clone());
        }

        let mode = match decision_out.regime {
            DecisionRegime::SafeHoldOrAbort => AwarenessMode::SafeHold,
            _ => AwarenessMode::FocusedDeliberation,
        };
        let (mind_frame, conscious_state) =
            self.build_awareness(tick, mode, "deliberation_completed");

        let outbound_comm = match decision_out.regime {
            DecisionRegime::ClarifyOrInquire => Some(build_outbound_spec(
                OutboundCommKind::ClarifyAmbiguity,
                Vec::new(),
                alloc::vec![decision_out.rationale.clone()],
                Vec::new(),
                Some("Please clarify before I act.".to_string()),
            )),
            DecisionRegime::SafeHoldOrAbort => Some(build_outbound_spec(
                OutboundCommKind::RefuseSafeHold,
                Vec::new(),
                alloc::vec![decision_out.rationale.clone()],
                Vec::new(),
                None,
            )),
            _ => None,
        };

        (
            decision_out,
            StepOutput {
                emitted_events: emitted,
                outbound_intents,
                outbound_comm,
                faults: Vec::new(),
                mind_frame,
                conscious_state,
                constructed_meanings: Vec::new(),
            },
        )
    }

    /// Public zero-hint causal learning entry: feeds raw structural features + observed
    /// outcome from a real `ActionOutcomeReport` or passive observation into exact
    /// Shannon-IG contrastive induction, Brier/ECE calibration, and drift detection!
    #[allow(clippy::too_many_arguments)]
    pub fn record_causal_experience(
        &mut self,
        tick: MonotonicTick,
        domain_key: &str,
        action: &str,
        observed_features: FeatureMap,
        predicted_outcome: Option<&str>,
        observed_outcome: Option<&str>,
        effect_deltas: Vec<FeatureEffect>,
        stated_confidence: ReliabilityOrUnknown,
        channel_health: ChannelHealth,
        is_intervention: bool,
        provenance: ProvenanceId,
    ) -> Vec<StampedEvent> {
        self.record_causal_experience_with_intent(
            tick,
            domain_key,
            action,
            observed_features,
            predicted_outcome,
            observed_outcome,
            effect_deltas,
            stated_confidence,
            channel_health,
            is_intervention,
            provenance,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn record_causal_experience_with_intent(
        &mut self,
        tick: MonotonicTick,
        domain_key: &str,
        action: &str,
        observed_features: FeatureMap,
        predicted_outcome: Option<&str>,
        observed_outcome: Option<&str>,
        effect_deltas: Vec<FeatureEffect>,
        stated_confidence: ReliabilityOrUnknown,
        channel_health: ChannelHealth,
        is_intervention: bool,
        provenance: ProvenanceId,
        linked_intent_id: Option<IntentId>,
    ) -> Vec<StampedEvent> {
        self.record_causal_experience_with_intent_eval(
            tick,
            domain_key,
            action,
            observed_features,
            predicted_outcome,
            observed_outcome,
            effect_deltas,
            stated_confidence,
            channel_health,
            is_intervention,
            provenance,
            linked_intent_id,
        )
        .0
    }

    #[allow(clippy::too_many_arguments)]
    fn record_causal_experience_with_intent_eval(
        &mut self,
        tick: MonotonicTick,
        domain_key: &str,
        action: &str,
        observed_features: FeatureMap,
        predicted_outcome: Option<&str>,
        observed_outcome: Option<&str>,
        effect_deltas: Vec<FeatureEffect>,
        stated_confidence: ReliabilityOrUnknown,
        channel_health: ChannelHealth,
        is_intervention: bool,
        provenance: ProvenanceId,
        linked_intent_id: Option<IntentId>,
    ) -> (Vec<StampedEvent>, EpisodeOutcomeKind) {
        let mut emitted = Vec::new();
        let pred_str = predicted_outcome.unwrap_or("");
        let eval = evaluate_prediction_error(
            pred_str,
            observed_outcome,
            stated_confidence,
            channel_health,
            true,
            self.knowledge
                .active_principles_for_action(action)
                .iter()
                .map(|p| p.successes)
                .max()
                .unwrap_or(0),
        );

        self.episode_counter = self.episode_counter.saturating_add(1);
        let episode_id = EpisodeId::new(format!("ep-{}", self.episode_counter));
        let ep_ev = self.memory.record(
            tick,
            EpisodeRecordEvent {
                episode_id: episode_id.clone(),
                context_entity_refs: Vec::new(),
                active_goal_refs: Vec::new(),
                prediction_summary: pred_str.to_string(),
                predicted_confidence: stated_confidence,
                committed_action_summary: action.to_string(),
                rejected_alternatives: Vec::new(),
                observed_outcome_summary: observed_outcome.unwrap_or("UNKNOWN").to_string(),
                verification: eval.verification,
                error_magnitude: eval.error_magnitude,
                attribution: eval.attribution,
                epistemic_status: if eval.verification == EpisodeOutcomeKind::Unknown {
                    EpistemicStatus::Unknown
                } else if eval.verification == EpisodeOutcomeKind::VerifiedMatch {
                    EpistemicStatus::Verified
                } else {
                    EpistemicStatus::Contradicted
                },
                provenance: provenance.clone(),
                linked_intent_id,
            },
        );
        emitted.push(self.stamp(tick, ep_ev));

        // Do NOT let Unknown or degraded/noisy sensor outcomes pollute causal induction!
        let can_learn = observed_outcome.is_some()
            && !matches!(
                channel_health,
                ChannelHealth::Unavailable | ChannelHealth::Unknown | ChannelHealth::Degraded | ChannelHealth::Occluded
            );
        if can_learn {
            if let Some(obs_out) = observed_outcome {
                let raw_evs = self.knowledge.observe_causal_sample(
                    episode_id,
                    action.to_string(),
                    observed_features,
                    obs_out.to_string(),
                    effect_deltas,
                    is_intervention,
                    provenance,
                );
                for ev in raw_evs {
                    emitted.push(self.stamp(tick, ev));
                }
            }
            if let (Some(pred), Some(obs), ReliabilityOrUnknown::Calibrated(conf)) =
                (predicted_outcome, observed_outcome, stated_confidence)
            {
                let cal_ev = self
                    .metacognition
                    .record_outcome(domain_key, conf, pred == obs);
                emitted.push(self.stamp(tick, cal_ev));
            }
        }

        if eval.verification == EpisodeOutcomeKind::Mismatch {
            let bump = eval.error_magnitude.calibrated().map(|r| r.get()).unwrap_or(0.5);
            self.error_accumulator = (self.error_accumulator + bump).min(5.0);
        }
        (emitted, eval.verification)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn ingest_outcome_and_learn(
        &mut self,
        tick: MonotonicTick,
        domain_key: &str,
        report: &ActionOutcomeReport,
        observed_effect: Option<&str>,
        observed_preconditions: Vec<String>,
        channel_health: ChannelHealth,
        preconditions_all_held: bool,
    ) -> Result<StepOutput, KernelError> {
        let mut emitted = Vec::new();
        let (pending, settle_ev) = self.decision.settle_outcome(report)?;
        emitted.push(self.stamp(tick, settle_ev));

        let learning_evs = self.run_prediction_error_learning(
            tick,
            domain_key,
            &pending.intent.desired_effect,
            &pending.predicted_outcome_summary,
            observed_effect,
            pending.predicted_confidence,
            channel_health,
            preconditions_all_held,
            observed_preconditions,
            pending.parent_goal.into_iter().collect(),
            Some(pending.intent.intent_id),
            pending.rejected_alternatives,
            ProvenanceId::new(report.intent_id.as_str()),
        );
        emitted.extend(learning_evs);

        let (mind_frame, conscious_state) =
            self.build_awareness(tick, AwarenessMode::ActiveInteractive, "outcome_integrated");
        Ok(StepOutput {
            emitted_events: emitted,
            outbound_intents: Vec::new(),
            outbound_comm: None,
            faults: Vec::new(),
            mind_frame,
            conscious_state,
            constructed_meanings: Vec::new(),
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn learn_from_passive_observation(
        &mut self,
        tick: MonotonicTick,
        domain_key: &str,
        cause_or_action: &str,
        predicted_effect: &str,
        observed_effect: Option<&str>,
        predicted_confidence: ReliabilityOrUnknown,
        channel_health: ChannelHealth,
        preconditions_all_held: bool,
        observed_preconditions: Vec<String>,
        provenance: ProvenanceId,
    ) -> Vec<StampedEvent> {
        self.run_prediction_error_learning(
            tick,
            domain_key,
            cause_or_action,
            predicted_effect,
            observed_effect,
            predicted_confidence,
            channel_health,
            preconditions_all_held,
            observed_preconditions,
            Vec::new(),
            None,
            Vec::new(),
            provenance,
        )
    }

    pub fn run_consolidation_if_due(
        &mut self,
        tick: MonotonicTick,
        threshold: f64,
    ) -> (ConsolidationReport, Vec<StampedEvent>) {
        let snap = self.world.snapshot();
        self.consolidation_counter = self.consolidation_counter.saturating_add(1);
        let report = maybe_consolidate_with_history(
            &snap,
            &mut self.memory,
            &mut self.knowledge,
            &mut self.promoted_consolidation_pairs,
            self.error_accumulator,
            threshold,
            DEFAULT_MAX_EPISODES_BEFORE_COMPRESS,
            self.consolidation_counter,
        );
        let mut stamped = Vec::new();
        if report.triggered {
            self.error_accumulator *= 0.25;
            for ev in &report.events {
                stamped.push(self.stamp(tick, ev.clone()));
            }
            for pev in self.concepts.prune_stale_concepts() {
                stamped.push(self.stamp(tick, pev));
            }
        } else {
            self.consolidation_counter = self.consolidation_counter.saturating_sub(1);
        }
        (report, stamped)
    }

    fn abort_current_plan_and_fail_skill(&mut self) -> Option<KernelEvent> {
        let cursor = self.active_plan_cursor.take()?;
        let matching_skill_id = self
            .skills
            .all()
            .find(|s| {
                s.steps.len() == cursor.plan.steps.len()
                    && s.steps
                        .iter()
                        .zip(cursor.plan.steps.iter())
                        .all(|(a, b)| a == &b.action)
            })
            .map(|s| s.id.clone())?;
        self.skills.record_outcome(&matching_skill_id, false)
    }

    fn update_active_plan_cursor_on_outcome(
        &mut self,
        intent_id: &IntentId,
        action: &str,
        status: ExecutionStatus,
        channel_health: ChannelHealth,
        verification: EpisodeOutcomeKind,
        is_no_change: bool,
    ) -> Option<KernelEvent> {
        let matches = self
            .active_plan_cursor
            .as_ref()
            .and_then(|c| c.last_dispatched_intent_id.as_ref())
            == Some(intent_id);
        if !matches {
            return None;
        }
        match status {
            ExecutionStatus::ObservedEffect
                if channel_health == ChannelHealth::Ok
                    && verification == EpisodeOutcomeKind::VerifiedMatch
                    && !is_no_change =>
            {
                if let Some(cursor) = &mut self.active_plan_cursor {
                    cursor.verified_steps_executed.push(action.to_string());
                    cursor.next_step_idx = cursor.next_step_idx.saturating_add(1);
                    cursor.last_dispatched_intent_id = None;
                }
                None
            }
            ExecutionStatus::ObservedEffect
                if channel_health == ChannelHealth::Ok
                    && verification == EpisodeOutcomeKind::Partial
                    && !is_no_change =>
            {
                // Advance only when unpredicted observation produced a real delta on an
                // exploratory step (no conflicting prediction); never advance on Mismatch/NoChange.
                let had_pred = self
                    .active_plan_cursor
                    .as_ref()
                    .and_then(|c| c.plan.steps.get(c.next_step_idx))
                    .is_some_and(|s| !s.expected_effect.trim().is_empty());
                if !had_pred {
                    if let Some(cursor) = &mut self.active_plan_cursor {
                        cursor.verified_steps_executed.push(action.to_string());
                        cursor.next_step_idx = cursor.next_step_idx.saturating_add(1);
                        cursor.last_dispatched_intent_id = None;
                    }
                    None
                } else {
                    self.abort_current_plan_and_fail_skill()
                }
            }
            ExecutionStatus::Failed
            | ExecutionStatus::Timeout
            | ExecutionStatus::RejectedPrecondition
            | ExecutionStatus::LocalReflexOverride
            | ExecutionStatus::ObservedEffect
            | ExecutionStatus::NoObservableChange => self.abort_current_plan_and_fail_skill(),
            ExecutionStatus::Cancelled | ExecutionStatus::Preempted => {
                self.active_plan_cursor = None;
                None
            }
            ExecutionStatus::Unknown => {
                // Unknown sensor feedback leaves reality unconfirmed; clear active plan without
                // penalizing the macro-skill (no contradiction was observed).
                self.active_plan_cursor = None;
                None
            }
        }
    }

    pub fn attempt_policy_mutation(&mut self, target_key: &str) -> Result<(), KernelError> {
        guard_constitutional_lock(target_key)
    }

    #[allow(clippy::too_many_arguments)]
    fn run_prediction_error_learning(
        &mut self,
        tick: MonotonicTick,
        domain_key: &str,
        cause_or_action: &str,
        predicted_effect: &str,
        observed_effect: Option<&str>,
        predicted_confidence: ReliabilityOrUnknown,
        channel_health: ChannelHealth,
        preconditions_all_held: bool,
        observed_preconditions: Vec<String>,
        active_goal_refs: Vec<GoalId>,
        linked_intent_id: Option<ultron_contracts::IntentId>,
        rejected_alternatives: Vec<(String, String)>,
        provenance: ProvenanceId,
    ) -> Vec<StampedEvent> {
        let mut emitted = Vec::new();
        let prior_successes = self
            .knowledge
            .all()
            .filter(|p| p.cause_or_action == cause_or_action)
            .map(|p| p.successes)
            .max()
            .unwrap_or(0);

        let eval = evaluate_prediction_error(
            predicted_effect,
            observed_effect,
            predicted_confidence,
            channel_health,
            preconditions_all_held,
            prior_successes,
        );

        self.episode_counter = self.episode_counter.saturating_add(1);
        let episode_id = EpisodeId::new(format!("ep-{}", self.episode_counter));
        let ep_ev = self.memory.record(
            tick,
            EpisodeRecordEvent {
                episode_id: episode_id.clone(),
                context_entity_refs: Vec::new(),
                active_goal_refs,
                prediction_summary: predicted_effect.to_string(),
                predicted_confidence,
                committed_action_summary: cause_or_action.to_string(),
                rejected_alternatives,
                observed_outcome_summary: observed_effect.unwrap_or("UNKNOWN").to_string(),
                verification: eval.verification,
                error_magnitude: eval.error_magnitude,
                attribution: eval.attribution,
                epistemic_status: if eval.verification == EpisodeOutcomeKind::Unknown {
                    EpistemicStatus::Unknown
                } else if eval.verification == EpisodeOutcomeKind::VerifiedMatch {
                    EpistemicStatus::Verified
                } else {
                    EpistemicStatus::Contradicted
                },
                provenance: provenance.clone(),
                linked_intent_id,
            },
        );
        emitted.push(self.stamp(tick, ep_ev));

        if eval.promote_knowledge {
            let matched = eval.verification == EpisodeOutcomeKind::VerifiedMatch;
            let (_pid, kn_ev) = self.knowledge.generalize_or_reinforce(
                cause_or_action.to_string(),
                eval.explanation.clone(),
                predicted_effect.to_string(),
                observed_preconditions,
                episode_id,
                provenance,
                matched,
            );
            emitted.push(self.stamp(tick, kn_ev));

            if let ReliabilityOrUnknown::Calibrated(stated) = predicted_confidence {
                let cal_ev = self
                    .metacognition
                    .record_outcome(domain_key, stated, matched);
                emitted.push(self.stamp(tick, cal_ev));
            }
        }

        if eval.verification == EpisodeOutcomeKind::Mismatch {
            let bump = eval.error_magnitude.calibrated().map(|r| r.get()).unwrap_or(0.5);
            self.error_accumulator = (self.error_accumulator + bump).min(5.0);
            self.attention.submit(
                CognitiveRef::PredictionTag(cause_or_action.to_string()),
                AttentionDrivers {
                    prediction_error_or_contradiction: safe_clamp(bump, 0.4, 1.0, 0.5),
                    safety_anomaly: 0.0,
                    goal_stakes_urgency: 0.5,
                    epistemic_info_gain: 0.8,
                    coherence_backlog: if eval.open_contradiction { 0.9 } else { 0.3 },
                },
                tick,
                self.priors.intrinsic_curiosity_weight,
            );
        }

        emitted
    }

    /// Automatically runs pure `#![no_std]` continuous-stream scientific discovery
    /// (`discover_causal_dag`, `check_continuous_confounding`, `fit_polynomial_bic`,
    /// `fit_ode_euler`) whenever sufficient finite numeric observations accumulate.
    /// Zero overhead on discrete/boolean worlds; all emitted discoveries are strictly
    /// event-sourced (`ScmEdgeUpserted` / unverified `HypothesisRecorded` / `HealthFault`).
    fn run_continuous_discovery(
        &mut self,
        tick: MonotonicTick,
        emitted: &mut Vec<StampedEvent>,
        faults: &mut Vec<HealthFault>,
    ) -> Result<(), KernelError> {
        if self.numeric_history.len() < 12
            || self
                .numeric_history_total
                .saturating_sub(self.last_numeric_discovery_total)
                < 8
        {
            return Ok(());
        }
        self.last_numeric_discovery_total = self.numeric_history_total;

        let Some((_, latest_map)) = self.numeric_history.last() else {
            return Ok(());
        };
        let mut common: Vec<String> = latest_map
            .keys()
            .filter(|k| {
                self.numeric_history
                    .iter()
                    .filter(|(_, m)| m.contains_key(*k))
                    .count()
                    >= 12
            })
            .cloned()
            .collect();
        common.sort();
        common.truncate(4);
        if common.is_empty() {
            return Ok(());
        }
        let aligned: Vec<(MonotonicTick, Vec<f64>)> = self
            .numeric_history
            .iter()
            .filter_map(|(t, m)| {
                let mut row = Vec::with_capacity(common.len());
                for k in &common {
                    row.push(*m.get(k)?);
                }
                Some((*t, row))
            })
            .collect();
        if aligned.len() < 12 {
            return Ok(());
        }

        let columns: Vec<Vec<f64>> = (0..common.len())
            .map(|ci| aligned.iter().map(|(_, r)| r[ci]).collect())
            .collect();

        // 1. PC-style causal DAG collider discovery (`X -> Z <- Y`).
        if common.len() >= 2 {
            if let Some(dag) = discover_causal_dag(&common, &columns, 2.5) {
                for (from, to) in dag.directed_edges {
                    if !self.scm.parents_of(&to).contains(&from) {
                        if let Some(ev) = self.scm.add_edge(from.clone(), to.clone()) {
                            emitted.push(self.stamp(tick, ev));
                        }
                    }
                    let hid = HypothesisId::new(format!("dag-{}->{}", from, to));
                    if !self.world.snapshot().hypotheses.contains_key(&hid) {
                        let ev = self.world.record_hypothesis(
                            self.next_seq,
                            tick,
                            hid,
                            format!("dag_collider:{}->{}", from, to),
                            WorldStratum::InternalEpistemicIntentional,
                            Reliability::new(0.55).unwrap_or(Reliability::ZERO),
                            ProvenanceId::new(format!("cont-dag-{}", tick.0)),
                            false,
                        )?;
                        emitted.push(self.stamp(tick, ev));
                    }
                }
            }
        }

        // 2. Continuous Simpson back-door confounding check (up to 6 ordered triples).
        if common.len() >= 3 {
            let mut checked = 0usize;
            'triples: for i in 0..common.len() {
                for j in 0..common.len() {
                    if i == j {
                        continue;
                    }
                    for k in 0..common.len() {
                        if k == i || k == j {
                            continue;
                        }
                        if checked >= 6 {
                            break 'triples;
                        }
                        checked += 1;
                        if let Some(rep) =
                            check_continuous_confounding(&columns[i], &columns[k], &columns[j])
                        {
                            if rep.is_confounded
                                && rep.crude_slope.abs() > 0.25
                                && rep.adjusted_slope.abs() < rep.crude_slope.abs() * 0.40
                            {
                                let gid = GoalId::new(format!(
                                    "epistemic-cont-deconfound-{}-{}-{}",
                                    common[i], common[j], common[k]
                                ));
                                if let Some(gev) = self.goals.ensure_epistemic_goal(
                                    gid,
                                    format!(
                                        "Intervene on {} to deconfound {} from {}",
                                        common[i], common[j], common[k]
                                    ),
                                    "Separate true continuous causal slope from confounder bias"
                                        .to_string(),
                                    "active intervention slope recorded".to_string(),
                                ) {
                                    emitted.push(self.stamp(tick, gev));
                                    let fault = HealthFault {
                                        subsystem: "math_depth:continuous_confounding".to_string(),
                                        severity: FaultSeverity::Warning,
                                        code: "CONTINUOUS_CONFOUNDING_DETECTED".to_string(),
                                        detail: format!(
                                            "x={} y={} z={} crude={:.2} adj={:.2}",
                                            common[i],
                                            common[j],
                                            common[k],
                                            rep.crude_slope,
                                            rep.adjusted_slope
                                        ),
                                        tick,
                                    };
                                    faults.push(fault.clone());
                                    emitted.push(self.stamp(tick, KernelEvent::FaultRecorded(fault)));
                                }
                            }
                        }
                    }
                }
            }
        }

        // 3. Nonlinear polynomial BIC discovery (`y = poly(x)`), rejecting linear overfitting.
        let poly_dim = common.len().min(3);
        if poly_dim >= 2 {
            for i in 0..poly_dim {
                for j in 0..poly_dim {
                    if i == j {
                        continue;
                    }
                    let pairs: Vec<(f64, f64)> = columns[i]
                        .iter()
                        .copied()
                        .zip(columns[j].iter().copied())
                        .collect();
                    if let Some(fit) = fit_polynomial_bic(&pairs, 3) {
                        let non_const = fit.degree >= 2
                            || fit
                                .coeffs
                                .first()
                                .is_some_and(|c| (c / fit.x_scale.max(1e-12)).abs() > 1e-4);
                        if fit.r_squared >= 0.97 && non_const {
                            let hid = HypothesisId::new(format!("poly-{}->{}", common[i], common[j]));
                            if !self.world.snapshot().hypotheses.contains_key(&hid) {
                                let conf = Reliability::new(safe_clamp(fit.r_squared * 0.65, 0.20, 0.70, 0.20))
                                    .unwrap_or(Reliability::ZERO);
                                let ev = self.world.record_hypothesis(
                                    self.next_seq,
                                    tick,
                                    hid,
                                    format!(
                                        "poly_law:{}=deg{}({};r2={:.4})",
                                        common[j], fit.degree, common[i], fit.r_squared
                                    ),
                                    WorldStratum::InternalEpistemicIntentional,
                                    conf,
                                    ProvenanceId::new(format!("cont-poly-{}", tick.0)),
                                    false,
                                )?;
                                emitted.push(self.stamp(tick, ev));
                            }
                        }
                    }
                }
            }
        }

        // 4. First-order continuous linear ODE Euler discovery (`dx/dt = a*x + b*u + c`).
        for i in 0..common.len().min(3) {
            let u_idx = (0..common.len()).find(|&k| k != i);
            let mut ode_samples = Vec::new();
            for w in 0..(aligned.len().saturating_sub(1)) {
                let (t0, ref r0) = aligned[w];
                let (t1, ref r1) = aligned[w + 1];
                if t1.0 > t0.0 {
                    let dt = (t1.0 - t0.0) as f64;
                    let u = u_idx.map(|k| r0[k]).unwrap_or(0.0);
                    ode_samples.push((r0[i], u, r1[i], dt));
                }
            }
            if let Some(ode) = fit_ode_euler(&ode_samples) {
                let active_dyn = ode.state_coeff.abs() > 1e-4
                    || ode.input_coeff.abs() > 1e-4
                    || ode.drift.abs() > 1e-4;
                if ode.r_squared >= 0.97 && active_dyn {
                    let hid = HypothesisId::new(format!("ode-{}", common[i]));
                    if !self.world.snapshot().hypotheses.contains_key(&hid) {
                        let conf = Reliability::new(safe_clamp(ode.r_squared * 0.65, 0.20, 0.70, 0.20))
                            .unwrap_or(Reliability::ZERO);
                        let ev = self.world.record_hypothesis(
                            self.next_seq,
                            tick,
                            hid,
                            format!(
                                "ode_law:d{}/dt={:.3}*x+{:.3}*u+{:.3}(r2={:.4})",
                                common[i], ode.state_coeff, ode.input_coeff, ode.drift, ode.r_squared
                            ),
                            WorldStratum::InternalEpistemicIntentional,
                            conf,
                            ProvenanceId::new(format!("cont-ode-{}", tick.0)),
                            false,
                        )?;
                        emitted.push(self.stamp(tick, ev));
                    }
                }
            }
        }
        Ok(())
    }

    /// Resolves open non-high-stakes feature contradictions on `eid` when a genuinely
    /// independent third witness source (`witness_source != existing && witness_source != incoming`)
    /// provides calibrated `Observed` evidence tipping `resolve_multi_claim_conflict` (`Law 12`).
    fn auto_resolve_witness_feature_contradictions(
        &mut self,
        now_tick: MonotonicTick,
        eid: &EntityId,
        witness_source: &str,
        witness_conf: Reliability,
        witness_features: &FeatureMap,
        emitted: &mut Vec<StampedEvent>,
    ) -> Result<(), KernelError> {
        let feat_prefix = format!("entity:{}:feat:", eid.as_str());
        let open_feat_ctrs: Vec<_> = self
            .world
            .snapshot()
            .contradictions
            .values()
            .filter(|c| {
                !c.resolved
                    && !c.high_stakes_paused
                    && c.target_key.starts_with(&feat_prefix)
                    && witness_source != c.existing_source_id
                    && witness_source != c.incoming_source_id
            })
            .cloned()
            .collect();
        for ctr in open_feat_ctrs {
            let Some(feat_key) = ctr.target_key.strip_prefix(&feat_prefix) else {
                continue;
            };
            let Some(obs_val) = witness_features.get(feat_key) else {
                continue;
            };
            let witness_claim = if ctr.existing_feature_value.as_ref() == Some(obs_val) {
                Some((ctr.existing_claim.clone(), false))
            } else if ctr.incoming_feature_value.as_ref() == Some(obs_val) {
                Some((ctr.incoming_claim.clone(), true))
            } else {
                None
            };
            let Some((matched_claim, winning_is_incoming)) = witness_claim else {
                continue;
            };
            let claims = [
                ClaimEvidence {
                    claim_value: ctr.existing_claim.clone(),
                    source_id: ctr.existing_source_id.clone(),
                    confidence: ctr.existing_confidence,
                },
                ClaimEvidence {
                    claim_value: ctr.incoming_claim.clone(),
                    source_id: ctr.incoming_source_id.clone(),
                    confidence: ctr.incoming_confidence,
                },
                ClaimEvidence {
                    claim_value: matched_claim.clone(),
                    source_id: witness_source.to_string(),
                    confidence: witness_conf,
                },
            ];
            if let Some(res) = self.world.resolve_multi_claim_conflict(&claims, false)
                && !res.pause_for_inquiry
                && res.winning_claim == matched_claim
            {
                let ev = self.world.resolve_contradiction(
                    self.next_seq,
                    now_tick,
                    &ctr.id,
                    winning_is_incoming,
                    format!(
                        "independent_witness_corroborated:{}(w={:.2})",
                        witness_source, res.winning_weight
                    ),
                )?;
                let stamped = self.stamp(now_tick, ev);
                let seq = stamped.seq;
                emitted.push(stamped);
                self.world.sync_cursor(seq, now_tick);
            }
        }
        Ok(())
    }

    /// Automatically arbitrates `3+` simultaneous conflicting claims on one entity attribute
    /// via source-attenuated evidence clustering (`SingleWorld::resolve_multi_claim_conflict`).
    /// Keeps conflicts explicitly paused when high-stakes top-2 clusters remain tied.
    fn auto_resolve_multi_claim_contradictions(
        &mut self,
        now_tick: MonotonicTick,
        eid: &EntityId,
        emitted: &mut Vec<StampedEvent>,
        faults: &mut Vec<HealthFault>,
    ) -> Result<(), KernelError> {
        let target_key = format!("entity:{}:label", eid.as_str());
        let snap = self.world.snapshot();
        let mut open: Vec<_> = snap
            .contradictions
            .values()
            .filter(|c| !c.resolved && c.target_key == target_key)
            .cloned()
            .collect();
        if open.len() < 2 {
            return Ok(());
        }
        open.sort_by(|a, b| a.id.cmp(&b.id));

        let mut claims = Vec::with_capacity(open.len() + 1);
        claims.push(ClaimEvidence {
            claim_value: open[0].existing_claim.clone(),
            source_id: open[0].existing_source_id.clone(),
            confidence: open[0].existing_confidence,
        });
        for rec in &open {
            claims.push(ClaimEvidence {
                claim_value: rec.incoming_claim.clone(),
                source_id: rec.incoming_source_id.clone(),
                confidence: rec.incoming_confidence,
            });
        }
        let any_high_stakes = open.iter().any(|c| c.high_stakes_paused);
        let Some(res) = self.world.resolve_multi_claim_conflict(&claims, any_high_stakes) else {
            return Ok(());
        };
        if res.pause_for_inquiry {
            let fault = HealthFault {
                subsystem: "world:multi_contradiction".to_string(),
                severity: FaultSeverity::Warning,
                code: "MULTI_CONTRADICTION_HIGH_STAKES_PAUSE".to_string(),
                detail: format!(
                    "target={} top={}({:.2}) runner_up={:?}({:.2})",
                    target_key,
                    res.winning_claim,
                    res.winning_weight,
                    res.runner_up_claim,
                    res.runner_up_weight
                ),
                tick: now_tick,
            };
            faults.push(fault.clone());
            emitted.push(self.stamp(now_tick, KernelEvent::FaultRecorded(fault)));
            if let Some(gev) = self.goals.ensure_epistemic_goal(
                GoalId::new(format!("epistemic-resolve-multi-{}", eid.as_str())),
                format!("Resolve high-stakes multi-claim conflict on {}", eid.as_str()),
                "Avoid committing on closely tied competing evidence".to_string(),
                "independent corroborating observation recorded".to_string(),
            ) {
                emitted.push(self.stamp(now_tick, gev));
            }
            return Ok(());
        }

        // Resolve records matching the winning incoming claim LAST so `ent.label` lands on winner.
        open.sort_by_key(|r| r.incoming_claim == res.winning_claim);
        for rec in open {
            let winning_is_incoming = rec.incoming_claim == res.winning_claim;
            let ev = self.world.resolve_contradiction(
                self.next_seq,
                now_tick,
                &rec.id,
                winning_is_incoming,
                format!("multi_claim_cluster_win(w={:.2})", res.winning_weight),
            )?;
            emitted.push(self.stamp(now_tick, ev));
        }
        Ok(())
    }

    fn build_awareness(
        &mut self,
        tick: MonotonicTick,
        mode: AwarenessMode,
        note: &str,
    ) -> (MindFrame, ConsciousState) {
        // Save/restore Attention checkpoint automatically on entering/leaving SafeHold!
        if mode == AwarenessMode::SafeHold && self.last_awareness_mode != AwarenessMode::SafeHold {
            self.attention.push_checkpoint();
        } else if mode != AwarenessMode::SafeHold
            && self.last_awareness_mode == AwarenessMode::SafeHold
        {
            let _ = self.attention.restore_checkpoint();
        }
        self.last_awareness_mode = mode;

        let fatigue = safe_clamp(self.error_accumulator / 5.0, 0.0, 1.0, 0.0);
        let empty_efforts = BTreeMap::new();
        let (focus, deferred) =
            self.attention
                .select_focus_with_budget(tick, fatigue, &empty_efforts);
        let refs: Vec<CognitiveRef> = focus.into_iter().map(|f| f.target).collect();
        let mut frame = MindFrame::empty(tick, self.world.current_seq());
        frame.present_focus_refs = refs.clone();
        frame.active_goal_refs = self
            .goals
            .active_summaries()
            .into_iter()
            .map(|(id, _)| id)
            .collect();
        let urgency = if self.world.snapshot().has_high_stakes_pause()
            || self.metacognition.has_any_drift_alarm()
        {
            0.95
        } else {
            0.30
        };
        let conscious = ConsciousState::synthesize(
            self.self_locus.id().clone(),
            tick,
            mode,
            refs,
            safe_clamp(self.error_accumulator / 5.0, 0.0, 1.0, 0.0),
            urgency,
            deferred,
            note.to_string(),
        );
        (frame, conscious)
    }
}
