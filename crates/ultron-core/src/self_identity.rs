//! Invariant content-free `Self` vs evolving evidence-gated `Identity` (`docs/01 §4`, Laws 5, 17).
//!
//! `Self` holds NO facts, NO skills, NO name string comparisons that re-mint identity.
//! `Identity` evolves smoothly across experience with bounded drift protection.

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use ultron_contracts::{
    IdentityComponentKind, KernelError, KernelEvent, ProvenanceId, Reliability, SelfId, Sha256,
    ct_eq_bytes, hmac_sha256,
};

/// Cryptographic HMAC-SHA256 creator authorization guard with monotonic nonce anti-replay.
/// Key bytes are supplied externally at bootstrap — ZERO hardcoded secrets inside Brain!
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreatorAuthGuard {
    secret: Vec<u8>,
    last_nonce: u64,
}

impl CreatorAuthGuard {
    pub fn with_secret(secret: Vec<u8>) -> Self {
        Self {
            secret,
            last_nonce: 0,
        }
    }

    pub fn is_configured(&self) -> bool {
        !self.secret.is_empty()
    }

    pub fn last_nonce(&self) -> u64 {
        self.last_nonce
    }

    /// Rotates/configures the external secret while preserving `last_nonce` monotonically
    /// so rotating keys can never re-enable replay of previously accepted nonces.
    /// Empty secrets are ignored so callers cannot disable authentication via `vec![]`.
    pub fn rotate_secret(&mut self, secret: Vec<u8>) {
        if !secret.is_empty() {
            self.secret = secret;
        }
    }

    /// Copies the non-persisted external HMAC secret to `dst` without exposing raw bytes
    /// (used strictly by `rollback_from_store` so error rollbacks never wipe live auth config).
    pub fn copy_secret_into(&self, dst: &mut Self) {
        if !self.secret.is_empty() {
            dst.secret = self.secret.clone();
        }
    }

    /// Builds an unambiguous length-prefixed canonical payload binding every identity
    /// update field into the HMAC-SHA256 tag (prevents delimiter ambiguity & field tampering).
    #[allow(clippy::too_many_arguments)]
    pub fn canonical_identity_payload(
        self_id: &SelfId,
        component: IdentityComponentKind,
        key: &str,
        value: &str,
        evidence_count: u32,
        confidence: Reliability,
        provenance: &ProvenanceId,
    ) -> Vec<u8> {
        let mut buf = Vec::new();
        let push_bytes = |b: &mut Vec<u8>, data: &[u8]| {
            b.extend_from_slice(&(data.len() as u64).to_le_bytes());
            b.extend_from_slice(data);
        };
        push_bytes(&mut buf, self_id.as_str().as_bytes());
        buf.push(component as u8);
        push_bytes(&mut buf, key.as_bytes());
        push_bytes(&mut buf, value.as_bytes());
        buf.extend_from_slice(&evidence_count.to_le_bytes());
        buf.extend_from_slice(&confidence.get().to_bits().to_le_bytes());
        push_bytes(&mut buf, provenance.as_str().as_bytes());
        buf
    }

    /// Verifies `HMAC-SHA256(secret, nonce_le || payload)` in constant time WITHOUT mutating
    /// `last_nonce`, so rejected downstream validation never burns a nonce live.
    pub fn verify_mac(
        &self,
        nonce: u64,
        payload: &[u8],
        provided_mac: &[u8; 32],
    ) -> Result<(), KernelError> {
        if self.secret.is_empty() {
            return Err(KernelError::IdentityDriftBlocked(
                "creator auth secret not configured".to_string(),
            ));
        }
        if nonce <= self.last_nonce {
            return Err(KernelError::IdentityDriftBlocked(
                "replayed or stale creator auth nonce".to_string(),
            ));
        }
        let mut msg = Vec::with_capacity(8 + payload.len());
        msg.extend_from_slice(&nonce.to_le_bytes());
        msg.extend_from_slice(payload);
        let expected = hmac_sha256(&self.secret, &msg);
        if !ct_eq_bytes(&expected, provided_mac) {
            return Err(KernelError::IdentityDriftBlocked(
                "invalid creator HMAC-SHA256 signature".to_string(),
            ));
        }
        Ok(())
    }

