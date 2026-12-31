//! Continuous Prediction & Multi-Step Forward Planner (`docs/04 §1`, Laws 8, 18, 19).
//!
//! - Single-step anticipation over immutable `WorldSnapshot`s & learned `KnowledgeBase`.
//! - Bounded-depth **multi-step beam forward planning** (`A -> B -> C`) strictly using
//!   empirically induced `FeaturePredicate`s and `FeatureEffect`s — zero hardcoded domain transitions!
//! - Cycle detection via `Fnv1a64`, strict node-expansion budget, exact joint confidence
//!   propagation across hops, and explicit `BeyondHorizonUnknown`.

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use ultron_contracts::{
    EpistemicStatus, FeatureMap, FeaturePredicate, FeatureValue, Fnv1a64, OutcomePolarity,
    Reliability, ReversibilityClass, UncertaintyHorizon, binary_entropy, safe_clamp,
};

use crate::knowledge::KnowledgeBase;
use crate::world::WorldSnapshot;

#[derive(Clone, Debug, PartialEq)]
pub struct ActionCandidate {
    pub action_name: String,
    pub target_summary: String,
    pub required_primitive: Option<String>,
    pub context_tags: Vec<String>,
    pub observed_features: FeatureMap,
    pub reversibility: ReversibilityClass,
    pub estimated_effort: f64,
    pub estimated_harm_severity: f64,
    pub tier_one_violations: Vec<String>,
    pub is_epistemic_probe: bool,
    pub is_wait_inaction: bool,
    pub horizon_depth: u32,
}

impl ActionCandidate {
    pub const PARAM_TAG_PREFIX: &'static str = "param:";

    /// Attaches a typed intent parameter (`param:<key>=<value>`) without polluting domain preconditions.
    pub fn push_parameter(&mut self, key: &str, value: &str) {
        let key = key.trim();
        if key.is_empty() {
            return;
        }
        let prefix = alloc::format!("{}{}=", Self::PARAM_TAG_PREFIX, key);
        self.context_tags.retain(|t| !t.starts_with(&prefix));
        self.context_tags
            .push(alloc::format!("{}{}{}", prefix, "", value));
    }

