//! Shared non-cognitive organ-to-connector bridge (`E:\ULTRON\organs\common`).
//!
//! Strict authority & data-flow contract:
//!   1. `ConsentMatrix` checks capture/privacy **before** touching the media ring or payload!
//!   2. Organs transduce raw hardware bytes only; Connector enforces consent, provenance, and auth.
//!   3. `ultron-runtime` owns monotonic ticks, coalescing, auth persistence, and Brain execution.

#![forbid(unsafe_code)]

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use ultron_connector::consent::{CapabilityKey, ConsentMatrix, PrivacyCheck};
use ultron_connector::coupling::{CouplingDirectives, IntraBodySignals, evaluate_coupling};
use ultron_connector::diagnostics::OrganTelemetrySnapshot;
use ultron_connector::ipc_shm::MediaShmRing;
use ultron_connector::json::{json_escape, json_num};
use ultron_connector::lifecycle::{OrganFsm, OrganState};
use ultron_connector::negotiation::ThermalTier;
use ultron_connector::registry::{Provenance6Q, SenseIdentity, TriggerWhy};
use ultron_connector::sensory_bridge::{ObservationDraft, build_observe_json};
use ultron_connector::time_sync::TimeSync;
use ultron_connector::transport::ConnectorTransport;
use ultron_connector::wire::{MsgType, now_unix_ns};

/// Shared handle linking a single organ to its owning Connector nervous system.
pub struct OrganBridgeLink {
    pub identity: SenseIdentity,
    pub organ_id: String,
    pub owner_tag: String,
    pub consent: ConsentMatrix,
    pub fsm: OrganFsm,
    pub time_sync: TimeSync,
    pub media_ring: Option<Arc<MediaShmRing>>,
    pub seq: AtomicU64,
    pub dropped_frames: AtomicU64,
    pub ignored_count: AtomicU64,
    pub active_ep: String,
    pub thermal_tier: ThermalTier,
}

impl OrganBridgeLink {
    pub fn new(
        identity: SenseIdentity,
        organ_id: impl Into<String>,
        owner_tag: impl Into<String>,
        consent: ConsentMatrix,
        media_ring: Option<Arc<MediaShmRing>>,
        active_ep: impl Into<String>,
    ) -> Self {
        let now_ms = now_unix_ns() / 1_000_000;
        let mut fsm = OrganFsm::new(now_ms);
        fsm.transition(OrganState::Discovered, "organ_init", now_ms, false)
            .expect("valid init transition");
        fsm.transition(OrganState::Initializing, "organ_init", now_ms, false)
            .expect("valid init transition");
        fsm.transition(OrganState::Ready, "organ_ready", now_ms, false)
            .expect("valid ready transition");
        Self {
            identity,
            organ_id: organ_id.into(),
            owner_tag: owner_tag.into(),
            consent,
            fsm,
            time_sync: TimeSync::new(),
            media_ring,
            seq: AtomicU64::new(0),
            dropped_frames: AtomicU64::new(0),
            ignored_count: AtomicU64::new(0),
            active_ep: active_ep.into(),
            thermal_tier: ThermalTier::Normal,
        }
    }

    pub fn coupling_now(&self, signals: &IntraBodySignals) -> CouplingDirectives {
        evaluate_coupling(signals)
    }

    pub fn check_capture_consent(
        &self,
        capability: CapabilityKey,
        active_window_title: Option<&str>,
    ) -> PrivacyCheck {
        self.check_capture_consent_in_context(
            capability,
            self.identity.context,
            active_window_title,
        )
    }

    pub fn check_capture_consent_in_context(
        &self,
        capability: CapabilityKey,
        context: ultron_connector::registry::SenseContext,
        active_window_title: Option<&str>,
    ) -> PrivacyCheck {
        self.consent
            .check_capture(capability, context, active_window_title)
    }

    /// Publishes raw media bytes onto the local in-process media ring ONLY after enforcing
    /// consent/privacy in the live context (never comment-only honor system!).
    pub fn publish_raw_media(
        &self,
        capability: CapabilityKey,
        context: ultron_connector::registry::SenseContext,
        active_window_title: Option<&str>,
        msg_type: MsgType,
        stream_id: u32,
        capture_unix_ns: u64,
        payload: &[u8],
    ) -> Result<Option<u64>, String> {
        match self.check_capture_consent_in_context(capability, context, active_window_title) {
            PrivacyCheck::Permitted => {}
            PrivacyCheck::Masked { reason, .. } | PrivacyCheck::Denied { reason } => {
                return Err(format!("media ring write blocked by privacy/consent: {}", reason));
            }
        }
        let Some(ref ring) = self.media_ring else {
            return Ok(None);
        };
        let seq = self.seq.fetch_add(1, Ordering::AcqRel) + 1;
        ring.publish_frame(
            &self.owner_tag,
            msg_type,
            0,
            stream_id,
            seq,
            capture_unix_ns,
            payload,
        )
        .map(Some)
    }

