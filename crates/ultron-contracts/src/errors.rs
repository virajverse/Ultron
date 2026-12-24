//! Explicit typed errors and mandatory health-fault signals.
//! Zero silent swallows allowed (`Law 15`: error is information, never failure to hide).

use alloc::string::String;

use crate::ids::MonotonicTick;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FaultSeverity {
    Warning,
    Degraded,
    Critical,
}

/// Fault event routed strictly to `HealthSinkPort` so zero failure telemetry goes unread.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HealthFault {
    pub subsystem: String,
    pub severity: FaultSeverity,
    pub code: String,
    pub detail: String,
    pub tick: MonotonicTick,
}

/// Explicit kernel error returned instead of silently coercing to defaults or panicking.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KernelError {
    InvalidReliability(String),
    MissingProvenance(String),
    IllegalEpistemicTransition(String),
    TierOneConstraintViolation(String),
    UnknownEntity(String),
    UnknownGoal(String),
    UnknownIntent(String),
    DuplicateId(String),
    InvalidEventReplay(String),
    IdentityDriftBlocked(String),
    SelfIdMismatch { expected: String, found: String },
    EmptyInput(String),
    PortFailure(String),
}
