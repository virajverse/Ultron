//! Unified typed event schema for the single append-only Event Log (`Law 12`).
//!
//! Every persistent change across World entities, relations, causal edges, hypotheses,
//! contradictions, Self/Identity, Episodes, Principles, Goals, Decisions, Calibration,
//! and Maintenance emits one typed `KernelEvent` stamped with `CausalSeq`.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use crate::envelopes::{ActionIntent, ExecutionStatus};
use crate::epistemics::{EpistemicStatus, Reliability, ReliabilityOrUnknown};
use crate::errors::HealthFault;
use crate::features::{FeatureEffect, FeatureMap, FeaturePredicate, FeatureValue};
use crate::ids::{
    BodyId, CausalSeq, EntityId, EpisodeId, GoalId, HypothesisId, IntentId, MonotonicTick,
    ObservationId, PrincipleId, ProvenanceId, RelationId, SelfId,
};

/// Three coupled strata inside the ONE coherent World (`docs/01 §3.1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WorldStratum {
    ExternalEnvironment,
    SelfBodyCapability,
    InternalEpistemicIntentional,
}

/// Envelope stamping every event persisted in the single Event Log.
#[derive(Clone, Debug, PartialEq)]
pub struct StampedEvent {
    pub seq: CausalSeq,
    pub tick: MonotonicTick,
    pub event: KernelEvent,
}

/// Complete union of all persistent cognitive events (zero siloed sub-databases!).
#[derive(Clone, Debug, PartialEq)]
pub enum KernelEvent {
    // --- Self & Identity (Laws 5, 17) ---
    SelfInitialized {
        self_id: SelfId,
    },
    IdentityComponentUpdated {
        component: IdentityComponentKind,
        key: String,
        value: String,
        evidence_count: u32,
        confidence: Reliability,
        provenance: ProvenanceId,
    },

    // --- Single Coherent World (Laws 3, 12) ---
    /// Stores a structured world entity event with typed features & Bayesian log-odds.
    WorldEntityUpserted(WorldEntityEvent),
    WorldRelationUpserted(WorldRelationEvent),
    HypothesisRecorded {
        hypothesis_id: HypothesisId,
        statement: String,
        stratum: WorldStratum,
        status: EpistemicStatus,
        confidence: Reliability,
        provenance: ProvenanceId,
        source_is_external_claim: bool,
    },
    ContradictionOpened(ContradictionEvent),
    ContradictionResolved {
        contradiction_id: String,
        winning_key: String,
        superseded_key: String,
        winning_is_incoming: bool,
        rationale: String,
    },

    // --- Causal Contrastive Sample (lossless replay for rule induction!) ---
    CausalSampleRecorded(CausalSampleEvent),

    // --- Episodic Memory (docs/03 §2) ---
    EpisodeRecorded(EpisodeRecordEvent),
    EpisodeCompressed {
        summary_id: String,
        covered_episodes: Vec<EpisodeId>,
        preserved_failure_ids: Vec<EpisodeId>,
        max_keep_recent: usize,
        summary_note: String,
    },

    // --- Generalized Knowledge (Laws 7, 19) ---
    PrincipleUpserted(PrincipleEvent),
    PrincipleSuperseded {
        old_principle_id: PrincipleId,
        new_principle_id: PrincipleId,
        counterexample_episode: EpisodeId,
    },

    // --- Goals (docs/04 §2) ---
    GoalTransitioned {
        goal_id: GoalId,
        origin: GoalOrigin,
        summary: String,
        why_matters: String,
        success_criteria: String,
        preconditions: Vec<String>,
        state: GoalState,
        rationale: String,
        verified_by_observation: Option<ObservationId>,
    },
    GoalInterruptPushed {
        parent_goal_id: GoalId,
        interrupt_goal_id: GoalId,
    },
    GoalInterruptPopped {
        parent_goal_id: GoalId,
    },

    // --- Decision & Intent Correlation (docs/04 §4, docs/05 §2.3) ---
    DecisionCommitted(DecisionEvent),
    IntentOutcomeRecorded {
        intent_id: IntentId,
        status: ExecutionStatus,
        observed_post_state_ref: Option<ObservationId>,
        reflex_reason: Option<String>,
    },

