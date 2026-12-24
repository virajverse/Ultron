//! Mind: dynamic present-only cognitive activity ("cognition in motion") (`docs/02 §1`).
//!
//! Holds ZERO permanent storage and NO plain-string thought lists.
//! Stores strictly transient references linking Past (Episodes), Present (WorldSnapshot),
//! and Future (Prediction references).

use alloc::string::String;
use alloc::vec::Vec;

use ultron_contracts::{CausalSeq, EntityId, EpisodeId, GoalId, MonotonicTick};

/// Reference-only handle pointing into the coherent World, Memory, or Goals.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CognitiveRef {
    Entity(EntityId),
    Episode(EpisodeId),
    Goal(GoalId),
    Contradiction(String),
    PredictionTag(String),
    ObservationTag(String),
}

/// Ephemeral active workspace representing a single present moment of Mind.
#[derive(Clone, Debug, PartialEq)]
pub struct MindFrame {
    pub tick: MonotonicTick,
    pub world_seq: CausalSeq,
    pub past_episode_refs: Vec<EpisodeId>,
    pub present_focus_refs: Vec<CognitiveRef>,
    pub future_projection_refs: Vec<String>,
    pub active_goal_refs: Vec<GoalId>,
}

impl MindFrame {
    pub fn empty(tick: MonotonicTick, world_seq: CausalSeq) -> Self {
        Self {
            tick,
            world_seq,
            past_episode_refs: Vec::new(),
            present_focus_refs: Vec::new(),
            future_projection_refs: Vec::new(),
            active_goal_refs: Vec::new(),
        }
    }
}
