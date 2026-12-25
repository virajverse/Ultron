//! Structural Meaning Construction Engine (`docs/02 §4`, Law 14).
//!
//! Moves beyond bare substring matching to 4-signal weighted grounding inside the World:
//! 1. Exact ID/label correspondence (optional),
//! 2. Structural feature-signature similarity (numeric tolerance + categorical/bool overlap),
//! 3. Relational / causal role binding,
//! 4. Working-focus coreference boost (resolving contextual references without guessing).
//!
//! Strict Ambiguity Margin Gate: when top-1 and top-2 candidates score too closely (or
//! none pass minimum grounding threshold), emits `needs_clarification = true` and `Unknown`.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use ultron_contracts::{
    EntityId, FeatureMap, FeatureValue, GoalId, ObservationId, ReliabilityOrUnknown, safe_clamp,
};

use crate::lexicon::LexiconEngine;
use crate::world::WorldSnapshot;

const MIN_GROUNDING_SCORE: f64 = 0.45;
const AMBIGUITY_MARGIN: f64 = 0.12;

#[derive(Clone, Debug, PartialEq)]
pub struct ConstructedMeaning {
    pub source_observation: ObservationId,
    pub surface_token: String,
    pub grounded_entities: Vec<EntityId>,
    pub grounding_scores: Vec<(EntityId, f64)>,
    pub missing_referent: bool,
    pub causal_relevance: Vec<String>,
    pub goal_significance: Vec<GoalId>,
    pub disambiguated_reading: Option<String>,
    pub needs_clarification: bool,
    pub ambiguity_reasons: Vec<String>,
    pub confidence: ReliabilityOrUnknown,
}

/// Computes normalized structural similarity in `[0.0, 1.0]` between query features
/// and a World entity's typed `FeatureMap` (zero surface-ID dependency!).
pub fn feature_signature_similarity(query: &FeatureMap, entity: &FeatureMap) -> f64 {
    if query.is_empty() || entity.is_empty() {
        return 0.0;
    }
    let mut matched_weight = 0.0;
    let mut total_weight = 0.0;
    for (k, qv) in query {
        total_weight += 1.0;
        if let Some(ev) = entity.get(k) {
            match (qv, ev) {
                (FeatureValue::Bool(a), FeatureValue::Bool(b)) => {
                    if a == b {
                        matched_weight += 1.0;
                    }
                }
                (FeatureValue::Cat(a), FeatureValue::Cat(b)) => {
                    if a.eq_ignore_ascii_case(b) {
                        matched_weight += 1.0;
                    }
                }
                (FeatureValue::Num(a), FeatureValue::Num(b)) if a.is_finite() && b.is_finite() => {
                    let scale = a.abs().max(b.abs()).max(1.0);
                    let rel_diff = (*a - *b).abs() / scale;
                    let sim = 1.0 / (1.0 + 4.0 * rel_diff);
                    matched_weight += sim;
                }
                _ => {}
            }
        }
    }
    if total_weight <= 1e-9 {
        0.0
    } else {
        safe_clamp(matched_weight / total_weight, 0.0, 1.0, 0.0)
    }
}

/// Full 4-signal grounding with optional structural query features & active working-focus refs.
#[allow(clippy::too_many_arguments)]
pub fn construct_meaning_structural(
    source_observation: ObservationId,
    surface_token: &str,
    hint_entity: Option<&EntityId>,
    query_features: Option<&FeatureMap>,
    working_focus_entities: &[EntityId],
    world: &WorldSnapshot,
    active_goals: &[(GoalId, String)],
    encoding_confidence: ReliabilityOrUnknown,
) -> ConstructedMeaning {
    construct_meaning_structural_with_thresholds(
        source_observation,
        surface_token,
        hint_entity,
        query_features,
        working_focus_entities,
        world,
        active_goals,
        encoding_confidence,
        MIN_GROUNDING_SCORE,
        AMBIGUITY_MARGIN,
    )
}

/// Same 4-signal grounding driven directly by caller-supplied `InnatePriors` thresholds.
#[allow(clippy::too_many_arguments)]
pub fn construct_meaning_structural_with_thresholds(
    source_observation: ObservationId,
    surface_token: &str,
    hint_entity: Option<&EntityId>,
    query_features: Option<&FeatureMap>,
    working_focus_entities: &[EntityId],
    world: &WorldSnapshot,
    active_goals: &[(GoalId, String)],
    encoding_confidence: ReliabilityOrUnknown,
    min_grounding_score: f64,
    ambiguity_margin: f64,
) -> ConstructedMeaning {
    construct_meaning_with_lexicon(
        source_observation,
        surface_token,
        hint_entity,
        query_features,
        working_focus_entities,
        world,
        active_goals,
        None,
        encoding_confidence,
        min_grounding_score,
        ambiguity_margin,
    )
}

