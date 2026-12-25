//! Sense Registry, Universal Identity, 6-Question Provenance & 11 Declarative Body Profiles
//! (`docs/07 §4.1`).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use ultron_contracts::Sha256;

use crate::json::{JsonVal, json_escape, parse_json};
use crate::wire::{encode_hex_lower, now_unix_ns};

static INSTANCE_SEQ: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HardwareFingerprint {
    pub vendor: String,
    pub product: String,
    pub serial: String,
    pub body_type: String,
    pub capabilities_root: String,
}

impl HardwareFingerprint {
    /// Deterministic immutable `body_id` from `SHA-256(vendor|product|serial|body_type|cap_root)`.
    /// Returns `None` when serial is hidden/empty so caller can persist a random UUID fallback.
    pub fn derive_body_id(&self) -> Option<String> {
        if self.serial.trim().is_empty() {
            return None;
        }
        let mut h = Sha256::new();
        for part in [
            self.vendor.trim(),
            self.product.trim(),
            self.serial.trim(),
            self.body_type.trim(),
            self.capabilities_root.trim(),
        ] {
            h.update(part.as_bytes());
            h.update(b"|");
        }
        let digest = h.finalize();
        Some(format!("body_{}", &encode_hex_lower(&digest)[..16]))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SenseOwner {
    SelfOwned,
    User(String),
    Org(String),
    Public,
}

impl SenseOwner {
    pub fn as_tag(&self) -> String {
        match self {
            Self::SelfOwned => "self".to_string(),
            Self::User(u) => format!("user:{}", u),
            Self::Org(o) => format!("org:{}", o),
            Self::Public => "public".to_string(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SenseContext {
    Bedroom,
    Office,
    Public,
    Transit,
    Industrial,
    Payment,
    Simulation,
}

impl SenseContext {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Bedroom => "bedroom",
            Self::Office => "office",
            Self::Public => "public",
            Self::Transit => "transit",
            Self::Industrial => "industrial",
            Self::Payment => "payment",
            Self::Simulation => "simulation",
        }
    }

    pub fn is_privacy_sensitive(self) -> bool {
        matches!(self, Self::Payment | Self::Bedroom)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SenseIdentity {
    pub body_id: String,
    pub owner: SenseOwner,
    pub context: SenseContext,
    pub location: Option<String>,
    pub session_id: String,
    pub connector_instance_id: String,
}

impl SenseIdentity {
    pub fn new(
        body_id: impl Into<String>,
        owner: SenseOwner,
        context: SenseContext,
        location: Option<String>,
    ) -> Self {
        let seq = INSTANCE_SEQ.fetch_add(1, Ordering::Relaxed);
        let ts = now_unix_ns();
        let pid = std::process::id();
        Self {
            body_id: body_id.into(),
            owner,
            context,
            location,
            session_id: format!("sess_{}_{}_{}", pid, seq, ts),
            connector_instance_id: format!("conn_{}_{}", pid, seq),
        }
    }

    pub fn rotate_session(&mut self) {
        let seq = INSTANCE_SEQ.fetch_add(1, Ordering::Relaxed);
        self.session_id = format!("sess_{}_{}_{}", std::process::id(), seq, now_unix_ns());
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TriggerWhy {
    PeriodicDiff,
    MotionSalience,
    WakeWord,
    GoalProbe,
    SafetyReflex,
    Hotplug,
}

impl TriggerWhy {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PeriodicDiff => "periodic_diff",
            Self::MotionSalience => "motion_salience",
            Self::WakeWord => "wake_word",
            Self::GoalProbe => "goal_probe",
            Self::SafetyReflex => "safety_reflex",
            Self::Hotplug => "hotplug",
        }
    }
}

/// 6-Question Provenance attached on every outbound observation envelope.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Provenance6Q {
    pub who: String,
    pub what: String,
    pub where_ref: String,
    pub when_unix_ns: u64,
    pub when_server_tick: u64,
    pub why: TriggerWhy,
    pub how_link: String,
}

impl Provenance6Q {
    pub fn to_json(&self) -> String {
        format!(
            "{{\"who\":{},\"what\":{},\"where\":{},\"when_unix_ns\":{},\"when_server_tick\":{},\"why\":{},\"how\":{}}}",
            json_escape(&self.who),
            json_escape(&self.what),
            json_escape(&self.where_ref),
            self.when_unix_ns,
            self.when_server_tick,
            json_escape(self.why.as_str()),
            json_escape(&self.how_link),
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Sensor,
    Actuator,
    SensorActuator,
}

/// Strict hierarchy node: `Body -> Organ -> Driver -> Adapter -> Sensor/Actuator`.
#[derive(Clone, Debug, PartialEq)]
pub struct RegisteredEndpoint {
    pub body_id: String,
    pub organ_id: String,
    pub driver_id: String,
    pub adapter_id: String,
    pub endpoint_id: String,
    pub channel_name: String,
    pub frame_id: String,
    pub kind: NodeKind,
    pub link_type: String,
    pub nominal_reliability: Option<f64>,
    pub online: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ThermalLimitsC {
    pub warm: f64,
    pub hot: f64,
    pub critical: f64,
    pub emergency: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BodyProfile {
    pub profile_id: String,
    pub expected_organs: Vec<String>,
    pub default_channels: Vec<String>,
    pub default_primitives: Vec<String>,
    pub power_profile: String,
    pub thermal_limits_c: ThermalLimitsC,
    pub max_fps_by_tier: BTreeMap<String, u32>,
    pub default_context: String,
    pub auth_mode: String,
    pub consent_defaults: BTreeMap<String, String>,
}

impl BodyProfile {
    pub fn load_from_path(path: impl AsRef<Path>) -> Result<Self, String> {
        let text = fs::read_to_string(path.as_ref())
            .map_err(|e| format!("read profile '{}' failed: {}", path.as_ref().display(), e))?;
        Self::from_json(&text)
    }

    pub fn from_json(text: &str) -> Result<Self, String> {
        let v = parse_json(text)?;
        let o = v.as_obj().ok_or("BodyProfile must be object")?;
        let str_vec = |key: &str| -> Vec<String> {
            o.get(key)
                .and_then(JsonVal::as_arr)
                .map(|a| {
                    a.iter()
                        .filter_map(JsonVal::as_str)
                        .map(|s| s.to_string())
                        .collect()
                })
                .unwrap_or_default()
        };
        let t = o
            .get("thermal_limits_c")
            .and_then(JsonVal::as_obj)
            .ok_or("missing thermal_limits_c")?;
        let thermal_limits_c = ThermalLimitsC {
            warm: t
                .get("warm")
                .and_then(JsonVal::as_f64)
                .ok_or("missing thermal_limits_c.warm")?,
            hot: t
                .get("hot")
                .and_then(JsonVal::as_f64)
                .ok_or("missing thermal_limits_c.hot")?,
            critical: t
                .get("critical")
                .and_then(JsonVal::as_f64)
                .ok_or("missing thermal_limits_c.critical")?,
            emergency: t
                .get("emergency")
                .and_then(JsonVal::as_f64)
                .ok_or("missing thermal_limits_c.emergency")?,
        };
        let mut max_fps_by_tier = BTreeMap::new();
        if let Some(m) = o.get("max_fps_by_tier").and_then(JsonVal::as_obj) {
            for (k, val) in m {
                if let Some(f) = val.as_u64() {
                    max_fps_by_tier.insert(k.clone(), f as u32);
                }
            }
        }
        let mut consent_defaults = BTreeMap::new();
        if let Some(m) = o.get("consent_defaults").and_then(JsonVal::as_obj) {
            for (k, val) in m {
                if let Some(s) = val.as_str() {
                    consent_defaults.insert(k.clone(), s.to_string());
                }
            }
        }
        Ok(Self {
            profile_id: o
                .get("profile_id")
                .and_then(JsonVal::as_str)
                .ok_or("missing profile_id")?
                .to_string(),
            expected_organs: str_vec("expected_organs"),
            default_channels: str_vec("default_channels"),
            default_primitives: str_vec("default_primitives"),
            power_profile: o
                .get("power_profile")
                .and_then(JsonVal::as_str)
                .unwrap_or("balanced")
                .to_string(),
            thermal_limits_c,
            max_fps_by_tier,
            default_context: o
                .get("default_context")
                .and_then(JsonVal::as_str)
                .ok_or("missing default_context")?
                .to_string(),
            auth_mode: o
                .get("auth_mode")
                .and_then(JsonVal::as_str)
                .ok_or("missing auth_mode")?
                .to_string(),
            consent_defaults,
        })
    }
}

/// Canonical Connector registry enforcing qualified `(body_id, organ_id, endpoint_id)` keys.
#[derive(Clone, Debug, Default)]
pub struct SenseRegistry {
    pub bodies: BTreeMap<String, SenseIdentity>,
    pub endpoints: BTreeMap<String, RegisteredEndpoint>,
}

impl SenseRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_body(&mut self, identity: SenseIdentity) {
        self.bodies.insert(identity.body_id.clone(), identity);
    }

    pub fn register_endpoint(&mut self, ep: RegisteredEndpoint) -> Result<(), String> {
        if !self.bodies.contains_key(&ep.body_id) {
            return Err(format!("unknown body '{}' for endpoint '{}'", ep.body_id, ep.endpoint_id));
        }
        let qkey = format!("{}::{}::{}", ep.body_id, ep.organ_id, ep.endpoint_id);
        self.endpoints.insert(qkey, ep);
        Ok(())
    }

    pub fn set_endpoint_online(&mut self, body_id: &str, organ_id: &str, endpoint_id: &str, online: bool) -> bool {
        let qkey = format!("{}::{}::{}", body_id, organ_id, endpoint_id);
        if let Some(ep) = self.endpoints.get_mut(&qkey) {
            ep.online = online;
            true
        } else {
            false
        }
    }

    pub fn set_organ_online(&mut self, body_id: &str, organ_id: &str, online: bool) -> usize {
        let mut count = 0;
        for ep in self.endpoints.values_mut() {
            if ep.body_id == body_id && ep.organ_id == organ_id {
                ep.online = online;
                count += 1;
            }
        }
        count
    }

    pub fn qualified_channels_for_body(&self, body_id: &str) -> Vec<&RegisteredEndpoint> {
        self.endpoints
            .values()
            .filter(|e| e.body_id == body_id)
            .collect()
    }
}
