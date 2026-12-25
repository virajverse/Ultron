//! Hierarchical Macro-Skill / Option Synthesis (`Laws 8, 16, 19`).
//!
//! Compresses repeatedly verified multi-step causal plans (`A -> B -> ...`) into
//! reusable hierarchical skills with lifted entry preconditions and sequentially
//! composed net `FeatureEffect`s. Hierarchical planning expands both primitives
//! and verified/observed macro-skills, reducing search depth on composite tasks
//! while keeping primitive step-by-step execution intact.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use ultron_contracts::{
    EpistemicStatus, FeatureEffect, FeatureMap, FeaturePredicate, KernelEvent, MacroSkillEvent,
    Reliability, Sha256, safe_clamp,
};

use crate::knowledge::KnowledgeBase;
use crate::prediction::MultiStepPlan;

const MAX_SKILLS: usize = 48;

/// Synthesized compound option composed of primitive steps.
#[derive(Clone, Debug, PartialEq)]
pub struct MacroSkill {
    pub id: String,
    pub steps: Vec<String>,
    pub entry_predicates: Vec<FeaturePredicate>,
    pub net_effects: Vec<FeatureEffect>,
    pub success_count: u32,
    pub failure_count: u32,
    pub status: EpistemicStatus,
    pub reliability: Reliability,
}

impl MacroSkill {
    pub fn matches_features(&self, features: &FeatureMap) -> bool {
        self.entry_predicates
            .iter()
            .all(|p| p.evaluate(features) == Some(true))
    }

    pub fn apply_net_effects(&self, features: &FeatureMap) -> FeatureMap {
        let mut out = features.clone();
        for ef in &self.net_effects {
            ef.apply(&mut out);
        }
        out
    }
}

/// Composes sequential `FeatureEffect`s (later writes override earlier ones on the same key;
/// numeric deltas sum cleanly!).
pub fn compose_effects(step_effects: &[Vec<FeatureEffect>]) -> Vec<FeatureEffect> {
    let mut by_key: BTreeMap<String, FeatureEffect> = BTreeMap::new();
    for effects in step_effects {
        for ef in effects {
            let key = match ef {
                FeatureEffect::SetBool { key, .. }
                | FeatureEffect::SetCat { key, .. }
                | FeatureEffect::SetNum { key, .. }
                | FeatureEffect::DeltaNum { key, .. }
                | FeatureEffect::Clear { key } => key.clone(),
            };
            match (by_key.get(&key), ef) {
                (
                    Some(FeatureEffect::DeltaNum { delta: prev, .. }),
                    FeatureEffect::DeltaNum { delta: cur, .. },
                ) => {
                    let sum = *prev + *cur;
                    if sum.abs() <= 1e-9 {
                        by_key.remove(&key);
                    } else if sum.is_finite() {
                        by_key.insert(
                            key.clone(),
                            FeatureEffect::DeltaNum { key, delta: sum },
                        );
                    }
                }
                (
                    Some(FeatureEffect::SetNum { value: prev, .. }),
                    FeatureEffect::DeltaNum { delta: cur, .. },
                ) => {
                    let next = *prev + *cur;
                    if next.is_finite() {
                        by_key.insert(key.clone(), FeatureEffect::SetNum { key, value: next });
                    }
                }
                (Some(FeatureEffect::Clear { .. }), FeatureEffect::DeltaNum { .. }) => {
                    // A delta cannot shift a cleared/absent key; preserve `Clear`!
                }
                (_, FeatureEffect::DeltaNum { delta, .. }) if !delta.is_finite() => {}
                (_, FeatureEffect::SetNum { value, .. }) if !value.is_finite() => {}
                _ => {
                    by_key.insert(key, ef.clone());
                }
            }
        }
    }
    by_key.into_values().collect()
}

/// Bounded skill library persisting synthesized hierarchical macro-options.
#[derive(Clone, Debug, Default)]
pub struct MacroSkillLibrary {
    skills: BTreeMap<String, MacroSkill>,
    seq_to_id: BTreeMap<String, String>,
    counter: u64,
}

impl MacroSkillLibrary {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn all(&self) -> impl Iterator<Item = &MacroSkill> {
        self.skills.values()
    }

    pub fn get(&self, id: &str) -> Option<&MacroSkill> {
        self.skills.get(id)
    }

