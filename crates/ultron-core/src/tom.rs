//! Theory of Mind: Multi-Agent Belief Tracking & False-Belief Detection (`Laws 2, 3, 14, 18`).
//!
//! Tracks arbitrary external agents (zero hardcoded user UUIDs!) strictly separate from
//! the Brain's own Single Coherent World:
//! - Infers `AgentEngagementState` from observed interaction latency/interval stats.
//! - Maintains per-agent beliefs (`Observed` / `Hypothesis` / `Unknown`).
//! - Detects **false beliefs & knowledge asymmetry** between Brain's grounded World and
//!   an external agent's mental model — enabling accurate prediction of what another
//!   agent will do and targeted clarification!
//! - Losslessly event-sourced via `AgentBeliefUpdated` with SHA-256 `hash_into`.

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use ultron_contracts::{
    AgentBeliefEvent, AgentEngagementState, EpistemicStatus, FeatureMap, FeatureValue, KernelEvent,
    MonotonicTick, Reliability, Sha256,
};

const MAX_AGENTS: usize = 32;
const MAX_BELIEFS_PER_AGENT: usize = 64;

#[derive(Clone, Debug, PartialEq)]
pub struct AgentBeliefRecord {
    pub value: Option<FeatureValue>,
    pub status: EpistemicStatus,
    pub confidence: Reliability,
    pub observed_tick: MonotonicTick,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AgentModel {
    pub agent_id: String,
    pub engagement: AgentEngagementState,
    pub last_interaction_tick: Option<MonotonicTick>,
    pub interaction_count: u64,
    pub avg_gap_ticks: f64,
    pub beliefs: BTreeMap<String, AgentBeliefRecord>,
}

/// Detected discrepancy between Brain's grounded reality estimate and an agent's belief.
#[derive(Clone, Debug, PartialEq)]
pub struct BeliefAsymmetry {
    pub agent_id: String,
    pub key: String,
    pub brain_value: FeatureValue,
    pub agent_belief: Option<FeatureValue>,
    pub is_false_belief: bool,
}

#[derive(Clone, Debug, Default)]
pub struct TheoryOfMind {
    agents: BTreeMap<String, AgentModel>,
}

impl TheoryOfMind {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn agent(&self, agent_id: &str) -> Option<&AgentModel> {
        self.agents.get(agent_id)
    }

    pub fn len(&self) -> usize {
        self.agents.len()
    }

    pub fn is_empty(&self) -> bool {
        self.agents.is_empty()
    }

    pub fn agents(&self) -> impl Iterator<Item = &AgentModel> {
        self.agents.values()
    }

    /// Updates one belief entry inside `agent_id`'s mental model and refreshes engagement
    /// state from interaction cadence (never mutating Brain's own World!).
    pub fn record_agent_belief(
        &mut self,
        agent_id: &str,
        key: String,
        value: Option<FeatureValue>,
        status: EpistemicStatus,
        confidence: Reliability,
        tick: MonotonicTick,
    ) -> Option<KernelEvent> {
        if agent_id.is_empty() || key.is_empty() {
            return None;
        }
        if !self.agents.contains_key(agent_id) && self.agents.len() >= MAX_AGENTS {
            return None;
        }
        let model = self
            .agents
            .entry(agent_id.to_string())
            .or_insert_with(|| AgentModel {
                agent_id: agent_id.to_string(),
                engagement: AgentEngagementState::Unknown,
                last_interaction_tick: None,
                interaction_count: 0,
                avg_gap_ticks: 0.0,
                beliefs: BTreeMap::new(),
            });

        if let Some(prev_tick) = model.last_interaction_tick {
            if tick > prev_tick {
                let gap = tick.elapsed_since(prev_tick) as f64;
                model.interaction_count = model.interaction_count.saturating_add(1);
                let n = model.interaction_count as f64;
                model.avg_gap_ticks += (gap - model.avg_gap_ticks) / n;
                model.engagement = classify_engagement(gap, model.avg_gap_ticks);
            }
        } else {
            model.interaction_count = 1;
            model.engagement = AgentEngagementState::Active;
        }
        if model
            .last_interaction_tick
            .is_none_or(|prev| tick >= prev)
        {
            model.last_interaction_tick = Some(tick);
        }

        if !model.beliefs.contains_key(&key) && model.beliefs.len() >= MAX_BELIEFS_PER_AGENT {
            // Evict oldest belief deterministically.
            if let Some(oldest_key) = model
                .beliefs
                .iter()
                .min_by_key(|(_, b)| b.observed_tick.0)
                .map(|(k, _)| k.clone())
            {
                model.beliefs.remove(&oldest_key);
            }
        }

        let (effective_status, effective_conf) = if value.is_none() {
            (EpistemicStatus::Unknown, Reliability::ZERO)
        } else {
            (status, confidence)
        };
        model.beliefs.insert(
            key.clone(),
            AgentBeliefRecord {
                value: value.clone(),
                status: effective_status,
                confidence: effective_conf,
                observed_tick: tick,
            },
        );
        Some(KernelEvent::AgentBeliefUpdated(AgentBeliefEvent {
            agent_id: agent_id.to_string(),
            key,
            value,
            status: effective_status,
            confidence: effective_conf,
            engagement: model.engagement,
            observed_tick: tick,
        }))
    }

