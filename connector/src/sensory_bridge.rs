//! Single-Authority `SensoryBridge`, Saliency/Diff Gating, Offline TTL Alert Ring &
//! Consent Redaction Gate (`docs/07 §4.6`).

use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Mutex};

use crate::consent::{CapabilityKey, ConsentMatrix, PrivacyCheck};
use crate::json::{json_escape, json_num};
use crate::registry::{Provenance6Q, SenseIdentity, TriggerWhy};
use crate::wire::{MAX_JSON_PAYLOAD_BYTES, sha256_hex};

#[derive(Clone, Debug, Default)]
struct ActiveBridgeSet(Arc<Mutex<BTreeMap<String, String>>>);

/// RAII single-authority ownership guard ensuring exactly ONE `SensoryBridge` owns outbound
/// forwarding per `body_id`. Duplicate registration fails closed.
#[derive(Debug)]
pub struct SensorBridgeGuard {
    body_id: String,
    instance_id: String,
    registry: ActiveBridgeSet,
}

impl Drop for SensorBridgeGuard {
    fn drop(&mut self) {
        if let Ok(mut map) = self.registry.0.lock() {
            if map.get(&self.body_id).map(String::as_str) == Some(self.instance_id.as_str()) {
                map.remove(&self.body_id);
            }
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct BridgeAuthority(ActiveBridgeSet);

impl BridgeAuthority {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn acquire(&self, body_id: &str, instance_id: &str) -> Result<SensorBridgeGuard, String> {
        let mut map = self
            .0
            .0
            .lock()
            .map_err(|_| "bridge authority poisoned".to_string())?;
        if let Some(existing) = map.get(body_id) {
            return Err(format!(
                "duplicate SensoryBridge for body '{}' (owned by '{}')",
                body_id, existing
            ));
        }
        map.insert(body_id.to_string(), instance_id.to_string());
        Ok(SensorBridgeGuard {
            body_id: body_id.to_string(),
            instance_id: instance_id.to_string(),
            registry: self.0.clone(),
        })
    }
}

/// Real frame deduplication & saliency gating using SHA-256 content hash + luminance diff ratio.
#[derive(Clone, Debug, Default)]
pub struct SaliencyGate {
    last_frame_hash: BTreeMap<String, String>,
    pub skipped_duplicates: u64,
    pub passed_deltas: u64,
}

impl SaliencyGate {
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns `true` if frame bytes represent a real change (or exceed `diff_threshold`).
    pub fn should_forward_frame(
        &mut self,
        channel: &str,
        frame_bytes: &[u8],
        scene_diff_ratio: f64,
        diff_threshold: f64,
    ) -> bool {
        if !scene_diff_ratio.is_finite() || !diff_threshold.is_finite() || diff_threshold < 0.0 {
            return false;
        }
        let hash = sha256_hex(frame_bytes);
        if let Some(prev) = self.last_frame_hash.get(channel) {
            if prev == &hash {
                self.skipped_duplicates += 1;
                return false;
            }
            if scene_diff_ratio < diff_threshold {
                self.skipped_duplicates += 1;
                return false;
            }
        }
        self.last_frame_hash.insert(channel.to_string(), hash);
        self.passed_deltas += 1;
        true
    }

    /// Simple speech/transient audio energy gate (RMS amplitude in `[0, 1]`).
    pub fn evaluate_audio_rms(pcm_i16_le: &[u8], speech_rms_thresh: f64, alarm_rms_thresh: f64) -> AudioGateDecision {
        let samples = pcm_i16_le.len() / 2;
        if samples == 0 {
            return AudioGateDecision::Silence;
        }
        let mut sum_sq = 0.0f64;
        for chunk in pcm_i16_le.chunks_exact(2) {
            let s = i16::from_le_bytes([chunk[0], chunk[1]]) as f64 / 32768.0;
            sum_sq += s * s;
        }
        let rms = (sum_sq / samples as f64).sqrt();
        if rms >= alarm_rms_thresh {
            AudioGateDecision::CriticalTransient(rms)
        } else if rms >= speech_rms_thresh {
            AudioGateDecision::Speech(rms)
        } else {
            AudioGateDecision::Silence
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AudioGateDecision {
    Silence,
    Speech(f64),
    CriticalTransient(f64),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CriticalAlert {
    pub alert_id: String,
    pub channel: String,
    pub detail: String,
    pub created_unix_ms: u64,
    pub max_alert_age_ms: u64,
}

#[derive(Clone, Debug)]
pub struct OfflineAlertRing {
    cap: usize,
    items: VecDeque<CriticalAlert>,
    pub dropped_overflow: u64,
    pub dropped_stale: u64,
}

impl OfflineAlertRing {
    pub fn new(cap: usize) -> Self {
        Self {
            cap: cap.max(1),
            items: VecDeque::new(),
            dropped_overflow: 0,
            dropped_stale: 0,
        }
    }

    pub fn push(&mut self, alert: CriticalAlert) {
        if self.items.len() >= self.cap {
            // Purge already-expired entries first before evicting a live alert!
            let now_ms = alert.created_unix_ms;
            let before = self.items.len();
            self.items
                .retain(|a| now_ms.saturating_sub(a.created_unix_ms) <= a.max_alert_age_ms);
            self.dropped_stale += (before - self.items.len()) as u64;
        }
        if self.items.len() >= self.cap {
            self.items.pop_front();
            self.dropped_overflow += 1;
        }
        self.items.push_back(alert);
    }

    /// Drains strictly fresh alerts, dropping expired ones past `max_alert_age_ms` and returning
    /// `(fresh_alerts, stale_dropped_count)` so reconnect never panics on 20-minute-old data.
    pub fn drain_fresh(&mut self, now_unix_ms: u64) -> (Vec<CriticalAlert>, u64) {
        let mut fresh = Vec::new();
        let mut stale = 0u64;
        while let Some(a) = self.items.pop_front() {
            let age = now_unix_ms.saturating_sub(a.created_unix_ms);
            if age > a.max_alert_age_ms {
                stale += 1;
            } else {
                fresh.push(a);
            }
        }
        self.dropped_stale += stale;
        (fresh, stale)
    }
}

#[derive(Clone, Debug)]
pub struct ObservationDraft {
    pub entity_key: String,
    pub channel: String,
    pub capability: CapabilityKey,
    pub active_window_title: Option<String>,
    pub capture_unix_ns: u64,
    pub delivery_latency_ms: f64,
    pub confidence: Option<f64>,
    pub why: TriggerWhy,
    pub how_link: String,
    pub features_json: String,
    pub priority_critical: bool,
}

/// Builds a redacted, provenance-stamped, `<= 1 MiB` JSON observation envelope ready for `/observe`.
pub fn build_observe_json(
    identity: &SenseIdentity,
    consent: &ConsentMatrix,
    last_server_tick: u64,
    draft: &ObservationDraft,
) -> Result<String, String> {
    let privacy = consent.check_capture(
        draft.capability,
        identity.context,
        draft.active_window_title.as_deref(),
    );
    let prov = Provenance6Q {
        who: identity.owner.as_tag(),
        what: draft.capability.as_str().to_string(),
        where_ref: format!("{}::{}", identity.body_id, draft.channel),
        when_unix_ns: draft.capture_unix_ns,
        when_server_tick: last_server_tick,
        why: draft.why,
        how_link: draft.how_link.clone(),
    };
    let (health, payload_fields, confidence_json) = match privacy {
        PrivacyCheck::Permitted => (
            "Ok",
            format!(
                "\"features\":{}",
                draft.features_json
            ),
            draft
                .confidence
                .map(json_num)
                .unwrap_or_else(|| "null".to_string()),
        ),
        PrivacyCheck::Masked {
            channel_health,
            reason,
        } => (
            channel_health,
            format!(
                "\"payload_type\":\"absent_signal\",\"reason\":{},\"absent_reason\":{}",
                json_escape(reason),
                json_escape(reason)
            ),
            "null".to_string(),
        ),
        PrivacyCheck::Denied { reason } => (
            "Unavailable",
            format!(
                "\"payload_type\":\"absent_signal\",\"reason\":{},\"absent_reason\":{}",
                json_escape(reason),
                json_escape(reason)
            ),
            "null".to_string(),
        ),
    };
    if !draft.delivery_latency_ms.is_finite() || draft.delivery_latency_ms < 0.0 {
        return Err("delivery_latency_ms must be finite and non-negative".to_string());
    }
    let parsed_feat = crate::json::parse_json(&draft.features_json)?;
    if parsed_feat.as_obj().is_none() {
        return Err("features_json must be a JSON object".to_string());
    }
    let priority_tag = if draft.priority_critical { "critical" } else { "normal" };
    let lat_est_u64 = draft.delivery_latency_ms.round() as u64;
    let payload = format!(
        "{{\"body_id\":{},\"owner\":{},\"context\":{},\"session_id\":{},\"connector_instance_id\":{},\"entity_id\":{},\"entity_key\":{},\"channel\":{},\"channel_health\":{},\"priority\":{},\"capture_clock\":{},\"capture_unix_ns\":{},\"delivery_latency_estimate\":{},\"delivery_latency_ms\":{},\"confidence\":{},\"provenance\":{},{}}}",
        json_escape(&identity.body_id),
        json_escape(&identity.owner.as_tag()),
        json_escape(identity.context.as_str()),
        json_escape(&identity.session_id),
        json_escape(&identity.connector_instance_id),
        json_escape(&draft.entity_key),
        json_escape(&draft.entity_key),
        json_escape(&draft.channel),
        json_escape(health),
        json_escape(priority_tag),
        last_server_tick,
        draft.capture_unix_ns,
        lat_est_u64,
        json_num(draft.delivery_latency_ms),
        confidence_json,
        prov.to_json(),
        payload_fields,
    );
    if payload.len() > MAX_JSON_PAYLOAD_BYTES {
        return Err(format!(
            "observation JSON {} bytes exceeds MAX_HTTP_BODY_BYTES {}",
            payload.len(),
            MAX_JSON_PAYLOAD_BYTES
        ));
    }
    Ok(payload)
}