    /// Splits `context_tags` into `(typed_parameters, clean_precondition_tags, explicit_target_body)`.
    pub fn extract_parameters_and_preconditions(
        &self,
    ) -> (BTreeMap<String, String>, Vec<String>, Option<String>) {
        let mut params = BTreeMap::new();
        params.insert("target".to_string(), self.target_summary.clone());
        let mut preconditions = Vec::new();
        let mut explicit_body = None;
        for tag in &self.context_tags {
            if let Some(rest) = tag.strip_prefix(Self::PARAM_TAG_PREFIX) {
                if let Some((k, v)) = rest.split_once('=') {
                    let k = k.trim();
                    if k == "target_body" {
                        let b = v.trim();
                        if !b.is_empty() {
                            explicit_body = Some(b.to_string());
                        }
                    } else if !k.is_empty() {
                        params.insert(k.to_string(), v.to_string());
                    }
                    continue;
                }
            }
            preconditions.push(tag.clone());
        }
        (params, preconditions, explicit_body)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PredictedTrajectory {
    pub action_name: String,
    pub projection: UncertaintyHorizon<String>,
    pub preconditions_satisfied: bool,
    pub missing_preconditions: Vec<String>,
    pub expected_info_gain: f64,
    pub expected_goal_progress: f64,
}

/// One step inside a multi-step forward plan.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanStep {
    pub action: String,
    pub principle_id: String,
    pub expected_effect: String,
    pub step_confidence: Reliability,
}

/// Ranked multi-step counterfactual trajectory (`docs/04 §1.2`).
#[derive(Clone, Debug, PartialEq)]
pub struct MultiStepPlan {
    pub steps: Vec<PlanStep>,
    pub final_features: FeatureMap,
    pub joint_confidence: Reliability,
    pub goal_reached: bool,
}

fn is_derived_feature_key(k: &str) -> bool {
    k.starts_with("latent:") || k.starts_with("quad:")
}

fn features_equal_base(a: &FeatureMap, b: &FeatureMap) -> bool {
    let mut ai = a.iter().filter(|(k, _)| !is_derived_feature_key(k));
    let mut bi = b.iter().filter(|(k, _)| !is_derived_feature_key(k));
    loop {
        match (ai.next(), bi.next()) {
            (None, None) => return true,
            (Some(x), Some(y)) if x == y => continue,
            _ => return false,
        }
    }
}

fn hash_features(features: &FeatureMap) -> u64 {
    let mut h = Fnv1a64::new();
    for (k, v) in features {
        h.update_str(k);
        match v {
            FeatureValue::Bool(b) => {
                h.update_bytes(&[1, u8::from(*b)]);
            }
            FeatureValue::Cat(s) => {
                h.update_bytes(&[2]);
                h.update_str(s);
            }
            FeatureValue::Num(n) => {
                h.update_bytes(&[3]);
                let canon = if *n == 0.0 { 0.0f64 } else { *n };
                h.update_bytes(&canon.to_le_bytes());
            }
        }
    }
    h.finish()
}

/// Projects a single candidate using feature-based principles first (generalizing across
/// unseen entity IDs!), falling back to tag-based principles when no features exist.
pub fn rollout_candidate(
    candidate: &ActionCandidate,
    world: &WorldSnapshot,
    knowledge: &KnowledgeBase,
    max_horizon_depth: u32,
    depth_decay_rate: f64,
) -> PredictedTrajectory {
    rollout_candidate_with_goal(
        candidate,
        world,
        knowledge,
        max_horizon_depth,
        depth_decay_rate,
        false,
        false,
    )
}

/// Goal-aware projection ensuring:
/// - No-effect (`NO_CHANGE`) or already-satisfied-effect rules earn `0.0` goal progress.
/// - Decayed curiosity prevents already-observed rules from starving truly unknown actions.
/// - Verified/observed steps on an active multi-step goal plan earn elevated progress.
#[allow(clippy::too_many_arguments)]
pub fn rollout_candidate_with_goal(
    candidate: &ActionCandidate,
    world: &WorldSnapshot,
    knowledge: &KnowledgeBase,
    max_horizon_depth: u32,
    depth_decay_rate: f64,
    is_goal_plan_step: bool,
    goal_plan_active: bool,
) -> PredictedTrajectory {
    if candidate.horizon_depth > max_horizon_depth {
        return PredictedTrajectory {
            action_name: candidate.action_name.clone(),
            projection: UncertaintyHorizon::BeyondHorizonUnknown {
                depth: candidate.horizon_depth,
            },
            preconditions_satisfied: false,
            missing_preconditions: alloc::vec!["beyond_predictive_horizon".to_string()],
            expected_info_gain: 0.0,
            expected_goal_progress: 0.0,
        };
    }

    if candidate.is_wait_inaction {
        let base_conf = Reliability::new(0.80).unwrap_or(Reliability::ZERO);
        let decayed = base_conf
            .decay(depth_decay_rate, candidate.horizon_depth as u64)
            .unwrap_or(base_conf);
        return PredictedTrajectory {
            action_name: candidate.action_name.clone(),
            projection: UncertaintyHorizon::Projected {
                outcome: "world_evolves_without_intervention".to_string(),
                depth: candidate.horizon_depth,
                confidence: decayed,
            },
            preconditions_satisfied: true,
            missing_preconditions: Vec::new(),
            expected_info_gain: 0.0,
            expected_goal_progress: 0.0,
        };
    }

    let mut missing = Vec::new();
    if let Some(prim) = &candidate.required_primitive {
        let body_ready = world
            .ready_bodies()
            .iter()
            .any(|b| b.primitives.iter().any(|p| p == prim));
        if !body_ready {
            missing.push(alloc::format!("missing_body_primitive:{}", prim));
        }
    }

    let feature_matches = if !candidate.observed_features.is_empty() {
        knowledge.match_by_features(&candidate.action_name, &candidate.observed_features)
    } else {
        Vec::new()
    };

    let raw_matches: Vec<_> = if !feature_matches.is_empty() {
        feature_matches
    } else {
        knowledge.match_applicable(&candidate.action_name, &candidate.context_tags)
    };
    let had_contradicted_match = raw_matches
        .iter()
        .any(|p| p.status == EpistemicStatus::Contradicted);
    let matched: Vec<_> = raw_matches
        .into_iter()
        .filter(|p| {
            !matches!(
                p.status,
                EpistemicStatus::Superseded | EpistemicStatus::Contradicted
            )
        })
        .collect();

    if let Some(best) = matched.first() {
        let decayed = best
            .confidence
            .decay(depth_decay_rate, candidate.horizon_depth as u64)
            .unwrap_or(Reliability::ZERO);
        let already_holds = !candidate.observed_features.is_empty()
            && !best.effects.is_empty()
            && {
                let mut after = candidate.observed_features.clone();
                for ef in &best.effects {
                    ef.apply(&mut after);
                }
                crate::autolearn::diff_features(&candidate.observed_features, &after).is_no_change
            };
        // Strictly typed polarity (zero `"NO_CHANGE"` or `"cr:"` string coupling!).
        let is_noop_rule = best.outcome_polarity == OutcomePolarity::NoChange || already_holds;
        let progress = if is_goal_plan_step {
            decayed.get()
        } else if is_noop_rule || goal_plan_active {
            0.0
        } else if matches!(best.status, EpistemicStatus::Verified | EpistemicStatus::Observed) {
            decayed.get()
        } else {
            0.0
        };
        // Exact Shannon binary entropy over Laplace/Beta(1,1) posterior so a 1-sample
        // no-op (`1/1 -> 2/3`) NEVER looks 100% certain and deadlocks exploration!
        // Horizon/epistemic decay relaxes probability TOWARD maximum entropy (`0.5`),
        // never toward `0.01`.
        let info_gain = {
            let n_obs = (best.successes.saturating_add(best.contradictions)) as f64;
            let p_laplace = ((best.successes as f64) + 1.0) / (n_obs + 2.0);
            let base_c = best.confidence.get().max(1e-6);
            let retention = safe_clamp(decayed.get() / base_c, 0.0, 1.0, 0.0);
            let p_eff = safe_clamp(0.5 + (p_laplace - 0.5) * retention, 0.01, 0.99, 0.5);
            let h_post = binary_entropy(p_eff);
            // Strip derived `latent:*`/`quad:*` keys so churn in derived features doesn't
            // spuriously reset exploratory entropy to 1.0.
            let state_seen = candidate.observed_features.is_empty()
                || knowledge
                    .samples_for_action(&candidate.action_name)
                    .iter()
                    .any(|s| features_equal_base(&s.features, &candidate.observed_features));
            if state_seen { h_post } else { binary_entropy(0.5) }
        };
        PredictedTrajectory {
            action_name: candidate.action_name.clone(),
            projection: UncertaintyHorizon::Projected {
                outcome: best.expected_effect.clone(),
                depth: candidate.horizon_depth,
                confidence: decayed,
            },
            preconditions_satisfied: missing.is_empty(),
            missing_preconditions: missing,
            expected_info_gain: info_gain,
            expected_goal_progress: progress,
        }
    } else if had_contradicted_match {
        // Distinguish actively contradicted mechanisms from never-observed actions:
        // zero goal progress, maximum epistemic uncertainty (`H(0.5)` = 1.0 bit).
        PredictedTrajectory {
            action_name: candidate.action_name.clone(),
            projection: UncertaintyHorizon::BeyondHorizonUnknown {
                depth: candidate.horizon_depth,
            },
            preconditions_satisfied: missing.is_empty(),
            missing_preconditions: missing,
            expected_info_gain: binary_entropy(0.5),
            expected_goal_progress: 0.0,
        }
    } else if candidate.is_epistemic_probe {
        let probe_conf = Reliability::new(0.50).unwrap_or(Reliability::ZERO);
        PredictedTrajectory {
            action_name: candidate.action_name.clone(),
            projection: UncertaintyHorizon::Projected {
                outcome: "observe_to_reduce_uncertainty".to_string(),
                depth: candidate.horizon_depth,
                confidence: probe_conf,
            },
            preconditions_satisfied: missing.is_empty(),
            missing_preconditions: missing,
            expected_info_gain: binary_entropy(0.5),
            expected_goal_progress: if is_goal_plan_step { probe_conf.get() } else { 0.0 },
        }
    } else {
        PredictedTrajectory {
            action_name: candidate.action_name.clone(),
            projection: UncertaintyHorizon::BeyondHorizonUnknown {
                depth: candidate.horizon_depth,
            },
            preconditions_satisfied: missing.is_empty(),
            missing_preconditions: missing,
            expected_info_gain: binary_entropy(0.5),
            expected_goal_progress: 0.0,
        }
    }
}

/// Bounded-depth multi-step forward beam planner (`A -> B -> C`) operating strictly over
/// empirically learned `KnowledgePrinciple` transitions with cycle detection & node budget.
#[allow(clippy::too_many_arguments)]
pub fn plan_multi_step(
    initial_features: &FeatureMap,
    available_actions: &[String],
    goal_predicates: &[FeaturePredicate],
    knowledge: &KnowledgeBase,
    max_depth: usize,
    beam_width: usize,
    max_expanded_nodes: usize,
    hop_decay_rate: f64,
) -> Option<MultiStepPlan> {
    plan_beam_internal(
        initial_features,
        available_actions,
        goal_predicates,
        knowledge,
        None,
        max_depth,
        beam_width,
        max_expanded_nodes,
        hop_decay_rate,
    )
}

/// Hierarchical bounded beam planner expanding BOTH primitive learned rules AND
/// synthesized reusable `MacroSkill`s (compressing multi-step search depth!).
/// Returns `steps` expanded cleanly to ordered primitive actions for execution.
#[allow(clippy::too_many_arguments)]
pub fn plan_hierarchical(
    initial_features: &FeatureMap,
    available_actions: &[String],
    goal_predicates: &[FeaturePredicate],
    knowledge: &KnowledgeBase,
    skills: &crate::skills::MacroSkillLibrary,
    max_depth: usize,
    beam_width: usize,
    max_expanded_nodes: usize,
    hop_decay_rate: f64,
) -> Option<MultiStepPlan> {
    plan_beam_internal(
        initial_features,
        available_actions,
        goal_predicates,
        knowledge,
        Some(skills),
        max_depth,
        beam_width,
        max_expanded_nodes,
        hop_decay_rate,
    )
}

/// Single shared beam-search engine backing both primitive and hierarchical planning (zero dup!).
#[allow(clippy::too_many_arguments)]
fn plan_beam_internal(
    initial_features: &FeatureMap,
    available_actions: &[String],
    goal_predicates: &[FeaturePredicate],
    knowledge: &KnowledgeBase,
    skills_opt: Option<&crate::skills::MacroSkillLibrary>,
    max_depth: usize,
    beam_width: usize,
    max_expanded_nodes: usize,
    hop_decay_rate: f64,
) -> Option<MultiStepPlan> {
    if goal_predicates.is_empty() || max_depth == 0 || beam_width == 0 || max_expanded_nodes == 0 {
        return None;
    }
    let satisfies_goal = |f: &FeatureMap| -> bool {
        goal_predicates.iter().all(|g| g.evaluate(f) == Some(true))
    };
    if satisfies_goal(initial_features) {
        return Some(MultiStepPlan {
            steps: Vec::new(),
            final_features: initial_features.clone(),
            joint_confidence: Reliability::ONE,
            goal_reached: true,
        });
    }

    let mut best_conf_by_state: BTreeMap<u64, f64> = BTreeMap::new();
    best_conf_by_state.insert(hash_features(initial_features), 1.0);
    let mut frontier: Vec<MultiStepPlan> = alloc::vec![MultiStepPlan {
        steps: Vec::new(),
        final_features: initial_features.clone(),
        joint_confidence: Reliability::ONE,
        goal_reached: false,
    }];

    let mut expanded = 0usize;
    let mut best_goal_plan: Option<MultiStepPlan> = None;

    for _depth in 0..max_depth {
        let mut next_layer: Vec<MultiStepPlan> = Vec::new();
        for node in &frontier {
            if expanded >= max_expanded_nodes {
                break;
            }
            expanded += 1;

            // Optional hierarchical macro-skill expansion (`1 macro-hop` spans `k` primitives).
            if let Some(skills) = skills_opt {
                for sk in skills.applicable(&node.final_features) {
                    if !sk.steps.iter().all(|s| available_actions.iter().any(|a| a == s)) {
                        continue;
                    }
                    // Skip a macro whose leading step is currently `Contradicted` or a known
                    // `NO_CHANGE` in this state (prevents re-planning loops after rule flips!).
                    if let Some(first_act) = sk.steps.first() {
                        if let Some(lead) = knowledge
                            .match_by_features(first_act, &node.final_features)
                            .into_iter()
                            .find(|r| r.status != EpistemicStatus::Superseded)
                        {
                            if lead.status == EpistemicStatus::Contradicted {
                                continue;
                            }
                            let already_holds = !lead.effects.is_empty() && {
                                let mut after = node.final_features.clone();
                                for ef in &lead.effects {
                                    ef.apply(&mut after);
                                }
                                crate::autolearn::diff_features(&node.final_features, &after)
                                    .is_no_change
                            };
                            if matches!(
                                lead.status,
                                EpistemicStatus::Verified | EpistemicStatus::Observed
                            ) && (lead.outcome_polarity == OutcomePolarity::NoChange
                                || already_holds)
                            {
                                continue;
                            }
                        }
                    }
                    let next_state = sk.apply_net_effects(&node.final_features);
                    let macro_hops = sk.steps.len().max(1) as u64;
                    let step_conf = sk
                        .reliability
                        .decay(hop_decay_rate, macro_hops)
                        .unwrap_or(Reliability::ZERO);
                    let joint = node.joint_confidence.scale(step_conf);
                    let sh = hash_features(&next_state);
                    let reached = satisfies_goal(&next_state);
                    if !reached
                        && best_conf_by_state
                            .get(&sh)
                            .is_some_and(|&prev| joint.get() <= prev + 1e-9)
                    {
                        continue;
                    }
                    if !reached {
                        best_conf_by_state.insert(sh, joint.get());
                    }
                    let mut steps = node.steps.clone();
                    for sub in &sk.steps {
                        steps.push(PlanStep {
                            action: sub.clone(),
                            principle_id: sk.id.clone(),
                            expected_effect: alloc::format!("macro:{}", sk.id),
                            step_confidence: step_conf,
                        });
                    }
                    let cand = MultiStepPlan {
                        steps,
                        final_features: next_state,
                        joint_confidence: joint,
                        goal_reached: reached,
                    };
                    if reached {
                        update_best_plan(&mut best_goal_plan, cand);
                    } else {
                        next_layer.push(cand);
                    }
                }
            }

            // Primitive empirical rule expansion.
            for act in available_actions {
                for pr in knowledge.match_by_features(act, &node.final_features) {
                    if pr.effects.is_empty()
                        || matches!(
                            pr.status,
                            EpistemicStatus::Contradicted | EpistemicStatus::Superseded
                        )
                    {
                        continue;
                    }
                    let mut next_state = node.final_features.clone();
                    for ef in &pr.effects {
                        ef.apply(&mut next_state);
                    }
                    let step_conf = pr
                        .confidence
                        .decay(hop_decay_rate, 1)
                        .unwrap_or(Reliability::ZERO);
                    let joint = node.joint_confidence.scale(step_conf);
                    let sh = hash_features(&next_state);
                    let reached = satisfies_goal(&next_state);
                    if !reached
                        && best_conf_by_state
                            .get(&sh)
                            .is_some_and(|&prev| joint.get() <= prev + 1e-9)
                    {
                        continue;
                    }
                    if !reached {
                        best_conf_by_state.insert(sh, joint.get());
                    }
                    let mut steps = node.steps.clone();
                    steps.push(PlanStep {
                        action: act.clone(),
                        principle_id: pr.id.as_str().to_string(),
                        expected_effect: pr.expected_effect.clone(),
                        step_confidence: step_conf,
                    });
                    let cand = MultiStepPlan {
                        steps,
                        final_features: next_state,
                        joint_confidence: joint,
                        goal_reached: reached,
                    };
                    if reached {
                        update_best_plan(&mut best_goal_plan, cand);
                    } else {
                        next_layer.push(cand);
                    }
                }
            }
        }
        if best_goal_plan.is_some() {
            return best_goal_plan;
        }
        next_layer.sort_by(|a, b| b.joint_confidence.get().total_cmp(&a.joint_confidence.get()));
        next_layer.truncate(beam_width);
        if next_layer.is_empty() {
            break;
        }
        frontier = next_layer;
    }
    best_goal_plan
}

fn update_best_plan(best: &mut Option<MultiStepPlan>, candidate: MultiStepPlan) {
    let replace = match best {
        None => true,
        Some(prev) => {
            candidate.joint_confidence.get() > prev.joint_confidence.get()
                || ((candidate.joint_confidence.get() - prev.joint_confidence.get()).abs() < 1e-6
                    && candidate.steps.len() < prev.steps.len())
        }
    };
    if replace {
        *best = Some(candidate);
    }
}

/// Stochastic MDP action choice using bounded **tree UCT Monte Carlo Tree Search**
/// (UCT selection with online `[0, 1]` reward normalization, multi-depth child expansion,
/// re-sampled stochastic transitions, random rollout, discounted backpropagation, and
/// min-support mean-Q root selection; pure `#![no_std]`, zero `unsafe` or external crates).
/// `step_fn(state, action, rng_sample_0_1) -> (next_state, reward, terminal)`.
#[allow(clippy::too_many_arguments)]
pub fn plan_mcts_uct<S, F>(
    initial_state: S,
    actions: &[String],
    iterations: usize,
    max_depth: usize,
    exploration_c: f64,
    gamma: f64,
    seed: u64,
    step_fn: F,
) -> Option<(String, f64)>
where
    S: Clone,
    F: Fn(&S, &str, f64) -> (S, f64, bool),
{
    use crate::math_depth::DeterministicRng;
    use ultron_contracts::{safe_ln, sqrt_no_std};

    if actions.is_empty() || iterations == 0 || max_depth == 0 {
        return None;
    }
    let k = actions.len();
    let g = safe_clamp(gamma, 0.0, 1.0, 0.9);
    let c_exp = if exploration_c.is_finite() && exploration_c >= 0.0 {
        exploration_c
    } else {
        1.4
    };
    let max_nodes = iterations.saturating_mul(2).clamp(64, 2048);
    let mut rng = DeterministicRng::new(seed);

    struct MctsNode {
        action_from_parent: Option<usize>,
        depth: usize,
        untried: Vec<usize>,
        children: Vec<usize>,
        visits: u64,
        value_sum: f64,
    }

    let mut nodes: Vec<MctsNode> = Vec::with_capacity(max_nodes.min(256));
    nodes.push(MctsNode {
        action_from_parent: None,
        depth: 0,
        untried: (0..k).rev().collect(),
        children: Vec::new(),
        visits: 0,
        value_sum: 0.0,
    });

    let mut min_ret = f64::INFINITY;
    let mut max_ret = f64::NEG_INFINITY;
    let mut path: Vec<(usize, f64)> = Vec::with_capacity(max_depth + 1);

    for _iter in 0..iterations {
        let mut cur_idx = 0usize;
        let mut cur_state = initial_state.clone();
        let mut cur_done = false;
        path.clear();

        // 1. Selection via UCT (re-samples stochastic transitions along selected path).
        // When the bounded arena is full, continue descending into already-expanded children
        // instead of stalling on a node whose `untried` actions can no longer be allocated.
        while !cur_done
            && nodes[cur_idx].depth < max_depth
            && !nodes[cur_idx].children.is_empty()
            && (nodes[cur_idx].untried.is_empty() || nodes.len() >= max_nodes)
        {
            let parent_visits = (nodes[cur_idx].visits.max(1)) as f64;
            let ln_parent = safe_ln(parent_visits).unwrap_or(0.0);
            let span = (max_ret - min_ret).max(1.0);
            let mut best_child = nodes[cur_idx].children[0];
            let mut best_ucb = f64::NEG_INFINITY;
            for &ch in &nodes[cur_idx].children {
                let cv = nodes[ch].visits.max(1) as f64;
                let mean = nodes[ch].value_sum / cv;
                let norm_mean = if min_ret.is_finite() && max_ret.is_finite() {
                    safe_clamp((mean - min_ret) / span, 0.0, 1.0, 0.5)
                } else {
                    0.5
                };
                let bonus = c_exp * sqrt_no_std(ln_parent / cv);
                let ucb = norm_mean + bonus;
                if ucb > best_ucb {
                    best_ucb = ucb;
                    best_child = ch;
                }
            }
            let Some(a_idx) = nodes[best_child].action_from_parent else {
                break;
            };
            let (ns, r, done) = step_fn(&cur_state, &actions[a_idx], rng.next_f64());
            let r_safe = if r.is_finite() { r } else { 0.0 };
            path.push((best_child, r_safe));
            cur_state = ns;
            cur_done = done;
            cur_idx = best_child;
        }

        // 2. Expansion of one untried child action (bounded arena).
        if !cur_done
            && nodes[cur_idx].depth < max_depth
            && !nodes[cur_idx].untried.is_empty()
            && nodes.len() < max_nodes
        {
            if let Some(a_idx) = nodes[cur_idx].untried.pop() {
                let (ns, r, done) = step_fn(&cur_state, &actions[a_idx], rng.next_f64());
                let r_safe = if r.is_finite() { r } else { 0.0 };
                let child_depth = nodes[cur_idx].depth + 1;
                let child_idx = nodes.len();
                let child_untried = if done || child_depth >= max_depth {
                    Vec::new()
                } else {
                    (0..k).rev().collect()
                };
                nodes.push(MctsNode {
                    action_from_parent: Some(a_idx),
                    depth: child_depth,
                    untried: child_untried,
                    children: Vec::new(),
                    visits: 0,
                    value_sum: 0.0,
                });
                nodes[cur_idx].children.push(child_idx);
                path.push((child_idx, r_safe));
                cur_state = ns;
                cur_done = done;
                cur_idx = child_idx;
            }
        }

        // 3. Random rollout to `max_depth` or terminal state.
        let mut rollout_ret = 0.0f64;
        let mut disc = 1.0f64;
        let mut depth = nodes[cur_idx].depth;
        while !cur_done && depth < max_depth {
            let pick = (rng.next_u64() as usize) % k;
            let (ns, r, done) = step_fn(&cur_state, &actions[pick], rng.next_f64());
            let r_safe = if r.is_finite() { r } else { 0.0 };
            rollout_ret += disc * r_safe;
            disc *= g;
            cur_state = ns;
            cur_done = done;
            depth += 1;
        }

        // 4. Discounted backpropagation along visited tree path up to root.
        let mut g_ret = rollout_ret;
        for &(node_idx, edge_r) in path.iter().rev() {
            g_ret = edge_r + g * g_ret;
            nodes[node_idx].visits += 1;
            nodes[node_idx].value_sum += g_ret;
            if g_ret < min_ret {
                min_ret = g_ret;
            }
            if g_ret > max_ret {
                max_ret = g_ret;
            }
        }
        nodes[0].visits += 1;
        nodes[0].value_sum += g_ret;
    }

    // Select best root action by mean Q among adequately sampled children (guards against both
    // single-visit lucky traps AND stale early-visit lock-in when a larger reward is found late!).
    let total_child_visits: u64 = nodes[0].children.iter().map(|&ch| nodes[ch].visits).sum();
    let min_support = (total_child_visits / ((k as u64).saturating_mul(4).max(1))).max(1);
    let mut best_action = 0usize;
    let mut best_q = f64::NEG_INFINITY;
    let mut found = false;
    for pass in 0..2 {
        for &ch in &nodes[0].children {
            let cv = nodes[ch].visits;
            if cv == 0 || (pass == 0 && cv < min_support) {
                continue;
            }
            let q = nodes[ch].value_sum / (cv as f64);
            if !found || q.total_cmp(&best_q) == core::cmp::Ordering::Greater {
                found = true;
                best_q = q;
                if let Some(a_idx) = nodes[ch].action_from_parent {
                    best_action = a_idx;
                }
            }
        }
        if found {
            break;
        }
    }
    if !found {
        return None;
    }
    Some((actions[best_action].clone(), best_q))
}
