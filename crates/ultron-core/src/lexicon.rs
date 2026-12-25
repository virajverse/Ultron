//! Zero-LLM Embodied Lexicon & Grounded Word-Binding Engine (`docs/02 §4`, `docs/03 §4.2`, `docs/04 §5`).
//!
//! - Pure `#![no_std]`, zero external crates, zero hardcoded natural-language dictionaries!
//! - Canonical helpers `format_feature_target_key` ensure exact delimiter-safe matching.
//! - Epistemic progression:
//!   - External `explicit_teach` enters strictly as `Hypothesis` (`<= 0.45`) until Reality
//!     corroborates it (`docs/03 §4.2`: teacher claim != immediate Verified Knowledge!).
//!   - Independent Reality co-occurrence (`non_explicit_support >= 2`) promotes to `Observed`.
//!   - `Verified` requires independent Reality support, positive conditional prob (`>= 0.60`),
//!     and positive PMI (`> 0.0`) whenever multiple targets exist (stops universal-target bypass!).
//! - Recomputes ALL bounded pairs on each update (eliminating order-dependent stale PMI).
//! - Evicting a pair cleanly decrements `token_counts`/`target_counts` so noisy 1-shot tokens
//!   never permanently exhaust `MAX_TOKENS = 512`.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use ultron_contracts::{
    EpistemicStatus, FeatureValue, KernelEvent, LN_2, Reliability, Sha256, safe_clamp, safe_ln,
};

const MAX_TOKENS: usize = 512;
const MAX_TARGETS: usize = 512;
const MAX_PAIRS: usize = 2048;

/// Canonical feature target key shared across `kernel.rs`, `lexicon.rs`, and `meaning.rs`.
pub fn format_feature_target_key(key: &str, value: &FeatureValue) -> String {
    format!("feat:{}={}", key, value.canonical_string())
}

#[derive(Clone, Debug, PartialEq)]
pub struct LexiconBinding {
    pub token: String,
    pub target_key: String,
    pub pmi_bits: f64,
    pub conditional_prob: f64,
    pub support: u32,
    pub explicit_teach: u32,
    pub reality_support: u32,
    pub status: EpistemicStatus,
    pub confidence: Reliability,
}

#[derive(Clone, Debug, PartialEq)]
pub enum LexiconLookup {
    Unknown,
    Grounded(LexiconBinding),
    Ambiguous(Vec<LexiconBinding>),
    Contradicted(LexiconBinding),
}

/// Normalizes a raw surface token purely lexically (Unicode lowercase + trim outer punctuation,
/// preserving Devanagari combining marks such as virama U+094D and nukta U+093C).
pub fn normalize_token(raw: &str) -> String {
    let is_keep_char = |c: char| {
        c.is_alphanumeric()
            || c == '_'
            || c == '-'
            || ('\u{0900}'..='\u{0963}').contains(&c)
            || ('\u{0966}'..='\u{097F}').contains(&c)
    };
    raw.trim()
        .trim_matches(|c: char| !is_keep_char(c))
        .to_lowercase()
}

