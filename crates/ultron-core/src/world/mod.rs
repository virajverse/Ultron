//! Single Coherent World (`Laws 3, 9, 12`) with:
//! - O(1) `Arc` copy-on-write immutable snapshots (`docs/01 §3.5`),
//! - Bayesian log-odds belief fusion with independent source tracking,
//! - Occlusion/temporal decay -> explicit `Stale`,
//! - Source-weighted contradiction preservation & resolution,
//! - Bounded `superseded_archive` (zero unbounded memory growth on long soaks),
//! - Full deterministic event replay & canonical SHA-256 digesting.

pub mod types;

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::sync::Arc;
use alloc::vec::Vec;

use ultron_contracts::{
    BodyId, CapabilityAdvertisement, CausalSeq, ContradictionEvent, EntityId, EpistemicStatus,
    FeatureMap, HypothesisId, KernelError, KernelEvent, MonotonicTick, ProvenanceId, RelationId,
    Reliability, Sha256, WorldEntityEvent, WorldRelationEvent, WorldStratum, logit, safe_clamp,
    sigmoid,
};

pub use types::{
    BodyCapabilityRecord, ContradictionRecord, HypothesisRecord, WorldEntity, WorldRelation,
    WorldSnapshot,
};

const MAX_LOG_ODDS: f64 = 12.0;
const MAX_SUPERSEDED_ARCHIVE: usize = 512;
const MAX_TRACKED_SOURCES: usize = 32;
const SAME_SOURCE_EWMA_ALPHA: f64 = 0.15;

fn bloom_bit_positions(src: &str) -> [(usize, u64); 3] {
    let salts: [u64; 3] = [
        0xcbf2_9ce4_8422_2325,
        0x9e37_79b9_7f4a_7c15,
        0x517c_c1b7_2722_0a95,
    ];
    let mut out = [(0usize, 0u64); 3];
    for (i, salt) in salts.iter().enumerate() {
        let mut h = *salt;
        for &b in src.as_bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
        let bit = (h % 256) as usize;
        out[i] = (bit / 64, 1u64 << (bit % 64));
    }
    out
}

fn bloom_contains(bloom: &[u64; 4], src: &str) -> bool {
    bloom_bit_positions(src)
        .iter()
        .all(|&(w, mask)| (bloom[w] & mask) != 0)
}

fn bloom_insert(bloom: &mut [u64; 4], src: &str) {
    for (w, mask) in bloom_bit_positions(src) {
        bloom[w] |= mask;
    }
}

fn resolved_status_for_confidence(win_conf: Reliability) -> EpistemicStatus {
    // Contradiction resolution alone does NOT corroborate into Verified (`docs/01 §3.3`);
    // require real independent corroboration or post-action confirmation!
    if win_conf.get() >= 0.50 {
        EpistemicStatus::Observed
    } else {
        EpistemicStatus::Hypothesis
    }
}

fn apply_contradiction_penalty(
    log_odds: f64,
    incoming_confidence: Reliability,
    incoming_source_weight: f64,
) -> f64 {
    let mag = incoming_source_weight.max(0.0) * incoming_confidence.get() * 1.5;
    safe_clamp(log_odds - mag, -MAX_LOG_ODDS, MAX_LOG_ODDS, 0.0)
}

fn feature_values_conflict(
    a: &ultron_contracts::FeatureValue,
    b: &ultron_contracts::FeatureValue,
) -> bool {
    use ultron_contracts::FeatureValue;
    match (a, b) {
        (FeatureValue::Num(x), FeatureValue::Num(y)) => {
            if !x.is_finite() || !y.is_finite() {
                return false;
            }
            let scale = x.abs().max(y.abs()).max(1.0);
            (x - y).abs() > 1e-3 * scale
        }
        _ => a != b,
    }
}

/// Single authoritative owner of the coherent internal World.
#[derive(Clone, Debug)]
pub struct SingleWorld {
    current_seq: CausalSeq,
    current_tick: MonotonicTick,
    entities: Arc<BTreeMap<EntityId, WorldEntity>>,
    relations: Arc<BTreeMap<RelationId, WorldRelation>>,
    hypotheses: Arc<BTreeMap<HypothesisId, HypothesisRecord>>,
    contradictions: Arc<BTreeMap<String, ContradictionRecord>>,
    bodies: Arc<BTreeMap<BodyId, BodyCapabilityRecord>>,
    /// Reverse TMS justification index: `premise_entity -> dependent inferred entities`.
    dependents: BTreeMap<EntityId, alloc::collections::BTreeSet<EntityId>>,
    superseded_archive: Vec<(String, String, MonotonicTick)>,
    contradiction_counter: u64,
}

impl Default for SingleWorld {
    fn default() -> Self {
        Self::empty()
    }
}

impl SingleWorld {
    /// Day-0 empty World (`docs/01 §3.6`): zero domain facts, zero entities, zero rules.
    pub fn empty() -> Self {
        Self {
            current_seq: CausalSeq::ZERO,
            current_tick: MonotonicTick::ZERO,
            entities: Arc::new(BTreeMap::new()),
            relations: Arc::new(BTreeMap::new()),
            hypotheses: Arc::new(BTreeMap::new()),
            contradictions: Arc::new(BTreeMap::new()),
            bodies: Arc::new(BTreeMap::new()),
            dependents: BTreeMap::new(),
            superseded_archive: Vec::new(),
            contradiction_counter: 0,
        }
    }

    /// O(1) structural-sharing immutable snapshot (`docs/01 §3.5`).
    pub fn snapshot(&self) -> WorldSnapshot {
        WorldSnapshot {
            at_seq: self.current_seq,
            at_tick: self.current_tick,
            entities: Arc::clone(&self.entities),
            relations: Arc::clone(&self.relations),
            hypotheses: Arc::clone(&self.hypotheses),
            contradictions: Arc::clone(&self.contradictions),
            bodies: Arc::clone(&self.bodies),
        }
    }

    pub fn current_seq(&self) -> CausalSeq {
        self.current_seq
    }

    pub fn current_tick(&self) -> MonotonicTick {
        self.current_tick
    }

    pub fn entity(&self, id: &EntityId) -> Option<&WorldEntity> {
        self.entities.get(id)
    }

    pub fn relation(&self, id: &RelationId) -> Option<&WorldRelation> {
        self.relations.get(id)
    }

    pub fn superseded_archive(&self) -> &[(String, String, MonotonicTick)] {
        &self.superseded_archive
    }

    /// Atomic entity commit with Bayesian log-odds fusion & multi-source contradiction detection.
    pub fn sync_cursor(&mut self, seq: CausalSeq, tick: MonotonicTick) {
        self.current_seq = seq;
        self.current_tick = tick;
    }

