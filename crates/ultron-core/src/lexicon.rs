//! Zero-LLM Embodied Lexicon & Grounded Word-Binding Engine (`docs/02 §4`, `docs/04 §5`, Law 14).
//!
//! - Pure `#![no_std]`, zero external crates, zero hardcoded natural-language dictionaries!
//! - Learns surface-token <-> canonical World target (`ent:<id>`, `feat:<k>=<v>`, `act:<name>`)
//!   associations purely from event-sourced co-occurrence & Pointwise Mutual Information (PMI).
//! - Epistemic progression: `Hypothesis` -> `Observed` -> `Verified` (never fabricates certainty
//!   on unseen or ambiguous words; surfaces explicit ambiguity for clarification!).
//! - Emergent synonym convergence: distinct surface tokens (e.g. from different languages)
//!   co-occurring with the same World entity/feature/effect automatically bind to the same
//!   canonical `target_key`.

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use ultron_contracts::{
    EpistemicStatus, KernelEvent, Reliability, Sha256, safe_clamp, safe_ln, LN_2,
};

const MAX_TOKENS: usize = 512;
const MAX_TARGETS: usize = 512;
const MAX_PAIRS: usize = 2048;

#[derive(Clone, Debug, PartialEq)]
pub struct LexiconBinding {
    pub token: String,
    pub target_key: String,
    pub pmi_bits: f64,
    pub conditional_prob: f64,
    pub support: u32,
    pub explicit_teach: u32,
    pub status: EpistemicStatus,
    pub confidence: Reliability,
}

#[derive(Clone, Debug, PartialEq)]
pub enum LexiconLookup {
    Unknown,
    Grounded(LexiconBinding),
    Ambiguous(Vec<LexiconBinding>),
}

/// Normalizes a raw surface token purely lexically (lowercase ASCII + trim outer punctuation).
/// Contains zero language-specific stopwords or word tables.
pub fn normalize_token(raw: &str) -> String {
    raw.trim()
        .trim_matches(|c: char| !c.is_alphanumeric() && c != '_' && c != '-')
        .to_lowercase()
}

/// Splits raw utterance text into normalized unique surface tokens (bounded to 32 tokens).
pub fn tokenize_surface(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for piece in text.split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '!' | '?' | '.' | ':' | '(' | ')' | '[' | ']' | '"' | '\'')) {
        let norm = normalize_token(piece);
        if norm.len() >= 2 && !out.contains(&norm) {
            out.push(norm);
            if out.len() >= 32 {
                break;
            }
        }
    }
    out
}

#[derive(Clone, Debug, Default)]
pub struct LexiconEngine {
    total_observations: u64,
    token_counts: BTreeMap<String, u32>,
    target_counts: BTreeMap<String, u32>,
    pair_counts: BTreeMap<(String, String), u32>,
    explicit_teach_counts: BTreeMap<(String, String), u32>,
    bindings: BTreeMap<(String, String), LexiconBinding>,
}

