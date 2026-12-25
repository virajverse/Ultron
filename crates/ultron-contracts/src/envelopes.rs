//! Formal, implementation-agnostic Brain-Body boundary envelopes (docs/05 §2)
//! and pure Language translation boundary records (docs/04 §5).

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use crate::epistemics::{EpistemicValue, Reliability, ReliabilityOrUnknown};
use crate::features::FeatureValue;
use crate::ids::{BodyId, EntityId, IntentId, MonotonicTick, ObservationId};

/// Health state advertised for a connected Body (`docs/05 §2.1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum BodyHealth {
    Ready,
    Degraded,
    Unavailable,
}

/// Health state of an individual sensory modality channel (`docs/05 §2.2`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ChannelHealth {
    Ok,
    Degraded,
    Occluded,
    Unavailable,
    Unknown,
}

/// Modality capability advertised by a Body (no OS/hardware/model assumptions).
#[derive(Clone, Debug, PartialEq)]
pub struct ModalitySpec {
    pub channel_name: String,
    pub reference_frame: String,
    pub nominal_reliability: ReliabilityOrUnknown,
}

/// Reversibility classification used by Value & Decision (`docs/04 §3.2, §4.2`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ReversibilityClass {
    Reversible,
    PartiallyReversible,
    Irreversible,
}

/// Abstract actuation primitive advertised by a Body (`docs/05 §2.1`).
#[derive(Clone, Debug, PartialEq)]
pub struct ActuationPrimitive {
    pub primitive_name: String,
    pub reversibility: ReversibilityClass,
    pub constraint_tags: Vec<String>,
}

/// Dynamic mutable telemetry separated from immutable Body identity (`docs/05 §2.1`).
#[derive(Clone, Debug, PartialEq)]
pub struct DynamicTelemetry {
    pub health: BodyHealth,
    pub latency_ticks_estimate: Option<u64>,
    pub load_ratio: ReliabilityOrUnknown,
    pub energy_ratio: ReliabilityOrUnknown,
    pub active_faults: Vec<String>,
    pub reported_at: MonotonicTick,
}

/// Envelope 1: `CapabilityAdvertisement` (Body -> Brain).
#[derive(Clone, Debug, PartialEq)]
pub struct CapabilityAdvertisement {
    pub body_identity: BodyId,
    pub origin_label: String,
    pub trust_tier: Reliability,
    pub modalities_observed: Vec<ModalitySpec>,
    pub actuation_primitives: Vec<ActuationPrimitive>,
    pub dynamic_telemetry: DynamicTelemetry,
}

/// Structurally encoded payload permitted at the periphery (`docs/05 §3.1`).
/// Contains normalized measurements, structural primitives, or surface symbols —
/// never semantic Meaning, intent attribution, or cognitive truth claims.
#[derive(Clone, Debug, PartialEq)]
pub enum SignalPayload {
    /// Quantitative structural attributes paired with explicit `Unknown` handling.
    Attributes(BTreeMap<String, EpistemicValue<f64>>),
    /// Typed universal structural feature vector (bool/num/cat) with explicit `Unknown` handling.
    /// Zero clean hints — allows Brain to discover relevant vs distractor features empirically.
    StructuredFeatures {
        entity_hint: Option<EntityId>,
        features: BTreeMap<String, EpistemicValue<FeatureValue>>,
    },
    /// Categorical/label surface primitive (e.g., detected contour/region class token).
    SurfaceTokens(Vec<String>),
    /// Spatial/geometric observation record without semantic claims.
    Geometry {
        entity_hint: Option<EntityId>,
        coordinates: Vec<f64>,
        extents: Vec<f64>,
    },
    /// Transduced symbolic utterance/text with optional encoding confidence.
    TransducedText {
        surface_text: String,
        source_label: String,
    },
    /// Boundary fault or missing-signal marker (never fabricated zeros).
    AbsentSignal { reason: String },
}

/// Envelope 2: `ObservationEnvelope` (Reality -> Brain).
/// Always treated inside the Brain as a fallible measurement estimate.
#[derive(Clone, Debug, PartialEq)]
pub struct ObservationEnvelope {
    pub observation_id: ObservationId,
    pub body_identity: BodyId,
    pub modality_channel: String,
    pub monotonic_capture_clock: MonotonicTick,
    pub delivery_latency_estimate: u64,
    pub raw_difference_payload: SignalPayload,
    pub measurement_confidence: ReliabilityOrUnknown,
    pub channel_health: ChannelHealth,
}