    /// Advances the monotonic anti-replay nonce strictly AFTER downstream validation succeeds.
    pub fn commit_nonce(&mut self, nonce: u64) -> KernelEvent {
        if nonce > self.last_nonce {
            self.last_nonce = nonce;
        }
        KernelEvent::CreatorAuthNonceAdvanced { nonce: self.last_nonce }
    }

    /// Verifies `HMAC-SHA256(secret, nonce_le || payload)` in constant time and enforces
    /// strictly increasing `nonce` to block replay attacks.
    pub fn verify_and_advance(
        &mut self,
        nonce: u64,
        payload: &[u8],
        provided_mac: &[u8; 32],
    ) -> Result<KernelEvent, KernelError> {
        self.verify_mac(nonce, payload, provided_mac)?;
        Ok(self.commit_nonce(nonce))
    }

    pub fn replay_event(&mut self, event: &KernelEvent) {
        if let KernelEvent::CreatorAuthNonceAdvanced { nonce } = event {
            if *nonce > self.last_nonce {
                self.last_nonce = *nonce;
            }
        }
    }

    pub fn hash_into(&self, h: &mut Sha256) {
        // External secret configuration is intentionally excluded from Event Log replay;
        // only the monotonic anti-replay nonce is event-sourced state.
        h.update_u64(self.last_nonce);
    }

    pub(crate) fn write_state(&self, e: &mut ultron_contracts::BinEncoder) {
        e.write_u64(self.last_nonce);
    }

    pub(crate) fn read_state(
        d: &mut ultron_contracts::BinDecoder<'_>,
    ) -> Result<Self, ultron_contracts::PortError> {
        Ok(Self {
            secret: Vec::new(),
            last_nonce: d.read_u64()?,
        })
    }
}

/// Singular, content-free continuity locus (`Laws 5, 17`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelfLocus {
    id: SelfId,
}

impl SelfLocus {
    pub fn initialize(id: SelfId) -> Result<(Self, KernelEvent), KernelError> {
        if id.is_empty() {
            return Err(KernelError::EmptyInput("self_id".to_string()));
        }
        let ev = KernelEvent::SelfInitialized {
            self_id: id.clone(),
        };
        Ok((Self { id }, ev))
    }

    pub fn id(&self) -> &SelfId {
        &self.id
    }
}

/// One versioned entry inside the evolving `IdentityProfile`.
#[derive(Clone, Debug, PartialEq)]
pub struct IdentityEntry {
    pub value: String,
    pub evidence_count: u32,
    pub confidence: Reliability,
    pub provenance: ProvenanceId,
}

/// Evolving description belonging to the singular `Self` (`docs/01 §4.2–4.3`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IdentityProfile {
    entries: BTreeMap<(IdentityComponentKind, String), IdentityEntry>,
}