    // --- Metacognition & Maintenance (docs/03 §4.4, §5.2) ---
    CalibrationUpdated(CalibrationBucketEvent),
    IntentExpired {
        intent_id: IntentId,
        expired_at_tick: MonotonicTick,
    },
    IntentProgressUpdated {
        intent_id: IntentId,
        progress: f64,
        note: String,
    },
    IntentCancelled {
        intent_id: IntentId,
        reason: String,
    },
    IntentPreempted {
        intent_id: IntentId,
        preempted_by: String,
    },
    LexiconObserved {
        tokens: Vec<String>,
        target_keys: Vec<String>,
        is_explicit_teach: bool,
    },
    ConsolidationCompleted {
        episodes_reviewed: usize,
        principles_promoted: usize,
        contradictions_checked: usize,
        rules_split: usize,
        rules_merged: usize,
        trigger_backlog_score: f64,
    },

    // --- Body Capability Stratum ---
    BodyCapabilityUpdated {
        body_id: BodyId,
        origin_label: String,
        trust_tier: Reliability,
        health: crate::envelopes::BodyHealth,
        modalities: Vec<String>,
        primitives: Vec<String>,
        primitive_meta: Vec<(String, crate::envelopes::ReversibilityClass, Vec<String>)>,
    },

    // --- Self-Evolution: Latent Concepts, Macro-Skills & Tier-2 Policy (Laws 7, 10, 16, 19) ---
    ConceptStatsObserved {
        features: FeatureMap,
    },
    LatentConceptUpserted(LatentConceptEvent),
    LatentConceptPruned {
        concept_id: String,
    },
    CausalRegimeFlipped {
        action: String,
        regime_epoch: u64,
        decay_factor: f64,
        keep_recent: usize,
        context_predicates: Vec<FeaturePredicate>,
    },
    MacroSkillUpserted(MacroSkillEvent),
    PolicyEvolved {
        proposal_id: String,
        parameter: String,
        previous_value: f64,
        new_value: f64,
        incumbent_score: f64,
        candidate_score: f64,
        evidence_episodes: usize,
        rationale: String,
        snapshot: EvolvedPolicySnapshot,
    },
    PolicyProposalRejected {
        reason: String,
    },
    PolicyRolledBack {
        rolled_back_from_proposal: String,
        reason: String,
        snapshot: EvolvedPolicySnapshot,
    },

    // --- 3D Spatial, Pearl SCM, Theory of Mind, TMS, Topic Boundary, Dialogue, Creator Auth ---
    SpatialPoseUpdated(SpatialPoseEvent),
    ScmEdgeUpserted {
        from_var: String,
        to_var: String,
    },
    ScmEquationUpserted(ScmEquationEvent),
    AgentBeliefUpdated(AgentBeliefEvent),
    TopicBoundaryUpdated(TopicBoundaryEvent),
    DialogueTurnRecorded(DialogueTurnEvent),
    PremiseDependencyLinked {
        premise: EntityId,
        dependent: EntityId,
    },
    BeliefRetracted {
        entity_id: EntityId,
        root_premise: EntityId,
        reason: String,
    },
    CreatorAuthNonceAdvanced {
        nonce: u64,
    },

