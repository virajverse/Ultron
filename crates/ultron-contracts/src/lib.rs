//! Pure, zero-dependency, `#![no_std]` boundary contracts, epistemic primitives,
//! typed kernel events, and external port traits for the ULTRON Brain.
//!
//! Enforces Law 20 (Universality): zero OS, hardware, database, network, clock,
//! random, or AI/ML dependencies exist inside this crate.

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod envelopes;
pub mod epistemics;
pub mod errors;
pub mod events;
pub mod features;
pub mod ids;
pub mod math;
pub mod ports;
pub mod wire;

pub use envelopes::{
    AbortPolicy, ActionIntent, ActionOutcomeReport, ActuationPrimitive, BodyHealth,
    CandidateProposition, CapabilityAdvertisement, ChannelHealth, DynamicTelemetry,
    ExecutionStatus, GroundedAssertion, LanguageInboundCandidate, LanguageOutboundSpec,
    ModalitySpec, ObservationEnvelope, OutboundCommKind, ReversibilityClass, SafetyBounds,
    SignalPayload,
};
pub use epistemics::{
    EpistemicError, EpistemicStatus, EpistemicValue, Reliability, ReliabilityOrUnknown,
    UncertaintyHorizon,
};
pub use errors::{FaultSeverity, HealthFault, KernelError};
pub use events::{
    AgentBeliefEvent, AgentEngagementState, CalibrationBucketEvent, CausalSampleEvent,
    ContradictionEvent, DecisionEvent, DecisionRegime, DialogueTurnEvent, EpisodeOutcomeKind,
    EpisodeRecordEvent, EvolvedPolicySnapshot, GoalOrigin, GoalState, IdentityComponentKind,
    KernelEvent, LatentConceptEvent, MacroSkillEvent, OutcomePolarity, PrincipleEvent,
    PrincipleOrigin, RootCauseClass, ScmEquationEvent, ScmEquationKind, SpatialPoseEvent,
    StampedEvent, TopicBoundaryEvent, WorldEntityEvent, WorldRelationEvent, WorldStratum,
};
pub use features::{FeatureEffect, FeatureMap, FeaturePredicate, FeatureValue, GoalCriterion};
pub use ids::{
    BodyId, CausalSeq, EntityId, EpisodeId, GoalId, HypothesisId, IntentId, MonotonicTick,
    ObservationId, PrincipleId, ProvenanceId, RelationId, SelfId,
};
pub use math::{
    LN_2, binary_entropy, ct_eq_bytes, hmac_sha256, information_gain_binary, kl_bernoulli, logit,
    mdl_bic_gain_bits, safe_clamp, safe_exp, safe_ln, sigmoid, sqrt_no_std, Fnv1a64, Sha256,
};
pub use ports::{BodyBoundaryPort, EventLogPort, HealthSinkPort, LanguageCodecPort, PortError};
pub use wire::{BinDecoder, BinEncoder};