impl IdentityProfile {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, component: IdentityComponentKind, key: &str) -> Option<&IdentityEntry> {
        self.entries.get(&(component, key.to_string()))
    }

    /// Updates an Identity component only when drift guard & evidence requirements pass:
    /// - `CoreCommitment` & `AutobiographicalContinuity` cannot flip abruptly from transient noise
    ///   (require `evidence_count >= min_evidence_episodes` and confidence delta <= `max_single_step_drift`
    ///   unless replacing an empty slot).
    /// - `CapabilitySelfModel` & `BehavioralTendency` update more fluidly with calibrated evidence.
    #[allow(clippy::too_many_arguments)]
    pub fn update_component(
        &mut self,
        component: IdentityComponentKind,
        key: String,
        value: String,
        evidence_count: u32,
        confidence: Reliability,
        provenance: ProvenanceId,
        max_single_step_drift: f64,
        min_evidence_episodes: u32,
    ) -> Result<KernelEvent, KernelError> {
        if provenance.is_empty() {
            return Err(KernelError::MissingProvenance("identity update".to_string()));
        }
        let map_key = (component, key.clone());
        let is_core = matches!(
            component,
            IdentityComponentKind::CoreCommitment
                | IdentityComponentKind::AutobiographicalContinuity
        );

        if is_core && (!max_single_step_drift.is_finite() || max_single_step_drift < 0.0) {
            return Err(KernelError::IdentityDriftBlocked(
                "invalid non-finite identity drift bound".to_string(),
            ));
        }

        if let Some(existing) = self.entries.get(&map_key) {
            let delta = (confidence.get() - existing.confidence.get()).abs();
            // Block abrupt shifts AND evidence-count regression on Core identity.
            if is_core
                && (evidence_count < existing.evidence_count
                    || (existing.value != value && evidence_count < min_evidence_episodes)
                    || delta > max_single_step_drift)
            {
                return Err(KernelError::IdentityDriftBlocked(
                    "core identity shift requires sustained multi-episode evidence and bounded drift"
                        .to_string(),
                ));
            }
        } else if is_core
            && (evidence_count == 0
                || (evidence_count < min_evidence_episodes && confidence.get() > 0.50))
        {
            return Err(KernelError::IdentityDriftBlocked(
                "initial core identity entry requires positive evidence count and bounded single-episode confidence"
                    .to_string(),
            ));
        }

        self.entries.insert(
            map_key,
            IdentityEntry {
                value: value.clone(),
                evidence_count,
                confidence,
                provenance: provenance.clone(),
            },
        );
        Ok(KernelEvent::IdentityComponentUpdated {
            component,
            key,
            value,
            evidence_count,
            confidence,
            provenance,
        })
    }

    pub fn replay_event(&mut self, event: &KernelEvent) {
        if let KernelEvent::IdentityComponentUpdated {
            component,
            key,
            value,
            evidence_count,
            confidence,
            provenance,
        } = event
        {
            self.entries.insert(
                (*component, key.clone()),
                IdentityEntry {
                    value: value.clone(),
                    evidence_count: *evidence_count,
                    confidence: *confidence,
                    provenance: provenance.clone(),
                },
            );
        }
    }

    pub fn hash_into(&self, h: &mut Sha256) {
        h.update_u64(self.entries.len() as u64);
        for ((comp, key), entry) in &self.entries {
            h.update_u64(*comp as u64);
            h.update_str(key);
            h.update_str(&entry.value);
            h.update_u64(entry.evidence_count as u64);
            h.update_f64(entry.confidence.get());
            h.update_str(entry.provenance.as_str());
        }
    }

    pub(crate) fn write_state(
        &self,
        e: &mut ultron_contracts::BinEncoder,
    ) -> Result<(), ultron_contracts::PortError> {
        e.write_map(
            &self.entries,
            |en, (comp, k)| {
                en.write_u8(match comp {
                    IdentityComponentKind::CoreCommitment => 0,
                    IdentityComponentKind::CapabilitySelfModel => 1,
                    IdentityComponentKind::BehavioralTendency => 2,
                    IdentityComponentKind::AutobiographicalContinuity => 3,
                });
                en.write_str(k)
            },
            |en, v| {
                en.write_str(&v.value)?;
                en.write_u32(v.evidence_count);
                en.write_rel(v.confidence);
                en.write_str(v.provenance.as_str())
            },
        )
    }

    pub(crate) fn read_state(
        d: &mut ultron_contracts::BinDecoder<'_>,
    ) -> Result<Self, ultron_contracts::PortError> {
        let entries = d.read_map(
            |de| {
                let comp = match de.read_u8()? {
                    0 => IdentityComponentKind::CoreCommitment,
                    1 => IdentityComponentKind::CapabilitySelfModel,
                    2 => IdentityComponentKind::BehavioralTendency,
                    3 => IdentityComponentKind::AutobiographicalContinuity,
                    other => {
                        return Err(ultron_contracts::PortError {
                            adapter: "ultron-core".to_string(),
                            detail: alloc::format!("invalid IdentityComponentKind {}", other),
                        });
                    }
                };
                Ok((comp, de.read_str()?))
            },
            |de| {
                Ok(IdentityEntry {
                    value: de.read_str()?,
                    evidence_count: de.read_u32()?,
                    confidence: de.read_rel()?,
                    provenance: ProvenanceId::new(de.read_str()?),
                })
            },
        )?;
        Ok(Self { entries })
    }
}
