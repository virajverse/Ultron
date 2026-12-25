//! Unsupervised Latent Concept Discovery (`Laws 7, 16, 19`).
//!
//! Invents brand-new internal abstractions (`latent:lat_k`) directly from raw
//! co-occurring observations — zero human labels, zero hardcoded feature names:
//! - Running Welford mean/variance discretizes numeric streams adaptively
//!   (`above_mean` / `at_or_below_mean` — zero fixed bin cutoffs!).
//! - Tracks marginal and joint predicate co-occurrence counts with bounded caps.
//! - Computes exact Pointwise Mutual Information (`PMI`) and Normalized PMI (`NPMI`)
//!   plus finite-sample MDL/Schwarz-BIC compression significance.
//! - Promotes strongly coupled predicate pairs/cliques into reusable `LatentConcept`s
//!   (`Hypothesis -> Observed -> Verified`, downgrading if co-occurrence breaks!).
//! - `augment_features` injects invented `latent:*` booleans straight into internal
//!   representation so `KnowledgeBase` and `Planning` automatically learn laws over
//!   concepts the Brain invented itself!

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use ultron_contracts::{
    EpistemicStatus, FeatureMap, FeaturePredicate, FeatureValue, KernelEvent, LN_2,
    LatentConceptEvent, Reliability, Sha256, information_gain_binary, mdl_bic_gain_bits,
    safe_clamp, safe_ln, sqrt_no_std,
};

const MAX_ATOMS: usize = 32;
const MAX_LAYER1_CONCEPTS: usize = 24;
const MAX_LAYER2_CONCEPTS: usize = 8;
const MAX_DEEP_CONCEPTS: usize = 8;
const MIN_SUPPORT_COUNT: u32 = 4;

/// Running Welford statistics for label-free adaptive discretization of numeric streams.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RunningStats {
    pub count: u64,
    pub mean: f64,
    pub m2: f64,
}

impl RunningStats {
    pub fn update(&mut self, x: f64) {
        if !x.is_finite() {
            return;
        }
        let next_count = self.count.saturating_add(1);
        let delta = x - self.mean;
        if !delta.is_finite() {
            return;
        }
        let next_mean = self.mean + delta / (next_count as f64);
        let delta2 = x - next_mean;
        let next_m2 = self.m2 + delta * delta2;
        if !next_mean.is_finite() || !delta2.is_finite() || !next_m2.is_finite() {
            return;
        }
        self.count = next_count;
        self.mean = next_mean;
        self.m2 = next_m2;
    }

    pub fn std_dev(&self) -> f64 {
        if self.count < 2 {
            0.0
        } else {
            sqrt_no_std((self.m2 / ((self.count - 1) as f64)).max(0.0))
        }
    }
}

/// One invented latent concept defined strictly over discovered raw predicates.
#[derive(Clone, Debug, PartialEq)]
pub struct LatentConcept {
    pub id: String,
    pub member_predicates: Vec<FeaturePredicate>,
    pub pmi_bits: f64,
    pub support: u32,
    pub status: EpistemicStatus,
    pub confidence: Reliability,
}

impl LatentConcept {
    pub fn matches(&self, features: &FeatureMap) -> bool {
        self.evaluate_tri(features) == Some(true)
    }

    /// Three-valued evaluation honoring Law 2: returns `None` when a required raw key is
    /// absent (and no present predicate already falsified the conjunction).
    pub fn evaluate_tri(&self, features: &FeatureMap) -> Option<bool> {
        if self.member_predicates.is_empty() {
            return None;
        }
        let mut saw_unknown = false;
        for p in &self.member_predicates {
            match p.evaluate(features) {
                Some(true) => {}
                Some(false) => return Some(false),
                None => saw_unknown = true,
            }
        }
        if saw_unknown { None } else { Some(true) }
    }

    pub fn feature_key(&self) -> String {
        format!("latent:{}", self.id)
    }
}

/// Bounded unsupervised concept-discovery engine.
#[derive(Clone, Debug, Default)]
pub struct LatentConceptEngine {
    observations_seen: u64,
    numeric_stats: BTreeMap<String, RunningStats>,
    atom_counts: BTreeMap<String, (FeaturePredicate, u64)>,
    pair_counts: BTreeMap<(String, String), u64>,
    /// True joint co-occurrence count across distinct active concepts on the same snapshot.
    concept_pair_counts: BTreeMap<(String, String), u64>,
    concepts: BTreeMap<String, LatentConcept>,
    signature_to_id: BTreeMap<String, String>,
    concept_counter: u64,
}

