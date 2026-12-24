//! Pure hexagonal Port traits implemented strictly outside the Brain (`docs/05 §1`).

use alloc::string::String;
use alloc::vec::Vec;

use crate::envelopes::{
    ActionIntent, ActionOutcomeReport, CapabilityAdvertisement, LanguageInboundCandidate,
    LanguageOutboundSpec, ObservationEnvelope,
};
use crate::errors::HealthFault;
use crate::events::StampedEvent;
use crate::ids::CausalSeq;

/// Explicit error returned by an outer port adapter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortError {
    pub adapter: String,
    pub detail: String,
}

/// Outer durable append-only Event Log port (`Law 12` — single source of truth).
pub trait EventLogPort {
    fn append(&mut self, event: &StampedEvent) -> Result<(), PortError>;
    fn replay_from(&self, from_seq: CausalSeq) -> Result<Vec<StampedEvent>, PortError>;
}

/// Outer replaceable Body boundary port (`docs/05 §2`).
pub trait BodyBoundaryPort {
    fn poll_capabilities(&mut self) -> Result<Vec<CapabilityAdvertisement>, PortError>;
    fn poll_observations(&mut self) -> Result<Vec<ObservationEnvelope>, PortError>;
    fn poll_outcomes(&mut self) -> Result<Vec<ActionOutcomeReport>, PortError>;
    fn dispatch_intent(&mut self, intent: &ActionIntent) -> Result<(), PortError>;
}

/// Mandatory fault & degradation sink (zero unread failure telemetry!).
pub trait HealthSinkPort {
    fn report_fault(&mut self, fault: &HealthFault);
}

/// Outer replaceable Language codec port (`docs/04 §5`).
/// Translates surface symbols only; never holds beliefs, goals, or decision authority.
pub trait LanguageCodecPort {
    fn decode_inbound(
        &self,
        obs: &ObservationEnvelope,
        surface_text: &str,
    ) -> Result<LanguageInboundCandidate, PortError>;

    fn encode_outbound(&self, spec: &LanguageOutboundSpec) -> Result<alloc::string::String, PortError>;
}
