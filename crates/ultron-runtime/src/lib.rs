//! Outer-ring continuous runtime host and minimal zero-dep HTTP/JSON gateway for ULTRON.
//!
//! Wires pure `#![no_std]` `BrainKernel` (`ultron-core`) directly to `PersistentBrainStore`
//! (`ultron-store`) and `HealthSinkPort` (`ultron-contracts`).
//! - Zero external crates (`std` only), `#![forbid(unsafe_code)]`.
//! - Optional Bearer token auth (`ULTRON_API_TOKEN`) checked in constant time.
//! - Default bind address: `127.0.0.1:7979` (configurable via `--bind` or `ULTRON_BIND`).

#![forbid(unsafe_code)]

pub mod json;

use std::collections::{BTreeMap, VecDeque};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ultron_contracts::{
    ActuationPrimitive, BodyHealth, BodyId, CapabilityAdvertisement, ChannelHealth,
    DynamicTelemetry, EntityId, EpistemicStatus, EpistemicValue, FeatureValue, HealthFault,
    HealthSinkPort, ModalitySpec, MonotonicTick, ObservationEnvelope, ObservationId, PortError,
    ProvenanceId, Reliability, ReliabilityOrUnknown, ReversibilityClass, SelfId, SignalPayload,
    ct_eq_bytes,
};
use ultron_core::{BrainKernel, InnatePriors};
use ultron_store::{PersistentBrainStore, RecoveryReport};

use crate::json::{JsonVal, json_escape, parse_json};

pub const DEFAULT_BIND_ADDR: &str = "127.0.0.1:7979";
pub const MAX_HTTP_BODY_BYTES: usize = 1024 * 1024;
const MAX_RECENT_FAULTS: usize = 128;

/// Bounded outer-ring `HealthSinkPort` retaining recent structured faults.
#[derive(Clone, Debug, Default)]
pub struct RingHealthSink {
    faults: VecDeque<HealthFault>,
}

impl RingHealthSink {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn recent(&self) -> Vec<HealthFault> {
        self.faults.iter().cloned().collect()
    }

    pub fn len(&self) -> usize {
        self.faults.len()
    }

    pub fn is_empty(&self) -> bool {
        self.faults.is_empty()
    }
}

impl HealthSinkPort for RingHealthSink {
    fn report_fault(&mut self, fault: &HealthFault) {
        if self.faults.len() >= MAX_RECENT_FAULTS {
            self.faults.pop_front();
        }
        self.faults.push_back(fault.clone());
    }
}

/// Live runtime owning `BrainKernel`, durable `PersistentBrainStore`, and `RingHealthSink`.
pub struct UltronRuntime {
    priors: InnatePriors,
    brain: BrainKernel,
    store: PersistentBrainStore,
    health: RingHealthSink,
    recovery_report: RecoveryReport,
    obs_counter: u64,
}

impl UltronRuntime {
    /// Opens an existing durable store directory (restoring `BrainKernel` from snapshot + WAL)
    /// or initializes a clean Day-0 genesis Brain and persists `SelfInitialized`.
    pub fn open_or_genesis(
        data_dir: impl AsRef<Path>,
        self_id: SelfId,
        priors: InnatePriors,
    ) -> Result<Self, PortError> {
        let (mut store, recovery_report) = PersistentBrainStore::open(data_dir)?;
        let mut health = RingHealthSink::new();
        for f in store.recovery_faults(MonotonicTick::ZERO) {
            health.report_fault(&f);
        }

        let has_existing =
            store.snapshot_path().exists() || !store.wal().is_empty();
        let brain = if has_existing {
            let (restored, _events) = store.restore_brain(priors.clone())?;
            restored
        } else {
            let (genesis_brain, ev0) = BrainKernel::genesis(self_id, priors.clone())
                .map_err(|e| rt_err(format!("genesis failed: {:?}", e)))?;
            store.append_batch(std::slice::from_ref(&ev0))?;
            genesis_brain
        };

        Ok(Self {
            priors,
            brain,
            store,
            health,
            recovery_report,
            obs_counter: 0,
        })
    }

    pub fn brain(&self) -> &BrainKernel {
        &self.brain
    }

    pub fn health(&self) -> &RingHealthSink {
        &self.health
    }

    pub fn recovery_report(&self) -> &RecoveryReport {
        &self.recovery_report
    }

