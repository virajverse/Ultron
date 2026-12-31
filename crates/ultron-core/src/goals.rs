//! Brain-owned Goal System (`docs/04 §2`, Laws 5, 17).
//!
//! - Goals belong strictly to the Brain under singular `Self`.
//! - Three origins: Extrinsic Directive, Intrinsic Epistemic, Coherence Maintenance.
//! - `Achieved` requires an explicit verified post-action `ObservationId` — never
//!   merely dispatching an `ActionIntent`!

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use ultron_contracts::{
    GoalId, GoalOrigin, GoalState, KernelError, KernelEvent, ObservationId, Sha256,
};

#[derive(Clone, Debug, PartialEq)]
pub struct GoalRecord {
    pub id: GoalId,
    pub origin: GoalOrigin,
    pub summary: String,
    pub why_matters: String,
    pub success_criteria: String,
    pub preconditions: Vec<String>,
    pub state: GoalState,
    pub rationale: String,
    pub verified_by_observation: Option<ObservationId>,
}

/// Exclusive resource claim submitted to `GoalArbiter` for contention resolution.
#[derive(Clone, Debug, PartialEq)]
pub struct ResourceClaim {
    pub goal_id: GoalId,
    pub resource_key: String,
    pub priority: f64,
}

#[derive(Clone, Debug, Default)]
pub struct GoalSystem {
    goals: BTreeMap<GoalId, GoalRecord>,
    interrupt_stack: Vec<GoalId>,
}

