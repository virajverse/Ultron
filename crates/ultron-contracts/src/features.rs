//! Domain-independent typed feature values, predicates, and transition effects.
//!
//! Enables real contrastive causal learning, numeric threshold splitting, spurious-
//! correlation rejection, and multi-step planning with ZERO domain hardcoding!

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;

/// Typed structural feature value carried across the boundary or inside the World.
#[derive(Clone, Debug, PartialEq)]
pub enum FeatureValue {
    Bool(bool),
    Num(f64),
    Cat(String),
}

impl FeatureValue {
    /// Deterministic canonical key for contingency tables and hashing.
    /// Quantizes finite floats to 2 decimal places (`1e-2` buckets) only when used as a discrete key.
    pub fn canonical_string(&self) -> String {
        match self {
            Self::Bool(b) => if *b { "b:1".into() } else { "b:0".into() },
            Self::Cat(s) => format!("c:{}", s),
            Self::Num(n) => {
                if !n.is_finite() {
                    "n:INVALID".into()
                } else if n.abs() > 9.0e15 {
                    // Avoid `i64::MAX` / `i64::MIN` saturation collisions for large finite floats.
                    let norm = if *n == 0.0 { 0.0f64 } else { *n };
                    format!("n:x{:016x}", norm.to_bits())
                } else {
                    let q = if *n >= 0.0 {
                        (*n * 100.0 + 0.5) as i64
                    } else {
                        (*n * 100.0 - 0.5) as i64
                    };
                    format!("n:{:.2}", (q as f64) / 100.0)
                }
            }
        }
    }

    pub fn as_num(&self) -> Option<f64> {
        match self {
            Self::Num(n) if n.is_finite() => Some(*n),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_cat(&self) -> Option<&str> {
        match self {
            Self::Cat(s) => Some(s.as_str()),
            _ => None,
        }
    }
}

/// Ordered deterministic map of raw/internal structural features.
pub type FeatureMap = BTreeMap<String, FeatureValue>;

/// Universal learned precondition predicate (zero hardcoded feature names!).
#[derive(Clone, Debug, PartialEq)]
pub enum FeaturePredicate {
    EqBool { key: String, expected: bool },
    EqCat { key: String, expected: String },
    NeCat { key: String, forbidden: String },
    GtNum { key: String, threshold: f64 },
    LeNum { key: String, threshold: f64 },
}

impl FeaturePredicate {
    pub fn key(&self) -> &str {
        match self {
            Self::EqBool { key, .. }
            | Self::EqCat { key, .. }
            | Self::NeCat { key, .. }
            | Self::GtNum { key, .. }
            | Self::LeNum { key, .. } => key.as_str(),
        }
    }

    /// Evaluates predicate strictly against observed features; missing/mismatched type -> `None` (`UNKNOWN`).
    pub fn evaluate(&self, features: &FeatureMap) -> Option<bool> {
        let val = features.get(self.key())?;
        match (self, val) {
            (Self::EqBool { expected, .. }, FeatureValue::Bool(b)) => Some(*b == *expected),
            (Self::EqCat { expected, .. }, FeatureValue::Cat(s)) => Some(s == expected),
            (Self::NeCat { forbidden, .. }, FeatureValue::Cat(s)) => Some(s != forbidden),
            (Self::GtNum { threshold, .. }, FeatureValue::Num(n))
                if n.is_finite() && threshold.is_finite() =>
            {
                Some(*n > *threshold)
            }
            (Self::LeNum { threshold, .. }, FeatureValue::Num(n))
                if n.is_finite() && threshold.is_finite() =>
            {
                Some(*n <= *threshold)
            }
            _ => None,
        }
    }

    /// Negates this predicate cleanly for automatic contrastive rule splitting.
    pub fn negate(&self) -> Self {
        match self {
            Self::EqBool { key, expected } => Self::EqBool {
                key: key.clone(),
                expected: !expected,
            },
            Self::EqCat { key, expected } => Self::NeCat {
                key: key.clone(),
                forbidden: expected.clone(),
            },
            Self::NeCat { key, forbidden } => Self::EqCat {
                key: key.clone(),
                expected: forbidden.clone(),
            },
            Self::GtNum { key, threshold } => Self::LeNum {
                key: key.clone(),
                threshold: *threshold,
            },
            Self::LeNum { key, threshold } => Self::GtNum {
                key: key.clone(),
                threshold: *threshold,
            },
        }
    }

    pub fn canonical_string(&self) -> String {
        match self {
            Self::EqBool { key, expected } => format!("{}=={}", key, expected),
            Self::EqCat { key, expected } => format!("{}=='{}'", key, expected),
            Self::NeCat { key, forbidden } => format!("{}!='{}'", key, forbidden),
            Self::GtNum { key, threshold } => format!("{}>{:.4}", key, threshold),
            Self::LeNum { key, threshold } => format!("{}<={:.4}", key, threshold),
        }
    }
}

/// Empirically learned transition effect applied inside multi-step counterfactual rollout.
#[derive(Clone, Debug, PartialEq)]
pub enum FeatureEffect {
    SetBool { key: String, value: bool },
    SetCat { key: String, value: String },
    SetNum { key: String, value: f64 },
    DeltaNum { key: String, delta: f64 },
    Clear { key: String },
}

impl FeatureEffect {
    pub fn apply(&self, state: &mut FeatureMap) {
        match self {
            Self::SetBool { key, value } => {
                state.insert(key.clone(), FeatureValue::Bool(*value));
            }
            Self::SetCat { key, value } => {
                state.insert(key.clone(), FeatureValue::Cat(value.clone()));
            }
            Self::SetNum { key, value } if value.is_finite() => {
                state.insert(key.clone(), FeatureValue::Num(*value));
            }
            Self::DeltaNum { key, delta } if delta.is_finite() => {
                if let Some(FeatureValue::Num(cur)) = state.get(key) {
                    let next = *cur + *delta;
                    if next.is_finite() {
                        state.insert(key.clone(), FeatureValue::Num(next));
                    }
                }
            }
            Self::Clear { key } => {
                state.remove(key);
            }
            _ => {}
        }
    }

    pub fn canonical_string(&self) -> String {
        match self {
            Self::SetBool { key, value } => format!("{}={}", key, value),
            Self::SetCat { key, value } => format!("{}='{}'", key, value),
            Self::SetNum { key, value } => format!("{}={:.4}", key, value),
            Self::DeltaNum { key, delta } => format!("{}+={:.4}", key, delta),
            Self::Clear { key } => format!("clear({})", key),
        }
    }
}