    // --- Mandatory Fault Record (Law 15) ---
    FaultRecorded(HealthFault),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum IdentityComponentKind {
    CoreCommitment,
    CapabilitySelfModel,
    BehavioralTendency,
    AutobiographicalContinuity,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WorldEntityEvent {
    pub entity_id: EntityId,
    pub stratum: WorldStratum,
    pub label: String,
    pub attributes: BTreeMap<String, String>,
    pub features: FeatureMap,
    pub status: EpistemicStatus,
    pub confidence: Reliability,
    /// Un-decayed evidence baseline at `last_observed_tick` (prevents factorial collapse).
    pub base_confidence: Reliability,
    pub log_odds: f64,
    pub source_ids: Vec<String>,
    /// Bounded 256-bit Bloom filter tracking sources beyond `MAX_TRACKED_SOURCES` (fail-closed).
    pub source_overflow_bloom: [u64; 4],
    pub provenance: ProvenanceId,
    pub last_observed_tick: MonotonicTick,
    pub staleness_rate_per_tick: f64,
    /// True strictly on temporal staleness decay emissions (never increments `evidence_count`).
    pub is_decay_update: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WorldRelationEvent {
    pub relation_id: RelationId,
    pub stratum: WorldStratum,
    pub from_entity: EntityId,
    pub predicate: String,
    pub to_entity: EntityId,
    pub is_causal: bool,
    pub status: EpistemicStatus,
    pub confidence: Reliability,
    pub provenance: ProvenanceId,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ContradictionEvent {
    pub contradiction_id: String,
    pub target_key: String,
    pub existing_claim: String,
    pub existing_feature_value: Option<FeatureValue>,
    pub existing_source_id: String,
    pub existing_confidence: Reliability,
    pub existing_evidence_count: u32,
    pub incoming_claim: String,
    pub incoming_feature_value: Option<FeatureValue>,
    pub incoming_source_id: String,
    pub incoming_confidence: Reliability,
    pub incoming_evidence_count: u32,
    pub incoming_source_weight: f64,
    pub high_stakes_paused: bool,
    pub provenance: ProvenanceId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum EpisodeOutcomeKind {
    VerifiedMatch,
    Mismatch,
    Partial,
    Unknown,
}

/// Five canonical root-cause attribution classes (`docs/03 §4.1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum RootCauseClass {
    FalseWorldPremise,
    MissingPrecondition,
    WrongCausalMechanism,
    NoisyBoundarySensor,
    NovelEnvironmentalRule,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EpisodeRecordEvent {
    pub episode_id: EpisodeId,
    pub context_entity_refs: Vec<EntityId>,
    pub active_goal_refs: Vec<GoalId>,
    pub prediction_summary: String,
    pub predicted_confidence: ReliabilityOrUnknown,
    pub committed_action_summary: String,
    pub rejected_alternatives: Vec<(String, String)>,
    pub observed_outcome_summary: String,
    pub verification: EpisodeOutcomeKind,
    pub error_magnitude: ReliabilityOrUnknown,
    pub attribution: Option<RootCauseClass>,
    pub epistemic_status: EpistemicStatus,
    pub provenance: ProvenanceId,
    pub linked_intent_id: Option<IntentId>,
}

/// Distinguishes empirically discovered contrastive laws from tag-reinforced entries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PrincipleOrigin {
    ContrastiveInduction,
    TagReinforced,
}

/// Typed polarity separating real state transitions from observed no-ops (no sentinel strings!).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum OutcomePolarity {
    StateChange,
    NoChange,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PrincipleEvent {
    pub principle_id: PrincipleId,
    pub origin: PrincipleOrigin,
    pub outcome_polarity: OutcomePolarity,
    pub preconditions: Vec<String>,
    pub predicates: Vec<FeaturePredicate>,
    pub cause_or_action: String,
    pub mechanism: String,
    pub expected_effect: String,
    pub effects: Vec<FeatureEffect>,
    pub validity_boundaries: Vec<String>,
    pub status: EpistemicStatus,
    pub confidence: Reliability,
    pub successes: u32,
    pub contradictions: u32,
    pub drift_score: f64,
    pub counterexample_episodes: Vec<EpisodeId>,
    pub source_episodes: Vec<EpisodeId>,
    pub provenance: ProvenanceId,
}

/// Persisted raw contrastive observation/intervention sample enabling exact replay
/// of version-space / InfoGain rule induction and automatic rule splitting.
#[derive(Clone, Debug, PartialEq)]
pub struct CausalSampleEvent {
    pub episode_id: EpisodeId,
    pub action: String,
    pub features: FeatureMap,
    pub outcome_label: String,
    pub effect_deltas: Vec<FeatureEffect>,
    pub is_intervention: bool,
    pub weight: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum GoalOrigin {
    ExtrinsicDirective,
    IntrinsicEpistemic,
    CoherenceMaintenance,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum GoalState {
    Proposed,
    Active,
    Blocked,
    Suspended,
    Achieved,
    Failed,
    Abandoned,
    Superseded,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum DecisionRegime {
    AutonomousCommit,
    EpistemicProbe,
    ClarifyOrInquire,
    SafeHoldOrAbort,
    NoActionWait,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DecisionEvent {
    pub decision_id: String,
    pub parent_goal_ref: Option<GoalId>,
    pub regime: DecisionRegime,
    pub rationale: String,
    pub chosen_intent: Option<ActionIntent>,
    pub predicted_confidence: ReliabilityOrUnknown,
    pub rejected_alternatives: Vec<(String, String)>,
    pub context_features: FeatureMap,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CalibrationBucketEvent {
    pub domain_key: String,
    pub predictions_count: u64,
    pub cumulative_stated_confidence: f64,
    pub cumulative_verified_success: f64,
    pub cumulative_brier: f64,
    pub bin_counts: [u64; 10],
    pub bin_conf_sum: [f64; 10],
    pub bin_acc_sum: [f64; 10],
    pub cusum_pos: f64,
    pub cusum_neg: f64,
    pub ema_gap: f64,
    pub drift_alarm: bool,
    pub threshold_adjustment: f64,
}

/// Unsupervised latent concept invented from co-occurring raw feature predicates (`Law 19`).
#[derive(Clone, Debug, PartialEq)]
pub struct LatentConceptEvent {
    pub concept_id: String,
    pub member_predicates: Vec<FeaturePredicate>,
    pub pmi_bits: f64,
    pub support: u32,
    pub status: EpistemicStatus,
    pub confidence: Reliability,
}

/// Synthesized hierarchical macro-skill compressing a verified multi-step action chain.
#[derive(Clone, Debug, PartialEq)]
pub struct MacroSkillEvent {
    pub skill_id: String,
    pub steps: Vec<String>,
    pub entry_predicates: Vec<FeaturePredicate>,
    pub net_effects: Vec<FeatureEffect>,
    pub success_count: u32,
    pub failure_count: u32,
    pub status: EpistemicStatus,
    pub reliability: Reliability,
}

/// Serializable Tier-2 cognitive policy parameters subject to counterfactual A/B self-evolution.
/// Tier-1 Constitutional Constraints are strictly outside this struct and immutable.
#[derive(Clone, Debug, PartialEq)]
pub struct EvolvedPolicySnapshot {
    pub attention_weights: [f64; 4],
    pub curiosity_weight: f64,
    pub passive_observation_weight: f64,
    pub staleness_threshold: f64,
    pub min_grounding_score: f64,
    pub ambiguity_margin: f64,
    pub commit_floor: f64,
    pub generation: u64,
}

/// 3D spatial entity pose & kinematics update (`docs/01 §3.1`, spatial world stratum).
#[derive(Clone, Debug, PartialEq)]
pub struct SpatialPoseEvent {
    pub entity_id: EntityId,
    pub position: [f64; 3],
    pub velocity: [f64; 3],
    pub half_extents: [f64; 3],
    pub observed_tick: MonotonicTick,
    pub teleport_detected: bool,
}

/// Structural equation persisted inside Pearl's 3-level SCM (`Linear` / `Threshold` / `XorBool`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ScmEquationKind {
    Linear,
    Threshold,
    XorBool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ScmEquationEvent {
    pub variable: String,
    pub kind: ScmEquationKind,
    pub parents: Vec<String>,
    pub weights: Vec<f64>,
    pub intercept: f64,
    pub threshold: f64,
}

/// External agent engagement state inferred from observed interaction timing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum AgentEngagementState {
    Active,
    Focused,
    Passive,
    Disengaged,
    Overloaded,
    Unknown,
}

/// Per-agent belief update strictly isolated from the Brain's own World (`Theory of Mind`).
#[derive(Clone, Debug, PartialEq)]
pub struct AgentBeliefEvent {
    pub agent_id: String,
    pub key: String,
    pub value: Option<crate::features::FeatureValue>,
    pub status: EpistemicStatus,
    pub confidence: Reliability,
    pub engagement: AgentEngagementState,
    pub observed_tick: MonotonicTick,
}

/// Per-topic empirical familiarity boundary (`docs/03 §5.3`).
#[derive(Clone, Debug, PartialEq)]
pub struct TopicBoundaryEvent {
    pub topic: String,
    pub encounters: u32,
    pub unknowns: u32,
    pub familiarity_ema: f64,
    pub last_tick: MonotonicTick,
}

/// Mind-side multi-turn dialogue continuity record (zero surface language rules!).
#[derive(Clone, Debug, PartialEq)]
pub struct DialogueTurnEvent {
    pub turn_id: u64,
    pub agent_id: String,
    pub referent_entities: Vec<EntityId>,
    pub open_clarification_id: Option<String>,
    pub resolved_clarification_id: Option<String>,
    pub topic_tag: Option<String>,
    pub tick: MonotonicTick,
}