/// Full 5-signal embodied grounding integrating learned zero-LLM `LexiconEngine` bindings
/// (`ent:<id>`, `feat:<k>=<v>`) alongside exact ID/label, feature similarity, focus, and goals.
#[allow(clippy::too_many_arguments)]
pub fn construct_meaning_with_lexicon(
    source_observation: ObservationId,
    surface_token: &str,
    hint_entity: Option<&EntityId>,
    query_features: Option<&FeatureMap>,
    working_focus_entities: &[EntityId],
    world: &WorldSnapshot,
    active_goals: &[(GoalId, String)],
    lexicon: Option<&LexiconEngine>,
    encoding_confidence: ReliabilityOrUnknown,
    min_grounding_score: f64,
    ambiguity_margin: f64,
) -> ConstructedMeaning {
    let token_lc = surface_token.to_lowercase();
    let lex_boosts = lexicon
        .map(|lx| lx.target_boosts_for_token(surface_token))
        .unwrap_or_default();
    let mut scored: Vec<(EntityId, f64)> = Vec::new();

    for (eid, ent) in world.entities.iter() {
        // Never ground current referring expressions onto retired/superseded entities.
        if ent.status == ultron_contracts::EpistemicStatus::Superseded {
            continue;
        }
        let mut score = 0.0;
        if hint_entity == Some(eid) {
            score += 0.85;
        }
        if !token_lc.is_empty()
            && (ent.label.to_lowercase() == token_lc || eid.as_str().to_lowercase() == token_lc)
        {
            score += 0.65;
        }
        // Emergent embodied word binding boost (`ent:<id>` or `feat:<k>=<canonical_val>`)
        let mut best_lex = 0.0f64;
        for (target_key, weight) in &lex_boosts {
            if let Some(ent_target) = target_key.strip_prefix("ent:") {
                let tgt_lc = ent_target.to_lowercase();
                if tgt_lc == eid.as_str().to_lowercase() || tgt_lc == ent.label.to_lowercase() {
                    best_lex = best_lex.max(*weight);
                }
            } else if target_key.starts_with("feat:") {
                // Exact canonical key matching avoids delimiter bugs if key/value contains '='.
                let tgt_lc = target_key.to_lowercase();
                for (fk, fv) in &ent.features {
                    if crate::lexicon::format_feature_target_key(fk, fv).to_lowercase() == tgt_lc {
                        best_lex = best_lex.max(*weight * 0.85);
                        break;
                    }
                }
            }
        }
        score += best_lex;
        if let Some(qf) = query_features {
            score += 0.70 * feature_signature_similarity(qf, &ent.features);
        }
        if working_focus_entities.iter().any(|f| f == eid) {
            score += 0.18;
        }
        let goal_hit = active_goals.iter().any(|(_, s)| {
            let sl = s.to_lowercase();
            sl.contains(&eid.as_str().to_lowercase())
                || (!token_lc.is_empty() && ent.label.to_lowercase() == token_lc && sl.contains(&token_lc))
        });
        if goal_hit {
            score += 0.15;
        }
        if score >= min_grounding_score {
            // Keep raw unclamped score for accurate ranking and ambiguity margin checks!
            scored.push((eid.clone(), score));
        }
    }

    scored.sort_by(|a, b| {
        let sa = if a.1.is_nan() {
            f64::NEG_INFINITY
        } else {
            a.1
        };
        let sb = if b.1.is_nan() {
            f64::NEG_INFINITY
        } else {
            b.1
        };
        sb.total_cmp(&sa).then_with(|| a.0.cmp(&b.0))
    });

    let mut ambiguity_reasons = Vec::new();
    let missing_referent = scored.is_empty();
    let ambiguous_tie = if scored.len() >= 2 {
        (scored[0].1 - scored[1].1) < ambiguity_margin
    } else {
        false
    };

    if missing_referent {
        ambiguity_reasons.push("ungrounded_referent_in_world".to_string());
    } else if ambiguous_tie {
        ambiguity_reasons.push("ambiguous_top_candidates_within_margin".to_string());
    }

    let grounded: Vec<EntityId> = if ambiguous_tie {
        scored.iter().take(2).map(|(id, _)| id.clone()).collect()
    } else if let Some((best, _)) = scored.first() {
        alloc::vec![best.clone()]
    } else {
        Vec::new()
    };

    let mut causal_relevance = Vec::new();
    for rel in world.relations.values() {
        if rel.is_causal && grounded.iter().any(|g| g == &rel.from_entity || g == &rel.to_entity) {
            causal_relevance.push(format!(
                "{} --{}--> {}",
                rel.from_entity.as_str(),
                rel.predicate,
                rel.to_entity.as_str()
            ));
        }
    }

    let mut goal_significance = Vec::new();
    for (gid, summary) in active_goals {
        let sum_lc = summary.to_lowercase();
        if (!token_lc.is_empty() && sum_lc.contains(&token_lc))
            || grounded
                .iter()
                .any(|g| sum_lc.contains(&g.as_str().to_lowercase()))
        {
            goal_significance.push(gid.clone());
        }
    }

    let disambiguated_reading = if !missing_referent && !ambiguous_tie {
        let best = &grounded[0];
        let label = world
            .entities
            .get(best)
            .map(|e| e.label.as_str())
            .unwrap_or(best.as_str());
        Some(if !goal_significance.is_empty() {
            format!("entity:{} (goal_relevant:{})", label, goal_significance.len())
        } else if !causal_relevance.is_empty() {
            format!("entity:{} (causal_links:{})", label, causal_relevance.len())
        } else {
            format!("entity:{} (grounded:{:.2})", label, scored[0].1)
        })
    } else {
        None
    };

    let needs_clarification = !ambiguity_reasons.is_empty();
    let confidence = if needs_clarification {
        ReliabilityOrUnknown::Unknown
    } else {
        encoding_confidence
    };

    ConstructedMeaning {
        source_observation,
        surface_token: surface_token.to_string(),
        grounded_entities: grounded,
        grounding_scores: scored,
        missing_referent,
        causal_relevance,
        goal_significance,
        disambiguated_reading,
        needs_clarification,
        ambiguity_reasons,
        confidence,
    }
}
