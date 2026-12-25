//! Types representing the Single Coherent World's three coupled strata (`docs/01 §3`).
//!
//! Uses `alloc::sync::Arc` structural sharing so taking immutable `WorldSnapshot`s is O(1)
//! (5 pointer refcount increments instead of cloning the full graph on every read!).

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use ultron_contracts::{
    BodyHealth, BodyId, CausalSeq, EntityId, EpistemicStatus, FeatureMap, HypothesisId,
    MonotonicTick, ProvenanceId, RelationId, Reliability, WorldStratum,
};

/// Persistent entity inside the unified World graph with typed structural features
/// and Bayesian log-odds belief state.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldEntity {
    pub id: EntityId,
    pub stratum: WorldStratum,
    pub label: String,
    pub attributes: BTreeMap<String, String>,
    pub features: FeatureMap,
    pub status: EpistemicStatus,
    pub confidence: Reliability,
    pub base_confidence: Reliability,
    pub log_odds: f64,
    pub source_ids: Vec<String>,
    pub source_overflow_bloom: [u64; 4],
    pub provenance: ProvenanceId,
    pub last_observed_tick: MonotonicTick,
    pub staleness_rate_per_tick: f64,
    pub evidence_count: u32,
}

/// Persistent relational or causal edge inside the unified World graph.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldRelation {
    pub id: RelationId,
    pub stratum: WorldStratum,
    pub from_entity: EntityId,
    pub predicate: String,
    pub to_entity: EntityId,
    pub is_causal: bool,
    pub status: EpistemicStatus,
    pub confidence: Reliability,
    pub provenance: ProvenanceId,
}

/// Unverified candidate hypothesis inside the World (e.g., teacher claim or curiosity guess).
#[derive(Clone, Debug, PartialEq)]
pub struct HypothesisRecord {
    pub id: HypothesisId,
    pub statement: String,
    pub stratum: WorldStratum,
    pub status: EpistemicStatus,
    pub confidence: Reliability,
    pub provenance: ProvenanceId,
    pub source_is_external_claim: bool,
}

/// Active contradiction retaining both sides explicitly (`docs/01 §3.4`).
#[derive(Clone, Debug, PartialEq)]
pub struct ContradictionRecord {
    pub id: String,
    pub target_key: String,
    pub existing_claim: String,
    pub existing_feature_value: Option<ultron_contracts::FeatureValue>,
    pub existing_source_id: String,
    pub existing_confidence: Reliability,
    pub existing_evidence_count: u32,
    pub incoming_claim: String,
    pub incoming_feature_value: Option<ultron_contracts::FeatureValue>,
    pub incoming_source_id: String,
    pub incoming_confidence: Reliability,
    pub incoming_evidence_count: u32,
    pub high_stakes_paused: bool,
    pub resolved: bool,
    pub winning_claim: Option<String>,
    pub superseded_claim: Option<String>,
    pub provenance: ProvenanceId,
}

/// Connected Body view inside the `SelfBodyCapability` stratum (`docs/01 §3.1`).
#[derive(Clone, Debug, PartialEq)]
pub struct BodyCapabilityRecord {
    pub body_id: BodyId,
    pub origin_label: String,
    pub trust_tier: Reliability,
    pub health: BodyHealth,
    pub modalities: Vec<String>,
    pub primitives: Vec<String>,
    pub primitive_meta: BTreeMap<String, (ultron_contracts::ReversibilityClass, Vec<String>)>,
}

/// O(1) structural-sharing immutable snapshot handed to read-only cognition (`docs/01 §3.5`).
#[derive(Clone, Debug, PartialEq)]
pub struct WorldSnapshot {
    pub at_seq: CausalSeq,
    pub at_tick: MonotonicTick,
    pub entities: Arc<BTreeMap<EntityId, WorldEntity>>,
    pub relations: Arc<BTreeMap<RelationId, WorldRelation>>,
    pub hypotheses: Arc<BTreeMap<HypothesisId, HypothesisRecord>>,
    pub contradictions: Arc<BTreeMap<String, ContradictionRecord>>,
    pub bodies: Arc<BTreeMap<BodyId, BodyCapabilityRecord>>,
}

impl WorldSnapshot {
    pub fn open_contradiction_count(&self) -> usize {
        self.contradictions.values().filter(|c| !c.resolved).count()
    }

    pub fn has_high_stakes_pause(&self) -> bool {
        self.contradictions
            .values()
            .any(|c| !c.resolved && c.high_stakes_paused)
    }

    pub fn ready_bodies(&self) -> Vec<&BodyCapabilityRecord> {
        self.bodies
            .values()
            .filter(|b| b.health == BodyHealth::Ready)
            .collect()
    }

    /// Returns direct outgoing causal edges from `entity`.
    pub fn causal_effects_of(&self, entity: &EntityId) -> Vec<&WorldRelation> {
        self.relations
            .values()
            .filter(|r| {
                r.is_causal
                    && &r.from_entity == entity
                    && !matches!(r.status, EpistemicStatus::Superseded)
            })
            .collect()
    }

    /// Bounded cycle-safe multi-hop causal chain search (`from -> ... -> to`).
    /// Traverses strictly grounded-current edges (`Observed`/`Verified`/`Inferred`)
    /// and selects the highest joint-confidence path within `max_depth`.
    pub fn find_causal_chain(
        &self,
        from: &EntityId,
        to: &EntityId,
        max_depth: usize,
    ) -> Option<(Vec<RelationId>, Reliability)> {
        use alloc::collections::VecDeque;
        if from == to || max_depth == 0 {
            return None;
        }
        let mut best_to_node: BTreeMap<(EntityId, usize), f64> = BTreeMap::new();
        best_to_node.insert((from.clone(), 0), 1.0);
        let mut queue: VecDeque<(EntityId, Vec<RelationId>, Vec<EntityId>, f64)> = VecDeque::new();
        queue.push_back((from.clone(), Vec::new(), alloc::vec![from.clone()], 1.0));
        let mut best_result: Option<(Vec<RelationId>, f64)> = None;
        let mut expansions = 0usize;
        const MAX_CAUSAL_EXPANSIONS: usize = 512;

        while let Some((cur, path, nodes, prob)) = queue.pop_front() {
            expansions = expansions.saturating_add(1);
            if expansions > MAX_CAUSAL_EXPANSIONS {
                break;
            }
            if path.len() >= max_depth {
                continue;
            }
            for edge in self.causal_effects_of(&cur) {
                if !edge.status.is_grounded_current() {
                    continue;
                }
                if nodes.contains(&edge.to_entity) {
                    continue;
                }
                let next_prob = prob * edge.confidence.get();
                if let Some((_, best_p)) = &best_result {
                    if next_prob <= *best_p {
                        continue;
                    }
                }
                let next_depth = path.len() + 1;
                let mut next_path = path.clone();
                next_path.push(edge.id.clone());
                if &edge.to_entity == to {
                    best_result = Some((next_path, next_prob));
                    continue;
                }
                let key = (edge.to_entity.clone(), next_depth);
                let prev_best = best_to_node.get(&key).copied().unwrap_or(0.0);
                if next_prob > prev_best + 1e-12 {
                    best_to_node.insert(key, next_prob);
                    let mut next_nodes = nodes.clone();
                    next_nodes.push(edge.to_entity.clone());
                    queue.push_back((edge.to_entity.clone(), next_path, next_nodes, next_prob));
                }
            }
        }
        best_result.map(|(p, prob)| (p, Reliability::new(prob).unwrap_or(Reliability::ZERO)))
    }
}