    pub fn len(&self) -> usize {
        self.skills.len()
    }

    pub fn is_empty(&self) -> bool {
        self.skills.is_empty()
    }

    /// Synthesizes or reinforces a reusable macro-skill from a verified `MultiStepPlan`
    /// (`len >= 2`), lifting entry preconditions by subtracting internal step effects.
    pub fn synthesize_from_plan(
        &mut self,
        plan: &MultiStepPlan,
        knowledge: &KnowledgeBase,
    ) -> Option<KernelEvent> {
        if plan.steps.len() < 2 || !plan.goal_reached {
            return None;
        }
        let step_names: Vec<String> = plan.steps.iter().map(|s| s.action.clone()).collect();
        let sig = step_names.join(">>");

        // Gather entry preconditions (value-sound lifting: only lift a predicate if an earlier
        // step explicitly produced a matching value on that key!) and net effects.
        let mut produced_effects: BTreeMap<String, FeatureEffect> = BTreeMap::new();
        let mut entry_preds: Vec<FeaturePredicate> = Vec::new();
        let mut step_effects: Vec<Vec<FeatureEffect>> = Vec::new();
        let mut prev_skill_id: Option<String> = None;

        for step in &plan.steps {
            // Skip consecutive duplicate `MacroSkill` IDs emitted when `plan_beam_internal`
            // expands one multi-step macro-skill into `k` primitive `PlanStep`s (C2).
            if prev_skill_id.as_deref() == Some(step.principle_id.as_str())
                && self.skills.contains_key(&step.principle_id)
            {
                continue;
            }
            let (preds, effs): (Vec<FeaturePredicate>, Vec<FeatureEffect>) = if let Some(pr) =
                knowledge.all().find(|p| p.id.as_str() == step.principle_id)
            {
                prev_skill_id = None;
                (pr.predicates.clone(), pr.effects.clone())
            } else if let Some(sk) = self.skills.get(&step.principle_id) {
                prev_skill_id = Some(step.principle_id.clone());
                (sk.entry_predicates.clone(), sk.net_effects.clone())
            } else {
                return None;
            };
            for pred in &preds {
                let satisfied_by_prior = match (produced_effects.get(pred.key()), pred) {
                    (Some(FeatureEffect::SetBool { value: v, .. }), FeaturePredicate::EqBool { expected: e, .. }) => v == e,
                    (Some(FeatureEffect::SetCat { value: v, .. }), FeaturePredicate::EqCat { expected: e, .. }) => v == e,
                    (Some(FeatureEffect::SetNum { value: v, .. }), FeaturePredicate::GtNum { threshold: t, .. }) => *v > *t,
                    (Some(FeatureEffect::SetNum { value: v, .. }), FeaturePredicate::LeNum { threshold: t, .. }) => *v <= *t,
                    (Some(FeatureEffect::DeltaNum { .. }), _) => false,
                    (Some(FeatureEffect::Clear { .. }), _) => false,
                    _ => false,
                };
                if !satisfied_by_prior
                    && !entry_preds
                        .iter()
                        .any(|e| e.canonical_string() == pred.canonical_string())
                {
                    entry_preds.push(pred.clone());
                }
            }
            for ef in &effs {
                let k = match ef {
                    FeatureEffect::SetBool { key, .. }
                    | FeatureEffect::SetCat { key, .. }
                    | FeatureEffect::SetNum { key, .. }
                    | FeatureEffect::DeltaNum { key, .. }
                    | FeatureEffect::Clear { key } => key.clone(),
                };
                produced_effects.insert(k, ef.clone());
            }
            step_effects.push(effs);
        }

        let net_effects = compose_effects(&step_effects);
        if net_effects.is_empty() {
            return None;
        }

        let event = if let Some(existing_id) = self.seq_to_id.get(&sig).cloned() {
            let skill = self.skills.get_mut(&existing_id)?;
            skill.success_count = skill.success_count.saturating_add(1);
            let total = skill.success_count.saturating_add(skill.failure_count).max(1) as f64;
            skill.reliability = Reliability::new(safe_clamp(
                skill.success_count as f64 / total,
                0.05,
                0.99,
                0.5,
            ))
            .unwrap_or(Reliability::ZERO);
            if skill.success_count >= 2 && skill.failure_count == 0 {
                skill.status = EpistemicStatus::Verified;
            } else if skill.success_count > skill.failure_count {
                skill.status = EpistemicStatus::Observed;
            }
            skill_to_event(skill)
        } else {
            if self.skills.len() >= MAX_SKILLS {
                // Evict lowest-reliability `Contradicted` skill first to make room cleanly.
                let evict_id = self
                    .skills
                    .values()
                    .filter(|s| s.status == EpistemicStatus::Contradicted)
                    .min_by(|a, b| {
                        a.reliability
                            .get()
                            .total_cmp(&b.reliability.get())
                            .then_with(|| a.id.cmp(&b.id))
                    })
                    .map(|s| s.id.clone());
                if let Some(eid) = evict_id {
                    if let Some(old) = self.skills.remove(&eid) {
                        self.seq_to_id.remove(&old.steps.join(">>"));
                    }
                } else {
                    return None;
                }
            }
            let id = format!("skill_{}", self.counter);
            self.counter = self.counter.saturating_add(1);
            let rel = Reliability::new(safe_clamp(plan.joint_confidence.get(), 0.10, 0.95, 0.5))
                .unwrap_or(Reliability::ZERO);
            let skill = MacroSkill {
                id: id.clone(),
                steps: step_names,
                entry_predicates: entry_preds,
                net_effects,
                success_count: 1,
                failure_count: 0,
                status: EpistemicStatus::Observed,
                reliability: rel,
            };
            self.seq_to_id.insert(sig, id.clone());
            self.skills.insert(id, skill.clone());
            skill_to_event(&skill)
        };
        Some(event)
    }