    pub fn health_json(&self) -> String {
        let snap = self.brain.world_snapshot();
        let last_seq = self.store.wal().last_seq().map(|s| s.0).unwrap_or(0);
        format!(
            "{{\"status\":\"ok\",\"self_id\":{},\"tick\":{},\"wal_events\":{},\"last_wal_seq\":{},\"state_digest\":{},\"entities\":{},\"bodies\":{},\"open_contradictions\":{},\"high_stakes_pause\":{},\"fault_count\":{},\"corrupt_tail_recovered\":{}}}",
            json_escape(self.brain.self_id().as_str()),
            self.brain.last_tick().0,
            self.store.wal().len(),
            last_seq,
            json_escape(&self.brain.state_digest_hex()),
            snap.entities.len(),
            snap.bodies.len(),
            snap.open_contradiction_count(),
            snap.has_high_stakes_pause(),
            self.health.len(),
            self.recovery_report.corrupt_tail_detected
        )
    }

    pub fn state_json(&self) -> String {
        let snap = self.brain.world_snapshot();
        let goals = self.brain.goals().active_summaries();
        let goal_json: Vec<String> = goals
            .iter()
            .map(|(gid, sum)| {
                format!(
                    "{{\"id\":{},\"summary\":{}}}",
                    json_escape(gid.as_str()),
                    json_escape(sum)
                )
            })
            .collect();
        let body_json: Vec<String> = snap
            .bodies
            .values()
            .map(|b| {
                let chs: Vec<String> = b.modalities.iter().map(|c| json_escape(c)).collect();
                let prs: Vec<String> = b.primitives.iter().map(|p| json_escape(p)).collect();
                format!(
                    "{{\"body_id\":{},\"trust_tier\":{},\"channels\":[{}],\"primitives\":[{}]}}",
                    json_escape(b.body_id.as_str()),
                    b.trust_tier.get(),
                    chs.join(","),
                    prs.join(",")
                )
            })
            .collect();
        let fault_json: Vec<String> = self
            .health
            .recent()
            .iter()
            .map(|f| {
                format!(
                    "{{\"subsystem\":{},\"code\":{},\"detail\":{},\"tick\":{}}}",
                    json_escape(&f.subsystem),
                    json_escape(&f.code),
                    json_escape(&f.detail),
                    f.tick.0
                )
            })
            .collect();
        format!(
            "{{\"self_id\":{},\"tick\":{},\"state_digest\":{},\"entities\":{},\"relations\":{},\"episodes\":{},\"pending_intents\":{},\"concept_observations\":{},\"open_contradictions\":{},\"active_goals\":[{}],\"bodies\":[{}],\"recent_faults\":[{}]}}",
            json_escape(self.brain.self_id().as_str()),
            self.brain.last_tick().0,
            json_escape(&self.brain.state_digest_hex()),
            snap.entities.len(),
            snap.relations.len(),
            self.brain.memory().all().len(),
            self.brain.pending_intent_count(),
            self.brain.concepts().observations_seen(),
            snap.open_contradiction_count(),
            goal_json.join(","),
            body_json.join(","),
            fault_json.join(",")
        )
    }

