//! Strong, typed identifiers and monotonic causal ordering primitives.
//!
//! Clock values are injected from outside the Brain as pure integers —
//! this crate never queries wall-clock or OS timers.

use alloc::string::String;

/// Monotonic capture or step tick immune to external wall-clock drift.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MonotonicTick(pub u64);

impl MonotonicTick {
    pub const ZERO: Self = Self(0);

    /// Elapsed monotonic ticks between `earlier` and `self`, saturating at 0.
    pub fn elapsed_since(self, earlier: Self) -> u64 {
        self.0.saturating_sub(earlier.0)
    }
}

/// Strict monotonically increasing causal sequence number for event ordering.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CausalSeq(pub u64);

impl CausalSeq {
    pub const ZERO: Self = Self(0);

    pub fn next(self) -> Self {
        Self(self.0.saturating_add(1))
    }
}

macro_rules! id_newtype {
    ($name:ident, $doc:literal) => {
        #[doc = $doc]
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(pub String);

        impl $name {
            pub fn new(raw: impl Into<String>) -> Self {
                Self(raw.into())
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }

            pub fn is_empty(&self) -> bool {
                self.0.is_empty()
            }
        }
    };
}

id_newtype!(SelfId, "Invariant continuity identifier for the singular Self (Laws 5, 17).");
id_newtype!(BodyId, "Immutable identifier of a connected physical, digital, or virtual Body.");
id_newtype!(ObservationId, "Unique identifier for an inbound ObservationEnvelope.");
id_newtype!(ProvenanceId, "Reference linking a belief, estimate, or event to its origin.");
id_newtype!(EntityId, "Persistent identity of an entity inside the single coherent World.");
id_newtype!(RelationId, "Identifier of a relation or causal edge inside the World.");
id_newtype!(HypothesisId, "Identifier of an unverified candidate hypothesis.");
id_newtype!(EpisodeId, "Identifier of a causal episodic experience record.");
id_newtype!(PrincipleId, "Identifier of a generalized causal Knowledge unit.");
id_newtype!(GoalId, "Identifier of a Brain-owned goal.");
id_newtype!(IntentId, "Correlation identifier matching ActionIntent to ActionOutcomeReport.");