    /// Records empirical outcome when executing a macro-skill (downgrades to `Contradicted` on fail).
    pub fn record_outcome(&mut self, skill_id: &str, succeeded: bool) -> Option<KernelEvent> {
        let skill = self.skills.get_mut(skill_id)?;
        if succeeded {
            skill.success_count = skill.success_count.saturating_add(1);
        } else {
            skill.failure_count = skill.failure_count.saturating_add(1);
        }
        let total = skill.success_count.saturating_add(skill.failure_count).max(1) as f64;
        let ratio = (skill.success_count as f64) / total;
        skill.reliability =
            Reliability::new(safe_clamp(ratio, 0.05, 0.99, 0.5)).unwrap_or(Reliability::ZERO);
        if !succeeded && ratio < 0.65 {
            skill.status = EpistemicStatus::Contradicted;
        } else if succeeded && skill.success_count >= 2 && skill.failure_count == 0 {
            skill.status = EpistemicStatus::Verified;
        } else {
            skill.status = EpistemicStatus::Observed;
        }
        Some(skill_to_event(skill))
    }

    /// Finds applicable non-contradicted macro-skills whose entry predicates hold on `features`.
    pub fn applicable(&self, features: &FeatureMap) -> Vec<&MacroSkill> {
        let mut hits: Vec<&MacroSkill> = self
            .skills
            .values()
            .filter(|s| {
                matches!(s.status, EpistemicStatus::Verified | EpistemicStatus::Observed)
                    && s.matches_features(features)
            })
            .collect();
        hits.sort_by(|a, b| {
            b.steps
                .len()
                .cmp(&a.steps.len())
                .then_with(|| b.reliability.get().total_cmp(&a.reliability.get()))
                .then_with(|| a.id.cmp(&b.id))
        });
        hits
    }

    /// Expands a hierarchical macro-plan step back down to its ordered primitive action queue.
    pub fn replay_event(&mut self, event: &KernelEvent) {
        if let KernelEvent::MacroSkillUpserted(ev) = event {
            let sig = ev.steps.join(">>");
            if !self.skills.contains_key(&ev.skill_id) && self.skills.len() >= MAX_SKILLS {
                if let Some(eid) = self
                    .skills
                    .values()
                    .filter(|s| s.status == EpistemicStatus::Contradicted)
                    .min_by(|a, b| {
                        a.reliability
                            .get()
                            .total_cmp(&b.reliability.get())
                            .then_with(|| a.id.cmp(&b.id))
                    })
                    .map(|s| s.id.clone())
                {
                    if let Some(old) = self.skills.remove(&eid) {
                        self.seq_to_id.remove(&old.steps.join(">>"));
                    }
                }
            }
            self.seq_to_id.insert(sig, ev.skill_id.clone());
            if let Some(num_str) = ev.skill_id.strip_prefix("skill_") {
                if let Ok(idx) = num_str.parse::<u64>() {
                    if idx >= self.counter {
                        self.counter = idx.saturating_add(1);
                    }
                }
            }
            self.skills.insert(
                ev.skill_id.clone(),
                MacroSkill {
                    id: ev.skill_id.clone(),
                    steps: ev.steps.clone(),
                    entry_predicates: ev.entry_predicates.clone(),
                    net_effects: ev.net_effects.clone(),
                    success_count: ev.success_count,
                    failure_count: ev.failure_count,
                    status: ev.status,
                    reliability: ev.reliability,
                },
            );
        }
    }