    pub fn handle_capability_json(&mut self, body: &str) -> Result<String, (u16, String)> {
        let val = parse_json(body).map_err(|e| (400, e))?;
        let obj = val.as_obj().ok_or((400, "JSON body must be an object".to_string()))?;

        let body_id = obj
            .get("body_id")
            .and_then(JsonVal::as_str)
            .filter(|s| !s.is_empty())
            .ok_or((400, "missing non-empty 'body_id'".to_string()))?;
        let origin_label = obj
            .get("origin_label")
            .and_then(JsonVal::as_str)
            .unwrap_or(body_id);
        let trust_raw = obj.get("trust_tier").and_then(JsonVal::as_f64).unwrap_or(0.8);
        let trust = Reliability::new(trust_raw)
            .map_err(|_| (400, format!("invalid 'trust_tier': {}", trust_raw)))?;

        let channels = obj
            .get("channels")
            .and_then(JsonVal::as_arr)
            .map(|arr| {
                arr.iter()
                    .filter_map(JsonVal::as_str)
                    .map(|c| ModalitySpec {
                        channel_name: c.to_string(),
                        reference_frame: "default".to_string(),
                        nominal_reliability: ReliabilityOrUnknown::Calibrated(trust),
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let primitives = obj
            .get("primitives")
            .and_then(JsonVal::as_arr)
            .map(|arr| {
                arr.iter()
                    .filter_map(JsonVal::as_str)
                    .map(|p| ActuationPrimitive {
                        primitive_name: p.to_string(),
                        reversibility: ReversibilityClass::Reversible,
                        constraint_tags: Vec::new(),
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();

        let tick = MonotonicTick(self.brain.last_tick().0.saturating_add(1));
        let ad = CapabilityAdvertisement {
            body_identity: BodyId::new(body_id),
            origin_label: origin_label.to_string(),
            trust_tier: trust,
            modalities_observed: channels,
            actuation_primitives: primitives,
            dynamic_telemetry: DynamicTelemetry {
                health: BodyHealth::Ready,
                latency_ticks_estimate: Some(1),
                load_ratio: ReliabilityOrUnknown::Unknown,
                energy_ratio: ReliabilityOrUnknown::Unknown,
                active_faults: Vec::new(),
                reported_at: tick,
            },
        };
        let ev = self.brain.ingest_capability(tick, &ad);
        self.store
            .append_batch(std::slice::from_ref(&ev))
            .map_err(|e| (500, e.detail))?;
        Ok(format!(
            "{{\"ok\":true,\"body_id\":{},\"seq\":{},\"tick\":{},\"state_digest\":{}}}",
            json_escape(body_id),
            ev.seq.0,
            ev.tick.0,
            json_escape(&self.brain.state_digest_hex())
        ))
    }

    pub fn handle_observe_json(&mut self, body: &str) -> Result<String, (u16, String)> {
        let val = parse_json(body).map_err(|e| (400, e))?;
        let obj = val.as_obj().ok_or((400, "JSON body must be an object".to_string()))?;

        let body_id = obj
            .get("body_id")
            .and_then(JsonVal::as_str)
            .filter(|s| !s.is_empty())
            .ok_or((400, "missing non-empty 'body_id'".to_string()))?;
        let channel = obj
            .get("channel")
            .and_then(JsonVal::as_str)
            .filter(|s| !s.is_empty())
            .ok_or((400, "missing non-empty 'channel'".to_string()))?;
        let entity_hint = obj
            .get("entity_id")
            .and_then(JsonVal::as_str)
            .filter(|s| !s.is_empty())
            .map(EntityId::new);

        let tick_val = match obj.get("tick").and_then(JsonVal::as_f64) {
            Some(t) if t >= 0.0 && t.is_finite() => {
                (t as u64).max(self.brain.last_tick().0.saturating_add(1))
            }
            _ => self.brain.last_tick().0.saturating_add(1),
        };
        let tick = MonotonicTick(tick_val);

        self.obs_counter = self.obs_counter.saturating_add(1);
        let obs_id = obj
            .get("observation_id")
            .and_then(JsonVal::as_str)
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("obs-{}", self.obs_counter));

        let conf = match obj.get("confidence") {
            Some(JsonVal::Null) | None => ReliabilityOrUnknown::Unknown,
            Some(JsonVal::Num(n)) => ReliabilityOrUnknown::Calibrated(
                Reliability::new(*n)
                    .map_err(|_| (400, format!("invalid 'confidence': {}", n)))?,
            ),
            Some(_) => return Err((400, "'confidence' must be a number or null".to_string())),
        };
        let feat_conf = conf.calibrated().unwrap_or(Reliability::ONE);

        let mut features = BTreeMap::new();
        if let Some(fmap) = obj.get("features").and_then(JsonVal::as_obj) {
            for (k, v) in fmap {
                let ev = match v {
                    JsonVal::Null => EpistemicValue::Unknown,
                    JsonVal::Bool(b) => EpistemicValue::known(
                        FeatureValue::Bool(*b),
                        EpistemicStatus::Observed,
                        feat_conf,
                        ProvenanceId::new(obs_id.as_str()),
                        tick,
                    )
                    .map_err(|_| (400, format!("invalid feature '{}'", k)))?,
                    JsonVal::Num(n) => EpistemicValue::known(
                        FeatureValue::Num(*n),
                        EpistemicStatus::Observed,
                        feat_conf,
                        ProvenanceId::new(obs_id.as_str()),
                        tick,
                    )
                    .map_err(|_| (400, format!("invalid feature '{}'", k)))?,
                    JsonVal::Str(s) => EpistemicValue::known(
                        FeatureValue::Cat(s.clone()),
                        EpistemicStatus::Observed,
                        feat_conf,
                        ProvenanceId::new(obs_id.as_str()),
                        tick,
                    )
                    .map_err(|_| (400, format!("invalid feature '{}'", k)))?,
                    _ => {
                        return Err((
                            400,
                            format!("feature '{}' must be bool, number, string, or null", k),
                        ));
                    }
                };
                features.insert(k.clone(), ev);
            }
        }

        let obs = ObservationEnvelope {
            observation_id: ObservationId::new(obs_id),
            body_identity: BodyId::new(body_id),
            modality_channel: channel.to_string(),
            monotonic_capture_clock: tick,
            delivery_latency_estimate: 0,
            raw_difference_payload: SignalPayload::StructuredFeatures {
                entity_hint,
                features,
            },
            measurement_confidence: conf,
            channel_health: ChannelHealth::Ok,
        };

        let (out, _, _) = self
            .brain
            .step(tick, &[obs], &[], &[], false)
            .map_err(|e| (500, format!("step failed: {:?}", e)))?;
        self.store
            .append_batch(&out.emitted_events)
            .map_err(|e| (500, e.detail))?;
        for f in &out.faults {
            self.health.report_fault(f);
        }

        Ok(format!(
            "{{\"ok\":true,\"tick\":{},\"emitted_events\":{},\"outbound_intents\":{},\"faults\":{},\"awareness_mode\":{},\"state_digest\":{}}}",
            tick.0,
            out.emitted_events.len(),
            out.outbound_intents.len(),
            out.faults.len(),
            json_escape(&format!("{:?}", out.conscious_state.mode)),
            json_escape(&self.brain.state_digest_hex())
        ))
    }

    pub fn handle_silent_step(&mut self) -> Result<String, (u16, String)> {
        let tick = MonotonicTick(self.brain.last_tick().0.saturating_add(1));
        let (out, _, _) = self
            .brain
            .step(tick, &[], &[], &[], false)
            .map_err(|e| (500, format!("step failed: {:?}", e)))?;
        self.store
            .append_batch(&out.emitted_events)
            .map_err(|e| (500, e.detail))?;
        for f in &out.faults {
            self.health.report_fault(f);
        }
        Ok(format!(
            "{{\"ok\":true,\"tick\":{},\"emitted_events\":{},\"faults\":{},\"awareness_mode\":{},\"state_digest\":{}}}",
            tick.0,
            out.emitted_events.len(),
            out.faults.len(),
            json_escape(&format!("{:?}", out.conscious_state.mode)),
            json_escape(&self.brain.state_digest_hex())
        ))
    }

    pub fn handle_checkpoint(&mut self) -> Result<String, (u16, String)> {
        let snap = self
            .store
            .save_snapshot_and_compact(&self.priors, &self.brain)
            .map_err(|e| (500, e.detail))?;
        Ok(format!(
            "{{\"ok\":true,\"created_at_seq\":{},\"created_at_tick\":{},\"state_digest\":{}}}",
            snap.created_at_seq.0,
            snap.created_at_tick.0,
            json_escape(&snap.state_digest_hex)
        ))
    }
}

/// Runs the blocking HTTP/1.1 JSON server on `listener`, optionally requiring
/// `Authorization: Bearer <api_token>` on mutating/state endpoints.
pub fn serve_listener(
    listener: TcpListener,
    runtime: Arc<Mutex<UltronRuntime>>,
    api_token: Option<String>,
) -> std::io::Result<()> {
    for stream_res in listener.incoming() {
        let Ok(stream) = stream_res else {
            continue;
        };
        let rt = Arc::clone(&runtime);
        let tok = api_token.clone();
        let _ = std::thread::spawn(move || {
            let _ = handle_connection(stream, &rt, tok.as_deref());
        });
    }
    Ok(())
}

/// Handles one HTTP/1.1 request/response cycle safely with strict body limits & timeouts.
pub fn handle_connection(
    mut stream: TcpStream,
    runtime: &Arc<Mutex<UltronRuntime>>,
    api_token: Option<&str>,
) -> std::io::Result<()> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));

    let (method, raw_path, headers, body) = match read_http_request(&mut stream) {
        Ok(r) => r,
        Err((status, msg)) => {
            return write_json_response(
                &mut stream,
                status,
                &format!("{{\"error\":{}}}", json_escape(&msg)),
            );
        }
    };
    let path = raw_path.split('?').next().unwrap_or(&raw_path);

    if method == "GET" && path == "/health" {
        let json = match runtime.lock() {
            Ok(rt) => rt.health_json(),
            Err(_) => {
                return write_json_response(
                    &mut stream,
                    500,
                    "{\"error\":\"runtime lock poisoned\"}",
                );
            }
        };
        return write_json_response(&mut stream, 200, &json);
    }

    if let Some(expected) = api_token {
        let provided = headers
            .get("authorization")
            .and_then(|v| v.strip_prefix("Bearer "))
            .unwrap_or("");
        if !ct_eq_bytes(expected.as_bytes(), provided.as_bytes()) {
            return write_json_response(&mut stream, 401, "{\"error\":\"unauthorized\"}");
        }
    }

    let mut rt = match runtime.lock() {
        Ok(g) => g,
        Err(_) => {
            return write_json_response(
                &mut stream,
                500,
                "{\"error\":\"runtime lock poisoned\"}",
            );
        }
    };

    let (status, json) = match (method.as_str(), path) {
        ("GET", "/state") => (200, rt.state_json()),
        ("POST", "/capability") => match rt.handle_capability_json(&body) {
            Ok(s) => (200, s),
            Err((code, msg)) => (code, format!("{{\"error\":{}}}", json_escape(&msg))),
        },
        ("POST", "/observe") => match rt.handle_observe_json(&body) {
            Ok(s) => (200, s),
            Err((code, msg)) => (code, format!("{{\"error\":{}}}", json_escape(&msg))),
        },
        ("POST", "/step") => match rt.handle_silent_step() {
            Ok(s) => (200, s),
            Err((code, msg)) => (code, format!("{{\"error\":{}}}", json_escape(&msg))),
        },
        ("POST", "/checkpoint") => match rt.handle_checkpoint() {
            Ok(s) => (200, s),
            Err((code, msg)) => (code, format!("{{\"error\":{}}}", json_escape(&msg))),
        },
        _ => (404, "{\"error\":\"not_found\"}".to_string()),
    };
    write_json_response(&mut stream, status, &json)
}

fn read_http_request(
    stream: &mut TcpStream,
) -> Result<(String, String, BTreeMap<String, String>, String), (u16, String)> {
    let mut buf = Vec::with_capacity(4096);
    let mut tmp = [0u8; 2048];
    let header_end = loop {
        if let Some(pos) = find_double_crlf(&buf) {
            break pos;
        }
        if buf.len() >= 16384 {
            return Err((431, "headers too large".to_string()));
        }
        let n = stream
            .read(&mut tmp)
            .map_err(|e| (400, format!("read failed: {}", e)))?;
        if n == 0 {
            return Err((400, "empty HTTP request".to_string()));
        }
        buf.extend_from_slice(&tmp[..n]);
    };

    let head_str = std::str::from_utf8(&buf[..header_end])
        .map_err(|_| (400, "invalid UTF-8 in HTTP headers".to_string()))?;
    let mut lines = head_str.split("\r\n");
    let req_line = lines.next().ok_or((400, "missing request line".to_string()))?;
    let mut parts = req_line.split_whitespace();
    let method = parts
        .next()
        .ok_or((400, "missing HTTP method".to_string()))?
        .to_string();
    let path = parts
        .next()
        .ok_or((400, "missing HTTP path".to_string()))?
        .to_string();

    let mut headers = BTreeMap::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }
    if headers.contains_key("transfer-encoding") {
        return Err((400, "chunked transfer-encoding not supported".to_string()));
    }

    let content_len = match headers.get("content-length") {
        Some(v) => v
            .parse::<usize>()
            .map_err(|_| (400, "invalid Content-Length".to_string()))?,
        None => 0,
    };
    if content_len > MAX_HTTP_BODY_BYTES {
        return Err((413, format!("body exceeds {} bytes", MAX_HTTP_BODY_BYTES)));
    }

    let body_start = header_end + 4;
    let mut body_bytes = buf[body_start..].to_vec();
    while body_bytes.len() < content_len {
        let to_read = (content_len - body_bytes.len()).min(tmp.len());
        let n = stream
            .read(&mut tmp[..to_read])
            .map_err(|e| (400, format!("body read failed: {}", e)))?;
        if n == 0 {
            return Err((400, "truncated HTTP request body".to_string()));
        }
        body_bytes.extend_from_slice(&tmp[..n]);
    }
    body_bytes.truncate(content_len);
    let body = String::from_utf8(body_bytes)
        .map_err(|_| (400, "invalid UTF-8 in HTTP body".to_string()))?;
    Ok((method, path, headers, body))
}

fn find_double_crlf(bytes: &[u8]) -> Option<usize> {
    bytes.windows(4).position(|w| w == b"\r\n\r\n")
}

fn write_json_response(stream: &mut TcpStream, status: u16, body: &str) -> std::io::Result<()> {
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        404 => "Not Found",
        413 => "Payload Too Large",
        431 => "Request Header Fields Too Large",
        _ => "Internal Server Error",
    };
    let head = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        status,
        reason,
        body.len()
    );
    stream.write_all(head.as_bytes())?;
    stream.write_all(body.as_bytes())?;
    stream.flush()
}

fn rt_err(detail: impl Into<String>) -> PortError {
    PortError {
        adapter: "ultron-runtime".to_string(),
        detail: detail.into(),
    }
}
