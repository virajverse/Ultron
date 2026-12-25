//! Pure Mind-Side Multi-Turn Dialogue Continuity State (`docs/02 §4`, `docs/04 §5`).
//!
//! Zero surface language rules, zero word-lists, zero grammar templates:
//! - Tracks bounded rolling turn history (`referent_entities`, `topic_tag`, `agent_id`).
//! - Carries active entity referents forward structurally across turns for ellipsis/anaphora.
//! - Tracks open vs resolved clarification/verification IDs so multi-turn follow-ups
//!   honestly close unresolved ambiguity loops.
//! - Losslessly event-sourced via `DialogueTurnRecorded` with SHA-256 `hash_into`.

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use ultron_contracts::{DialogueTurnEvent, EntityId, KernelEvent, MonotonicTick, Sha256};

const MAX_DIALOGUE_TURNS: usize = 64;
const MAX_OPEN_CLARIFICATIONS: usize = 256;
const MAX_TOPIC_STACK: usize = 16;

#[derive(Clone, Debug, PartialEq)]
pub struct DialogueTurnRecord {
    pub turn_id: u64,
    pub agent_id: String,
    pub referent_entities: Vec<EntityId>,
    pub open_clarification_id: Option<String>,
    pub resolved_clarification_id: Option<String>,
    pub topic_tag: Option<String>,
    pub tick: MonotonicTick,
}

#[derive(Clone, Debug, Default)]
pub struct DialogueState {
    next_turn_id: u64,
    turns: Vec<DialogueTurnRecord>,
    open_clarifications: BTreeSet<String>,
    topic_stack: Vec<String>,
}