impl GoalSystem {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, id: &GoalId) -> Option<&GoalRecord> {
        self.goals.get(id)
    }

    pub fn active_summaries(&self) -> Vec<(GoalId, String)> {
        self.goals
            .values()
            .filter(|g| g.state == GoalState::Active)
            .map(|g| (g.id.clone(), g.summary.clone()))
            .collect()
    }

    pub fn all(&self) -> impl Iterator<Item = &GoalRecord> {
        self.goals.values()
    }

    pub fn stack_depth(&self) -> usize {
        self.interrupt_stack.len()
    }

    /// Suspends the current active `parent_goal` onto the nested interrupt stack and activates
    /// `interrupt_goal` (bounded stack depth = 16). Validates both goals before mutating so a
    /// rejected transition can never strand `parent_goal` in `Suspended`.
    pub fn push_interrupt_goal(
        &mut self,
        parent_goal: &GoalId,
        interrupt_goal: &GoalId,
    ) -> Result<Vec<KernelEvent>, KernelError> {
        if parent_goal == interrupt_goal {
            return Err(KernelError::IllegalEpistemicTransition(
                "goal cannot preempt itself".to_string(),
            ));
        }
        if self.interrupt_stack.len() >= 16 {
            return Err(KernelError::IllegalEpistemicTransition(
                "goal interrupt stack depth exceeded".to_string(),
            ));
        }
        for gid in [parent_goal, interrupt_goal] {
            let rec = self
                .goals
                .get(gid)
                .ok_or_else(|| KernelError::UnknownGoal(gid.as_str().to_string()))?;
            if matches!(
                rec.state,
                GoalState::Achieved
                    | GoalState::Failed
                    | GoalState::Abandoned
                    | GoalState::Superseded
            ) {
                return Err(KernelError::IllegalEpistemicTransition(alloc::format!(
                    "cannot preempt with terminal goal state {:?}",
                    rec.state
                )));
            }
        }
        let mut evs = Vec::with_capacity(3);
        evs.push(self.transition(
            parent_goal,
            GoalState::Suspended,
            alloc::format!("preempted_by_interrupt:{}", interrupt_goal.as_str()),
            None,
        )?);
        evs.push(self.transition(
            interrupt_goal,
            GoalState::Active,
            alloc::format!("interrupting_parent:{}", parent_goal.as_str()),
            None,
        )?);
        self.interrupt_stack.push(parent_goal.clone());
        evs.push(KernelEvent::GoalInterruptPushed {
            parent_goal_id: parent_goal.clone(),
            interrupt_goal_id: interrupt_goal.clone(),
        });
        Ok(evs)
    }

    /// Pops and resumes the most recently suspended parent goal after an interrupt terminates,
    /// emitting `GoalInterruptPopped` (and `GoalTransitioned` if still `Suspended`) for exact replay.
    pub fn pop_and_resume(&mut self) -> Result<Vec<KernelEvent>, KernelError> {
        let Some(parent_id) = self.interrupt_stack.pop() else {
            return Ok(Vec::new());
        };
        let mut evs = alloc::vec![KernelEvent::GoalInterruptPopped {
            parent_goal_id: parent_id.clone(),
        }];
        if let Some(rec) = self.goals.get(&parent_id) {
            if rec.state == GoalState::Suspended {
                let ev = self.transition(
                    &parent_id,
                    GoalState::Active,
                    "resumed_after_interrupt_completion".to_string(),
                    None,
                )?;
                evs.push(ev);
            }
        }
        Ok(evs)
    }

    /// Arbitrates mutually exclusive resource/device claims across competing goals:
    /// winner stays active; losers transition explicitly to `Blocked` (zero silent drops!).
    pub fn arbitrate_resources(&mut self, claims: &[ResourceClaim]) -> Vec<KernelEvent> {
        let mut by_resource: BTreeMap<&str, Vec<&ResourceClaim>> = BTreeMap::new();
        for c in claims {
            by_resource.entry(c.resource_key.as_str()).or_default().push(c);
        }
        let mut events = Vec::new();
        for (res_key, mut contenders) in by_resource {
            if contenders.len() < 2 {
                continue;
            }
            contenders.sort_by(|a, b| {
                let orig_rank = |gid: &GoalId| -> u8 {
                    match self.goals.get(gid).map(|g| g.origin) {
                        Some(GoalOrigin::CoherenceMaintenance) => 2,
                        Some(GoalOrigin::IntrinsicEpistemic) => 1,
                        _ => 0,
                    }
                };
                let pa = if a.priority.is_nan() {
                    f64::NEG_INFINITY
                } else {
                    a.priority
                };
                let pb = if b.priority.is_nan() {
                    f64::NEG_INFINITY
                } else {
                    b.priority
                };
                pb.total_cmp(&pa)
                    .then_with(|| orig_rank(&b.goal_id).cmp(&orig_rank(&a.goal_id)))
                    .then_with(|| a.goal_id.cmp(&b.goal_id))
            });
            let winner = contenders[0].goal_id.clone();
            for loser in contenders.iter().skip(1) {
                if let Some(rec) = self.goals.get(&loser.goal_id) {
                    if rec.state == GoalState::Active {
                        if let Ok(ev) = self.transition(
                            &loser.goal_id,
                            GoalState::Blocked,
                            alloc::format!(
                                "resource_contention:{}:won_by:{}",
                                res_key,
                                winner.as_str()
                            ),
                            None,
                        ) {
                            events.push(ev);
                        }
                    }
                }
            }
        }
        events
    }

    /// Proposes a causally grounded goal (`docs/04 §2.3`).
    pub fn propose(
        &mut self,
        id: GoalId,
        origin: GoalOrigin,
        summary: String,
        why_matters: String,
        success_criteria: String,
        preconditions: Vec<String>,
        rationale: String,
    ) -> Result<KernelEvent, KernelError> {
        if id.is_empty() || summary.trim().is_empty() || success_criteria.trim().is_empty() {
            return Err(KernelError::EmptyInput(
                "goal requires id, summary, and verifiable success_criteria".to_string(),
            ));
        }
        if self.goals.contains_key(&id) {
            return Err(KernelError::DuplicateId(id.as_str().to_string()));
        }
        let rec = GoalRecord {
            id: id.clone(),
            origin,
            summary: summary.clone(),
            why_matters: why_matters.clone(),
            success_criteria: success_criteria.clone(),
            preconditions: preconditions.clone(),
            state: GoalState::Proposed,
            rationale: rationale.clone(),
            verified_by_observation: None,
        };
        self.goals.insert(id.clone(), rec);
        Ok(KernelEvent::GoalTransitioned {
            goal_id: id,
            origin,
            summary,
            why_matters,
            success_criteria,
            preconditions,
            state: GoalState::Proposed,
            rationale,
            verified_by_observation: None,
        })
    }

    /// Transitions goal lifecycle while enforcing that `Achieved` MUST cite a real
    /// post-action `ObservationId` (`docs/04 §2.2`).
    pub fn transition(
        &mut self,
        id: &GoalId,
        next_state: GoalState,
        rationale: String,
        verified_by_observation: Option<ObservationId>,
    ) -> Result<KernelEvent, KernelError> {
        if next_state == GoalState::Achieved && verified_by_observation.is_none() {
            return Err(KernelError::IllegalEpistemicTransition(
                "goal cannot become Achieved without verified post-action ObservationId".to_string(),
            ));
        }
        let rec = self
            .goals
            .get_mut(id)
            .ok_or_else(|| KernelError::UnknownGoal(id.as_str().to_string()))?;
        if matches!(
            rec.state,
            GoalState::Achieved | GoalState::Failed | GoalState::Abandoned | GoalState::Superseded
        ) {
            return Err(KernelError::IllegalEpistemicTransition(alloc::format!(
                "cannot transition terminal goal state {:?}",
                rec.state
            )));
        }
        rec.state = next_state;
        rec.rationale = rationale.clone();
        rec.verified_by_observation = verified_by_observation.clone();

        Ok(KernelEvent::GoalTransitioned {
            goal_id: rec.id.clone(),
            origin: rec.origin,
            summary: rec.summary.clone(),
            why_matters: rec.why_matters.clone(),
            success_criteria: rec.success_criteria.clone(),
            preconditions: rec.preconditions.clone(),
            state: next_state,
            rationale,
            verified_by_observation,
        })
    }

    /// Spawns an intrinsic epistemic goal deduplicated by `id` (never spams duplicate goals
    /// on repeated cycles while an unresolved gap persists).
    pub fn ensure_epistemic_goal(
        &mut self,
        id: GoalId,
        summary: String,
        why_matters: String,
        success_criteria: String,
    ) -> Option<KernelEvent> {
        // Keep terminal history while allowing a later occurrence of an inquiry.
        let base = id;
        let mut id = base.clone();
        let mut occurrence = 0usize;
        while let Some(previous) = self.goals.get(&id) {
            if !matches!(previous.state, GoalState::Achieved | GoalState::Failed
                | GoalState::Abandoned | GoalState::Superseded) { return None; }
            occurrence += 1;
            id = GoalId::new(format!("{}#{}", base.as_str(), occurrence));
        }
        let rec = GoalRecord {
            id: id.clone(),
            origin: GoalOrigin::IntrinsicEpistemic,
            summary: summary.clone(),
            why_matters: why_matters.clone(),
            success_criteria: success_criteria.clone(),
            preconditions: Vec::new(),
            state: GoalState::Active,
            rationale: "intrinsic_epistemic_gap_detected".to_string(),
            verified_by_observation: None,
        };
        self.goals.insert(id.clone(), rec);
        Some(KernelEvent::GoalTransitioned {
            goal_id: id,
            origin: GoalOrigin::IntrinsicEpistemic,
            summary,
            why_matters,
            success_criteria,
            preconditions: Vec::new(),
            state: GoalState::Active,
            rationale: "intrinsic_epistemic_gap_detected".to_string(),
            verified_by_observation: None,
        })
    }

    pub fn replay_event(&mut self, event: &KernelEvent) {
        match event {
            KernelEvent::GoalTransitioned {
                goal_id,
                origin,
                summary,
                why_matters,
                success_criteria,
                preconditions,
                state,
                rationale,
                verified_by_observation,
            } => {
                self.goals.insert(
                    goal_id.clone(),
                    GoalRecord {
                        id: goal_id.clone(),
                        origin: *origin,
                        summary: summary.clone(),
                        why_matters: why_matters.clone(),
                        success_criteria: success_criteria.clone(),
                        preconditions: preconditions.clone(),
                        state: *state,
                        rationale: rationale.clone(),
                        verified_by_observation: verified_by_observation.clone(),
                    },
                );
            }
            KernelEvent::GoalInterruptPushed { parent_goal_id, .. } => {
                if self.interrupt_stack.len() < 16 {
                    self.interrupt_stack.push(parent_goal_id.clone());
                }
            }
            KernelEvent::GoalInterruptPopped { .. } => {
                self.interrupt_stack.pop();
            }
            _ => {}
        }
    }

    pub fn hash_into(&self, h: &mut Sha256) {
        h.update_u64(self.goals.len() as u64);
        for (id, g) in &self.goals {
            h.update_str(id.as_str());
            h.update_u64(g.origin as u64);
            h.update_str(&g.summary);
            h.update_str(&g.why_matters);
            h.update_str(&g.success_criteria);
            h.update_u64(g.preconditions.len() as u64);
            for pre in &g.preconditions {
                h.update_str(pre);
            }
            h.update_u64(g.state as u64);
            h.update_str(&g.rationale);
            h.update_str(
                g.verified_by_observation
                    .as_ref()
                    .map(|o| o.as_str())
                    .unwrap_or(""),
            );
        }
        h.update_u64(self.interrupt_stack.len() as u64);
        for gid in &self.interrupt_stack {
            h.update_str(gid.as_str());
        }
    }

    pub(crate) fn write_state(
        &self,
        e: &mut ultron_contracts::BinEncoder,
    ) -> Result<(), ultron_contracts::PortError> {
        e.write_map(
            &self.goals,
            |en, id| en.write_str(id.as_str()),
            |en, g| {
                en.write_str(g.id.as_str())?;
                en.write_u8(match g.origin {
                    GoalOrigin::ExtrinsicDirective => 0,
                    GoalOrigin::IntrinsicEpistemic => 1,
                    GoalOrigin::CoherenceMaintenance => 2,
                });
                en.write_str(&g.summary)?;
                en.write_str(&g.why_matters)?;
                en.write_str(&g.success_criteria)?;
                en.write_vec(&g.preconditions, |en2, s| en2.write_str(s))?;
                en.write_u8(match g.state {
                    GoalState::Proposed => 0,
                    GoalState::Active => 1,
                    GoalState::Blocked => 2,
                    GoalState::Suspended => 3,
                    GoalState::Achieved => 4,
                    GoalState::Failed => 5,
                    GoalState::Abandoned => 6,
                    GoalState::Superseded => 7,
                });
                en.write_str(&g.rationale)?;
                en.write_opt(&g.verified_by_observation, |en2, o| en2.write_str(o.as_str()))
            },
        )?;
        e.write_vec(&self.interrupt_stack, |en, gid| en.write_str(gid.as_str()))
    }

    pub(crate) fn read_state(
        d: &mut ultron_contracts::BinDecoder<'_>,
    ) -> Result<Self, ultron_contracts::PortError> {
        let goals = d.read_map(
            |de| Ok(GoalId::new(de.read_str()?)),
            |de| {
                let id = GoalId::new(de.read_str()?);
                let origin = match de.read_u8()? {
                    0 => GoalOrigin::ExtrinsicDirective,
                    1 => GoalOrigin::IntrinsicEpistemic,
                    2 => GoalOrigin::CoherenceMaintenance,
                    other => {
                        return Err(ultron_contracts::PortError {
                            adapter: "ultron-core".to_string(),
                            detail: alloc::format!("invalid GoalOrigin {}", other),
                        });
                    }
                };
                let summary = de.read_str()?;
                let why_matters = de.read_str()?;
                let success_criteria = de.read_str()?;
                let preconditions = de.read_vec(|d2| d2.read_str())?;
                let state = match de.read_u8()? {
                    0 => GoalState::Proposed,
                    1 => GoalState::Active,
                    2 => GoalState::Blocked,
                    3 => GoalState::Suspended,
                    4 => GoalState::Achieved,
                    5 => GoalState::Failed,
                    6 => GoalState::Abandoned,
                    7 => GoalState::Superseded,
                    other => {
                        return Err(ultron_contracts::PortError {
                            adapter: "ultron-core".to_string(),
                            detail: alloc::format!("invalid GoalState {}", other),
                        });
                    }
                };
                let rationale = de.read_str()?;
                let verified_by_observation =
                    de.read_opt(|d2| Ok(ObservationId::new(d2.read_str()?)))?;
                Ok(GoalRecord {
                    id,
                    origin,
                    summary,
                    why_matters,
                    success_criteria,
                    preconditions,
                    state,
                    rationale,
                    verified_by_observation,
                })
            },
        )?;
        let interrupt_stack = d.read_vec(|de| Ok(GoalId::new(de.read_str()?)))?;
        if interrupt_stack.len() > 16 {
            return Err(ultron_contracts::PortError {
                adapter: "ultron-core".into(),
                detail: "goal interrupt_stack exceeds cap 16".into(),
            });
        }
        Ok(Self {
            goals,
            interrupt_stack,
        })
    }
}