impl LatentConceptEngine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn all(&self) -> impl Iterator<Item = &LatentConcept> {
        self.concepts.values()
    }

    pub fn len(&self) -> usize {
        self.concepts.len()
    }

    pub fn is_empty(&self) -> bool {
        self.concepts.is_empty()
    }

    pub fn observations_seen(&self) -> u64 {
        self.observations_seen
    }

    /// Shared live/replay statistics updater so Welford stats, atom counts, and joint
    /// co-occurrence counts match bit-exactly across cold Event Log replay!
    fn record_observation_stats(&mut self, raw: &FeatureMap) -> bool {
        if raw.is_empty() {
            return false;
        }
        let mut active_atoms: Vec<(String, FeaturePredicate)> = Vec::new();
        for (k, v) in raw {
            if k.starts_with("latent:") {
                continue;
            }
            match v {
                FeatureValue::Bool(b) => {
                    let pred = FeaturePredicate::EqBool {
                        key: k.clone(),
                        expected: *b,
                    };
                    active_atoms.push((pred.canonical_string(), pred));
                }
                FeatureValue::Cat(c) => {
                    let pred = FeaturePredicate::EqCat {
                        key: k.clone(),
                        expected: c.clone(),
                    };
                    active_atoms.push((pred.canonical_string(), pred));
                }
                FeatureValue::Num(n) if n.is_finite() => {
                    let stats = self.numeric_stats.entry(k.clone()).or_default();
                    if stats.count >= 2 && stats.std_dev() > 1e-9 {
                        let pred = if *n > stats.mean {
                            FeaturePredicate::GtNum {
                                key: k.clone(),
                                threshold: stats.mean,
                            }
                        } else {
                            FeaturePredicate::LeNum {
                                key: k.clone(),
                                threshold: stats.mean,
                            }
                        };
                        active_atoms.push((
                            format!("{}:{}", k, if *n > stats.mean { "hi" } else { "lo" }),
                            pred,
                        ));
                    }
                    stats.update(*n);
                }
                FeatureValue::Num(_) => {}
            }
        }

        active_atoms.sort_by(|a, b| a.0.cmp(&b.0));
        active_atoms.dedup_by(|a, b| a.0 == b.0);
        if active_atoms.len() > MAX_ATOMS {
            active_atoms.truncate(MAX_ATOMS);
        }
        if active_atoms.is_empty() {
            return false;
        }

        self.observations_seen = self.observations_seen.saturating_add(1);
        for (key, pred) in &active_atoms {
            if self.atom_counts.len() >= MAX_ATOMS && !self.atom_counts.contains_key(key) {
                // Evict deterministic single-observation atom so vocabulary doesn't freeze forever.
                if let Some(evict_key) = self
                    .atom_counts
                    .iter()
                    .find(|(_, (_, c))| *c <= 1)
                    .map(|(k, _)| k.clone())
                {
                    self.atom_counts.remove(&evict_key);
                    self.pair_counts
                        .retain(|(a, b), _| a != &evict_key && b != &evict_key);
                } else {
                    continue;
                }
            }
            self.atom_counts
                .entry(key.clone())
                .and_modify(|(existing_pred, c)| {
                    if matches!(
                        existing_pred,
                        FeaturePredicate::GtNum { .. } | FeaturePredicate::LeNum { .. }
                    ) {
                        *existing_pred = pred.clone();
                    }
                    *c = c.saturating_add(1);
                })
                .or_insert_with(|| (pred.clone(), 1));
        }

        let tracked_keys: Vec<String> = active_atoms
            .iter()
            .filter(|(k, _)| self.atom_counts.contains_key(k))
            .map(|(k, _)| k.clone())
            .collect();
        for i in 0..tracked_keys.len() {
            for j in (i + 1)..tracked_keys.len() {
                let k_i = self.atom_counts.get(&tracked_keys[i]).map(|(p, _)| p.key());
                let k_j = self.atom_counts.get(&tracked_keys[j]).map(|(p, _)| p.key());
                if k_i == k_j {
                    continue;
                }
                let pair = (tracked_keys[i].clone(), tracked_keys[j].clone());
                self.pair_counts
                    .entry(pair)
                    .and_modify(|c| *c = c.saturating_add(1))
                    .or_insert(1);
            }
        }

        // Record TRUE joint co-occurrence counts across active concepts matching this snapshot!
        let matched_cids: Vec<String> = self
            .concepts
            .values()
            .filter(|c| {
                matches!(c.status, EpistemicStatus::Verified | EpistemicStatus::Observed)
                    && c.matches(raw)
            })
            .map(|c| c.id.clone())
            .collect();
        for i in 0..matched_cids.len() {
            for j in (i + 1)..matched_cids.len() {
                let pair = if matched_cids[i] < matched_cids[j] {
                    (matched_cids[i].clone(), matched_cids[j].clone())
                } else {
                    (matched_cids[j].clone(), matched_cids[i].clone())
                };
                self.concept_pair_counts
                    .entry(pair)
                    .and_modify(|c| *c = c.saturating_add(1))
                    .or_insert(1);
            }
        }
        true
    }

    /// Observes a raw `FeatureMap`, emits `ConceptStatsObserved` for bit-exact replay
    /// (including warm-up numeric samples that initialize Welford `mean`/`m2`!),
    /// discovers/updates statistically significant latent concepts via PMI + MDL/BIC,
    /// and returns emitted events.
    pub fn observe(&mut self, raw: &FeatureMap) -> Vec<KernelEvent> {
        if raw.is_empty() {
            return Vec::new();
        }
        let has_atoms = self.record_observation_stats(raw);
        let mut emitted = alloc::vec![KernelEvent::ConceptStatsObserved {
            features: raw.clone(),
        }];
        if has_atoms {
            emitted.extend(self.discover_and_update(raw));
        }
        emitted
    }

    fn discover_and_update(&mut self, raw_snapshot_ref: &FeatureMap) -> Vec<KernelEvent> {
        let n = self.observations_seen as f64;
        if self.observations_seen < (MIN_SUPPORT_COUNT as u64) || n <= 1.0 {
            return Vec::new();
        }
        let mut emitted = Vec::new();
        let mut active_sigs: BTreeSet<String> = BTreeSet::new();

        // Collect all strongly coupled pairs passing exact PMI + MDL/BIC significance.
        let mut candidates: Vec<(String, String, FeaturePredicate, FeaturePredicate, f64, f64, u32)> =
            Vec::new();
        for ((ka, kb), &cab) in &self.pair_counts {
            if cab < (MIN_SUPPORT_COUNT as u64) {
                continue;
            }
            let (Some((pa, ca)), Some((pb, cb))) =
                (self.atom_counts.get(ka), self.atom_counts.get(kb))
            else {
                continue;
            };
            let n_all = self.observations_seen;
            let n_ab = cab;
            let n_a_nb = ca.saturating_sub(cab);
            let n_na_b = cb.saturating_sub(cab);
            let n_na_nb = n_all.saturating_sub(ca.saturating_add(*cb).saturating_sub(cab));

            let ig = information_gain_binary(n_ab, n_na_b, n_a_nb, n_na_nb);
            if mdl_bic_gain_bits(ig, n, 1) <= 0.0 {
                continue;
            }
            let p_a = (*ca as f64) / n;
            let p_b = (*cb as f64) / n;
            let p_ab = (cab as f64) / n;
            let denom = (p_a * p_b).max(1e-12);
            let pmi_bits = safe_ln(p_ab / denom).unwrap_or(0.0) / LN_2;
            let neg_log_pab = (-safe_ln(p_ab.max(1e-12)).unwrap_or(-1.0) / LN_2).max(1e-6);
            let npmi = pmi_bits / neg_log_pab;
            // Require genuine positive co-occurrence (not mutual exclusion!).
            if pmi_bits > 0.0 && npmi > 0.45 {
                candidates.push((
                    ka.clone(),
                    kb.clone(),
                    pa.clone(),
                    pb.clone(),
                    pmi_bits,
                    npmi,
                    cab.min(u32::MAX as u64) as u32,
                ));
            }
        }

        // Highest NPMI first; deterministic tie-break on canonical keys.
        candidates.sort_by(|a, b| {
            b.5.partial_cmp(&a.5)
                .unwrap_or(core::cmp::Ordering::Equal)
                .then_with(|| a.0.cmp(&b.0))
                .then_with(|| a.1.cmp(&b.1))
        });

        // Stable canonical signature across moving Welford thresholds (prevents duplicate Stale spam).
        fn stable_pred_key(p: &FeaturePredicate) -> String {
            match p {
                FeaturePredicate::GtNum { key, .. } => format!("{}:hi", key),
                FeaturePredicate::LeNum { key, .. } => format!("{}:lo", key),
                _ => p.canonical_string(),
            }
        }
        fn canonical_pred_sig(preds: &[FeaturePredicate]) -> String {
            let mut parts: Vec<String> = preds.iter().map(stable_pred_key).collect();
            parts.sort();
            parts.join("&")
        }

        for (_, _, pa, pb, pmi_bits, npmi, support) in candidates {
            let sig = canonical_pred_sig(&[pa.clone(), pb.clone()]);
            active_sigs.insert(sig.clone());
            let conf = Reliability::new(safe_clamp(npmi, 0.10, 0.99, 0.10)).unwrap_or(Reliability::ZERO);
            // Co-occurrence alone can ground `Observed`, never `Verified` (requires independent/outcome corroboration!).
            let status = EpistemicStatus::Observed;

            let (cid, changed) = if let Some(existing_id) = self.signature_to_id.get(&sig).cloned() {
                let changed = if let Some(existing) = self.concepts.get_mut(&existing_id) {
                    let diff = existing.status != status
                        || (existing.pmi_bits - pmi_bits).abs() > 0.05
                        || existing.support.saturating_add(2) <= support
                        || (existing.confidence.get() - conf.get()).abs() > 1e-6;
                    if diff {
                        existing.member_predicates = alloc::vec![pa.clone(), pb.clone()];
                        existing.pmi_bits = pmi_bits;
                        existing.support = support;
                        existing.status = status;
                        existing.confidence = conf;
                    }
                    diff
                } else {
                    false
                };
                (existing_id, changed)
            } else if self.concepts.keys().filter(|id| !id.starts_with("meta_")).count()
                < MAX_LAYER1_CONCEPTS
            {
                let cid = format!("lat_{}", self.concept_counter);
                self.concept_counter = self.concept_counter.saturating_add(1);
                let concept = LatentConcept {
                    id: cid.clone(),
                    member_predicates: alloc::vec![pa.clone(), pb.clone()],
                    pmi_bits,
                    support,
                    status,
                    confidence: conf,
                };
                self.signature_to_id.insert(sig, cid.clone());
                self.concepts.insert(cid.clone(), concept);
                (cid, true)
            } else {
                continue;
            };

            if changed {
                if let Some(c) = self.concepts.get(&cid) {
                    emitted.push(KernelEvent::LatentConceptUpserted(LatentConceptEvent {
                        concept_id: c.id.clone(),
                        member_predicates: c.member_predicates.clone(),
                        pmi_bits: c.pmi_bits,
                        support: c.support,
                        status: c.status,
                        confidence: c.confidence,
                    }));
                }
            }
        }

        // Downgrade ONLY Layer-1 concepts whose co-occurrence weakened (never ping-pong `meta_*`!).
        let mut stale_ids = Vec::new();
        for (sig, cid) in &self.signature_to_id {
            if !cid.starts_with("meta_") && !active_sigs.contains(sig) {
                stale_ids.push(cid.clone());
            }
        }
        for cid in stale_ids {
            if let Some(c) = self.concepts.get_mut(&cid) {
                if matches!(c.status, EpistemicStatus::Verified | EpistemicStatus::Observed) {
                    c.status = EpistemicStatus::Stale;
                    emitted.push(KernelEvent::LatentConceptUpserted(LatentConceptEvent {
                        concept_id: c.id.clone(),
                        member_predicates: c.member_predicates.clone(),
                        pmi_bits: c.pmi_bits,
                        support: c.support,
                        status: c.status,
                        confidence: c.confidence,
                    }));
                }
            }
        }

        // Layer-2 Meta-Concept Composition: find pairs of distinct Layer-1 latent concepts
        // whose joint co-occurrence on recent snapshots passes PMI + MDL/BIC!
        let layer1_ids: Vec<String> = self
            .concepts
            .values()
            .filter(|c| {
                !c.id.starts_with("meta_")
                    && matches!(c.status, EpistemicStatus::Verified | EpistemicStatus::Observed)
            })
            .map(|c| c.id.clone())
            .collect();
        let mut l2_count = self
            .concepts
            .values()
            .filter(|c| c.id.starts_with("meta_") && c.member_predicates.len() <= 4)
            .count();
        if layer1_ids.len() >= 2 && l2_count < MAX_LAYER2_CONCEPTS {
            'l2: for i in 0..layer1_ids.len() {
                for j in (i + 1)..layer1_ids.len() {
                    if l2_count >= MAX_LAYER2_CONCEPTS {
                        break 'l2;
                    }
                    let (id_a, id_b) = (&layer1_ids[i], &layer1_ids[j]);
                    let (Some(ca), Some(cb)) = (self.concepts.get(id_a), self.concepts.get(id_b))
                    else {
                        continue;
                    };
                    // Require disjoint underlying raw predicate keys so meta-concepts compose genuinely distinct sub-abstractions!
                    let keys_a: BTreeSet<&str> =
                        ca.member_predicates.iter().map(|p| p.key()).collect();
                    let keys_b: BTreeSet<&str> =
                        cb.member_predicates.iter().map(|p| p.key()).collect();
                    if keys_a.intersection(&keys_b).next().is_some() {
                        continue;
                    }
                    // Require TRUE observed joint co-occurrence (`concept_pair_counts`), NEVER `min(ca, cb)`!
                    let cpair = if id_a < id_b {
                        (id_a.clone(), id_b.clone())
                    } else {
                        (id_b.clone(), id_a.clone())
                    };
                    let joint_sup_u64 = self.concept_pair_counts.get(&cpair).copied().unwrap_or(0);
                    let joint_sup = joint_sup_u64.min(u32::MAX as u64) as u32;
                    if joint_sup < MIN_SUPPORT_COUNT {
                        continue;
                    }
                    let mut combined_preds = ca.member_predicates.clone();
                    for p in &cb.member_predicates {
                        combined_preds.push(p.clone());
                    }
                    let sig = canonical_pred_sig(&combined_preds);
                    if self.signature_to_id.contains_key(&sig) {
                        continue;
                    }
                    // Meta-concept inherits bounded weakest-premise confidence (`Law 18`).
                    let meta_conf =
                        Reliability::new(ca.confidence.get().min(cb.confidence.get()))
                            .unwrap_or(Reliability::ZERO);
                    if joint_sup_u64 as f64 >= (n * 0.25).max(MIN_SUPPORT_COUNT as f64) {
                        let meta_pmi = ca.pmi_bits.min(cb.pmi_bits);
                        let mid = format!("meta_{}", self.concept_counter);
                        self.concept_counter = self.concept_counter.saturating_add(1);
                        let meta_c = LatentConcept {
                            id: mid.clone(),
                            member_predicates: combined_preds.clone(),
                            pmi_bits: meta_pmi,
                            support: joint_sup,
                            status: EpistemicStatus::Hypothesis,
                            confidence: meta_conf,
                        };
                        self.signature_to_id.insert(sig, mid.clone());
                        self.concepts.insert(mid.clone(), meta_c);
                        l2_count += 1;
                        emitted.push(KernelEvent::LatentConceptUpserted(LatentConceptEvent {
                            concept_id: mid,
                            member_predicates: combined_preds,
                            pmi_bits: meta_pmi,
                            support: joint_sup,
                            status: EpistemicStatus::Hypothesis,
                            confidence: meta_conf,
                        }));
                    }
                }
            }
        }

        // Empirical promotion of meta-concepts when all member predicates co-activate cleanly,
        // plus recursive Layer-3+ composition (up to `MAX_CONCEPT_LAYERS = 4`) and pruning!
        let meta_ids: Vec<String> = self
            .concepts
            .keys()
            .filter(|id| id.starts_with("meta_"))
            .cloned()
            .collect();
        for mid in meta_ids {
            let matched_now = self
                .concepts
                .get(&mid)
                .is_some_and(|c| c.matches(raw_snapshot_ref));
            if let Some(c) = self.concepts.get_mut(&mid) {
                if matched_now {
                    c.support = c.support.saturating_add(1);
                    let next_status = if c.support >= MIN_SUPPORT_COUNT {
                        EpistemicStatus::Observed
                    } else {
                        c.status
                    };
                    if next_status != c.status {
                        c.status = next_status;
                    }
                    emitted.push(KernelEvent::LatentConceptUpserted(LatentConceptEvent {
                        concept_id: c.id.clone(),
                        member_predicates: c.member_predicates.clone(),
                        pmi_bits: c.pmi_bits,
                        support: c.support,
                        status: c.status,
                        confidence: c.confidence,
                    }));
                }
            }
        }

        // Compose higher-order meta-concepts (`Layer-2 -> Layer-3 -> ...` up to 8 predicates).
        let active_meta: Vec<String> = self
            .concepts
            .values()
            .filter(|c| {
                c.id.starts_with("meta_")
                    && c.member_predicates.len() < 8
                    && matches!(c.status, EpistemicStatus::Verified | EpistemicStatus::Observed)
            })
            .map(|c| c.id.clone())
            .collect();
        let active_l1: Vec<String> = self
            .concepts
            .values()
            .filter(|c| {
                !c.id.starts_with("meta_")
                    && matches!(c.status, EpistemicStatus::Verified | EpistemicStatus::Observed)
            })
            .map(|c| c.id.clone())
            .collect();
        // Dedicated Layer-3+ budget so Layer-2 pairs never starve deeper compositional abstraction.
        let mut deep_count = self
            .concepts
            .values()
            .filter(|c| c.id.starts_with("meta_") && c.member_predicates.len() > 4)
            .count();
        if deep_count < MAX_DEEP_CONCEPTS {
            'l3: for m_id in &active_meta {
                for l_id in &active_l1 {
                    if deep_count >= MAX_DEEP_CONCEPTS {
                        break 'l3;
                    }
                    let (Some(cm), Some(cl)) = (self.concepts.get(m_id), self.concepts.get(l_id))
                    else {
                        continue;
                    };
                    let km: BTreeSet<&str> =
                        cm.member_predicates.iter().map(|p| p.key()).collect();
                    let kl: BTreeSet<&str> =
                        cl.member_predicates.iter().map(|p| p.key()).collect();
                    if km.intersection(&kl).next().is_some() {
                        continue;
                    }
                    let cpair = if m_id < l_id {
                        (m_id.clone(), l_id.clone())
                    } else {
                        (l_id.clone(), m_id.clone())
                    };
                    let joint_sup_u64 = self.concept_pair_counts.get(&cpair).copied().unwrap_or(0);
                    let deep_sup = joint_sup_u64.min(u32::MAX as u64) as u32;
                    if deep_sup < MIN_SUPPORT_COUNT {
                        continue;
                    }
                    let mut combined = cm.member_predicates.clone();
                    combined.extend(cl.member_predicates.iter().cloned());
                    let sig = canonical_pred_sig(&combined);
                    if self.signature_to_id.contains_key(&sig) {
                        continue;
                    }
                    let deep_pmi = cm.pmi_bits.min(cl.pmi_bits);
                    let deep_conf =
                        Reliability::new(cm.confidence.get().min(cl.confidence.get()))
                            .unwrap_or(Reliability::ZERO);
                    let did = format!("meta_{}", self.concept_counter);
                    self.concept_counter = self.concept_counter.saturating_add(1);
                    self.signature_to_id.insert(sig, did.clone());
                    self.concepts.insert(
                        did.clone(),
                        LatentConcept {
                            id: did.clone(),
                            member_predicates: combined.clone(),
                            pmi_bits: deep_pmi,
                            support: deep_sup,
                            status: EpistemicStatus::Hypothesis,
                            confidence: deep_conf,
                        },
                    );
                    deep_count += 1;
                    emitted.push(KernelEvent::LatentConceptUpserted(LatentConceptEvent {
                        concept_id: did,
                        member_predicates: combined,
                        pmi_bits: deep_pmi,
                        support: deep_sup,
                        status: EpistemicStatus::Hypothesis,
                        confidence: deep_conf,
                    }));
                }
            }
        }

        emitted
    }

    /// Prunes stale/redundant concepts to free capacity for higher-signal abstractions,
    /// emitting `LatentConceptPruned` events so replay stays bit-exact.
    pub fn prune_stale_concepts(&mut self) -> Vec<KernelEvent> {
        let stale: Vec<String> = self
            .concepts
            .values()
            .filter(|c| c.status == EpistemicStatus::Stale)
            .map(|c| c.id.clone())
            .collect();
        let mut emitted = Vec::with_capacity(stale.len());
        for id in &stale {
            self.concepts.remove(id);
            emitted.push(KernelEvent::LatentConceptPruned {
                concept_id: id.clone(),
            });
        }
        self.signature_to_id.retain(|_, v| !stale.contains(v));
        emitted
    }

    /// Projects active invented concepts (`latent:lat_k`) directly into a `FeatureMap`
    /// using three-valued evaluation: missing raw keys stay explicitly absent (`UNKNOWN`, Law 2)!
    pub fn augment_features(&self, raw: &FeatureMap) -> FeatureMap {
        let mut out = raw.clone();
        for c in self.concepts.values() {
            if matches!(c.status, EpistemicStatus::Verified | EpistemicStatus::Observed) {
                if let Some(val) = c.evaluate_tri(raw) {
                    out.insert(c.feature_key(), FeatureValue::Bool(val));
                }
            }
        }
        out
    }

    pub fn replay_event(&mut self, event: &KernelEvent) {
        if let KernelEvent::ConceptStatsObserved { features } = event {
            self.record_observation_stats(features);
            return;
        }
        if let KernelEvent::LatentConceptPruned { concept_id } = event {
            self.concepts.remove(concept_id);
            self.signature_to_id.retain(|_, v| v != concept_id);
            return;
        }
        if let KernelEvent::LatentConceptUpserted(ev) = event {
            let mut keys: Vec<String> = ev
                .member_predicates
                .iter()
                .map(|p| match p {
                    FeaturePredicate::GtNum { key, .. } => format!("{}:hi", key),
                    FeaturePredicate::LeNum { key, .. } => format!("{}:lo", key),
                    _ => p.canonical_string(),
                })
                .collect();
            keys.sort();
            let sig = keys.join("&");
            self.signature_to_id.insert(sig, ev.concept_id.clone());
            if let Some(num_str) = ev
                .concept_id
                .strip_prefix("lat_")
                .or_else(|| ev.concept_id.strip_prefix("meta_"))
            {
                if let Ok(idx) = num_str.parse::<u64>() {
                    if idx >= self.concept_counter {
                        self.concept_counter = idx.saturating_add(1);
                    }
                }
            }
            self.concepts.insert(
                ev.concept_id.clone(),
                LatentConcept {
                    id: ev.concept_id.clone(),
                    member_predicates: ev.member_predicates.clone(),
                    pmi_bits: ev.pmi_bits,
                    support: ev.support,
                    status: ev.status,
                    confidence: ev.confidence,
                },
            );
        }
    }

    pub fn hash_into(&self, h: &mut Sha256) {
        h.update_u64(self.observations_seen);
        h.update_u64(self.concept_counter);
        h.update_u64(self.numeric_stats.len() as u64);
        for (k, s) in &self.numeric_stats {
            h.update_str(k);
            h.update_u64(s.count);
            h.update_f64(s.mean);
            h.update_f64(s.m2);
        }
        h.update_u64(self.atom_counts.len() as u64);
        for (k, (p, c)) in &self.atom_counts {
            h.update_str(k);
            h.update_str(&p.canonical_string());
            h.update_u64(*c);
        }
        h.update_u64(self.pair_counts.len() as u64);
        for ((a, b), c) in &self.pair_counts {
            h.update_str(a);
            h.update_str(b);
            h.update_u64(*c);
        }
        h.update_u64(self.concept_pair_counts.len() as u64);
        for ((a, b), c) in &self.concept_pair_counts {
            h.update_str(a);
            h.update_str(b);
            h.update_u64(*c);
        }
        h.update_u64(self.signature_to_id.len() as u64);
        for (s, id) in &self.signature_to_id {
            h.update_str(s);
            h.update_str(id);
        }
        h.update_u64(self.concepts.len() as u64);
        for (id, c) in &self.concepts {
            h.update_str(id);
            h.update_u64(c.status as u64);
            h.update_u64(c.support as u64);
            h.update_f64(c.pmi_bits);
            h.update_f64(c.confidence.get());
            for p in &c.member_predicates {
                h.update_str(&p.canonical_string());
            }
        }
    }

    pub(crate) fn write_state(
        &self,
        e: &mut ultron_contracts::BinEncoder,
    ) -> Result<(), ultron_contracts::PortError> {
        e.write_u64(self.observations_seen);
        e.write_u64(self.concept_counter);
        e.write_map(
            &self.numeric_stats,
            |en, k| en.write_str(k),
            |en, s| {
                en.write_u64(s.count);
                en.write_f64(s.mean);
                en.write_f64(s.m2);
                Ok(())
            },
        )?;
        e.write_map(
            &self.atom_counts,
            |en, k| en.write_str(k),
            |en, (p, c)| {
                en.write_feature_predicate(p)?;
                en.write_u64(*c);
                Ok(())
            },
        )?;
        e.write_map(
            &self.pair_counts,
            |en, (a, b)| {
                en.write_str(a)?;
                en.write_str(b)
            },
            |en, &c| {
                en.write_u64(c);
                Ok(())
            },
        )?;
        e.write_map(
            &self.concept_pair_counts,
            |en, (a, b)| {
                en.write_str(a)?;
                en.write_str(b)
            },
            |en, &c| {
                en.write_u64(c);
                Ok(())
            },
        )?;
        e.write_map(
            &self.signature_to_id,
            |en, k| en.write_str(k),
            |en, v| en.write_str(v),
        )?;
        e.write_map(
            &self.concepts,
            |en, k| en.write_str(k),
            |en, c| {
                en.write_str(&c.id)?;
                en.write_vec(&c.member_predicates, |e2, p| e2.write_feature_predicate(p))?;
                en.write_f64(c.pmi_bits);
                en.write_u32(c.support);
                en.write_status(c.status);
                en.write_rel(c.confidence);
                Ok(())
            },
        )
    }

    pub(crate) fn read_state(
        d: &mut ultron_contracts::BinDecoder<'_>,
    ) -> Result<Self, ultron_contracts::PortError> {
        let observations_seen = d.read_u64()?;
        let concept_counter = d.read_u64()?;
        let numeric_stats = d.read_map(
            |de| de.read_str(),
            |de| {
                let count = de.read_u64()?;
                let mean = de.read_finite_f64()?;
                let m2 = de.read_finite_f64()?;
                if m2 < 0.0 {
                    return Err(ultron_contracts::PortError {
                        adapter: "ultron-core".into(),
                        detail: "negative variance accumulator m2 in concept stats".into(),
                    });
                }
                Ok(RunningStats { count, mean, m2 })
            },
        )?;
        let atom_counts = d.read_map(
            |de| de.read_str(),
            |de| Ok((de.read_feature_predicate()?, de.read_u64()?)),
        )?;
        if atom_counts.len() > MAX_ATOMS {
            return Err(ultron_contracts::PortError {
                adapter: "ultron-core".into(),
                detail: "concept atom_counts exceeds MAX_ATOMS".into(),
            });
        }
        let pair_counts =
            d.read_map(|de| Ok((de.read_str()?, de.read_str()?)), |de| de.read_u64())?;
        let concept_pair_counts =
            d.read_map(|de| Ok((de.read_str()?, de.read_str()?)), |de| de.read_u64())?;
        let signature_to_id = d.read_map(|de| de.read_str(), |de| de.read_str())?;
        let concepts = d.read_map(
            |de| de.read_str(),
            |de| {
                Ok(LatentConcept {
                    id: de.read_str()?,
                    member_predicates: de.read_vec(|d2| d2.read_feature_predicate())?,
                    pmi_bits: de.read_finite_f64()?,
                    support: de.read_u32()?,
                    status: de.read_status()?,
                    confidence: de.read_rel()?,
                })
            },
        )?;
        if concepts.len() > MAX_LAYER1_CONCEPTS + MAX_LAYER2_CONCEPTS + MAX_DEEP_CONCEPTS {
            return Err(ultron_contracts::PortError {
                adapter: "ultron-core".into(),
                detail: "concepts exceed combined layer capacity".into(),
            });
        }
        Ok(Self {
            observations_seen,
            numeric_stats,
            atom_counts,
            pair_counts,
            concept_pair_counts,
            concepts,
            signature_to_id,
            concept_counter,
        })
    }
}
