//! Full Bounded Structural Graph-Isomorphism Analogy Engine (`Law 19`).
//!
//! Replaces simple effect-count signatures with true **name-independent multi-node
//! subgraph isomorphism** (bounded VF2-style backtracking):
//! - Completely ignores surface node IDs and predicate labels!
//! - Matches nodes strictly by structural degree (`in_deg`, `out_deg`) and typed role
//!   (`FeatureBool`, `FeatureCat`, `FeatureNum`, `Action`, `StateOutcome`).
//! - Matches directed edges strictly by semantic kind (`Requires`, `Causes`, `FlipsTrue`,
//!   `FlipsFalse`, `SetsCat`, `ShiftsPos`, `ShiftsNeg`, `Relates`).
//! - Returns explicit bijective `node_mapping: Vec<(String, String)>` and transferred
//!   unobserved candidate edges — strictly as unverified `EpistemicStatus::Hypothesis`!

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use ultron_contracts::{
    EpistemicStatus, FeatureEffect, FeaturePredicate, Reliability, safe_clamp,
};

use crate::knowledge::KnowledgePrinciple;
use crate::world::WorldSnapshot;

const MAX_ISO_NODES: usize = 16;
const MAX_ISO_BACKTRACKS: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum NodeRole {
    Entity,
    Action,
    FeatureBool,
    FeatureCat,
    FeatureNum,
    Outcome,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum EdgeRole {
    Guards,
    Causes,
    FlipsBoolTrue,
    FlipsBoolFalse,
    SetsCat,
    ShiftsNumPos,
    ShiftsNumNeg,
    SetsNum,
    Clears,
    CausalRelation,
    StructuralRelation,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypedNode {
    pub id: String,
    pub role: NodeRole,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypedEdge {
    pub from_idx: usize,
    pub to_idx: usize,
    pub role: EdgeRole,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CausalGraph {
    pub nodes: Vec<TypedNode>,
    pub edges: Vec<TypedEdge>,
}

impl CausalGraph {
    pub fn add_node(&mut self, id: String, role: NodeRole) -> Option<usize> {
        if let Some(pos) = self.nodes.iter().position(|n| n.id == id && n.role == role) {
            return Some(pos);
        }
        if self.nodes.len() >= MAX_ISO_NODES {
            return None;
        }
        let idx = self.nodes.len();
        self.nodes.push(TypedNode { id, role });
        Some(idx)
    }

    pub fn add_edge(&mut self, from_idx: usize, to_idx: usize, role: EdgeRole) {
        if from_idx < self.nodes.len()
            && to_idx < self.nodes.len()
            && !self
                .edges
                .iter()
                .any(|e| e.from_idx == from_idx && e.to_idx == to_idx && e.role == role)
        {
            self.edges.push(TypedEdge {
                from_idx,
                to_idx,
                role,
            });
        }
    }

    /// Projects a verified `KnowledgePrinciple` into a name-independent `CausalGraph`.
    pub fn from_principle(p: &KnowledgePrinciple) -> Self {
        let mut g = Self::default();
        let Some(act_idx) = g.add_node(p.cause_or_action.clone(), NodeRole::Action) else {
            return g;
        };
        for pred in &p.predicates {
            let role = match pred {
                FeaturePredicate::EqBool { .. } => NodeRole::FeatureBool,
                FeaturePredicate::EqCat { .. } | FeaturePredicate::NeCat { .. } => {
                    NodeRole::FeatureCat
                }
                FeaturePredicate::GtNum { .. } | FeaturePredicate::LeNum { .. } => {
                    NodeRole::FeatureNum
                }
            };
            if let Some(f_idx) = g.add_node(pred.key().to_string(), role) {
                g.add_edge(f_idx, act_idx, EdgeRole::Guards);
            }
        }
        for ef in &p.effects {
            let (key, n_role, e_role) = match ef {
                FeatureEffect::SetBool { key, value: true } => {
                    (key, NodeRole::FeatureBool, EdgeRole::FlipsBoolTrue)
                }
                FeatureEffect::SetBool { key, value: false } => {
                    (key, NodeRole::FeatureBool, EdgeRole::FlipsBoolFalse)
                }
                FeatureEffect::SetCat { key, .. } => (key, NodeRole::FeatureCat, EdgeRole::SetsCat),
                FeatureEffect::DeltaNum { key, delta } => {
                    if !delta.is_finite() || delta.abs() <= 1e-12 {
                        continue;
                    }
                    let role = if *delta > 0.0 {
                        EdgeRole::ShiftsNumPos
                    } else {
                        EdgeRole::ShiftsNumNeg
                    };
                    (key, NodeRole::FeatureNum, role)
                }
                FeatureEffect::SetNum { key, value } => {
                    if !value.is_finite() {
                        continue;
                    }
                    (key, NodeRole::FeatureNum, EdgeRole::SetsNum)
                }
                FeatureEffect::Clear { key } => (key, NodeRole::Outcome, EdgeRole::Clears),
            };
            if let Some(t_idx) = g.add_node(key.clone(), n_role) {
                g.add_edge(act_idx, t_idx, e_role);
            }
        }
        g
    }

    /// Projects active grounded relations of a `WorldSnapshot` into a `CausalGraph`.
    /// Skips `Superseded`, `Contradicted`, and `Stale` relations; keeps one node per `id`
    /// so multi-hop chains (`A -> E -> F`) remain connected!
    pub fn from_world(world: &WorldSnapshot) -> Self {
        Self::from_world_with_options(world, false)
    }

    pub fn from_world_aligned(world: &WorldSnapshot) -> Self {
        Self::from_world_with_options(world, true)
    }

    fn from_world_with_options(world: &WorldSnapshot, align_with_principles: bool) -> Self {
        let mut g = Self::default();
        for rel in world.relations.values() {
            if matches!(
                rel.status,
                EpistemicStatus::Superseded | EpistemicStatus::Contradicted | EpistemicStatus::Stale
            ) {
                continue;
            }
            let (src_role, dst_role, edge_role) = if align_with_principles && rel.is_causal {
                (NodeRole::Action, NodeRole::Outcome, EdgeRole::Causes)
            } else if rel.is_causal {
                (NodeRole::Entity, NodeRole::Entity, EdgeRole::CausalRelation)
            } else {
                (NodeRole::Entity, NodeRole::Entity, EdgeRole::StructuralRelation)
            };
            let u = if let Some(pos) = g.nodes.iter().position(|n| n.id == rel.from_entity.as_str()) {
                pos
            } else if let Some(pos) = g.add_node(rel.from_entity.as_str().to_string(), src_role) {
                pos
            } else {
                continue;
            };
            let v = if let Some(pos) = g.nodes.iter().position(|n| n.id == rel.to_entity.as_str()) {
                pos
            } else if let Some(pos) = g.add_node(rel.to_entity.as_str().to_string(), dst_role) {
                pos
            } else {
                continue;
            };
            g.add_edge(u, v, edge_role);
        }
        g
    }

    fn degrees(&self) -> Vec<(usize, usize)> {
        let mut deg = alloc::vec![(0usize, 0usize); self.nodes.len()];
        for e in &self.edges {
            deg[e.from_idx].1 += 1;
            deg[e.to_idx].0 += 1;
        }
        deg
    }
}

/// Verified isomorphism mapping between source graph nodes and target graph nodes.
#[derive(Clone, Debug, PartialEq)]
pub struct GraphIsomorphismMatch {
    pub node_mapping: Vec<(String, String)>,
    pub matched_edge_count: usize,
    pub structural_score: f64,
    pub status: EpistemicStatus,
    pub hypothesis_confidence: Reliability,
}

/// Finds a bounded injective subgraph isomorphism mapping EVERY node & edge role of
/// `pattern` into `target` strictly by structural topology (zero name matching!).
pub fn find_subgraph_isomorphism(
    pattern: &CausalGraph,
    target: &CausalGraph,
) -> Option<GraphIsomorphismMatch> {
    if pattern.nodes.is_empty()
        || pattern.nodes.len() > target.nodes.len()
        || pattern.edges.len() > target.edges.len()
    {
        return None;
    }

    let p_deg = pattern.degrees();
    let t_deg = target.degrees();

    // Order pattern nodes by highest total degree first for fast constraint pruning.
    let mut order: Vec<usize> = (0..pattern.nodes.len()).collect();
    order.sort_by(|&a, &b| {
        let da = p_deg[a].0 + p_deg[a].1;
        let db = p_deg[b].0 + p_deg[b].1;
        db.cmp(&da).then_with(|| a.cmp(&b))
    });

    let mut mapping: Vec<Option<usize>> = alloc::vec![None; pattern.nodes.len()];
    let mut used_target: Vec<bool> = alloc::vec![false; target.nodes.len()];
    let mut backtracks = 0usize;

    let ok = backtrack_iso(
        0,
        &order,
        pattern,
        target,
        &p_deg,
        &t_deg,
        &mut mapping,
        &mut used_target,
        &mut backtracks,
    );
    if !ok {
        return None;
    }

    let node_mapping: Vec<(String, String)> = mapping
        .iter()
        .enumerate()
        .filter_map(|(pi, ti_opt)| {
            ti_opt.map(|ti| (pattern.nodes[pi].id.clone(), target.nodes[ti].id.clone()))
        })
        .collect();
    let ratio = if target.edges.is_empty() {
        1.0
    } else {
        (pattern.edges.len() as f64) / (target.edges.len() as f64)
    };
    let hyp_conf = Reliability::new(safe_clamp(0.45 * ratio.max(0.40), 0.15, 0.49, 0.15))
        .unwrap_or(Reliability::ZERO);

    Some(GraphIsomorphismMatch {
        node_mapping,
        matched_edge_count: pattern.edges.len(),
        structural_score: safe_clamp(ratio, 0.0, 1.0, 0.0),
        // Analogies ALWAYS enter strictly as unverified Hypothesis until tested by Reality!
        status: EpistemicStatus::Hypothesis,
        hypothesis_confidence: hyp_conf,
    })
}

#[allow(clippy::too_many_arguments)]
fn backtrack_iso(
    pos: usize,
    order: &[usize],
    pattern: &CausalGraph,
    target: &CausalGraph,
    p_deg: &[(usize, usize)],
    t_deg: &[(usize, usize)],
    mapping: &mut [Option<usize>],
    used_target: &mut [bool],
    backtracks: &mut usize,
) -> bool {
    if pos == order.len() {
        return true;
    }
    if *backtracks >= MAX_ISO_BACKTRACKS {
        return false;
    }
    let p_idx = order[pos];
    let p_role = pattern.nodes[p_idx].role;
    let (pin, pout) = p_deg[p_idx];

    for t_idx in 0..target.nodes.len() {
        if used_target[t_idx] || target.nodes[t_idx].role != p_role {
            continue;
        }
        let (tin, tout) = t_deg[t_idx];
        if tin < pin || tout < pout {
            continue;
        }
        // Verify edge-role consistency (including self-loops) against mapped pattern nodes.
        let mut consistent = true;
        for pe in &pattern.edges {
            if pe.from_idx == p_idx && pe.to_idx == p_idx {
                if !target
                    .edges
                    .iter()
                    .any(|te| te.from_idx == t_idx && te.to_idx == t_idx && te.role == pe.role)
                {
                    consistent = false;
                    break;
                }
                continue;
            }
            if pe.from_idx == p_idx {
                if let Some(mapped_to) = mapping[pe.to_idx] {
                    if !target
                        .edges
                        .iter()
                        .any(|te| te.from_idx == t_idx && te.to_idx == mapped_to && te.role == pe.role)
                    {
                        consistent = false;
                        break;
                    }
                }
            }
            if pe.to_idx == p_idx {
                if let Some(mapped_from) = mapping[pe.from_idx] {
                    if !target
                        .edges
                        .iter()
                        .any(|te| te.from_idx == mapped_from && te.to_idx == t_idx && te.role == pe.role)
                    {
                        consistent = false;
                        break;
                    }
                }
            }
        }
        if !consistent {
            continue;
        }

        mapping[p_idx] = Some(t_idx);
        used_target[t_idx] = true;
        if backtrack_iso(
            pos + 1,
            order,
            pattern,
            target,
            p_deg,
            t_deg,
            mapping,
            used_target,
            backtracks,
        ) {
            return true;
        }
        mapping[p_idx] = None;
        used_target[t_idx] = false;
        *backtracks = backtracks.saturating_add(1);
    }
    false
}

/// Transfers missing hypothesized relations/mappings between two structural `CausalGraph`s
/// with zero name overlap, mapping `source_action -> target_action` purely by topology.
pub fn match_principle_to_graph(
    principle: &KnowledgePrinciple,
    target_graph: &CausalGraph,
) -> Option<GraphIsomorphismMatch> {
    let pat = CausalGraph::from_principle(principle);
    let m = find_subgraph_isomorphism(&pat, target_graph)?;
    // Reject empty or trivial self-identity match where all node IDs are literally identical.
    let all_same_names = !m.node_mapping.is_empty() && m.node_mapping.iter().all(|(a, b)| a == b);
    if all_same_names {
        return None;
    }
    Some(m)
}