    pub fn hash_into(&self, h: &mut Sha256) {
        h.update_u64(self.counter);
        h.update_u64(self.seq_to_id.len() as u64);
        for (sig, id) in &self.seq_to_id {
            h.update_str(sig);
            h.update_str(id);
        }
        h.update_u64(self.skills.len() as u64);
        for (id, s) in &self.skills {
            h.update_str(id);
            h.update_u64(s.status as u64);
            h.update_u64(s.success_count as u64);
            h.update_u64(s.failure_count as u64);
            h.update_f64(s.reliability.get());
            for st in &s.steps {
                h.update_str(st);
            }
            h.update_u64(s.entry_predicates.len() as u64);
            for p in &s.entry_predicates {
                h.update_str(&p.canonical_string());
            }
            h.update_u64(s.net_effects.len() as u64);
            for ef in &s.net_effects {
                h.update_str(&ef.canonical_string());
            }
        }
    }

    pub(crate) fn write_state(
        &self,
        e: &mut ultron_contracts::BinEncoder,
    ) -> Result<(), ultron_contracts::PortError> {
        e.write_u64(self.counter);
        e.write_map(&self.seq_to_id, |en, k| en.write_str(k), |en, v| en.write_str(v))?;
        e.write_map(
            &self.skills,
            |en, k| en.write_str(k),
            |en, s| {
                en.write_str(&s.id)?;
                en.write_vec(&s.steps, |e2, st| e2.write_str(st))?;
                en.write_vec(&s.entry_predicates, |e2, p| e2.write_feature_predicate(p))?;
                en.write_vec(&s.net_effects, |e2, ef| e2.write_feature_effect(ef))?;
                en.write_u32(s.success_count);
                en.write_u32(s.failure_count);
                en.write_status(s.status);
                en.write_rel(s.reliability);
                Ok(())
            },
        )
    }

    pub(crate) fn read_state(
        d: &mut ultron_contracts::BinDecoder<'_>,
    ) -> Result<Self, ultron_contracts::PortError> {
        let counter = d.read_u64()?;
        let seq_to_id = d.read_map(|de| de.read_str(), |de| de.read_str())?;
        let skills = d.read_map(
            |de| de.read_str(),
            |de| {
                Ok(MacroSkill {
                    id: de.read_str()?,
                    steps: de.read_vec(|d2| d2.read_str())?,
                    entry_predicates: de.read_vec(|d2| d2.read_feature_predicate())?,
                    net_effects: de.read_vec(|d2| d2.read_feature_effect())?,
                    success_count: de.read_u32()?,
                    failure_count: de.read_u32()?,
                    status: de.read_status()?,
                    reliability: de.read_rel()?,
                })
            },
        )?;
        if skills.len() > MAX_SKILLS || seq_to_id.len() > MAX_SKILLS {
            return Err(ultron_contracts::PortError {
                adapter: "ultron-core".into(),
                detail: "macro skill library exceeds MAX_SKILLS".into(),
            });
        }
        Ok(Self {
            skills,
            seq_to_id,
            counter,
        })
    }
}

fn skill_to_event(s: &MacroSkill) -> KernelEvent {
    KernelEvent::MacroSkillUpserted(MacroSkillEvent {
        skill_id: s.id.clone(),
        steps: s.steps.clone(),
        entry_predicates: s.entry_predicates.clone(),
        net_effects: s.net_effects.clone(),
        success_count: s.success_count,
        failure_count: s.failure_count,
        status: s.status,
        reliability: s.reliability,
    })
}