/// Hard safety envelope bound attached to every outbound `ActionIntent`.
#[derive(Clone, Debug, PartialEq)]
pub struct SafetyBounds {
    pub max_duration_ticks: u64,
    pub max_effort_ratio: Reliability,
    pub allow_irreversible: bool,
    pub abort_on_reflex: bool,
}

/// Abort policy governing peripheral execution on unexpected deviation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbortPolicy {
    HaltImmediately,
    ReturnToSafeState,
    PauseAndReport,
}

/// Envelope 3: `ActionIntent` (Brain -> Body).
/// Deliberately omits internal cognitive beliefs and `parent_goal_ref` per `docs/05 §2.3`
/// (goal linkage lives solely inside Brain trace events).
#[derive(Clone, Debug, PartialEq)]
pub struct ActionIntent {
    pub intent_id: IntentId,
    pub desired_effect: String,
    pub parameters: BTreeMap<String, String>,
    pub preconditions_expected: Vec<String>,
    pub predicted_outcome_summary: String,
    pub validity_timeout_ticks: u64,
    pub reversibility_class: ReversibilityClass,
    pub safety_bounds: SafetyBounds,
    pub abort_policy: AbortPolicy,
    pub target_body_selection: Option<BodyId>,
}

/// Execution status values mandated by `docs/05 §2.4`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ExecutionStatus {
    ObservedEffect,
    NoObservableChange,
    RejectedPrecondition,
    LocalReflexOverride,
    Timeout,
    Failed,
    Unknown,
    Cancelled,
    Preempted,
}

/// Envelope 4: `ActionOutcomeReport` (Body -> Brain).
/// Dispatch is never completion; every intent stays incomplete until observed outcome arrives.
#[derive(Clone, Debug, PartialEq)]
pub struct ActionOutcomeReport {
    pub intent_id: IntentId,
    pub execution_status: ExecutionStatus,
    pub observed_post_state_ref: Option<ObservationId>,
    pub observed_effects: BTreeMap<String, String>,
    pub monotonic_completion_clock: MonotonicTick,
    pub reflex_reason: Option<String>,
}

/// Pure inbound language translation output handed to Mind (`docs/04 §5.1`).
/// Contains candidate propositions and ambiguity markers only — never direct World/Goal edits.
#[derive(Clone, Debug, PartialEq)]
pub struct LanguageInboundCandidate {
    pub source_observation: ObservationId,
    pub surface_text: String,
    pub candidate_propositions: Vec<CandidateProposition>,
    pub ambiguity_markers: Vec<String>,
    pub encoding_confidence: ReliabilityOrUnknown,
    pub is_question: bool,
    pub is_external_claim: bool,
}

/// Candidate proposition extracted by a replaceable Language codec (unverified input).
#[derive(Clone, Debug, PartialEq)]
pub struct CandidateProposition {
    pub subject_hint: Option<String>,
    pub predicate_hint: String,
    pub object_hint: Option<String>,
    pub requested_effect_hint: Option<String>,
    pub causal_why_hint: Option<String>,
}

/// Pure outbound Mind-authorized semantic specification handed to a Language codec (`docs/04 §5.2`).
#[derive(Clone, Debug, PartialEq)]
pub struct LanguageOutboundSpec {
    pub intent_kind: OutboundCommKind,
    pub grounded_claims: Vec<GroundedAssertion>,
    pub explicit_unknowns: Vec<String>,
    pub caveats: Vec<String>,
    pub question_to_ask: Option<String>,
    pub target_body_selection: Option<BodyId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutboundCommKind {
    Report,
    ClarifyAmbiguity,
    ReportUnknown,
    AskVerification,
    RefuseSafeHold,
    AcknowledgeGoal,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GroundedAssertion {
    pub statement: String,
    pub status: crate::epistemics::EpistemicStatus,
    pub confidence: ReliabilityOrUnknown,
    pub provenance_refs: Vec<String>,
}