impl DialogueState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open_clarification_count(&self) -> usize {
        self.open_clarifications.len()
    }

    pub fn current_topic(&self) -> Option<&str> {
        self.topic_stack.last().map(|s| s.as_str())
    }

    pub fn turns(&self) -> &[DialogueTurnRecord] {
        &self.turns
    }

    pub fn record_turn(
        &mut self,
        agent_id: String,
        referent_entities: Vec<EntityId>,
        open_clarification_id: Option<String>,
        resolved_clarification_id: Option<String>,
        topic_tag: Option<String>,
        tick: MonotonicTick,
    ) -> KernelEvent {
        self.next_turn_id = self.next_turn_id.saturating_add(1);
        let turn_id = self.next_turn_id;
        if let Some(oc) = &open_clarification_id {
            if !self.open_clarifications.contains(oc)
                && self.open_clarifications.len() >= MAX_OPEN_CLARIFICATIONS
            {
                let _ = self.open_clarifications.pop_first();
            }
            self.open_clarifications.insert(oc.clone());
        }
        if let Some(rc) = &resolved_clarification_id {
            self.open_clarifications.remove(rc);
        }
        if let Some(t) = &topic_tag {
            if self.topic_stack.last().map(|x| x.as_str()) != Some(t.as_str()) {
                self.topic_stack.push(t.clone());
                if self.topic_stack.len() > MAX_TOPIC_STACK {
                    self.topic_stack.remove(0);
                }
            }
        }
        let rec = DialogueTurnRecord {
            turn_id,
            agent_id: agent_id.clone(),
            referent_entities: referent_entities.clone(),
            open_clarification_id: open_clarification_id.clone(),
            resolved_clarification_id: resolved_clarification_id.clone(),
            topic_tag: topic_tag.clone(),
            tick,
        };
        self.turns.push(rec);
        if self.turns.len() > MAX_DIALOGUE_TURNS {
            let drain = self.turns.len() - MAX_DIALOGUE_TURNS;
            self.turns.drain(0..drain);
        }
        KernelEvent::DialogueTurnRecorded(DialogueTurnEvent {
            turn_id,
            agent_id,
            referent_entities,
            open_clarification_id,
            resolved_clarification_id,
            topic_tag,
            tick,
        })
    }

    /// Structural referent carryover for ellipsis/anaphora: returns most recent grounded
    /// entities from `agent_id` (falling back to any recent turn), deduplicated.
    pub fn recent_referents(&self, agent_id: &str, max_entities: usize) -> Vec<EntityId> {
        let mut out = Vec::new();
        for t in self.turns.iter().rev() {
            if t.agent_id != agent_id {
                continue;
            }
            for e in &t.referent_entities {
                if !out.contains(e) {
                    out.push(e.clone());
                    if out.len() >= max_entities {
                        return out;
                    }
                }
            }
        }
        if out.is_empty() {
            for t in self.turns.iter().rev() {
                for e in &t.referent_entities {
                    if !out.contains(e) {
                        out.push(e.clone());
                        if out.len() >= max_entities {
                            return out;
                        }
                    }
                }
            }
        }
        out
    }

    pub fn replay_event(&mut self, event: &KernelEvent) {
        if let KernelEvent::DialogueTurnRecorded(ev) = event {
            if ev.turn_id > self.next_turn_id {
                self.next_turn_id = ev.turn_id;
            }
            if let Some(oc) = &ev.open_clarification_id {
                if !self.open_clarifications.contains(oc)
                    && self.open_clarifications.len() >= MAX_OPEN_CLARIFICATIONS
                {
                    let _ = self.open_clarifications.pop_first();
                }
                self.open_clarifications.insert(oc.clone());
            }
            if let Some(rc) = &ev.resolved_clarification_id {
                self.open_clarifications.remove(rc);
            }
            if let Some(t) = &ev.topic_tag {
                if self.topic_stack.last().map(|x| x.as_str()) != Some(t.as_str()) {
                    self.topic_stack.push(t.clone());
                    if self.topic_stack.len() > MAX_TOPIC_STACK {
                        self.topic_stack.remove(0);
                    }
                }
            }
            self.turns.push(DialogueTurnRecord {
                turn_id: ev.turn_id,
                agent_id: ev.agent_id.clone(),
                referent_entities: ev.referent_entities.clone(),
                open_clarification_id: ev.open_clarification_id.clone(),
                resolved_clarification_id: ev.resolved_clarification_id.clone(),
                topic_tag: ev.topic_tag.clone(),
                tick: ev.tick,
            });
            if self.turns.len() > MAX_DIALOGUE_TURNS {
                let drain = self.turns.len() - MAX_DIALOGUE_TURNS;
                self.turns.drain(0..drain);
            }
        }
    }

    pub fn hash_into(&self, h: &mut Sha256) {
        h.update_u64(self.next_turn_id);
        h.update_u64(self.open_clarifications.len() as u64);
        for oc in &self.open_clarifications {
            h.update_str(oc);
        }
        h.update_u64(self.topic_stack.len() as u64);
        for t in &self.topic_stack {
            h.update_str(t);
        }
        h.update_u64(self.turns.len() as u64);
        for tr in &self.turns {
            h.update_u64(tr.turn_id);
            h.update_str(&tr.agent_id);
            h.update_u64(tr.open_clarification_id.is_some() as u64);
            if let Some(s) = &tr.open_clarification_id {
                h.update_str(s);
            }
            h.update_u64(tr.resolved_clarification_id.is_some() as u64);
            if let Some(s) = &tr.resolved_clarification_id {
                h.update_str(s);
            }
            h.update_u64(tr.topic_tag.is_some() as u64);
            if let Some(s) = &tr.topic_tag {
                h.update_str(s);
            }
            h.update_u64(tr.tick.0);
            h.update_u64(tr.referent_entities.len() as u64);
            for e in &tr.referent_entities {
                h.update_str(e.as_str());
            }
        }
    }

    pub(crate) fn write_state(
        &self,
        e: &mut ultron_contracts::BinEncoder,
    ) -> Result<(), ultron_contracts::PortError> {
        e.write_u64(self.next_turn_id);
        e.write_vec(&self.turns, |en, t| {
            en.write_u64(t.turn_id);
            en.write_str(&t.agent_id)?;
            en.write_vec(&t.referent_entities, |en2, id| en2.write_str(id.as_str()))?;
            en.write_opt(&t.open_clarification_id, |en2, s| en2.write_str(s))?;
            en.write_opt(&t.resolved_clarification_id, |en2, s| en2.write_str(s))?;
            en.write_opt(&t.topic_tag, |en2, s| en2.write_str(s))?;
            en.write_u64(t.tick.0);
            Ok(())
        })?;
        e.write_set(&self.open_clarifications, |en, s| en.write_str(s))?;
        e.write_vec(&self.topic_stack, |en, s| en.write_str(s))
    }

    pub(crate) fn read_state(
        d: &mut ultron_contracts::BinDecoder<'_>,
    ) -> Result<Self, ultron_contracts::PortError> {
        let next_turn_id = d.read_u64()?;
        let turns = d.read_vec(|de| {
            Ok(DialogueTurnRecord {
                turn_id: de.read_u64()?,
                agent_id: de.read_str()?,
                referent_entities: de.read_vec(|d2| Ok(EntityId::new(d2.read_str()?)))?,
                open_clarification_id: de.read_opt(|d2| d2.read_str())?,
                resolved_clarification_id: de.read_opt(|d2| d2.read_str())?,
                topic_tag: de.read_opt(|d2| d2.read_str())?,
                tick: MonotonicTick(de.read_u64()?),
            })
        })?;
        let open_clarifications = d.read_set(|de| de.read_str())?;
        let topic_stack = d.read_vec(|de| de.read_str())?;
        if turns.len() > MAX_DIALOGUE_TURNS
            || topic_stack.len() > MAX_TOPIC_STACK
            || open_clarifications.len() > MAX_OPEN_CLARIFICATIONS
        {
            return Err(ultron_contracts::PortError {
                adapter: "ultron-core".into(),
                detail: "dialogue state exceeds bounded caps".into(),
            });
        }
        Ok(Self {
            next_turn_id,
            turns,
            open_clarifications,
            topic_stack,
        })
    }
}