impl LexiconEngine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn total_observations(&self) -> u64 {
        self.total_observations
    }

    pub fn binding_count(&self) -> usize {
        self.bindings.len()
    }

    pub fn token_count(&self) -> usize {
        self.token_counts.len()
    }

    pub fn all_bindings(&self) -> impl Iterator<Item = &LexiconBinding> {
        self.bindings.values()
    }

    /// Emits a typed event-sourced observation linking surface tokens with active World targets.
    /// Reapplying the emitted event via `replay_event` produces bit-identical state.
    pub fn observe_event(
        &mut self,
        tokens: &[String],
        target_keys: &[String],
        is_explicit_teach: bool,
    ) -> Option<KernelEvent> {
        let mut norm_tokens = Vec::new();
        for t in tokens {
            let n = normalize_token(t);
            if !n.is_empty() && !norm_tokens.contains(&n) {
                norm_tokens.push(n);
            }
        }
        let mut norm_targets = Vec::new();
        for tg in target_keys {
            let tr = tg.trim();
            if !tr.is_empty() && !norm_targets.iter().any(|x| x == tr) {
                norm_targets.push(tr.to_string());
            }
        }
        if norm_tokens.is_empty() || norm_targets.is_empty() {
            return None;
        }
        let ev = KernelEvent::LexiconObserved {
            tokens: norm_tokens,
            target_keys: norm_targets,
            is_explicit_teach,
        };
        self.replay_event(&ev);
        Some(ev)
    }

    /// Applies one `LexiconObserved` event and deterministically recomputes PMI/confidence/status
    /// strictly for affected tokens and pairs.
    pub fn replay_event(&mut self, event: &KernelEvent) {
        let KernelEvent::LexiconObserved {
            tokens,
            target_keys,
            is_explicit_teach,
        } = event
        else {
            return;
        };
        if tokens.is_empty() || target_keys.is_empty() {
            return;
        }
        let weight: u32 = if *is_explicit_teach { 2 } else { 1 };
        self.total_observations = self.total_observations.saturating_add(weight as u64);

        for t in tokens {
            if !self.token_counts.contains_key(t) && self.token_counts.len() >= MAX_TOKENS {
                continue;
            }
            let c = self.token_counts.entry(t.clone()).or_insert(0);
            *c = c.saturating_add(weight);
        }
        for tg in target_keys {
            if !self.target_counts.contains_key(tg) && self.target_counts.len() >= MAX_TARGETS {
                continue;
            }
            let c = self.target_counts.entry(tg.clone()).or_insert(0);
            *c = c.saturating_add(weight);
        }

        for t in tokens {
            if !self.token_counts.contains_key(t) {
                continue;
            }
            for tg in target_keys {
                if !self.target_counts.contains_key(tg) {
                    continue;
                }
                let key = (t.clone(), tg.clone());
                if !self.pair_counts.contains_key(&key) && self.pair_counts.len() >= MAX_PAIRS {
                    // Evict lowest-support pair deterministically (lexicographic tie-break).
                    if let Some(evict) = self
                        .pair_counts
                        .iter()
                        .min_by(|a, b| a.1.cmp(b.1).then_with(|| a.0.cmp(b.0)))
                        .map(|(k, _)| k.clone())
                    {
                        self.pair_counts.remove(&evict);
                        self.explicit_teach_counts.remove(&evict);
                        self.bindings.remove(&evict);
                    }
                }
                let pc = self.pair_counts.entry(key.clone()).or_insert(0);
                *pc = pc.saturating_add(weight);
                if *is_explicit_teach {
                    let ec = self.explicit_teach_counts.entry(key).or_insert(0);
                    *ec = ec.saturating_add(1);
                }
            }
        }

        self.recompute_bindings_for_tokens(tokens, target_keys);
    }

    fn recompute_bindings_for_tokens(&mut self, tokens: &[String], targets: &[String]) {
        let total = (self.total_observations.max(1)) as f64;
        // Recompute affected `(token, *)` and `(*, target)` pairs so competing targets update
        // their conditional probabilities and downgrade honestly when conflicts arrive.
        let affected_keys: Vec<(String, String)> = self
            .pair_counts
            .keys()
            .filter(|(t, tg)| tokens.contains(t) || targets.contains(tg))
            .cloned()
            .collect();

        for key in affected_keys {
            let support = self.pair_counts.get(&key).copied().unwrap_or(0);
            let t_cnt = self.token_counts.get(&key.0).copied().unwrap_or(0);
            let tg_cnt = self.target_counts.get(&key.1).copied().unwrap_or(0);
            let explicit_teach = self.explicit_teach_counts.get(&key).copied().unwrap_or(0);
            if support == 0 || t_cnt == 0 || tg_cnt == 0 {
                self.bindings.remove(&key);
                continue;
            }
            let p_xy = (support as f64) / total;
            let p_x = (t_cnt as f64) / total;
            let p_y = (tg_cnt as f64) / total;
            let ratio = if p_x * p_y > 1e-12 {
                p_xy / (p_x * p_y)
            } else {
                1.0
            };
            let pmi_bits = safe_ln(ratio.max(1e-9)).unwrap_or(0.0) / LN_2;
            let cond = safe_clamp((support as f64) / (t_cnt as f64), 0.0, 1.0, 0.0);

            // Strict epistemic promotion ladder: Hypothesis -> Observed -> Verified.
            // Conflicting evidence naturally drops `cond` and prevents premature certainty.
            let status = if (explicit_teach >= 2 && cond >= 0.70)
                || (support >= 3 && pmi_bits >= 0.5 && cond >= 0.60)
            {
                EpistemicStatus::Verified
            } else if (explicit_teach >= 1 && cond >= 0.55)
                || (support >= 2 && pmi_bits > 0.0 && cond >= 0.45)
            {
                EpistemicStatus::Observed
            } else if pmi_bits < -0.25 && support >= 2 {
                EpistemicStatus::Contradicted
            } else {
                EpistemicStatus::Hypothesis
            };

            let raw_conf = match status {
                EpistemicStatus::Verified => safe_clamp(0.55 + 0.40 * cond, 0.55, 0.95, 0.7),
                EpistemicStatus::Observed => safe_clamp(0.35 + 0.35 * cond, 0.35, 0.75, 0.5),
                EpistemicStatus::Hypothesis => safe_clamp(0.15 + 0.25 * cond, 0.15, 0.45, 0.25),
                _ => 0.10,
            };
            let confidence = Reliability::new(raw_conf).unwrap_or(Reliability::ZERO);

            self.bindings.insert(
                key.clone(),
                LexiconBinding {
                    token: key.0,
                    target_key: key.1,
                    pmi_bits,
                    conditional_prob: cond,
                    support,
                    explicit_teach,
                    status,
                    confidence,
                },
            );
        }
    }

    /// Returns all non-contradicted bindings for `token`, sorted highest confidence/PMI first.
    pub fn bindings_for_token(&self, token: &str) -> Vec<LexiconBinding> {
        let norm = normalize_token(token);
        let mut out: Vec<LexiconBinding> = self
            .bindings
            .values()
            .filter(|b| b.token == norm && b.status != EpistemicStatus::Contradicted)
            .cloned()
            .collect();
        out.sort_by(|a, b| {
            b.confidence
                .get()
                .total_cmp(&a.confidence.get())
                .then_with(|| b.pmi_bits.total_cmp(&a.pmi_bits))
                .then_with(|| a.target_key.cmp(&b.target_key))
        });
        out
    }

    /// Resolves a surface token strictly with an ambiguity margin gate (never guesses ties!).
    pub fn lookup(&self, token: &str, ambiguity_margin: f64) -> LexiconLookup {
        let hits = self.bindings_for_token(token);
        if hits.is_empty() {
            return LexiconLookup::Unknown;
        }
        if hits.len() >= 2 && (hits[0].confidence.get() - hits[1].confidence.get()) < ambiguity_margin
        {
            return LexiconLookup::Ambiguous(hits.into_iter().take(3).collect());
        }
        LexiconLookup::Grounded(hits[0].clone())
    }

    /// Emergent synonym discovery: finds other tokens grounded onto the same top canonical target.
    pub fn synonyms_of(&self, token: &str) -> Vec<String> {
        let norm = normalize_token(token);
        let Some(top) = self.bindings_for_token(&norm).into_iter().next() else {
            return Vec::new();
        };
        let mut syns: Vec<String> = self
            .bindings
            .values()
            .filter(|b| {
                b.target_key == top.target_key
                    && b.token != norm
                    && matches!(b.status, EpistemicStatus::Observed | EpistemicStatus::Verified)
            })
            .map(|b| b.token.clone())
            .collect();
        syns.sort();
        syns.dedup();
        syns
    }

    /// Returns entity IDs or feature key hints matching `token` (for `meaning.rs` integration).
    pub fn target_boosts_for_token(&self, token: &str) -> Vec<(String, f64)> {
        self.bindings_for_token(token)
            .into_iter()
            .filter(|b| b.conditional_prob >= 0.40)
            .map(|b| {
                let weight = match b.status {
                    EpistemicStatus::Verified => 0.72 * b.confidence.get(),
                    EpistemicStatus::Observed => 0.56 * b.confidence.get(),
                    _ => 0.30 * b.confidence.get(),
                };
                (b.target_key, weight)
            })
            .collect()
    }

    pub fn hash_into(&self, h: &mut Sha256) {
        h.update_u64(self.total_observations);
        h.update_u64(self.token_counts.len() as u64);
        for (k, v) in &self.token_counts {
            h.update_str(k);
            h.update_u64(*v as u64);
        }
        h.update_u64(self.target_counts.len() as u64);
        for (k, v) in &self.target_counts {
            h.update_str(k);
            h.update_u64(*v as u64);
        }
        h.update_u64(self.pair_counts.len() as u64);
        for ((t, tg), v) in &self.pair_counts {
            h.update_str(t);
            h.update_str(tg);
            h.update_u64(*v as u64);
        }
        h.update_u64(self.explicit_teach_counts.len() as u64);
        for ((t, tg), v) in &self.explicit_teach_counts {
            h.update_str(t);
            h.update_str(tg);
            h.update_u64(*v as u64);
        }
        h.update_u64(self.bindings.len() as u64);
        for ((t, tg), b) in &self.bindings {
            h.update_str(t);
            h.update_str(tg);
            h.update_f64(b.pmi_bits);
            h.update_f64(b.conditional_prob);
            h.update_u64(b.support as u64);
            h.update_u64(b.explicit_teach as u64);
            h.update_u64(b.status as u64);
            h.update_f64(b.confidence.get());
        }
    }

    pub(crate) fn write_state(
        &self,
        e: &mut ultron_contracts::BinEncoder,
    ) -> Result<(), ultron_contracts::PortError> {
        e.write_u64(self.total_observations);
        e.write_map(&self.token_counts, |en, k| en.write_str(k), |en, &v| {
            en.write_u32(v);
            Ok(())
        })?;
        e.write_map(&self.target_counts, |en, k| en.write_str(k), |en, &v| {
            en.write_u32(v);
            Ok(())
        })?;
        e.write_map(
            &self.pair_counts,
            |en, (a, b)| {
                en.write_str(a)?;
                en.write_str(b)
            },
            |en, &v| {
                en.write_u32(v);
                Ok(())
            },
        )?;
        e.write_map(
            &self.explicit_teach_counts,
            |en, (a, b)| {
                en.write_str(a)?;
                en.write_str(b)
            },
            |en, &v| {
                en.write_u32(v);
                Ok(())
            },
        )?;
        e.write_map(
            &self.bindings,
            |en, (a, b)| {
                en.write_str(a)?;
                en.write_str(b)
            },
            |en, b| {
                en.write_str(&b.token)?;
                en.write_str(&b.target_key)?;
                en.write_f64(b.pmi_bits);
                en.write_f64(b.conditional_prob);
                en.write_u32(b.support);
                en.write_u32(b.explicit_teach);
                en.write_status(b.status);
                en.write_rel(b.confidence);
                Ok(())
            },
        )
    }

    pub(crate) fn read_state(
        d: &mut ultron_contracts::BinDecoder<'_>,
    ) -> Result<Self, ultron_contracts::PortError> {
        let total_observations = d.read_u64()?;
        let token_counts = d.read_map(|de| de.read_str(), |de| de.read_u32())?;
        let target_counts = d.read_map(|de| de.read_str(), |de| de.read_u32())?;
        let pair_counts = d.read_map(|de| Ok((de.read_str()?, de.read_str()?)), |de| de.read_u32())?;
        let explicit_teach_counts =
            d.read_map(|de| Ok((de.read_str()?, de.read_str()?)), |de| de.read_u32())?;
        let bindings = d.read_map(
            |de| Ok((de.read_str()?, de.read_str()?)),
            |de| {
                Ok(LexiconBinding {
                    token: de.read_str()?,
                    target_key: de.read_str()?,
                    pmi_bits: de.read_f64()?,
                    conditional_prob: de.read_f64()?,
                    support: de.read_u32()?,
                    explicit_teach: de.read_u32()?,
                    status: de.read_status()?,
                    confidence: de.read_rel()?,
                })
            },
        )?;
        Ok(Self {
            total_observations,
            token_counts,
            target_counts,
            pair_counts,
            explicit_teach_counts,
            bindings,
        })
    }
}