    /// Detects false beliefs (`agent_val != brain_val`) and knowledge gaps (`agent` never saw `key`)
    /// relative to Brain's grounded `brain_features`.
    pub fn detect_asymmetries(
        &self,
        agent_id: &str,
        brain_features: &FeatureMap,
    ) -> Vec<BeliefAsymmetry> {
        let Some(model) = self.agents.get(agent_id) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for (k, brain_val) in brain_features {
            match model.beliefs.get(k) {
                Some(ab) => match &ab.value {
                    Some(av) => {
                        let differs = match (av, brain_val) {
                            (FeatureValue::Num(a), FeatureValue::Num(b)) => (a - b).abs() > 1e-6,
                            _ => av != brain_val,
                        };
                        if differs {
                            out.push(BeliefAsymmetry {
                                agent_id: model.agent_id.clone(),
                                key: k.clone(),
                                brain_value: brain_val.clone(),
                                agent_belief: Some(av.clone()),
                                is_false_belief: true,
                            });
                        }
                    }
                    None => out.push(BeliefAsymmetry {
                        agent_id: model.agent_id.clone(),
                        key: k.clone(),
                        brain_value: brain_val.clone(),
                        agent_belief: None,
                        is_false_belief: false,
                    }),
                },
                None => out.push(BeliefAsymmetry {
                    agent_id: model.agent_id.clone(),
                    key: k.clone(),
                    brain_value: brain_val.clone(),
                    agent_belief: None,
                    is_false_belief: false,
                }),
            }
        }
        out
    }

    /// Estimates 2nd-order belief: what `observer_agent` thinks `subject_agent` knows about `key`
    /// using composite key `tom:<subject_agent>:<key>` inside `observer_agent`'s model.
    pub fn second_order_belief(
        &self,
        observer_agent: &str,
        subject_agent: &str,
        key: &str,
    ) -> Option<&AgentBeliefRecord> {
        let composite = alloc::format!("tom:{}:{}", subject_agent, key);
        self.agents.get(observer_agent)?.beliefs.get(&composite)
    }

    pub fn replay_event(&mut self, event: &KernelEvent) {
        if let KernelEvent::AgentBeliefUpdated(ev) = event {
            if !self.agents.contains_key(&ev.agent_id) && self.agents.len() >= MAX_AGENTS {
                return;
            }
            let model = self
                .agents
                .entry(ev.agent_id.clone())
                .or_insert_with(|| AgentModel {
                    agent_id: ev.agent_id.clone(),
                    engagement: ev.engagement,
                    last_interaction_tick: None,
                    interaction_count: 0,
                    avg_gap_ticks: 0.0,
                    beliefs: BTreeMap::new(),
                });
            if let Some(prev_tick) = model.last_interaction_tick {
                if ev.observed_tick > prev_tick {
                    let gap = ev.observed_tick.elapsed_since(prev_tick) as f64;
                    model.interaction_count = model.interaction_count.saturating_add(1);
                    let n = model.interaction_count as f64;
                    model.avg_gap_ticks += (gap - model.avg_gap_ticks) / n;
                }
            } else {
                model.interaction_count = 1;
            }
            if model
                .last_interaction_tick
                .is_none_or(|prev| ev.observed_tick >= prev)
            {
                model.last_interaction_tick = Some(ev.observed_tick);
            }
            model.engagement = ev.engagement;
            if !model.beliefs.contains_key(&ev.key) && model.beliefs.len() >= MAX_BELIEFS_PER_AGENT
            {
                if let Some(oldest_key) = model
                    .beliefs
                    .iter()
                    .min_by_key(|(_, b)| b.observed_tick.0)
                    .map(|(k, _)| k.clone())
                {
                    model.beliefs.remove(&oldest_key);
                }
            }
            model.beliefs.insert(
                ev.key.clone(),
                AgentBeliefRecord {
                    value: ev.value.clone(),
                    status: ev.status,
                    confidence: ev.confidence,
                    observed_tick: ev.observed_tick,
                },
            );
        }
    }

