//! Strictly typed, hardware-only, context-keyed `OrganMemory` (`docs/07 §4.3`).
//! Rejects ANY unknown or semantic field at parse time (`deny_unknown_fields` contract).
//! Persisted atomically with CRC-32C framing.

use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::json::{JsonVal, json_escape, json_num, parse_json, reject_unknown_fields};
use crate::wire::crc32c;

#[derive(Clone, Debug, PartialEq)]
pub struct CameraHwPreset {
    pub exposure_ms: f64,
    pub gain: f64,
    pub white_balance: u32,
    pub fov_deg: f64,
    pub preferred_res: (u32, u32),
    pub preferred_fps: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MicHwPreset {
    pub noise_floor_db: f64,
    pub agc_gain: f64,
    pub sample_rate_hz: u32,
    pub echo_cancel_profile: String,
    pub clip_count_hist: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SpeakerHwPreset {
    pub output_device_id: String,
    pub volume_pct: f64,
    pub voice_profile_id: String,
    pub latency_offset_ms: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ActuatorHwPreset {
    pub home_pose: Vec<f64>,
    pub workspace_bounds: Vec<f64>,
    pub dpi_scale: f64,
    pub max_speed: f64,
    pub max_torque_nm: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LinkHwStats {
    pub last_endpoint: String,
    pub avg_rtt_ms: f64,
    pub median_rtt_ms: f64,
    pub uptime_ratio: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum OrganHwPreset {
    Camera(CameraHwPreset),
    Mic(MicHwPreset),
    Speaker(SpeakerHwPreset),
    Actuator(ActuatorHwPreset),
    Link(LinkHwStats),
}

impl OrganHwPreset {
    fn to_json(&self) -> String {
        match self {
            Self::Camera(c) => format!(
                "{{\"kind\":\"camera\",\"exposure_ms\":{},\"gain\":{},\"white_balance\":{},\"fov_deg\":{},\"preferred_res\":[{},{}],\"preferred_fps\":{}}}",
                json_num(c.exposure_ms),
                json_num(c.gain),
                c.white_balance,
                json_num(c.fov_deg),
                c.preferred_res.0,
                c.preferred_res.1,
                c.preferred_fps
            ),
            Self::Mic(m) => format!(
                "{{\"kind\":\"mic\",\"noise_floor_db\":{},\"agc_gain\":{},\"sample_rate_hz\":{},\"echo_cancel_profile\":{},\"clip_count_hist\":{}}}",
                json_num(m.noise_floor_db),
                json_num(m.agc_gain),
                m.sample_rate_hz,
                json_escape(&m.echo_cancel_profile),
                m.clip_count_hist
            ),
            Self::Speaker(s) => format!(
                "{{\"kind\":\"speaker\",\"output_device_id\":{},\"volume_pct\":{},\"voice_profile_id\":{},\"latency_offset_ms\":{}}}",
                json_escape(&s.output_device_id),
                json_num(s.volume_pct),
                json_escape(&s.voice_profile_id),
                json_num(s.latency_offset_ms)
            ),
            Self::Actuator(a) => {
                let hp: Vec<String> = a.home_pose.iter().map(|x| json_num(*x)).collect();
                let wb: Vec<String> = a.workspace_bounds.iter().map(|x| json_num(*x)).collect();
                format!(
                    "{{\"kind\":\"actuator\",\"home_pose\":[{}],\"workspace_bounds\":[{}],\"dpi_scale\":{},\"max_speed\":{},\"max_torque_nm\":{}}}",
                    hp.join(","),
                    wb.join(","),
                    json_num(a.dpi_scale),
                    json_num(a.max_speed),
                    json_num(a.max_torque_nm)
                )
            }
            Self::Link(l) => format!(
                "{{\"kind\":\"link\",\"last_endpoint\":{},\"avg_rtt_ms\":{},\"median_rtt_ms\":{},\"uptime_ratio\":{}}}",
                json_escape(&l.last_endpoint),
                json_num(l.avg_rtt_ms),
                json_num(l.median_rtt_ms),
                json_num(l.uptime_ratio)
            ),
        }
    }

    fn from_json_obj(o: &BTreeMap<String, JsonVal>) -> Result<Self, String> {
        let kind = o
            .get("kind")
            .and_then(JsonVal::as_str)
            .ok_or("preset missing 'kind'")?;
        match kind {
            "camera" => {
                reject_unknown_fields(
                    o,
                    &["kind", "exposure_ms", "gain", "white_balance", "fov_deg", "preferred_res", "preferred_fps"],
                    "CameraHwPreset",
                )?;
                let res = o
                    .get("preferred_res")
                    .and_then(JsonVal::as_arr)
                    .filter(|a| a.len() == 2)
                    .ok_or("camera preferred_res must be [w,h]")?;
                Ok(Self::Camera(CameraHwPreset {
                    exposure_ms: o.get("exposure_ms").and_then(JsonVal::as_f64).ok_or("bad exposure_ms")?,
                    gain: o.get("gain").and_then(JsonVal::as_f64).ok_or("bad gain")?,
                    white_balance: o.get("white_balance").and_then(JsonVal::as_u64).ok_or("bad white_balance")? as u32,
                    fov_deg: o.get("fov_deg").and_then(JsonVal::as_f64).ok_or("bad fov_deg")?,
                    preferred_res: (
                        res[0].as_u64().ok_or("bad res w")? as u32,
                        res[1].as_u64().ok_or("bad res h")? as u32,
                    ),
                    preferred_fps: o.get("preferred_fps").and_then(JsonVal::as_u64).ok_or("bad preferred_fps")? as u32,
                }))
            }
            "mic" => {
                reject_unknown_fields(
                    o,
                    &["kind", "noise_floor_db", "agc_gain", "sample_rate_hz", "echo_cancel_profile", "clip_count_hist"],
                    "MicHwPreset",
                )?;
                Ok(Self::Mic(MicHwPreset {
                    noise_floor_db: o.get("noise_floor_db").and_then(JsonVal::as_f64).ok_or("bad noise_floor_db")?,
                    agc_gain: o.get("agc_gain").and_then(JsonVal::as_f64).ok_or("bad agc_gain")?,
                    sample_rate_hz: o.get("sample_rate_hz").and_then(JsonVal::as_u64).ok_or("bad sample_rate_hz")? as u32,
                    echo_cancel_profile: o.get("echo_cancel_profile").and_then(JsonVal::as_str).ok_or("bad echo_cancel_profile")?.to_string(),
                    clip_count_hist: o.get("clip_count_hist").and_then(JsonVal::as_u64).ok_or("bad clip_count_hist")?,
                }))
            }
            "speaker" => {
                reject_unknown_fields(
                    o,
                    &["kind", "output_device_id", "volume_pct", "voice_profile_id", "latency_offset_ms"],
                    "SpeakerHwPreset",
                )?;
                Ok(Self::Speaker(SpeakerHwPreset {
                    output_device_id: o.get("output_device_id").and_then(JsonVal::as_str).ok_or("bad output_device_id")?.to_string(),
                    volume_pct: o.get("volume_pct").and_then(JsonVal::as_f64).ok_or("bad volume_pct")?,
                    voice_profile_id: o.get("voice_profile_id").and_then(JsonVal::as_str).ok_or("bad voice_profile_id")?.to_string(),
                    latency_offset_ms: o.get("latency_offset_ms").and_then(JsonVal::as_f64).ok_or("bad latency_offset_ms")?,
                }))
            }
            "actuator" => {
                reject_unknown_fields(
                    o,
                    &["kind", "home_pose", "workspace_bounds", "dpi_scale", "max_speed", "max_torque_nm"],
                    "ActuatorHwPreset",
                )?;
                let floats = |k: &str| -> Result<Vec<f64>, String> {
                    o.get(k)
                        .and_then(JsonVal::as_arr)
                        .ok_or_else(|| format!("bad {}", k))?
                        .iter()
                        .map(|x| x.as_f64().ok_or_else(|| format!("non-number in {}", k)))
                        .collect()
                };
                Ok(Self::Actuator(ActuatorHwPreset {
                    home_pose: floats("home_pose")?,
                    workspace_bounds: floats("workspace_bounds")?,
                    dpi_scale: o.get("dpi_scale").and_then(JsonVal::as_f64).ok_or("bad dpi_scale")?,
                    max_speed: o.get("max_speed").and_then(JsonVal::as_f64).ok_or("bad max_speed")?,
                    max_torque_nm: o.get("max_torque_nm").and_then(JsonVal::as_f64).ok_or("bad max_torque_nm")?,
                }))
            }
            "link" => {
                reject_unknown_fields(
                    o,
                    &["kind", "last_endpoint", "avg_rtt_ms", "median_rtt_ms", "uptime_ratio"],
                    "LinkHwStats",
                )?;
                Ok(Self::Link(LinkHwStats {
                    last_endpoint: o.get("last_endpoint").and_then(JsonVal::as_str).ok_or("bad last_endpoint")?.to_string(),
                    avg_rtt_ms: o.get("avg_rtt_ms").and_then(JsonVal::as_f64).ok_or("bad avg_rtt_ms")?,
                    median_rtt_ms: o.get("median_rtt_ms").and_then(JsonVal::as_f64).ok_or("bad median_rtt_ms")?,
                    uptime_ratio: o.get("uptime_ratio").and_then(JsonVal::as_f64).ok_or("bad uptime_ratio")?,
                }))
            }
            other => Err(format!("unknown OrganHwPreset kind '{}'", other)),
        }
    }
}

/// Keyed by `(body_id, organ_id, ambient_bucket)`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OrganMemoryStore {
    presets: BTreeMap<String, OrganHwPreset>,
}

impl OrganMemoryStore {
    pub fn new() -> Self {
        Self::default()
    }

    fn key(body_id: &str, organ_id: &str, ambient_bucket: &str) -> String {
        format!("{}::{}::{}", body_id, organ_id, ambient_bucket)
    }

    pub fn put(&mut self, body_id: &str, organ_id: &str, ambient_bucket: &str, preset: OrganHwPreset) {
        self.presets
            .insert(Self::key(body_id, organ_id, ambient_bucket), preset);
    }

    pub fn get(&self, body_id: &str, organ_id: &str, ambient_bucket: &str) -> Option<&OrganHwPreset> {
        self.presets
            .get(&Self::key(body_id, organ_id, ambient_bucket))
    }

    pub fn to_json(&self) -> String {
        let entries: Vec<String> = self
            .presets
            .iter()
            .map(|(k, v)| format!("{}:{}", json_escape(k), v.to_json()))
            .collect();
        format!("{{\"schema_ver\":1,\"presets\":{{{}}}}}", entries.join(","))
    }

    pub fn from_json(text: &str) -> Result<Self, String> {
        let val = parse_json(text)?;
        let root = val.as_obj().ok_or("OrganMemory root must be object")?;
        reject_unknown_fields(root, &["schema_ver", "presets"], "OrganMemory")?;
        let ver = root.get("schema_ver").and_then(JsonVal::as_u64).unwrap_or(0);
        if ver != 1 {
            return Err(format!("unsupported OrganMemory schema_ver {}", ver));
        }
        let map = root
            .get("presets")
            .and_then(JsonVal::as_obj)
            .ok_or("missing presets map")?;
        let mut presets = BTreeMap::new();
        for (k, v) in map {
            let po = v
                .as_obj()
                .ok_or_else(|| format!("preset '{}' must be object", k))?;
            presets.insert(k.clone(), OrganHwPreset::from_json_obj(po)?);
        }
        Ok(Self { presets })
    }

    /// Atomic CRC-32C framed save (`[magic:4 "OMEM"][crc32c:4][utf8-json...]`).
    pub fn save_atomic(&self, path: impl AsRef<Path>) -> Result<(), String> {
        let path: &Path = path.as_ref();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("create organ_memory dir failed: {}", e))?;
        }
        let payload = self.to_json();
        let crc = crc32c(payload.as_bytes());
        let mut bytes = Vec::with_capacity(8 + payload.len());
        bytes.extend_from_slice(b"OMEM");
        bytes.extend_from_slice(&crc.to_le_bytes());
        bytes.extend_from_slice(payload.as_bytes());

        static TMP_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let seq = TMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let tmp: PathBuf = path.with_extension(format!("{}.{}.tmp", std::process::id(), seq));
        let mut f = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(&tmp)
            .map_err(|e| format!("open tmp organ_memory failed: {}", e))?;
        if let Err(e) = f
            .write_all(&bytes)
            .and_then(|_| f.flush())
            .and_then(|_| f.sync_all())
        {
            drop(f);
            let _ = fs::remove_file(&tmp);
            return Err(format!("write tmp organ_memory failed: {}", e));
        }
        drop(f);
        fs::rename(&tmp, path).map_err(|e| {
            let _ = fs::remove_file(&tmp);
            format!("rename organ_memory failed: {}", e)
        })
    }

    pub fn load_verified(path: impl AsRef<Path>) -> Result<Self, String> {
        let raw = fs::read(path.as_ref())
            .map_err(|e| format!("read organ_memory failed: {}", e))?;
        if raw.len() < 8 || &raw[0..4] != b"OMEM" {
            return Err("invalid OMEM magic or truncated header".to_string());
        }
        let expected = u32::from_le_bytes(raw[4..8].try_into().unwrap());
        let payload = &raw[8..];
        let actual = crc32c(payload);
        if actual != expected {
            return Err(format!(
                "organ_memory CRC mismatch (got 0x{:08x}, expected 0x{:08x})",
                actual, expected
            ));
        }
        let text = std::str::from_utf8(payload).map_err(|_| "organ_memory invalid UTF-8")?;
        Self::from_json(text)
    }
}