/// Splits raw utterance text into normalized unique surface tokens (bounded to 32 tokens).
/// Handles English, Hinglish, and Devanagari punctuation (`।`, `॥`, `/`, `—`, quotes, ZWJ/ZWNJ).
pub fn tokenize_surface(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for piece in text.split(|c: char| {
        c.is_whitespace()
            || matches!(
                c,
                ',' | ';'
                    | '!'
                    | '?'
                    | '.'
                    | ':'
                    | '('
                    | ')'
                    | '['
                    | ']'
                    | '"'
                    | '/'
                    | '\\'
                    | '|'
                    | '—'
                    | '–'
                    | '…'
                    | '‘'
                    | '’'
                    | '“'
                    | '”'
                    | '\u{0964}'
                    | '\u{0965}'
            )
    }) {
        let norm = normalize_token(piece);
        let char_len = norm.chars().count();
        let keep = if norm.is_ascii() {
            char_len >= 2
        } else {
            char_len >= 1
        };
        if keep && !out.contains(&norm) {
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
        let norm_tokens = dedup_norm_tokens(tokens);
        let norm_targets = dedup_targets(target_keys);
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

    /// Applies one `LexiconObserved` event (normalizing & deduplicating unconditionally so
    /// replayed external/malformed events cannot corrupt counts!) and recomputes all bindings
    /// for order-independent PMI.
    pub fn replay_event(&mut self, event: &KernelEvent) {
        let KernelEvent::LexiconObserved {
            tokens,
            target_keys,
            is_explicit_teach,
        } = event
        else {
            return;
        };
        let norm_tokens = dedup_norm_tokens(tokens);
        let norm_targets = dedup_targets(target_keys);
        if norm_tokens.is_empty() || norm_targets.is_empty() {
            return;
        }
        // Explicit teaching enters with unit Hypothesis weight (never overrides Reality!).
        // Increment each unique token count ONCE per observation and each unique target count
        // ONCE per observation (NOT once per pair!), preserving `p_xy <= min(p_x, p_y) <= 1.0`.
        let weight: u32 = 1;
        let mut tracked_tokens: BTreeSet<String> = BTreeSet::new();
        let mut tracked_targets: BTreeSet<String> = BTreeSet::new();
        let mut tracked_any_pair = false;
        let protected_tokens: alloc::collections::BTreeSet<&str> =
            norm_tokens.iter().map(|s| s.as_str()).collect();
        let protected_targets: alloc::collections::BTreeSet<&str> =
            norm_targets.iter().map(|s| s.as_str()).collect();

        for t in &norm_tokens {
            let new_tok_count = tracked_tokens
                .iter()
                .filter(|x| !self.token_counts.contains_key(*x))
                .count();
            if !self.token_counts.contains_key(t)
                && !tracked_tokens.contains(t)
                && self.token_counts.len() + new_tok_count >= MAX_TOKENS
            {
                if !self.evict_one_lowest_token(&protected_tokens) {
                    continue;
                }
            }
            for tg in &norm_targets {
                let new_tgt_count = tracked_targets
                    .iter()
                    .filter(|x| !self.target_counts.contains_key(*x))
                    .count();
                if !self.target_counts.contains_key(tg)
                    && !tracked_targets.contains(tg)
                    && self.target_counts.len() + new_tgt_count >= MAX_TARGETS
                {
                    if !self.evict_one_lowest_target(&protected_targets) {
                        continue;
                    }
                }
                let key = (t.clone(), tg.clone());
                if !self.pair_counts.contains_key(&key) && self.pair_counts.len() >= MAX_PAIRS {
                    let _ = self.evict_one_lowest_pair(&protected_tokens, &protected_targets);
                }
                if !self.pair_counts.contains_key(&key) && self.pair_counts.len() >= MAX_PAIRS {
                    continue;
                }
                // Re-check strict bounds before inserting so deferred `tracked_*` can NEVER exceed MAX_*.
                let tok_would_add = !self.token_counts.contains_key(t) && !tracked_tokens.contains(t);
                let tgt_would_add = !self.target_counts.contains_key(tg) && !tracked_targets.contains(tg);
                let cur_new_tok = tracked_tokens
                    .iter()
                    .filter(|x| !self.token_counts.contains_key(*x))
                    .count();
                let cur_new_tgt = tracked_targets
                    .iter()
                    .filter(|x| !self.target_counts.contains_key(*x))
                    .count();
                if (tok_would_add && self.token_counts.len() + cur_new_tok >= MAX_TOKENS)
                    || (tgt_would_add && self.target_counts.len() + cur_new_tgt >= MAX_TARGETS)
                {
                    continue;
                }
                *self.pair_counts.entry(key.clone()).or_insert(0) =
                    self.pair_counts.get(&key).copied().unwrap_or(0).saturating_add(weight);
                if *is_explicit_teach {
                    *self.explicit_teach_counts.entry(key).or_insert(0) = self
                        .explicit_teach_counts
                        .get(&(t.clone(), tg.clone()))
                        .copied()
                        .unwrap_or(0)
                        .saturating_add(1);
                }
                tracked_tokens.insert(t.clone());
                tracked_targets.insert(tg.clone());
                tracked_any_pair = true;
            }
        }

        if tracked_any_pair {
            for t in tracked_tokens {
                *self.token_counts.entry(t.clone()).or_insert(0) =
                    self.token_counts.get(&t).copied().unwrap_or(0).saturating_add(weight);
            }
            for tg in tracked_targets {
                *self.target_counts.entry(tg.clone()).or_insert(0) =
                    self.target_counts.get(&tg).copied().unwrap_or(0).saturating_add(weight);
            }
            self.total_observations = self.total_observations.saturating_add(weight as u64);
            self.recompute_all_bindings();
        }
    }

    /// Evicts the single lowest-support pair, decrementing token/target marginals safely
    /// (clamped to `>= max remaining pair support`) so evicted history cannot inflate PMI (`AUD-B07`).
    fn evict_one_lowest_pair(
        &mut self,
        protected_tokens: &alloc::collections::BTreeSet<&str>,
        protected_targets: &alloc::collections::BTreeSet<&str>,
    ) -> bool {
        let Some((evict_key, evict_cnt)) = self
            .pair_counts
            .iter()
            .filter(|((t, tg), _)| {
                !protected_tokens.contains(t.as_str()) && !protected_targets.contains(tg.as_str())
            })
            .min_by(|a, b| {
                let ra = self.bindings.get(a.0).map(|x| x.reality_support).unwrap_or(0);
                let rb = self.bindings.get(b.0).map(|x| x.reality_support).unwrap_or(0);
                ra.cmp(&rb)
                    .then_with(|| a.1.cmp(b.1))
                    .then_with(|| a.0.cmp(b.0))
            })
            .map(|(k, &v)| (k.clone(), v))
        else {
            return false;
        };
        self.remove_pair_and_update_marginals(&evict_key, evict_cnt);
        true
    }

    fn evict_one_lowest_token(
        &mut self,
        protected_tokens: &alloc::collections::BTreeSet<&str>,
    ) -> bool {
        let Some(victim) = self
            .token_counts
            .iter()
            .filter(|(t, _)| !protected_tokens.contains(t.as_str()))
            .min_by(|a, b| {
                let ra: u64 = self
                    .bindings
                    .range((a.0.clone(), String::new())..)
                    .take_while(|((t, _), _)| t == a.0)
                    .map(|(_, bd)| bd.reality_support as u64)
                    .sum();
                let rb: u64 = self
                    .bindings
                    .range((b.0.clone(), String::new())..)
                    .take_while(|((t, _), _)| t == b.0)
                    .map(|(_, bd)| bd.reality_support as u64)
                    .sum();
                ra.cmp(&rb).then_with(|| a.1.cmp(b.1)).then_with(|| a.0.cmp(b.0))
            })
            .map(|(t, _)| t.clone())
        else {
            return false;
        };
        let keys: Vec<((String, String), u32)> = self
            .pair_counts
            .range((victim.clone(), String::new())..)
            .take_while(|((t, _), _)| t == &victim)
            .map(|(k, &v)| (k.clone(), v))
            .collect();
        for (k, c) in keys {
            self.remove_pair_and_update_marginals(&k, c);
        }
        self.token_counts.remove(&victim);
        true
    }

    fn evict_one_lowest_target(
        &mut self,
        protected_targets: &alloc::collections::BTreeSet<&str>,
    ) -> bool {
        let Some(victim) = self
            .target_counts
            .iter()
            .filter(|(tg, _)| !protected_targets.contains(tg.as_str()))
            .min_by(|a, b| a.1.cmp(b.1).then_with(|| a.0.cmp(b.0)))
            .map(|(tg, _)| tg.clone())
        else {
            return false;
        };
        let keys: Vec<((String, String), u32)> = self
            .pair_counts
            .iter()
            .filter(|((_, tg), _)| tg == &victim)
            .map(|(k, &v)| (k.clone(), v))
            .collect();
        for (k, c) in keys {
            self.remove_pair_and_update_marginals(&k, c);
        }
        self.target_counts.remove(&victim);
        true
    }

    fn remove_pair_and_update_marginals(&mut self, evict_key: &(String, String), evict_cnt: u32) {
        self.pair_counts.remove(evict_key);
        self.explicit_teach_counts.remove(evict_key);
        self.bindings.remove(evict_key);
        let max_tok_rem = self
            .pair_counts
            .range((evict_key.0.clone(), String::new())..)
            .take_while(|((t, _), _)| t == &evict_key.0)
            .map(|(_, &v)| v)
            .max()
            .unwrap_or(0);
        if max_tok_rem == 0 {
            self.token_counts.remove(&evict_key.0);
        } else if let Some(tc) = self.token_counts.get_mut(&evict_key.0) {
            *tc = tc.saturating_sub(evict_cnt).max(max_tok_rem);
        }
        let max_tgt_rem = self
            .pair_counts
            .iter()
            .filter(|((_, tg), _)| tg == &evict_key.1)
            .map(|(_, &v)| v)
            .max()
            .unwrap_or(0);
        if max_tgt_rem == 0 {
            self.target_counts.remove(&evict_key.1);
        } else if let Some(tgc) = self.target_counts.get_mut(&evict_key.1) {
            *tgc = tgc.saturating_sub(evict_cnt).max(max_tgt_rem);
        }
    }

    fn recompute_all_bindings(&mut self) {
        let max_marginal = self
            .token_counts
            .values()
            .chain(self.target_counts.values())
            .copied()
            .max()
            .unwrap_or(1) as u64;
        let total = self.total_observations.max(max_marginal).max(1) as f64;
        let multi_target = self.target_counts.len() > 1;
        let keys: Vec<(String, String)> = self.pair_counts.keys().cloned().collect();

        for key in keys {
            let support = self.pair_counts.get(&key).copied().unwrap_or(0);
            let t_cnt = self.token_counts.get(&key.0).copied().unwrap_or(0);
            let tg_cnt = self.target_counts.get(&key.1).copied().unwrap_or(0);
            let explicit_teach = self.explicit_teach_counts.get(&key).copied().unwrap_or(0);
            let reality_support = support.saturating_sub(explicit_teach);
            if support == 0 || t_cnt == 0 || tg_cnt == 0 {
                self.bindings.remove(&key);
                continue;
            }
            let bounded_sup = support.min(t_cnt).min(tg_cnt);
            let p_xy = (bounded_sup as f64) / total;
            let p_x = (t_cnt as f64) / total;
            let p_y = (tg_cnt as f64) / total;
            let ratio = if p_x * p_y > 1e-12 {
                p_xy / (p_x * p_y)
            } else {
                1.0
            };
            let pmi_bits = safe_ln(ratio.max(1e-9)).unwrap_or(0.0) / LN_2;
            let cond = safe_clamp((support as f64) / (t_cnt as f64), 0.0, 1.0, 0.0);

            // Strict epistemic ladder (`docs/03 §4.2`):
            // - Explicit teach ALONE stays strictly `Hypothesis` (zero fabricated certainty!).
            // - Single-target cold-start (`!multi_target`) can reach `Observed` via Reality support,
            //   never `Verified` until discriminative multi-target contrast confirms PMI > 0!
            let status = if multi_target && pmi_bits < -0.25 && reality_support >= 2 {
                EpistemicStatus::Contradicted
            } else if multi_target && reality_support >= 2 && pmi_bits >= 0.5 && cond >= 0.60 {
                EpistemicStatus::Verified
            } else if reality_support >= 2 && cond >= 0.45 && (!multi_target || pmi_bits > 0.0) {
                EpistemicStatus::Observed
            } else if reality_support >= 1 && explicit_teach >= 1 && cond >= 0.55 && (!multi_target || pmi_bits >= 0.0) {
                EpistemicStatus::Observed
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
                    reality_support,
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
            .range((norm.clone(), String::new())..)
            .take_while(|((t, _), _)| t == &norm)
            .map(|(_, b)| b)
            .filter(|b| b.status != EpistemicStatus::Contradicted)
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

    /// Resolves a surface token strictly with an ambiguity margin gate (never hides `Contradicted`!).
    pub fn lookup(&self, token: &str, ambiguity_margin: f64) -> LexiconLookup {
        let norm = normalize_token(token);
        let margin = if ambiguity_margin.is_finite() {
            ambiguity_margin.max(0.0)
        } else {
            0.12
        };
        let hits = self.bindings_for_token(&norm);
        if let Some((_, c)) = self
            .bindings
            .range((norm.clone(), String::new())..)
            .take_while(|((t, _), _)| t == &norm)
            .find(|(_, b)| b.status == EpistemicStatus::Contradicted)
        {
            // Never mask a contradicted binding behind a weaker unverified Hypothesis!
            let top_strong = hits
                .first()
                .is_some_and(|h| h.status.is_grounded_current() && h.confidence.get() > c.confidence.get() + margin);
            if !top_strong {
                return LexiconLookup::Contradicted(c.clone());
            }
        }
        if hits.is_empty() {
            return LexiconLookup::Unknown;
        }
        if hits.len() >= 2 && (hits[0].confidence.get() - hits[1].confidence.get()) < margin {
            return LexiconLookup::Ambiguous(hits.into_iter().take(3).collect());
        }
        LexiconLookup::Grounded(hits[0].clone())
    }

    /// Emergent synonym discovery gated on `ambiguity_margin` (returns empty on ambiguous/unknown!).
    pub fn synonyms_of(&self, token: &str, ambiguity_margin: f64) -> Vec<String> {
        let norm = normalize_token(token);
        let LexiconLookup::Grounded(top) = self.lookup(&norm, ambiguity_margin) else {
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
            h.update_u64(b.reality_support as u64);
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
                en.write_u32(b.reality_support);
                en.write_status(b.status);
                en.write_rel(b.confidence);
                Ok(())
            },
        )
    }

    pub(crate) fn read_state(
        d: &mut ultron_contracts::BinDecoder<'_>,
    ) -> Result<Self, ultron_contracts::PortError> {
        let cap_err = |msg: &str| ultron_contracts::PortError {
            adapter: "ultron-core:lexicon".into(),
            detail: msg.to_string(),
        };
        let total_observations = d.read_u64()?;
        let token_counts = d.read_map(|de| de.read_str(), |de| de.read_u32())?;
        let target_counts = d.read_map(|de| de.read_str(), |de| de.read_u32())?;
        let pair_counts = d.read_map(|de| Ok((de.read_str()?, de.read_str()?)), |de| de.read_u32())?;
        let explicit_teach_counts =
            d.read_map(|de| Ok((de.read_str()?, de.read_str()?)), |de| de.read_u32())?;
        let bindings = d.read_map(
            |de| Ok((de.read_str()?, de.read_str()?)),
            |de| {
                let token = de.read_str()?;
                let target_key = de.read_str()?;
                let pmi_bits = de.read_finite_f64()?;
                let conditional_prob = de.read_finite_f64()?;
                if !(0.0..=1.0).contains(&conditional_prob) {
                    return Err(cap_err("lexicon conditional_prob out of [0,1]"));
                }
                Ok(LexiconBinding {
                    token,
                    target_key,
                    pmi_bits,
                    conditional_prob,
                    support: de.read_u32()?,
                    explicit_teach: de.read_u32()?,
                    reality_support: de.read_u32()?,
                    status: de.read_status()?,
                    confidence: de.read_rel()?,
                })
            },
        )?;
        if token_counts.len() > MAX_TOKENS
            || target_counts.len() > MAX_TARGETS
            || pair_counts.len() > MAX_PAIRS
            || explicit_teach_counts.len() > MAX_PAIRS
            || bindings.len() > MAX_PAIRS
        {
            return Err(cap_err("lexicon state exceeds bounded caps"));
        }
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

fn dedup_norm_tokens(tokens: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for t in tokens {
        let n = normalize_token(t);
        if !n.is_empty() && !out.contains(&n) {
            out.push(n);
            if out.len() >= 32 {
                break;
            }
        }
    }
    out
}

fn dedup_targets(targets: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for tg in targets {
        let tr = tg.trim();
        if !tr.is_empty() && !out.iter().any(|x| x == tr) {
            out.push(tr.to_string());
            if out.len() >= 32 {
                break;
            }
        }
    }
    out
}