    pub fn sync_current_tick(&mut self, tick: MonotonicTick) {
        self.current_tick = tick;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn commit_entity(
        &mut self,
        seq: CausalSeq,
        tick: MonotonicTick,
        entity_id: EntityId,
        stratum: WorldStratum,
        label: String,
        attributes: BTreeMap<String, String>,
        features: FeatureMap,
        status: EpistemicStatus,
        confidence: Reliability,
        provenance: ProvenanceId,
        source_id: Option<String>,
        staleness_rate_per_tick: f64,
        high_stakes: bool,
    ) -> Result<Vec<KernelEvent>, KernelError> {
        self.commit_entity_with_unknown(
            seq,
            tick,
            entity_id,
            stratum,
            label,
            attributes,
            features,
            status,
            confidence,
            false,
            provenance,
            source_id,
            staleness_rate_per_tick,
            high_stakes,
        )
    }

    /// Commits an entity while distinguishing genuine `ReliabilityOrUnknown::Unknown` from
    /// calibrated `0.0` so Unknown readings never coerce to `logit(0.05)` (`AUD-B01`).
    #[allow(clippy::too_many_arguments)]
    pub fn commit_entity_with_unknown(
        &mut self,
        seq: CausalSeq,
        tick: MonotonicTick,
        entity_id: EntityId,
        stratum: WorldStratum,
        label: String,
        attributes: BTreeMap<String, String>,
        features: FeatureMap,
        status: EpistemicStatus,
        confidence: Reliability,
        is_confidence_unknown: bool,
        provenance: ProvenanceId,
        source_id: Option<String>,
        staleness_rate_per_tick: f64,
        high_stakes: bool,
    ) -> Result<Vec<KernelEvent>, KernelError> {
        if provenance.is_empty() {
            return Err(KernelError::MissingProvenance("entity commit".to_string()));
        }
        if !staleness_rate_per_tick.is_finite() || staleness_rate_per_tick < 0.0 {
            return Err(KernelError::InvalidReliability(
                "negative or non-finite staleness rate".to_string(),
            ));
        }

        let src_key = source_id.unwrap_or_else(|| provenance.as_str().to_string());
        let mut events = Vec::new();
        let existing_opt = self.entities.get(&entity_id).cloned();

        let (fused_log_odds, fused_conf, merged_sources, next_bloom, effective_status) = if let Some(existing) = &existing_opt {
            let active_for_conflict = (existing.status.is_grounded_current()
                || existing.status == EpistemicStatus::Contradicted)
                && !matches!(existing.status, EpistemicStatus::Stale);
            let label_conflict = existing.label != label && active_for_conflict;
            let same_tick_feat_conflict = if !label_conflict
                && active_for_conflict
                && tick == existing.last_observed_tick
            {
                let feat_hit = features.iter().find_map(|(k, v)| {
                    existing
                        .features
                        .get(k)
                        .filter(|ev| feature_values_conflict(ev, v))
                        .map(|ev| {
                            (
                                format!("entity:{}:feat:{}", entity_id.as_str(), k),
                                ev.canonical_string(),
                                v.canonical_string(),
                                Some(ev.clone()),
                                Some(v.clone()),
                            )
                        })
                });
                feat_hit.or_else(|| {
                    attributes.iter().find_map(|(k, v)| {
                        existing
                            .attributes
                            .get(k)
                            .filter(|ev| {
                                *ev != v
                                    && *ev != "UNKNOWN"
                                    && v != "UNKNOWN"
                                    && *ev != "UNKNOWN_NON_FINITE"
                                    && v != "UNKNOWN_NON_FINITE"
                            })
                            .map(|ev| {
                                (
                                    format!("entity:{}:attr:{}", entity_id.as_str(), k),
                                    ev.clone(),
                                    v.clone(),
                                    None,
                                    None,
                                )
                            })
                    })
                })
            } else {
                None
            };
            let has_conflict = label_conflict || same_tick_feat_conflict.is_some();

            // Unverified Hypothesis can NEVER overwrite Verified truth (`docs/03 §4.3`).
            if existing.status == EpistemicStatus::Verified
                && status == EpistemicStatus::Hypothesis
            {
                return Err(KernelError::IllegalEpistemicTransition(
                    "unverified hypothesis cannot overwrite verified entity".to_string(),
                ));
            }

            let in_exact_sources = existing.source_ids.iter().any(|s| s == &src_key);
            let in_overflow_bloom = existing.source_ids.len() >= MAX_TRACKED_SOURCES
                && bloom_contains(&existing.source_overflow_bloom, &src_key);
            let is_independent_source = !in_exact_sources && !in_overflow_bloom;
            let incoming_lr = if is_confidence_unknown {
                0.0
            } else {
                logit(safe_clamp(confidence.get(), 0.05, 0.98, 0.5))
            };
            // Same source repeating itself gets heavily attenuated (0.15x) so a stuck sensor
            // cannot spoof multi-source corroboration — including sources beyond MAX_TRACKED_SOURCES!
            let source_weight = if is_independent_source { 1.0 } else { 0.15 };

            // Anti-regression (`docs/01 §3.4`, `docs/03 §4.3`):
            // - Unknown readings never beat calibrated beliefs.
            // - Non-Verified claims never silently overwrite Verified truth.
            // - Hypotheses never silently overwrite grounded beliefs (preserve conflict explicitly!).
            let incoming_beats = if is_confidence_unknown && existing.status.is_grounded_current() {
                false
            } else if existing.status == EpistemicStatus::Verified
                && status != EpistemicStatus::Verified
                && has_conflict
            {
                false
            } else if existing.status.is_grounded_current()
                && status == EpistemicStatus::Hypothesis
                && has_conflict
            {
                false
            } else {
                confidence.get() > existing.confidence.get()
                    || (status == EpistemicStatus::Verified
                        && existing.status != EpistemicStatus::Verified
                        && !is_confidence_unknown
                        && confidence.get() >= existing.confidence.get())
            };

            // Preserve conflicting claims explicitly for grounded or contradicted entities
            // (`AUD-B03`, `docs/01 §3.4`) unless a calibrated `Verified` claim upgrades non-Verified.
            let must_preserve_conflict = has_conflict
                && (existing.status.is_grounded_current()
                    || existing.status == EpistemicStatus::Contradicted)
                && !(status == EpistemicStatus::Verified
                    && existing.status != EpistemicStatus::Verified
                    && !is_confidence_unknown);
            if has_conflict && (!incoming_beats || must_preserve_conflict) {
                // Penalize existing log-odds by source-weighted opposing evidence, keeping conflict explicit.
                let cid = self.next_contradiction_id();
                let (target_key, existing_claim_val, incoming_claim_val, ex_fv, in_fv) =
                    if let Some((tk, ec, ic, efv, ifv)) = same_tick_feat_conflict {
                        (tk, ec, ic, efv, ifv)
                    } else {
                        (
                            format!("entity:{}:label", entity_id.as_str()),
                            existing.label.clone(),
                            label,
                            None,
                            None,
                        )
                    };
                let existing_src = existing
                    .source_ids
                    .last()
                    .cloned()
                    .unwrap_or_else(|| existing.provenance.as_str().to_string());
                let ce = ContradictionEvent {
                    contradiction_id: cid,
                    target_key,
                    existing_claim: existing_claim_val,
                    existing_feature_value: ex_fv,
                    existing_source_id: existing_src,
                    existing_confidence: existing.confidence,
                    existing_evidence_count: existing.source_ids.len().max(1) as u32,
                    incoming_claim: incoming_claim_val,
                    incoming_feature_value: in_fv,
                    incoming_source_id: src_key.clone(),
                    incoming_confidence: confidence,
                    incoming_evidence_count: 1,
                    incoming_source_weight: source_weight,
                    high_stakes_paused: high_stakes,
                    provenance,
                };
                self.apply_contradiction_opened(&ce);
                if let Some(mut_ent) = Arc::make_mut(&mut self.entities).get_mut(&entity_id) {
                    // Record conflicting source so repeated low-conf spam from the same source
                    // is attenuated to 0.15x on subsequent repeats (matches replay!).
                    if !mut_ent.source_ids.iter().any(|s| s == &src_key) {
                        if mut_ent.source_ids.len() < MAX_TRACKED_SOURCES {
                            mut_ent.source_ids.push(src_key);
                        } else {
                            bloom_insert(&mut mut_ent.source_overflow_bloom, &src_key);
                        }
                    }
                    mut_ent.status = EpistemicStatus::Contradicted;
                    if !is_confidence_unknown {
                        mut_ent.log_odds = apply_contradiction_penalty(
                            mut_ent.log_odds,
                            confidence,
                            source_weight,
                        );
                        // Keep `confidence` synchronized with penalized `log_odds` so future
                        // non-conflicting updates cannot silently beat a stale pre-conflict number!
                        let penalized_p = safe_clamp(
                            ultron_contracts::sigmoid(mut_ent.log_odds),
                            0.005,
                            0.995,
                            0.5,
                        );
                        mut_ent.confidence =
                            Reliability::new(penalized_p).unwrap_or(mut_ent.confidence);
                    }
                }
                self.current_seq = seq;
                self.current_tick = tick;
                events.push(KernelEvent::ContradictionOpened(ce));
                return Ok(events);
            }

            // Preserve `Verified` on corroborating `Observed` updates of the same claim instead of
            // regressing or tripping IllegalEpistemicTransition.
            // Preserve `Contradicted` on non-beating follow-up observations/hypotheses while a
            // contradiction remains open (`Law 12`: never silently clear conflicts or abort ticks!).
            let has_open_ctr_for_entity = self.contradictions.values().any(|c| {
                !c.resolved
                    && c.target_key
                        .strip_prefix("entity:")
                        .and_then(|rest| {
                            rest.strip_suffix(":label")
                                .or_else(|| rest.rsplit_once(":feat:").map(|(id, _)| id))
                                .or_else(|| rest.rsplit_once(":attr:").map(|(id, _)| id))
                        })
                        == Some(entity_id.as_str())
            });
            let next_status = if !has_conflict
                && existing.status == EpistemicStatus::Verified
                && status == EpistemicStatus::Observed
            {
                EpistemicStatus::Verified
            } else if (existing.status == EpistemicStatus::Contradicted || has_open_ctr_for_entity)
                && matches!(status, EpistemicStatus::Observed | EpistemicStatus::Hypothesis | EpistemicStatus::Verified)
                && !has_conflict
            {
                // Hold `Contradicted` until `resolve_contradiction` explicitly settles every open dispute.
                EpistemicStatus::Contradicted
            } else if existing.status == EpistemicStatus::Contradicted
                && matches!(status, EpistemicStatus::Observed | EpistemicStatus::Hypothesis)
                && !incoming_beats
            {
                EpistemicStatus::Contradicted
            } else {
                status
            };

            if !existing.status.can_transition_to(next_status, incoming_beats) {
                return Err(KernelError::IllegalEpistemicTransition(format!(
                    "{:?} -> {:?} rejected for entity {}",
                    existing.status,
                    next_status,
                    entity_id.as_str()
                )));
            }

            let mut sources = existing.source_ids.clone();
            let mut bloom = existing.source_overflow_bloom;
            if is_independent_source {
                if sources.len() < MAX_TRACKED_SOURCES {
                    sources.push(src_key);
                } else {
                    bloom_insert(&mut bloom, &src_key);
                }
            }

            let (next_lo, conf_out) = if is_confidence_unknown {
                // Skip Bayesian LR update when incoming confidence is genuinely Unknown (`AUD-B01`).
                (existing.log_odds, existing.confidence)
            } else if has_conflict && incoming_beats {
                (
                    safe_clamp(incoming_lr, -MAX_LOG_ODDS, MAX_LOG_ODDS, 0.0),
                    confidence,
                )
            } else if is_independent_source {
                // True signed Bayesian log-odds update: independent low-confidence evidence
                // genuinely lowers belief (no upward-only `.max(0.0)` ratchet!).
                let lo = safe_clamp(
                    existing.log_odds + incoming_lr,
                    -MAX_LOG_ODDS,
                    MAX_LOG_ODDS,
                    existing.log_odds,
                );
                let p = safe_clamp(sigmoid(lo), 0.005, 0.995, confidence.get());
                (lo, Reliability::new(p).unwrap_or(confidence))
            } else {
                // Same-source repeat uses bounded EWMA toward the sensor's calibrated reading
                // so a stuck 0.70 sensor converges to 0.70 instead of ratcheting to 0.995!
                let lo = safe_clamp(
                    (1.0 - SAME_SOURCE_EWMA_ALPHA) * existing.log_odds
                        + SAME_SOURCE_EWMA_ALPHA * incoming_lr,
                    -MAX_LOG_ODDS,
                    MAX_LOG_ODDS,
                    existing.log_odds,
                );
                let p = safe_clamp(sigmoid(lo), 0.005, 0.995, confidence.get());
                (lo, Reliability::new(p).unwrap_or(confidence))
            };
            (next_lo, conf_out, sources, bloom, next_status)
        } else {
            let (lo, init_conf) = if is_confidence_unknown {
                // Uninformative prior log-odds (0.0) without fabricating 0.05 certainty (`AUD-B01`).
                (0.0, Reliability::ZERO)
            } else {
                (
                    safe_clamp(
                        logit(safe_clamp(confidence.get(), 0.05, 0.98, 0.5)),
                        -MAX_LOG_ODDS,
                        MAX_LOG_ODDS,
                        0.0,
                    ),
                    confidence,
                )
            };
            (lo, init_conf, alloc::vec![src_key], [0u64; 4], status)
        };

        let merged_features = if let Some(existing) = &existing_opt {
            if existing.label == label {
                let mut f = existing.features.clone();
                for (k, v) in features {
                    f.insert(k, v);
                }
                f
            } else {
                features
            }
        } else {
            features
        };

        let ev = WorldEntityEvent {
            entity_id,
            stratum,
            label,
            attributes,
            features: merged_features,
            status: effective_status,
            confidence: fused_conf,
            base_confidence: fused_conf,
            log_odds: fused_log_odds,
            source_ids: merged_sources,
            source_overflow_bloom: next_bloom,
            provenance,
            last_observed_tick: tick,
            staleness_rate_per_tick,
            is_decay_update: false,
        };
        self.apply_entity_event(&ev, seq, tick);
        events.push(KernelEvent::WorldEntityUpserted(ev));
        Ok(events)
    }

    /// Commits a relational or causal edge; `Inferred` edges are bounded strictly by weakest premise.
    #[allow(clippy::too_many_arguments)]
    pub fn commit_relation(
        &mut self,
        seq: CausalSeq,
        tick: MonotonicTick,
        relation_id: RelationId,
        stratum: WorldStratum,
        from_entity: EntityId,
        predicate: String,
        to_entity: EntityId,
        is_causal: bool,
        status: EpistemicStatus,
        requested_confidence: Reliability,
        provenance: ProvenanceId,
    ) -> Result<KernelEvent, KernelError> {
        if provenance.is_empty() {
            return Err(KernelError::MissingProvenance("relation commit".to_string()));
        }
        let bounded_conf = if status == EpistemicStatus::Inferred {
            let from_c = self
                .entities
                .get(&from_entity)
                .map(|e| e.confidence)
                .unwrap_or(Reliability::ZERO);
            let to_c = self
                .entities
                .get(&to_entity)
                .map(|e| e.confidence)
                .unwrap_or(Reliability::ZERO);
            requested_confidence.weakest(from_c).weakest(to_c)
        } else {
            requested_confidence
        };
        if let Some(existing) = self.relations.get(&relation_id) {
            if existing.stratum != stratum
                || existing.from_entity != from_entity
                || existing.predicate != predicate
                || existing.to_entity != to_entity
                || existing.is_causal != is_causal
            {
                return Err(KernelError::DuplicateId(format!(
                    "relation_id '{}' already bound to {} -[{}]-> {}",
                    relation_id.as_str(),
                    existing.from_entity.as_str(),
                    existing.predicate,
                    existing.to_entity.as_str()
                )));
            }
            let beats = bounded_conf.get() >= existing.confidence.get();
            if !existing.status.can_transition_to(status, beats) {
                return Err(KernelError::IllegalEpistemicTransition(format!(
                    "{:?} -> {:?} rejected for relation {}",
                    existing.status,
                    status,
                    relation_id.as_str()
                )));
            }
        }

        let ev = WorldRelationEvent {
            relation_id,
            stratum,
            from_entity,
            predicate,
            to_entity,
            is_causal,
            status,
            confidence: bounded_conf,
            provenance,
        };
        self.apply_relation_event(&ev, seq, tick);
        Ok(KernelEvent::WorldRelationUpserted(ev))
    }

    pub fn record_hypothesis(
        &mut self,
        seq: CausalSeq,
        tick: MonotonicTick,
        hypothesis_id: HypothesisId,
        statement: String,
        stratum: WorldStratum,
        confidence: Reliability,
        provenance: ProvenanceId,
        source_is_external_claim: bool,
    ) -> Result<KernelEvent, KernelError> {
        if provenance.is_empty() {
            return Err(KernelError::MissingProvenance("hypothesis".to_string()));
        }
        let status = EpistemicStatus::Hypothesis;
        let ev = KernelEvent::HypothesisRecorded {
            hypothesis_id: hypothesis_id.clone(),
            statement: statement.clone(),
            stratum,
            status,
            confidence,
            provenance: provenance.clone(),
            source_is_external_claim,
        };
        Arc::make_mut(&mut self.hypotheses).insert(
            hypothesis_id.clone(),
            HypothesisRecord {
                id: hypothesis_id,
                statement,
                stratum,
                status,
                confidence,
                provenance,
                source_is_external_claim,
            },
        );
        self.current_seq = seq;
        self.current_tick = tick;
        Ok(ev)
    }

    /// Applies occlusion/unobserved temporal decay -> explicit `Stale` without deleting entities.
    pub fn apply_staleness_decay(
        &mut self,
        seq_start: CausalSeq,
        now_tick: MonotonicTick,
        staleness_threshold: f64,
    ) -> Result<Vec<KernelEvent>, KernelError> {
        let mut events = Vec::new();
        let mut seq = seq_start;
        let ids: Vec<EntityId> = self.entities.keys().cloned().collect();
        for id in ids {
            let update = if let Some(ent) = self.entities.get(&id) {
                if matches!(
                    ent.status,
                    EpistemicStatus::Observed
                        | EpistemicStatus::Verified
                        | EpistemicStatus::Inferred
                        | EpistemicStatus::Stale
                ) {
                    let elapsed = now_tick.elapsed_since(ent.last_observed_tick);
                    if elapsed > 0 && ent.staleness_rate_per_tick > 0.0 {
                        // Compute rational decay strictly from `base_confidence` relative to
                        // `last_observed_tick` so repeated ticks never suffer factorial collapse!
                        let decayed = ent
                            .base_confidence
                            .decay(ent.staleness_rate_per_tick, elapsed)
                            .map_err(|_| {
                                KernelError::InvalidReliability("decay failed".to_string())
                            })?;
                        let next_status = if decayed.get() < staleness_threshold {
                            EpistemicStatus::Stale
                        } else {
                            ent.status
                        };
                        if next_status != ent.status
                            || (decayed.get() - ent.confidence.get()).abs() > 1e-6
                        {
                            let next_lo = safe_clamp(
                                logit(safe_clamp(decayed.get(), 0.005, 0.995, 0.5)),
                                -MAX_LOG_ODDS,
                                MAX_LOG_ODDS,
                                0.0,
                            );
                            let went_stale = next_status == EpistemicStatus::Stale
                                && ent.status != EpistemicStatus::Stale;
                            Some((
                                WorldEntityEvent {
                                    entity_id: ent.id.clone(),
                                    stratum: ent.stratum,
                                    label: ent.label.clone(),
                                    attributes: ent.attributes.clone(),
                                    features: ent.features.clone(),
                                    status: next_status,
                                    confidence: decayed,
                                    base_confidence: ent.base_confidence,
                                    log_odds: next_lo,
                                    source_ids: ent.source_ids.clone(),
                                    source_overflow_bloom: ent.source_overflow_bloom,
                                    provenance: ent.provenance.clone(),
                                    last_observed_tick: ent.last_observed_tick,
                                    staleness_rate_per_tick: ent.staleness_rate_per_tick,
                                    is_decay_update: true,
                                },
                                went_stale,
                            ))
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                } else {
                    None
                }
            } else {
                None
            };

            if let Some((ev, went_stale)) = update {
                let eid = ev.entity_id.clone();
                self.apply_entity_event(&ev, seq, now_tick);
                events.push(KernelEvent::WorldEntityUpserted(ev));
                seq = seq.next();
                if went_stale {
                    let ret_evs =
                        self.retract_belief_cascade(seq, now_tick, &eid, "premise_staleness_decay");
                    for rev in ret_evs {
                        events.push(rev);
                        seq = seq.next();
                    }
                }
            }
        }
        Ok(events)
    }

    pub fn resolve_contradiction(
        &mut self,
        seq: CausalSeq,
        tick: MonotonicTick,
        contradiction_id: &str,
        winning_is_incoming: bool,
        rationale: String,
    ) -> Result<KernelEvent, KernelError> {
        let (target_key, archive_key, winner, loser, win_conf, win_fv) = {
            let rec = Arc::make_mut(&mut self.contradictions)
                .get_mut(contradiction_id)
                .ok_or_else(|| KernelError::UnknownEntity(contradiction_id.to_string()))?;
            if rec.resolved {
                return Err(KernelError::IllegalEpistemicTransition(format!(
                    "contradiction {} already resolved",
                    contradiction_id
                )));
            }
            let (winner, loser, win_conf, win_fv) = if winning_is_incoming {
                (
                    rec.incoming_claim.clone(),
                    rec.existing_claim.clone(),
                    rec.incoming_confidence,
                    rec.incoming_feature_value.clone(),
                )
            } else {
                (
                    rec.existing_claim.clone(),
                    rec.incoming_claim.clone(),
                    rec.existing_confidence,
                    rec.existing_feature_value.clone(),
                )
            };
            rec.resolved = true;
            rec.high_stakes_paused = false;
            rec.winning_claim = Some(winner.clone());
            rec.superseded_claim = Some(loser.clone());
            let ak = if let Some(rest) = rec.target_key.strip_prefix("entity:") {
                let ent_part = rest
                    .strip_suffix(":label")
                    .or_else(|| rest.rsplit_once(":feat:").map(|(id, _)| id))
                    .or_else(|| rest.rsplit_once(":attr:").map(|(id, _)| id))
                    .unwrap_or(rest);
                format!("entity:{}", ent_part)
            } else {
                rec.target_key.clone()
            };
            (rec.target_key.clone(), ak, winner, loser, win_conf, win_fv)
        };

        let resolved_status = resolved_status_for_confidence(win_conf);
        let restored_lo = safe_clamp(
            logit(safe_clamp(win_conf.get(), 0.05, 0.995, 0.5)),
            -MAX_LOG_ODDS,
            MAX_LOG_ODDS,
            0.0,
        );
        if let Some(rest) = target_key.strip_prefix("entity:") {
            let parsed_target = if let Some(ent_id_str) = rest.strip_suffix(":label") {
                Some((ent_id_str, "label", ""))
            } else if let Some((ent_id_str, attr_key)) = rest.rsplit_once(":attr:") {
                Some((ent_id_str, "attr", attr_key))
            } else if let Some((ent_id_str, feat_key)) = rest.rsplit_once(":feat:") {
                Some((ent_id_str, "feat", feat_key))
            } else {
                None
            };
            if let Some((ent_id_str, kind, subkey)) = parsed_target {
                let still_disputed = self.contradictions.values().any(|c| {
                    !c.resolved
                        && c.target_key
                            .strip_prefix("entity:")
                            .and_then(|r| {
                                r.strip_suffix(":label")
                                    .or_else(|| r.rsplit_once(":feat:").map(|(id, _)| id))
                                    .or_else(|| r.rsplit_once(":attr:").map(|(id, _)| id))
                            })
                            == Some(ent_id_str)
                });
                if let Some(ent) =
                    Arc::make_mut(&mut self.entities).get_mut(&EntityId::new(ent_id_str))
                {
                    if ent.status != EpistemicStatus::Superseded {
                        match kind {
                            "label" => ent.label = winner.clone(),
                            "attr" => {
                                ent.attributes.insert(subkey.to_string(), winner.clone());
                            }
                            "feat" => {
                                if let Some(fv) = win_fv {
                                    ent.features.insert(subkey.to_string(), fv);
                                }
                            }
                            _ => {}
                        }
                        ent.status = if still_disputed {
                            EpistemicStatus::Contradicted
                        } else {
                            resolved_status
                        };
                        ent.confidence = win_conf;
                        ent.base_confidence = win_conf;
                        ent.log_odds = restored_lo;
                        ent.last_observed_tick = tick;
                        ent.evidence_count = ent.evidence_count.saturating_add(1);
                    }
                }
            }
        }

        self.push_archive(archive_key, loser.clone(), tick);
        self.current_seq = seq;
        self.current_tick = tick;

        Ok(KernelEvent::ContradictionResolved {
            contradiction_id: contradiction_id.to_string(),
            winning_key: winner,
            superseded_key: loser,
            winning_is_incoming,
            rationale,
        })
    }

    pub fn record_body_capability(
        &mut self,
        seq: CausalSeq,
        tick: MonotonicTick,
        ad: &CapabilityAdvertisement,
    ) -> KernelEvent {
        let modalities: Vec<String> = ad
            .modalities_observed
            .iter()
            .map(|m| m.channel_name.clone())
            .collect();
        let primitives: Vec<String> = ad
            .actuation_primitives
            .iter()
            .map(|p| p.primitive_name.clone())
            .collect();
        let mut primitive_meta_map = BTreeMap::new();
        let mut primitive_meta_vec = Vec::with_capacity(ad.actuation_primitives.len());
        for p in &ad.actuation_primitives {
            primitive_meta_map.insert(
                p.primitive_name.clone(),
                (p.reversibility, p.constraint_tags.clone()),
            );
            primitive_meta_vec.push((
                p.primitive_name.clone(),
                p.reversibility,
                p.constraint_tags.clone(),
            ));
        }
        Arc::make_mut(&mut self.bodies).insert(
            ad.body_identity.clone(),
            BodyCapabilityRecord {
                body_id: ad.body_identity.clone(),
                origin_label: ad.origin_label.clone(),
                trust_tier: ad.trust_tier,
                health: ad.dynamic_telemetry.health,
                modalities: modalities.clone(),
                primitives: primitives.clone(),
                primitive_meta: primitive_meta_map,
            },
        );
        self.current_seq = seq;
        self.current_tick = tick;
        KernelEvent::BodyCapabilityUpdated {
            body_id: ad.body_identity.clone(),
            origin_label: ad.origin_label.clone(),
            trust_tier: ad.trust_tier,
            health: ad.dynamic_telemetry.health,
            modalities,
            primitives,
            primitive_meta: primitive_meta_vec,
        }
    }

    /// Replays a persisted `KernelEvent` deterministically.
    pub fn replay_event(&mut self, seq: CausalSeq, tick: MonotonicTick, event: &KernelEvent) {
        match event {
            KernelEvent::WorldEntityUpserted(ev) => self.apply_entity_event(ev, seq, tick),
            KernelEvent::WorldRelationUpserted(ev) => self.apply_relation_event(ev, seq, tick),
            KernelEvent::HypothesisRecorded {
                hypothesis_id,
                statement,
                stratum,
                status,
                confidence,
                provenance,
                source_is_external_claim,
            } => {
                Arc::make_mut(&mut self.hypotheses).insert(
                    hypothesis_id.clone(),
                    HypothesisRecord {
                        id: hypothesis_id.clone(),
                        statement: statement.clone(),
                        stratum: *stratum,
                        status: *status,
                        confidence: *confidence,
                        provenance: provenance.clone(),
                        source_is_external_claim: *source_is_external_claim,
                    },
                );
                self.current_seq = seq;
                self.current_tick = tick;
            }
            KernelEvent::ContradictionOpened(ce) => {
                self.contradiction_counter = self.contradiction_counter.saturating_add(1);
                self.apply_contradiction_opened(ce);
                if let Some(rest) = ce.target_key.strip_prefix("entity:") {
                    let ent_id_str = rest
                        .strip_suffix(":label")
                        .or_else(|| rest.rsplit_once(":feat:").map(|(id, _)| id))
                        .or_else(|| rest.rsplit_once(":attr:").map(|(id, _)| id))
                        .unwrap_or(rest);
                    if let Some(ent) = Arc::make_mut(&mut self.entities)
                        .get_mut(&EntityId::new(ent_id_str))
                    {
                        if !ent.source_ids.iter().any(|s| s == &ce.incoming_source_id) {
                            if ent.source_ids.len() < MAX_TRACKED_SOURCES {
                                ent.source_ids.push(ce.incoming_source_id.clone());
                            } else {
                                bloom_insert(&mut ent.source_overflow_bloom, &ce.incoming_source_id);
                            }
                        }
                        ent.status = EpistemicStatus::Contradicted;
                        ent.log_odds = apply_contradiction_penalty(
                            ent.log_odds,
                            ce.incoming_confidence,
                            ce.incoming_source_weight,
                        );
                        let penalized_p = safe_clamp(
                            ultron_contracts::sigmoid(ent.log_odds),
                            0.005,
                            0.995,
                            0.5,
                        );
                        ent.confidence = Reliability::new(penalized_p).unwrap_or(ent.confidence);
                    }
                }
                self.current_seq = seq;
                self.current_tick = tick;
            }
            KernelEvent::ContradictionResolved {
                contradiction_id,
                winning_key,
                superseded_key,
                winning_is_incoming,
                ..
            } => {
                let mut target_key_opt = None;
                let mut winner_conf = None;
                let mut winner_fv = None;
                if let Some(rec) = Arc::make_mut(&mut self.contradictions).get_mut(contradiction_id)
                {
                    rec.resolved = true;
                    rec.high_stakes_paused = false;
                    rec.winning_claim = Some(winning_key.clone());
                    rec.superseded_claim = Some(superseded_key.clone());
                    target_key_opt = Some(rec.target_key.clone());
                    if *winning_is_incoming {
                        winner_conf = Some(rec.incoming_confidence);
                        winner_fv = rec.incoming_feature_value.clone();
                    } else {
                        winner_conf = Some(rec.existing_confidence);
                        winner_fv = rec.existing_feature_value.clone();
                    }
                }
                if let Some(tk) = target_key_opt {
                    let archive_key = if let Some(rest) = tk.strip_prefix("entity:") {
                        let ent_part = rest
                            .strip_suffix(":label")
                            .or_else(|| rest.rsplit_once(":feat:").map(|(id, _)| id))
                            .or_else(|| rest.rsplit_once(":attr:").map(|(id, _)| id))
                            .unwrap_or(rest);
                        format!("entity:{}", ent_part)
                    } else {
                        tk.clone()
                    };
                    if let Some(rest) = tk.strip_prefix("entity:") {
                        let parsed_target = if let Some(ent_id_str) = rest.strip_suffix(":label") {
                            Some((ent_id_str, "label", ""))
                        } else if let Some((ent_id_str, attr_key)) = rest.rsplit_once(":attr:") {
                            Some((ent_id_str, "attr", attr_key))
                        } else if let Some((ent_id_str, feat_key)) = rest.rsplit_once(":feat:") {
                            Some((ent_id_str, "feat", feat_key))
                        } else {
                            None
                        };
                        if let Some((ent_id_str, kind, subkey)) = parsed_target {
                            let still_disputed = self.contradictions.values().any(|c| {
                                !c.resolved
                                    && c.target_key
                                        .strip_prefix("entity:")
                                        .and_then(|r| {
                                            r.strip_suffix(":label")
                                                .or_else(|| r.rsplit_once(":feat:").map(|(id, _)| id))
                                                .or_else(|| r.rsplit_once(":attr:").map(|(id, _)| id))
                                        })
                                        == Some(ent_id_str)
                            });
                            let restored_lo = winner_conf.map(|wc| {
                                safe_clamp(
                                    logit(safe_clamp(wc.get(), 0.05, 0.995, 0.5)),
                                    -MAX_LOG_ODDS,
                                    MAX_LOG_ODDS,
                                    0.0,
                                )
                            });
                            if let Some(ent) = Arc::make_mut(&mut self.entities)
                                .get_mut(&EntityId::new(ent_id_str))
                            {
                                if ent.status != EpistemicStatus::Superseded {
                                    match kind {
                                        "label" => ent.label = winning_key.clone(),
                                        "attr" => {
                                            ent.attributes.insert(subkey.to_string(), winning_key.clone());
                                        }
                                        "feat" => {
                                            if let Some(fv) = winner_fv {
                                                ent.features.insert(subkey.to_string(), fv);
                                            }
                                        }
                                        _ => {}
                                    }
                                    if let Some(wc) = winner_conf {
                                        ent.status = if still_disputed {
                                            EpistemicStatus::Contradicted
                                        } else {
                                            resolved_status_for_confidence(wc)
                                        };
                                        ent.confidence = wc;
                                        ent.base_confidence = wc;
                                        if let Some(lo) = restored_lo {
                                            ent.log_odds = lo;
                                        }
                                    }
                                    ent.last_observed_tick = tick;
                                    ent.evidence_count = ent.evidence_count.saturating_add(1);
                                }
                            }
                        }
                    }
                    self.push_archive(archive_key, superseded_key.clone(), tick);
                }
                self.current_seq = seq;
                self.current_tick = tick;
            }
            KernelEvent::BodyCapabilityUpdated {
                body_id,
                origin_label,
                trust_tier,
                health,
                modalities,
                primitives,
                primitive_meta,
            } => {
                let mut pm_map = BTreeMap::new();
                for (name, rev, tags) in primitive_meta {
                    pm_map.insert(name.clone(), (*rev, tags.clone()));
                }
                Arc::make_mut(&mut self.bodies).insert(
                    body_id.clone(),
                    BodyCapabilityRecord {
                        body_id: body_id.clone(),
                        origin_label: origin_label.clone(),
                        trust_tier: *trust_tier,
                        health: *health,
                        modalities: modalities.clone(),
                        primitives: primitives.clone(),
                        primitive_meta: pm_map,
                    },
                );
                self.current_seq = seq;
                self.current_tick = tick;
            }
            KernelEvent::PremiseDependencyLinked { premise, dependent } => {
                self.dependents
                    .entry(premise.clone())
                    .or_default()
                    .insert(dependent.clone());
                self.current_seq = seq;
                self.current_tick = tick;
            }
            KernelEvent::BeliefRetracted { entity_id, .. } => {
                if let Some(ent) = Arc::make_mut(&mut self.entities).get_mut(entity_id) {
                    ent.status = EpistemicStatus::Stale;
                    ent.confidence = Reliability::ZERO;
                    ent.base_confidence = Reliability::ZERO;
                    ent.log_odds = -MAX_LOG_ODDS;
                }
                self.current_seq = seq;
                self.current_tick = tick;
            }
            _ => {}
        }
    }

    /// Feeds canonical World state into SHA-256 for exact live-vs-replay verification.
    /// Registers a TMS justification link (`dependent` was inferred from `premise`).
    /// Resolves `3+` simultaneous conflicting claims on one attribute via source-attenuated
    /// clustering (`math_depth::resolve_multi_contradiction`).
    pub fn resolve_multi_claim_conflict(
        &self,
        claims: &[crate::math_depth::ClaimEvidence],
        high_stakes: bool,
    ) -> Option<crate::math_depth::MultiContradictionResolution> {
        crate::math_depth::resolve_multi_contradiction(claims, high_stakes)
    }

    pub fn link_premise_dependency(
        &mut self,
        premise: EntityId,
        dependent: EntityId,
    ) -> Option<KernelEvent> {
        if premise == dependent {
            return None;
        }
        self.dependents
            .entry(premise.clone())
            .or_default()
            .insert(dependent.clone());
        Some(KernelEvent::PremiseDependencyLinked { premise, dependent })
    }

    /// Cycle-safe iterative BFS **TMS Belief Retraction Cascade**: when `root_premise` becomes
    /// `Contradicted` / `Stale` / invalidated, downgrades EVERY downstream `Inferred` entity
    /// dependent on it to `Stale` (never deleting provenance!).
    pub fn retract_belief_cascade(
        &mut self,
        seq: CausalSeq,
        tick: MonotonicTick,
        root_premise: &EntityId,
        reason: &str,
    ) -> Vec<KernelEvent> {
        use alloc::collections::{BTreeSet, VecDeque};
        let mut visited: BTreeSet<EntityId> = BTreeSet::new();
        visited.insert(root_premise.clone());
        let mut q: VecDeque<EntityId> = VecDeque::new();
        q.push_back(root_premise.clone());
        let mut events = Vec::new();

        while let Some(cur) = q.pop_front() {
            let kids: Vec<EntityId> = self
                .dependents
                .get(&cur)
                .map(|s| s.iter().cloned().collect())
                .unwrap_or_default();
            for dep in kids {
                if !visited.insert(dep.clone()) {
                    continue;
                }
                let should_retract = self
                    .entities
                    .get(&dep)
                    .is_some_and(|e| e.status == EpistemicStatus::Inferred);
                if should_retract {
                    if let Some(ent) = Arc::make_mut(&mut self.entities).get_mut(&dep) {
                        ent.status = EpistemicStatus::Stale;
                        ent.confidence = Reliability::ZERO;
                        ent.base_confidence = Reliability::ZERO;
                        ent.log_odds = -MAX_LOG_ODDS;
                    }
                    events.push(KernelEvent::BeliefRetracted {
                        entity_id: dep.clone(),
                        root_premise: root_premise.clone(),
                        reason: reason.to_string(),
                    });
                }
                // Always keep traversing downstream dependents even through non-`Inferred`
                // intermediate nodes so hidden `Inferred` descendants cannot stay stale-proof!
                q.push_back(dep);
            }
        }
        if !events.is_empty() {
            self.current_seq = CausalSeq(seq.0.saturating_add((events.len() - 1) as u64));
            self.current_tick = tick;
        }
        events
    }

    pub fn hash_into(&self, h: &mut Sha256) {
        h.update_u64(self.current_seq.0);
        h.update_u64(self.current_tick.0);
        h.update_u64(self.contradiction_counter);
        h.update_u64(self.entities.len() as u64);
        for (id, e) in self.entities.iter() {
            h.update_str(id.as_str());
            h.update_u64(e.stratum as u64);
            h.update_str(&e.label);
            h.update_u64(e.status as u64);
            h.update_f64(e.confidence.get());
            h.update_f64(e.base_confidence.get());
            h.update_f64(e.log_odds);
            h.update_f64(e.staleness_rate_per_tick);
            h.update_str(e.provenance.as_str());
            h.update_u64(e.last_observed_tick.0);
            h.update_u64(e.evidence_count as u64);
            h.update_u64(e.attributes.len() as u64);
            for (ak, av) in &e.attributes {
                h.update_str(ak);
                h.update_str(av);
            }
            h.update_u64(e.features.len() as u64);
            for (fk, fv) in &e.features {
                h.update_str(fk);
                h.update_str(&fv.canonical_string());
            }
            h.update_u64(e.source_ids.len() as u64);
            for s in &e.source_ids {
                h.update_str(s);
            }
            for w in &e.source_overflow_bloom {
                h.update_u64(*w);
            }
        }
        h.update_u64(self.relations.len() as u64);
        for (id, r) in self.relations.iter() {
            h.update_str(id.as_str());
            h.update_u64(r.stratum as u64);
            h.update_str(r.from_entity.as_str());
            h.update_str(&r.predicate);
            h.update_str(r.to_entity.as_str());
            h.update_bool(r.is_causal);
            h.update_u64(r.status as u64);
            h.update_f64(r.confidence.get());
            h.update_str(r.provenance.as_str());
        }
        h.update_u64(self.hypotheses.len() as u64);
        for (id, hy) in self.hypotheses.iter() {
            h.update_str(id.as_str());
            h.update_u64(hy.stratum as u64);
            h.update_str(&hy.statement);
            h.update_u64(hy.status as u64);
            h.update_f64(hy.confidence.get());
            h.update_str(hy.provenance.as_str());
            h.update_bool(hy.source_is_external_claim);
        }
        h.update_u64(self.contradictions.len() as u64);
        for (id, c) in self.contradictions.iter() {
            h.update_str(id);
            h.update_str(&c.target_key);
            h.update_str(&c.existing_claim);
            h.update_str(&c.existing_source_id);
            h.update_f64(c.existing_confidence.get());
            h.update_u64(c.existing_evidence_count as u64);
            h.update_str(&c.incoming_claim);
            h.update_str(&c.incoming_source_id);
            h.update_f64(c.incoming_confidence.get());
            h.update_u64(c.incoming_evidence_count as u64);
            h.update_bool(c.resolved);
            h.update_bool(c.high_stakes_paused);
            h.update_bool(c.winning_claim.is_some());
            h.update_str(c.winning_claim.as_deref().unwrap_or(""));
            h.update_bool(c.superseded_claim.is_some());
            h.update_str(c.superseded_claim.as_deref().unwrap_or(""));
            h.update_bool(c.existing_feature_value.is_some());
            if let Some(fv) = &c.existing_feature_value {
                h.update_str(&fv.canonical_string());
            }
            h.update_bool(c.incoming_feature_value.is_some());
            if let Some(fv) = &c.incoming_feature_value {
                h.update_str(&fv.canonical_string());
            }
            h.update_str(c.provenance.as_str());
        }
        h.update_u64(self.bodies.len() as u64);
        for (id, b) in self.bodies.iter() {
            h.update_str(id.as_str());
            h.update_str(&b.origin_label);
            h.update_f64(b.trust_tier.get());
            h.update_u64(b.health as u64);
            h.update_u64(b.modalities.len() as u64);
            for m in &b.modalities {
                h.update_str(m);
            }
            h.update_u64(b.primitives.len() as u64);
            for p in &b.primitives {
                h.update_str(p);
            }
            h.update_u64(b.primitive_meta.len() as u64);
            for (k, (rev, tags)) in &b.primitive_meta {
                h.update_str(k);
                h.update_u64(*rev as u64);
                h.update_u64(tags.len() as u64);
                for tag in tags {
                    h.update_str(tag);
                }
            }
        }
        h.update_u64(self.superseded_archive.len() as u64);
        for (k, v, t) in &self.superseded_archive {
            h.update_str(k);
            h.update_str(v);
            h.update_u64(t.0);
        }
        h.update_u64(self.dependents.len() as u64);
        for (prem, deps) in &self.dependents {
            h.update_str(prem.as_str());
            h.update_u64(deps.len() as u64);
            for d in deps {
                h.update_str(d.as_str());
            }
        }
    }

    fn apply_entity_event(&mut self, ev: &WorldEntityEvent, seq: CausalSeq, tick: MonotonicTick) {
        // Archive superseded grounded labels inside the single live/replay mutation path
        // so `superseded_archive` matches bit-exactly across cold Event Log replay!
        if !ev.is_decay_update {
            if let Some(prev) = self.entities.get(&ev.entity_id) {
                if prev.label != ev.label
                    && (prev.status.is_grounded_current()
                        || prev.status == EpistemicStatus::Contradicted)
                    && !matches!(prev.status, EpistemicStatus::Stale)
                {
                    self.push_archive(
                        format!("entity:{}", ev.entity_id.as_str()),
                        prev.label.clone(),
                        ev.last_observed_tick,
                    );
                }
            }
        }
        let count = match self.entities.get(&ev.entity_id) {
            Some(prev) if ev.is_decay_update => prev.evidence_count,
            Some(prev) => prev.evidence_count.saturating_add(1),
            None => 1,
        };
        Arc::make_mut(&mut self.entities).insert(
            ev.entity_id.clone(),
            WorldEntity {
                id: ev.entity_id.clone(),
                stratum: ev.stratum,
                label: ev.label.clone(),
                attributes: ev.attributes.clone(),
                features: ev.features.clone(),
                status: ev.status,
                confidence: ev.confidence,
                base_confidence: ev.base_confidence,
                log_odds: ev.log_odds,
                source_ids: ev.source_ids.clone(),
                source_overflow_bloom: ev.source_overflow_bloom,
                provenance: ev.provenance.clone(),
                last_observed_tick: ev.last_observed_tick,
                staleness_rate_per_tick: ev.staleness_rate_per_tick,
                evidence_count: count,
            },
        );
        self.current_seq = seq;
        self.current_tick = tick;
    }

    fn apply_relation_event(
        &mut self,
        ev: &WorldRelationEvent,
        seq: CausalSeq,
        tick: MonotonicTick,
    ) {
        Arc::make_mut(&mut self.relations).insert(
            ev.relation_id.clone(),
            WorldRelation {
                id: ev.relation_id.clone(),
                stratum: ev.stratum,
                from_entity: ev.from_entity.clone(),
                predicate: ev.predicate.clone(),
                to_entity: ev.to_entity.clone(),
                is_causal: ev.is_causal,
                status: ev.status,
                confidence: ev.confidence,
                provenance: ev.provenance.clone(),
            },
        );
        self.current_seq = seq;
        self.current_tick = tick;
    }

    fn apply_contradiction_opened(&mut self, ce: &ContradictionEvent) {
        Arc::make_mut(&mut self.contradictions).insert(
            ce.contradiction_id.clone(),
            ContradictionRecord {
                id: ce.contradiction_id.clone(),
                target_key: ce.target_key.clone(),
                existing_claim: ce.existing_claim.clone(),
                existing_feature_value: ce.existing_feature_value.clone(),
                existing_source_id: ce.existing_source_id.clone(),
                existing_confidence: ce.existing_confidence,
                existing_evidence_count: ce.existing_evidence_count,
                incoming_claim: ce.incoming_claim.clone(),
                incoming_feature_value: ce.incoming_feature_value.clone(),
                incoming_source_id: ce.incoming_source_id.clone(),
                incoming_confidence: ce.incoming_confidence,
                incoming_evidence_count: ce.incoming_evidence_count,
                high_stakes_paused: ce.high_stakes_paused,
                resolved: false,
                winning_claim: None,
                superseded_claim: None,
                provenance: ce.provenance.clone(),
            },
        );
    }

    fn push_archive(&mut self, target_key: String, old_claim: String, tick: MonotonicTick) {
        if self.superseded_archive.len() >= MAX_SUPERSEDED_ARCHIVE {
            self.superseded_archive.remove(0);
        }
        self.superseded_archive.push((target_key, old_claim, tick));
    }

    fn next_contradiction_id(&mut self) -> String {
        self.contradiction_counter = self.contradiction_counter.saturating_add(1);
        format!("ctr-{}", self.contradiction_counter)
    }

    pub(crate) fn write_state(
        &self,
        e: &mut ultron_contracts::BinEncoder,
    ) -> Result<(), ultron_contracts::PortError> {
        use ultron_contracts::BodyHealth;
        let enc_stratum = |s: WorldStratum| match s {
            WorldStratum::ExternalEnvironment => 0u8,
            WorldStratum::SelfBodyCapability => 1,
            WorldStratum::InternalEpistemicIntentional => 2,
        };
        e.write_u64(self.current_seq.0);
        e.write_u64(self.current_tick.0);
        e.write_u64(self.contradiction_counter);
        e.write_map(
            self.entities.as_ref(),
            |en, id| en.write_str(id.as_str()),
            |en, ent| {
                en.write_str(ent.id.as_str())?;
                en.write_u8(enc_stratum(ent.stratum));
                en.write_str(&ent.label)?;
                en.write_map(&ent.attributes, |e2, k| e2.write_str(k), |e2, v| e2.write_str(v))?;
                en.write_feature_map(&ent.features)?;
                en.write_status(ent.status);
                en.write_rel(ent.confidence);
                en.write_rel(ent.base_confidence);
                en.write_f64(ent.log_odds);
                en.write_vec(&ent.source_ids, |e2, s| e2.write_str(s))?;
                for w in ent.source_overflow_bloom {
                    en.write_u64(w);
                }
                en.write_str(ent.provenance.as_str())?;
                en.write_u64(ent.last_observed_tick.0);
                en.write_f64(ent.staleness_rate_per_tick);
                en.write_u32(ent.evidence_count);
                Ok(())
            },
        )?;
        e.write_map(
            self.relations.as_ref(),
            |en, id| en.write_str(id.as_str()),
            |en, r| {
                en.write_str(r.id.as_str())?;
                en.write_u8(enc_stratum(r.stratum));
                en.write_str(r.from_entity.as_str())?;
                en.write_str(&r.predicate)?;
                en.write_str(r.to_entity.as_str())?;
                en.write_bool(r.is_causal);
                en.write_status(r.status);
                en.write_rel(r.confidence);
                en.write_str(r.provenance.as_str())
            },
        )?;
        e.write_map(
            self.hypotheses.as_ref(),
            |en, id| en.write_str(id.as_str()),
            |en, h| {
                en.write_str(h.id.as_str())?;
                en.write_str(&h.statement)?;
                en.write_u8(enc_stratum(h.stratum));
                en.write_status(h.status);
                en.write_rel(h.confidence);
                en.write_str(h.provenance.as_str())?;
                en.write_bool(h.source_is_external_claim);
                Ok(())
            },
        )?;
        e.write_map(
            self.contradictions.as_ref(),
            |en, k| en.write_str(k),
            |en, c| {
                en.write_str(&c.id)?;
                en.write_str(&c.target_key)?;
                en.write_str(&c.existing_claim)?;
                en.write_opt(&c.existing_feature_value, |e2, v| e2.write_feature_value(v))?;
                en.write_str(&c.existing_source_id)?;
                en.write_rel(c.existing_confidence);
                en.write_u32(c.existing_evidence_count);
                en.write_str(&c.incoming_claim)?;
                en.write_opt(&c.incoming_feature_value, |e2, v| e2.write_feature_value(v))?;
                en.write_str(&c.incoming_source_id)?;
                en.write_rel(c.incoming_confidence);
                en.write_u32(c.incoming_evidence_count);
                en.write_bool(c.high_stakes_paused);
                en.write_bool(c.resolved);
                en.write_opt(&c.winning_claim, |e2, s| e2.write_str(s))?;
                en.write_opt(&c.superseded_claim, |e2, s| e2.write_str(s))?;
                en.write_str(c.provenance.as_str())
            },
        )?;
        e.write_map(
            self.bodies.as_ref(),
            |en, id| en.write_str(id.as_str()),
            |en, b| {
                en.write_str(b.body_id.as_str())?;
                en.write_str(&b.origin_label)?;
                en.write_rel(b.trust_tier);
                en.write_u8(match b.health {
                    BodyHealth::Ready => 0,
                    BodyHealth::Degraded => 1,
                    BodyHealth::Unavailable => 2,
                });
                en.write_vec(&b.modalities, |e2, s| e2.write_str(s))?;
                en.write_vec(&b.primitives, |e2, s| e2.write_str(s))?;
                en.write_map(
                    &b.primitive_meta,
                    |e2, k| e2.write_str(k),
                    |e2, (rev, tags)| {
                        e2.write_u8(match rev {
                            ultron_contracts::ReversibilityClass::Reversible => 0,
                            ultron_contracts::ReversibilityClass::PartiallyReversible => 1,
                            ultron_contracts::ReversibilityClass::Irreversible => 2,
                        });
                        e2.write_vec(tags, |e3, t| e3.write_str(t))
                    },
                )
            },
        )?;
        e.write_map(
            &self.dependents,
            |en, id| en.write_str(id.as_str()),
            |en, set| en.write_set(set, |e2, d| e2.write_str(d.as_str())),
        )?;
        e.write_vec(&self.superseded_archive, |en, (k, v, t)| {
            en.write_str(k)?;
            en.write_str(v)?;
            en.write_u64(t.0);
            Ok(())
        })
    }

    pub(crate) fn read_state(
        d: &mut ultron_contracts::BinDecoder<'_>,
    ) -> Result<Self, ultron_contracts::PortError> {
        use ultron_contracts::BodyHealth;
        let dec_stratum = |de: &mut ultron_contracts::BinDecoder<'_>| match de.read_u8()? {
            0 => Ok(WorldStratum::ExternalEnvironment),
            1 => Ok(WorldStratum::SelfBodyCapability),
            2 => Ok(WorldStratum::InternalEpistemicIntentional),
            other => Err(ultron_contracts::PortError {
                adapter: "ultron-core".into(),
                detail: alloc::format!("invalid WorldStratum {}", other),
            }),
        };
        let current_seq = CausalSeq(d.read_u64()?);
        let current_tick = MonotonicTick(d.read_u64()?);
        let contradiction_counter = d.read_u64()?;
        let entities = d.read_map(
            |de| Ok(EntityId::new(de.read_str()?)),
            |de| {
                let id = EntityId::new(de.read_str()?);
                let stratum = dec_stratum(de)?;
                let label = de.read_str()?;
                let attributes = de.read_map(|d2| d2.read_str(), |d2| d2.read_str())?;
                let features = de.read_feature_map()?;
                let status = de.read_status()?;
                let confidence = de.read_rel()?;
                let base_confidence = de.read_rel()?;
                let log_odds = de.read_finite_f64()?;
                if !(-MAX_LOG_ODDS..=MAX_LOG_ODDS).contains(&log_odds) {
                    return Err(ultron_contracts::PortError {
                        adapter: "ultron-core".into(),
                        detail: "entity log_odds out of bounds".into(),
                    });
                }
                let source_ids = de.read_vec(|d2| d2.read_str())?;
                if source_ids.len() > MAX_TRACKED_SOURCES {
                    return Err(ultron_contracts::PortError {
                        adapter: "ultron-core".into(),
                        detail: "entity source_ids exceeds MAX_TRACKED_SOURCES".into(),
                    });
                }
                let source_overflow_bloom = [
                    de.read_u64()?,
                    de.read_u64()?,
                    de.read_u64()?,
                    de.read_u64()?,
                ];
                let provenance = ProvenanceId::new(de.read_str()?);
                let last_observed_tick = MonotonicTick(de.read_u64()?);
                let staleness_rate_per_tick = de.read_finite_f64()?;
                if staleness_rate_per_tick < 0.0 {
                    return Err(ultron_contracts::PortError {
                        adapter: "ultron-core".into(),
                        detail: "negative staleness_rate_per_tick".into(),
                    });
                }
                let evidence_count = de.read_u32()?;
                Ok(WorldEntity {
                    id,
                    stratum,
                    label,
                    attributes,
                    features,
                    status,
                    confidence,
                    base_confidence,
                    log_odds,
                    source_ids,
                    source_overflow_bloom,
                    provenance,
                    last_observed_tick,
                    staleness_rate_per_tick,
                    evidence_count,
                })
            },
        )?;
        let relations = d.read_map(
            |de| Ok(RelationId::new(de.read_str()?)),
            |de| {
                Ok(WorldRelation {
                    id: RelationId::new(de.read_str()?),
                    stratum: dec_stratum(de)?,
                    from_entity: EntityId::new(de.read_str()?),
                    predicate: de.read_str()?,
                    to_entity: EntityId::new(de.read_str()?),
                    is_causal: de.read_bool()?,
                    status: de.read_status()?,
                    confidence: de.read_rel()?,
                    provenance: ProvenanceId::new(de.read_str()?),
                })
            },
        )?;
        let hypotheses = d.read_map(
            |de| Ok(HypothesisId::new(de.read_str()?)),
            |de| {
                Ok(HypothesisRecord {
                    id: HypothesisId::new(de.read_str()?),
                    statement: de.read_str()?,
                    stratum: dec_stratum(de)?,
                    status: de.read_status()?,
                    confidence: de.read_rel()?,
                    provenance: ProvenanceId::new(de.read_str()?),
                    source_is_external_claim: de.read_bool()?,
                })
            },
        )?;
        let contradictions = d.read_map(
            |de| de.read_str(),
            |de| {
                Ok(ContradictionRecord {
                    id: de.read_str()?,
                    target_key: de.read_str()?,
                    existing_claim: de.read_str()?,
                    existing_feature_value: de.read_opt(|d2| d2.read_feature_value())?,
                    existing_source_id: de.read_str()?,
                    existing_confidence: de.read_rel()?,
                    existing_evidence_count: de.read_u32()?,
                    incoming_claim: de.read_str()?,
                    incoming_feature_value: de.read_opt(|d2| d2.read_feature_value())?,
                    incoming_source_id: de.read_str()?,
                    incoming_confidence: de.read_rel()?,
                    incoming_evidence_count: de.read_u32()?,
                    high_stakes_paused: de.read_bool()?,
                    resolved: de.read_bool()?,
                    winning_claim: de.read_opt(|d2| d2.read_str())?,
                    superseded_claim: de.read_opt(|d2| d2.read_str())?,
                    provenance: ProvenanceId::new(de.read_str()?),
                })
            },
        )?;
        let bodies = d.read_map(
            |de| Ok(BodyId::new(de.read_str()?)),
            |de| {
                let body_id = BodyId::new(de.read_str()?);
                let origin_label = de.read_str()?;
                let trust_tier = de.read_rel()?;
                let health = match de.read_u8()? {
                    0 => BodyHealth::Ready,
                    1 => BodyHealth::Degraded,
                    2 => BodyHealth::Unavailable,
                    other => {
                        return Err(ultron_contracts::PortError {
                            adapter: "ultron-core".into(),
                            detail: alloc::format!("invalid BodyHealth {}", other),
                        });
                    }
                };
                Ok(BodyCapabilityRecord {
                    body_id,
                    origin_label,
                    trust_tier,
                    health,
                    modalities: de.read_vec(|d2| d2.read_str())?,
                    primitives: de.read_vec(|d2| d2.read_str())?,
                    primitive_meta: de.read_map(
                        |d2| d2.read_str(),
                        |d2| {
                            let rev = match d2.read_u8()? {
                                0 => ultron_contracts::ReversibilityClass::Reversible,
                                1 => ultron_contracts::ReversibilityClass::PartiallyReversible,
                                2 => ultron_contracts::ReversibilityClass::Irreversible,
                                other => {
                                    return Err(ultron_contracts::PortError {
                                        adapter: "ultron-core".into(),
                                        detail: alloc::format!("invalid ReversibilityClass {}", other),
                                    });
                                }
                            };
                            let tags = d2.read_vec(|d3| d3.read_str())?;
                            Ok((rev, tags))
                        },
                    )?,
                })
            },
        )?;
        let dependents = d.read_map(
            |de| Ok(EntityId::new(de.read_str()?)),
            |de| de.read_set(|d2| Ok(EntityId::new(d2.read_str()?))),
        )?;
        let superseded_archive = d.read_vec(|de| {
            Ok((de.read_str()?, de.read_str()?, MonotonicTick(de.read_u64()?)))
        })?;
        if superseded_archive.len() > MAX_SUPERSEDED_ARCHIVE {
            return Err(ultron_contracts::PortError {
                adapter: "ultron-core".into(),
                detail: "superseded_archive exceeds MAX_SUPERSEDED_ARCHIVE".into(),
            });
        }
        Ok(Self {
            current_seq,
            current_tick,
            entities: Arc::new(entities),
            relations: Arc::new(relations),
            hypotheses: Arc::new(hypotheses),
            contradictions: Arc::new(contradictions),
            bodies: Arc::new(bodies),
            dependents,
            superseded_archive,
            contradiction_counter,
        })
    }
}