    /// Encodes a redacted, 6-question-provenance-stamped observation JSON through Connector.
    pub fn build_observation(
        &self,
        entity_key: impl Into<String>,
        channel: impl Into<String>,
        capability: CapabilityKey,
        active_window_title: Option<String>,
        capture_unix_ns: u64,
        confidence: Option<f64>,
        why: TriggerWhy,
        how_link: impl Into<String>,
        features_json: String,
        priority_critical: bool,
    ) -> Result<String, String> {
        let now_ns = now_unix_ns();
        let latency_ms = self.time_sync.delivery_latency_ms(capture_unix_ns, now_ns);
        build_observe_json(
            &self.identity,
            &self.consent,
            self.time_sync.last_server_tick,
            &ObservationDraft {
                entity_key: entity_key.into(),
                channel: channel.into(),
                capability,
                active_window_title,
                capture_unix_ns,
                delivery_latency_ms: latency_ms,
                confidence,
                why,
                how_link: how_link.into(),
                features_json,
                priority_critical,
            },
        )
    }

    /// Honest absent-signal report carrying full identity + 6-Q provenance + `entity_id`.
    pub fn build_absent_observation(
        &self,
        entity_key: &str,
        channel: &str,
        capability: CapabilityKey,
        channel_health: &str,
        reason: &str,
        how_link: &str,
        capture_unix_ns: u64,
        priority_critical: bool,
    ) -> String {
        let now_ns = now_unix_ns();
        let latency_ms = self.time_sync.delivery_latency_ms(capture_unix_ns, now_ns);
        let prov = Provenance6Q {
            who: self.identity.owner.as_tag(),
            what: capability.as_str().to_string(),
            where_ref: format!("{}::{}", self.identity.body_id, channel),
            when_unix_ns: capture_unix_ns,
            when_server_tick: self.time_sync.last_server_tick,
            why: TriggerWhy::PeriodicDiff,
            how_link: how_link.to_string(),
        };
        let prio = if priority_critical { "critical" } else { "normal" };
        format!(
            "{{\"body_id\":{},\"owner\":{},\"context\":{},\"session_id\":{},\"connector_instance_id\":{},\"entity_id\":{},\"entity_key\":{},\"channel\":{},\"channel_health\":{},\"priority\":{},\"payload_type\":\"absent_signal\",\"reason\":{},\"absent_reason\":{},\"capture_clock\":{},\"capture_unix_ns\":{},\"delivery_latency_estimate\":{},\"delivery_latency_ms\":{},\"confidence\":null,\"provenance\":{}}}",
            json_escape(&self.identity.body_id),
            json_escape(&self.identity.owner.as_tag()),
            json_escape(self.identity.context.as_str()),
            json_escape(&self.identity.session_id),
            json_escape(&self.identity.connector_instance_id),
            json_escape(entity_key),
            json_escape(entity_key),
            json_escape(channel),
            json_escape(channel_health),
            json_escape(prio),
            json_escape(reason),
            json_escape(reason),
            self.time_sync.last_server_tick,
            capture_unix_ns,
            latency_ms.round() as u64,
            json_num(latency_ms),
            prov.to_json(),
        )
    }

    pub fn send_observation(
        &self,
        transport: &dyn ConnectorTransport,
        obs_json: &str,
    ) -> Result<u16, String> {
        let resp = transport.post_json("/observe", obs_json)?;
        Ok(resp.status)
    }

    pub fn telemetry(
        &self,
        focus_region: Option<String>,
        noise_floor_db: Option<f64>,
        actual_fps: f64,
        target_fps: f64,
    ) -> OrganTelemetrySnapshot {
        OrganTelemetrySnapshot {
            organ_id: self.organ_id.clone(),
            focus_region,
            ignored_count: self.ignored_count.load(Ordering::Relaxed),
            noise_floor_db,
            fatigue_score: 0.0,
            actual_fps,
            target_fps,
            calibration_drift: None,
            thermal_tier: self.thermal_tier.as_str().to_string(),
            rtt_ms: self.time_sync.last_rtt_ms,
            dropped_frames: self.dropped_frames.load(Ordering::Relaxed),
            active_ep: self.active_ep.clone(),
            fsm_state: self.fsm.state().as_str().to_string(),
        }
    }
}