    pub fn hash_into(&self, h: &mut Sha256) {
        h.update_u64(self.agents.len() as u64);
        for (aid, m) in &self.agents {
            h.update_str(aid);
            h.update_u64(m.engagement as u64);
            h.update_u64(m.last_interaction_tick.map(|t| t.0).unwrap_or(0));
            h.update_u64(m.interaction_count);
            h.update_f64(m.avg_gap_ticks);
            h.update_u64(m.beliefs.len() as u64);
            for (k, b) in &m.beliefs {
                h.update_str(k);
                h.update_u64(b.status as u64);
                h.update_f64(b.confidence.get());
                h.update_u64(b.observed_tick.0);
                h.update_u64(b.value.is_some() as u64);
                if let Some(v) = &b.value {
                    h.update_str(&v.canonical_string());
                }
            }
        }
    }

    pub(crate) fn write_state(
        &self,
        e: &mut ultron_contracts::BinEncoder,
    ) -> Result<(), ultron_contracts::PortError> {
        e.write_map(
            &self.agents,
            |en, k| en.write_str(k),
            |en, a| {
                en.write_str(&a.agent_id)?;
                en.write_u8(match a.engagement {
                    AgentEngagementState::Active => 0,
                    AgentEngagementState::Focused => 1,
                    AgentEngagementState::Passive => 2,
                    AgentEngagementState::Disengaged => 3,
                    AgentEngagementState::Overloaded => 4,
                    AgentEngagementState::Unknown => 5,
                });
                en.write_opt(&a.last_interaction_tick, |en2, t| {
                    en2.write_u64(t.0);
                    Ok(())
                })?;
                en.write_u64(a.interaction_count);
                en.write_f64(a.avg_gap_ticks);
                en.write_map(
                    &a.beliefs,
                    |en2, bk| en2.write_str(bk),
                    |en2, bv| {
                        en2.write_opt(&bv.value, |en3, fv| en3.write_feature_value(fv))?;
                        en2.write_status(bv.status);
                        en2.write_rel(bv.confidence);
                        en2.write_u64(bv.observed_tick.0);
                        Ok(())
                    },
                )
            },
        )
    }

    pub(crate) fn read_state(
        d: &mut ultron_contracts::BinDecoder<'_>,
    ) -> Result<Self, ultron_contracts::PortError> {
        let agents = d.read_map(
            |de| de.read_str(),
            |de| {
                let agent_id = de.read_str()?;
                let engagement = match de.read_u8()? {
                    0 => AgentEngagementState::Active,
                    1 => AgentEngagementState::Focused,
                    2 => AgentEngagementState::Passive,
                    3 => AgentEngagementState::Disengaged,
                    4 => AgentEngagementState::Overloaded,
                    5 => AgentEngagementState::Unknown,
                    other => {
                        return Err(ultron_contracts::PortError {
                            adapter: "ultron-core".to_string(),
                            detail: alloc::format!("invalid AgentEngagementState {}", other),
                        });
                    }
                };
                let last_interaction_tick = de.read_opt(|d2| Ok(MonotonicTick(d2.read_u64()?)))?;
                let interaction_count = de.read_u64()?;
                let avg_gap_ticks = de.read_finite_f64()?;
                if avg_gap_ticks < 0.0 {
                    return Err(ultron_contracts::PortError {
                        adapter: "ultron-core".to_string(),
                        detail: "negative avg_gap_ticks in TheoryOfMind".to_string(),
                    });
                }
                let beliefs = de.read_map(
                    |d2| d2.read_str(),
                    |d2| {
                        Ok(AgentBeliefRecord {
                            value: d2.read_opt(|d3| d3.read_feature_value())?,
                            status: d2.read_status()?,
                            confidence: d2.read_rel()?,
                            observed_tick: MonotonicTick(d2.read_u64()?),
                        })
                    },
                )?;
                if beliefs.len() > MAX_BELIEFS_PER_AGENT {
                    return Err(ultron_contracts::PortError {
                        adapter: "ultron-core".to_string(),
                        detail: "agent beliefs exceed MAX_BELIEFS_PER_AGENT".to_string(),
                    });
                }
                Ok(AgentModel {
                    agent_id,
                    engagement,
                    last_interaction_tick,
                    interaction_count,
                    avg_gap_ticks,
                    beliefs,
                })
            },
        )?;
        if agents.len() > MAX_AGENTS {
            return Err(ultron_contracts::PortError {
                adapter: "ultron-core".to_string(),
                detail: "TheoryOfMind agents exceed MAX_AGENTS".to_string(),
            });
        }
        Ok(Self { agents })
    }
}

fn classify_engagement(latest_gap: f64, avg_gap: f64) -> AgentEngagementState {
    if latest_gap <= 1.0 {
        AgentEngagementState::Overloaded
    } else if latest_gap <= avg_gap.max(2.0) * 1.25 {
        AgentEngagementState::Focused
    } else if latest_gap <= avg_gap.max(2.0) * 3.0 {
        AgentEngagementState::Passive
    } else {
        AgentEngagementState::Disengaged
    }
}
