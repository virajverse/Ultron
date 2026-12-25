//! `ultron_connectord` — Full Runnable ULTRON Nervous-System Daemon.
//!
//! Wires:
//! 1. Profile + persisted `ConsentMatrix` + persisted `OrganMemoryStore` + `OsShmChannel` (DACL).
//! 2. `POST /capability` handshake (`server_epoch`, `server_tick`, `server_time_ms`).
//! 3. Dedicated decoupled **`1.2 s` heartbeat thread** feeding dual-domain `TimeSync`.
//! 4. Dedicated **`GET /intents/wait`** push/abort listener feeding:
//!    - `aborted_intents[]` -> live `Mouth` barge-in & `CommandRunner` abort token
//!    - `outbound_comm[]` -> `MouthOrgan` (`HybridMouthSynth`: optional `ultron voice` plugin -> offline `WindowsSapiSynth`)
//!    - `outbound_intents[]` -> `CommandRunner` (`intent_wal.bin`) + `ManipulatorOrgan` (`DpiScale`!) + `POST /outcome`
//! 5. Real **`WM_DEVICECHANGE` / `WM_POWERBROADCAST`** watcher thread.
//! 6. Real **`DXGI Desktop Duplication` -> `EyeOrgan`** (`OsShmChannel` + privacy mask) +
//!    **`WASAPI` live mic -> `EarOrgan`** (real `Mouth -> Ear` AEC coupling + alarm + barge-in)!

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use ultron_connector::command_runner::{AbortPolicyMode, CommandRunner, ExecutableCommand};
use ultron_connector::consent::{CapabilityKey, ConsentDecision, ConsentMatrix};
use ultron_connector::coupling::IntraBodySignals;
use ultron_connector::diagnostics::{LatencyPercentiles, OrganTelemetrySnapshot, write_rolling_report};
use ultron_connector::discovery::{PowerRecoveryEvent, handle_power_event};
use ultron_connector::json::{JsonVal, json_escape, parse_json};
use ultron_connector::lifecycle::{HEARTBEAT_INTERVAL_MS, OrganFsm, OrganState};
use ultron_connector::negotiation::{CapacityState, ThermalTier, effective_fps, negotiate_modality};
use ultron_connector::organ_memory::{LinkHwStats, OrganHwPreset, OrganMemoryStore};
use ultron_connector::plugin_host::{PluginChannelHealth, SidecarPlugin};
use ultron_connector::registry::{BodyProfile, SenseContext, SenseIdentity, SenseOwner};
use ultron_connector::sensory_bridge::SaliencyGate;
use ultron_connector::tf_tree::{Pose3D, TfTree};
use ultron_connector::time_sync::TimeSync;
use ultron_connector::transport::{ConnectorTransport, HttpAuthConfig, HttpJsonV1Transport};
use ultron_connector::wire::{MsgType, now_unix_ms, now_unix_ns};
use ultron_organ_common::OrganBridgeLink;
use ultron_organ_ear::EarOrgan;
use ultron_organ_ear::local_ml_sidecar::{EarMlSidecar, EarSidecarConfig};
use ultron_organ_ear::vad::VadState;
use ultron_organ_eye::EyeOrgan;
use ultron_organ_eye::local_vision_sidecar::{EyeMlSidecar, EyeSidecarConfig};
use ultron_organ_eye::teacher::VisionTeacher;
use ultron_organ_manipulator::ManipulatorOrgan;
use ultron_organ_manipulator::trajectory::{Point2D, WorkspaceBounds2D};
use ultron_organ_mouth::edge_plugin::{EdgeTtsPluginConfig, HybridMouthSynth};
use ultron_organ_mouth::{MouthOrgan, SpeechPriority, UtteranceRequest};
use ultron_win32_bridge::audio_wasapi::WasapiCapture;
use ultron_win32_bridge::desktop::{
    DpiScale, Win32DesktopBackend, get_active_window_title, get_cursor_pos, get_screen_resolution,
    is_kill_switch_pressed,
};
use ultron_win32_bridge::power_hotplug::{OsEventWatcher, OsLifecycleEvent};
use ultron_win32_bridge::screen_dxgi::{DxgiCaptureOutcome, DxgiDuplicator};
use ultron_win32_bridge::shm_win32::OsShmChannel;

fn decode_hex(hex: &str) -> Option<Vec<u8>> {
    let b = hex.trim().as_bytes();
    if b.len() % 2 != 0 || b.is_empty() {
        return None;
    }
    let mut out = Vec::with_capacity(b.len() / 2);
    for i in (0..b.len()).step_by(2) {
        let s = std::str::from_utf8(&b[i..i + 2]).ok()?;
        out.push(u8::from_str_radix(s, 16).ok()?);
    }
    Some(out)
}

enum DownlinkMsg {
    AbortIntent(String),
    Speak {
        id: String,
        text: String,
        priority: SpeechPriority,
        target_body_id: Option<String>,
        is_intent: bool,
    },
    Action {
        intent_id: String,
        effect: String,
        x: Option<f64>,
        y: Option<f64>,
        coords_physical: bool,
        text: Option<String>,
        is_irreversible: bool,
        allow_irreversible: bool,
        max_effort: Option<f64>,
        max_duration_ms: u64,
        abort_on_reflex: bool,
        abort_policy: AbortPolicyMode,
        coordination_group_id: Option<String>,
        target_body_selection: Option<String>,
    },
}

fn parse_sense_context(raw: &str) -> SenseContext {
    match raw.trim().to_ascii_lowercase().as_str() {
        "bedroom" => SenseContext::Bedroom,
        "office" => SenseContext::Office,
        "public" => SenseContext::Public,
        "transit" => SenseContext::Transit,
        "industrial" => SenseContext::Industrial,
        "payment" => SenseContext::Payment,
        "simulation" => SenseContext::Simulation,
        _ => SenseContext::Public, // fail conservatively when unrecognized
    }
}

fn parse_abort_policy_mode(raw: Option<&str>) -> AbortPolicyMode {
    match raw.unwrap_or("HaltImmediately") {
        "ReturnToSafeState" => AbortPolicyMode::ReturnToSafeState,
        "PauseAndReport" => AbortPolicyMode::PauseAndReport,
        _ => AbortPolicyMode::HaltImmediately,
    }
}

fn parse_downlink_messages(json_text: &str) -> Vec<DownlinkMsg> {
    let Ok(val) = parse_json(json_text) else {
        eprintln!("warning: failed to parse /intents/wait JSON payload");
        return Vec::new();
    };
    let Some(obj) = val.as_obj() else {
        return Vec::new();
    };
    let mut out = Vec::new();

    if let Some(arr) = obj.get("aborted_intents").and_then(JsonVal::as_arr) {
        for item in arr {
            if let Some(iid) = item.as_obj().and_then(|o| o.get("intent_id")).and_then(JsonVal::as_str) {
                out.push(DownlinkMsg::AbortIntent(iid.to_string()));
            }
        }
    }
    if let Some(arr) = obj.get("outbound_comm").and_then(JsonVal::as_arr) {
        for (idx, item) in arr.iter().enumerate() {
            let Some(co) = item.as_obj() else { continue; };
            let target = co.get("target_body_selection").and_then(JsonVal::as_str).map(str::to_string);
            let kind = co.get("intent_kind").and_then(JsonVal::as_str).unwrap_or("Report");
            let mut parts: Vec<String> = Vec::new();
            if let Some(q) = co.get("question_to_ask").and_then(JsonVal::as_str).filter(|s| !s.trim().is_empty()) {
                parts.push(q.trim().to_string());
            }
            if let Some(claims) = co.get("grounded_claims").and_then(JsonVal::as_arr) {
                for c in claims {
                    if let Some(clo) = c.as_obj() {
                        if let Some(stmt) = clo.get("statement").and_then(JsonVal::as_str).filter(|s| !s.trim().is_empty()) {
                            let status = clo.get("status").and_then(JsonVal::as_str).unwrap_or("Unknown");
                            if status == "Verified" {
                                parts.push(stmt.trim().to_string());
                            } else {
                                parts.push(format!("[{}] {}", status, stmt.trim()));
                            }
                        }
                    }
                }
            }
            if let Some(unknowns) = co.get("explicit_unknowns").and_then(JsonVal::as_arr) {
                let u: Vec<&str> = unknowns.iter().filter_map(JsonVal::as_str).filter(|s| !s.trim().is_empty()).collect();
                if !u.is_empty() {
                    parts.push(format!("Unknown: {}", u.join("; ")));
                }
            }
            if let Some(caveats) = co.get("caveats").and_then(JsonVal::as_arr) {
                let cv: Vec<&str> = caveats.iter().filter_map(JsonVal::as_str).filter(|s| !s.trim().is_empty()).collect();
                if !cv.is_empty() {
                    parts.push(format!("Caveat: {}", cv.join("; ")));
                }
            }
            if !parts.is_empty() {
                let priority = if kind == "RefuseSafeHold" {
                    SpeechPriority::SafetyCritical
                } else {
                    SpeechPriority::Normal
                };
                out.push(DownlinkMsg::Speak {
                    id: format!("comm_{}_{}", now_unix_ms(), idx),
                    text: parts.join(" "),
                    priority,
                    target_body_id: target,
                    is_intent: false,
                });
            }
        }
    }
    if let Some(arr) = obj.get("outbound_intents").and_then(JsonVal::as_arr) {
        for item in arr {
            let Some(io) = item.as_obj() else { continue; };
            let Some(iid) = io.get("intent_id").and_then(JsonVal::as_str) else { continue; };
            let effect = io.get("desired_effect").and_then(JsonVal::as_str).unwrap_or("");
            let params = io.get("parameters").and_then(JsonVal::as_obj);
            let num_param = |k: &str| -> Option<f64> {
                params.and_then(|p| p.get(k)).and_then(|v| {
                    v.as_f64().or_else(|| v.as_str().and_then(|s| s.parse::<f64>().ok()))
                })
            };
            let str_param = |k: &str| -> Option<String> {
                params.and_then(|p| p.get(k)).and_then(JsonVal::as_str).map(str::to_string)
            };
            let coords_physical = str_param("coord_space").as_deref() == Some("physical");
            let rev_str = io.get("reversibility_class").and_then(JsonVal::as_str);
            // Fail closed on missing/unrecognized reversibility_class!
            let is_irreversible = !matches!(rev_str, Some("Reversible") | Some("PartiallyReversible"));
            let sb = io.get("safety_bounds").and_then(JsonVal::as_obj);
            let allow_irrev = sb.and_then(|s| s.get("allow_irreversible")).and_then(JsonVal::as_bool).unwrap_or(false);
            let max_effort = sb.and_then(|s| s.get("max_effort_ratio")).and_then(JsonVal::as_f64);
            let max_dur_ticks = sb.and_then(|s| s.get("max_duration_ticks")).and_then(JsonVal::as_u64).unwrap_or(10);
            let max_duration_ms = max_dur_ticks.saturating_mul(250).clamp(250, 30_000);
            let abort_on_reflex = sb.and_then(|s| s.get("abort_on_reflex")).and_then(JsonVal::as_bool).unwrap_or(true);
            let abort_policy = parse_abort_policy_mode(io.get("abort_policy").and_then(JsonVal::as_str));
            let coordination_group_id = io.get("coordination_group_id").and_then(JsonVal::as_str).map(str::to_string);
            let target_body_selection = io.get("target_body_selection").and_then(JsonVal::as_str).map(str::to_string);
            out.push(DownlinkMsg::Action {
                intent_id: iid.to_string(),
                effect: effect.to_string(),
                x: num_param("x"),
                y: num_param("y"),
                coords_physical,
                text: str_param("text"),
                is_irreversible,
                allow_irreversible: allow_irrev,
                max_effort,
                max_duration_ms,
                abort_on_reflex,
                abort_policy,
                coordination_group_id,
                target_body_selection,
            });
        }
    }
    out
}

fn post_outcome_report(
    transport: &HttpJsonV1Transport,
    intent_id: &str,
    status: &str,
    tick: u64,
    reflex_reason: Option<&str>,
    observed_post_state_ref: Option<&str>,
    observed_effects_json: &str,
    priority: &str,
) -> Result<u16, String> {
    let reason_json = reflex_reason.map(json_escape).unwrap_or_else(|| "null".to_string());
    let post_ref_json = observed_post_state_ref.map(json_escape).unwrap_or_else(|| "null".to_string());
    let body = format!(
        "{{\"intent_id\":{},\"execution_status\":{},\"completion_clock\":{},\"reflex_reason\":{},\"observed_post_state_ref\":{},\"observed_effects\":{},\"priority\":{}}}",
        json_escape(intent_id),
        json_escape(status),
        tick,
        reason_json,
        post_ref_json,
        observed_effects_json,
        json_escape(priority),
    );
    let resp = transport.send_outcome(&body)?;
    Ok(resp.status)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut endpoint = String::from("127.0.0.1:7979");
    let mut body_id = std::env::var("ULTRON_BODY_ID").unwrap_or_else(|_| "laptop_main".to_string());
    let mut kid = std::env::var("ULTRON_KEY_ID").ok().filter(|s| !s.is_empty());
    let mut profile_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("connector")
        .join("profiles")
        .join("windows_laptop.json");
    let mut data_dir = PathBuf::from("ultron_connector_data");
    let mut run_ms: Option<u64> = None;
    let mut allow_screen = false;
    let mut allow_mic = false;
    let mut allow_actuate = false;
    let mut voice_plugin_url: Option<String> = None;
    let mut voice_name = String::from("en-US-ChristopherNeural");
    let mut piper_exe_path = PathBuf::from(r"E:\ULTRON\models\piper\piper\piper.exe");
    let mut piper_model_path = PathBuf::from(r"E:\ULTRON\models\piper\voices\en_US-lessac-medium.onnx");
    let mut enable_ear_sidecar = false;
    let mut ear_python_exe = PathBuf::from(r"E:\Taliyo Tech\VirajVerse\Brain_Mind\.venv\Scripts\python.exe");
    let ear_script_path = PathBuf::from(r"E:\ULTRON\organs\ear\sidecar\ear_ml_sidecar.py");
    let mut ear_vad_model = PathBuf::from(r"E:\ULTRON\models\ear\silero_vad\silero_vad_v6.onnx");
    let mut ear_whisper_model = PathBuf::from(r"E:\ULTRON\models\ear\faster-whisper-tiny");
    let mut ear_whisper_device = String::from("auto");
    let mut ear_whisper_lang: Option<String> = None;
    let mut enable_eye_sidecar = false;
    let mut eye_python_exe = PathBuf::from(r"E:\Taliyo Tech\VirajVerse\Brain_Mind\.venv\Scripts\python.exe");
    let eye_script_path = PathBuf::from(r"E:\ULTRON\organs\eye\sidecar\eye_ml_sidecar.py");
    let mut eye_model_path = PathBuf::from(
        r"E:\Taliyo Tech\VirajVerse\Brain_Mind\models\weights\vision\yolov8x.pt",
    );
    let mut eye_depth_model = PathBuf::from(r"E:\ULTRON\models\eye\depth-anything-v2-small");
    let mut eye_device = String::from("auto");
    let mut thermal_c: Option<f64> = None;
    let mut plugin_specs: Vec<String> = Vec::new();
    let mut sample_interval_ms = 500u64;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--endpoint" if i + 1 < args.len() => { endpoint = args[i + 1].clone(); i += 2; }
            "--body-id" if i + 1 < args.len() => { body_id = args[i + 1].clone(); i += 2; }
            "--kid" if i + 1 < args.len() => { kid = Some(args[i + 1].clone()); i += 2; }
            "--profile" if i + 1 < args.len() => { profile_path = PathBuf::from(&args[i + 1]); i += 2; }
            "--data-dir" if i + 1 < args.len() => { data_dir = PathBuf::from(&args[i + 1]); i += 2; }
            "--run-ms" if i + 1 < args.len() => { run_ms = args[i + 1].parse::<u64>().ok(); i += 2; }
            "--interval-ms" if i + 1 < args.len() => { sample_interval_ms = args[i + 1].parse::<u64>().unwrap_or(500).max(50); i += 2; }
            "--voice-plugin-url" if i + 1 < args.len() => { voice_plugin_url = Some(args[i + 1].clone()); i += 2; }
            "--voice" if i + 1 < args.len() => { voice_name = args[i + 1].clone(); i += 2; }
            "--piper-exe" if i + 1 < args.len() => { piper_exe_path = PathBuf::from(&args[i + 1]); i += 2; }
            "--piper-model" if i + 1 < args.len() => { piper_model_path = PathBuf::from(&args[i + 1]); i += 2; }
            "--ear-sidecar" => { enable_ear_sidecar = true; i += 1; }
            "--ear-python" if i + 1 < args.len() => { ear_python_exe = PathBuf::from(&args[i + 1]); i += 2; }
            "--vad-model" if i + 1 < args.len() => { ear_vad_model = PathBuf::from(&args[i + 1]); i += 2; }
            "--whisper-model" if i + 1 < args.len() => { ear_whisper_model = PathBuf::from(&args[i + 1]); i += 2; }
            "--whisper-device" if i + 1 < args.len() => { ear_whisper_device = args[i + 1].clone(); i += 2; }
            "--whisper-lang" if i + 1 < args.len() => { ear_whisper_lang = Some(args[i + 1].clone()); i += 2; }
            "--eye-sidecar" => { enable_eye_sidecar = true; i += 1; }
            "--eye-python" if i + 1 < args.len() => { eye_python_exe = PathBuf::from(&args[i + 1]); i += 2; }
            "--eye-model" if i + 1 < args.len() => { eye_model_path = PathBuf::from(&args[i + 1]); i += 2; }
            "--eye-depth-model" if i + 1 < args.len() => { eye_depth_model = PathBuf::from(&args[i + 1]); i += 2; }
            "--eye-device" if i + 1 < args.len() => { eye_device = args[i + 1].clone(); i += 2; }
            "--thermal-c" if i + 1 < args.len() => { thermal_c = args[i + 1].parse::<f64>().ok(); i += 2; }
            "--plugin" if i + 1 < args.len() => { plugin_specs.push(args[i + 1].clone()); i += 2; }
            "--allow-screen" => { allow_screen = true; i += 1; }
            "--allow-mic" => { allow_mic = true; i += 1; }
            "--allow-actuate" => { allow_actuate = true; i += 1; }
            _ => { i += 1; }
        }
    }

    let profile = match BodyProfile::load_from_path(&profile_path) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("failed to load profile '{}': {}", profile_path.display(), e);
            std::process::exit(2);
        }
    };
    if profile.auth_mode != "hmac_sha256" {
        eprintln!(
            "refusing unsupported auth_mode '{}' in zero-dep HTTP daemon (docs/06 §7 requires proxy for TLS/mTLS)",
            profile.auth_mode
        );
        std::process::exit(2);
    }

    let consent_path = data_dir.join(format!("{}.consent", body_id));
    let mut consent = if consent_path.exists() {
        match ConsentMatrix::load_verified(&consent_path) {
            Ok(c) => c,
            Err(e) => {
                // Fail closed on corrupt consent file: Deny everything and DO NOT overwrite evidence!
                eprintln!(
                    "CRITICAL: corrupt consent store '{}' ({}); failing closed to ALL Deny without overwriting",
                    consent_path.display(),
                    e
                );
                let mut deny_all = ConsentMatrix::default();
                for cap in CapabilityKey::ALL {
                    deny_all.set(cap, ConsentDecision::Deny);
                }
                deny_all
            }
        }
    } else {
        ConsentMatrix::from_profile_defaults(&profile.consent_defaults)
    };
    let mut consent_dirty = !consent_path.exists();
    if allow_screen && consent.get(CapabilityKey::ScreenCapture) != ConsentDecision::Deny {
        consent.set(CapabilityKey::ScreenCapture, ConsentDecision::Allow);
        consent_dirty = true;
    }
    if allow_mic && consent.get(CapabilityKey::MicAmbient) != ConsentDecision::Deny {
        consent.set(CapabilityKey::MicAmbient, ConsentDecision::Allow);
        consent_dirty = true;
    }
    if allow_actuate && consent.get(CapabilityKey::MouseKeyboard) != ConsentDecision::Deny {
        consent.set(CapabilityKey::MouseKeyboard, ConsentDecision::Allow);
        consent_dirty = true;
    }
    if consent_dirty {
        let _ = consent.save_atomic(&consent_path);
    }

    let omem_path = data_dir.join(format!("{}.omem", body_id));
    let mut omem = if omem_path.exists() {
        OrganMemoryStore::load_verified(&omem_path).unwrap_or_default()
    } else {
        OrganMemoryStore::new()
    };

    let nonce_path = data_dir.join(format!("{}.nonce", body_id));
    let initial_nonce = std::fs::read_to_string(&nonce_path)
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .unwrap_or(0);
    let persist_nonce = |n: u64| {
        let _ = std::fs::create_dir_all(&data_dir);
        let tmp = nonce_path.with_extension(format!("{}.tmp", std::process::id()));
        if std::fs::write(&tmp, n.to_string()).is_ok() {
            let _ = std::fs::rename(&tmp, &nonce_path);
        }
    };

    let wal_path = data_dir.join(format!("{}.intent_wal.bin", body_id));
    let mut runner = match CommandRunner::new(&wal_path) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("CommandRunner WAL init failed: {}", e);
            std::process::exit(2);
        }
    };

    let bearer = std::env::var("ULTRON_API_TOKEN").ok().filter(|s| !s.is_empty());
    let hmac_secret = std::env::var("ULTRON_BODY_SECRET_HEX").ok().and_then(|h| decode_hex(&h));

    let transport = Arc::new(
        match HttpJsonV1Transport::new(
            vec![endpoint.clone()],
            Some(HttpAuthConfig {
                bearer_token: bearer,
                body_id: body_id.clone(),
                key_id: kid,
                hmac_secret,
            }),
            initial_nonce,
        ) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("transport init failed: {}", e);
                std::process::exit(2);
            }
        },
    );

    // Probe real OS hardware FIRST so POST /capability never advertises phantom channels!
    let os_watcher = OsEventWatcher::start().ok();
    let mut dxgi = if allow_screen && consent.get(CapabilityKey::ScreenCapture) == ConsentDecision::Allow {
        DxgiDuplicator::open_primary().ok()
    } else {
        None
    };
    let wasapi = if allow_mic && consent.get(CapabilityKey::MicAmbient) == ConsentDecision::Allow {
        WasapiCapture::open_default_mic().ok()
    } else {
        None
    };
    let kernel_shm = OsShmChannel::create_restricted(
        &format!("Local\\ultron_{}_media", body_id),
        1024 * 1024,
    )
    .ok();

    let mut live_channels: Vec<&str> = Vec::new();
    if dxgi.is_some() {
        live_channels.push("screen_capture");
    }
    if wasapi.is_some() {
        live_channels.push("mic_ambient");
    }
    let cap_channels: Vec<String> = live_channels.iter().map(|c| format!("\"{}\"", c)).collect();
    let cap_body = format!(
        "{{\"body_id\":{},\"channels\":[{}],\"primitives\":[{{\"primitive_name\":\"mouse_move\",\"reversibility\":\"Reversible\"}},{{\"primitive_name\":\"speak_tts\",\"reversibility\":\"Reversible\"}},{{\"primitive_name\":\"set_online_tts\",\"reversibility\":\"PartiallyReversible\"}}]}}",
        json_escape(&body_id),
        cap_channels.join(",")
    );
    let ts_shared = Arc::new(Mutex::new(TimeSync::new()));
    let cap_t0 = Instant::now();
    let cap_w0 = now_unix_ms() as f64;
    match transport.send_capability(&cap_body) {
        Ok(resp) => {
            let cap_rtt_ms = cap_t0.elapsed().as_secs_f64() * 1000.0;
            println!("capability status={} body={}", resp.status, resp.body);
            if let Ok(v) = parse_json(&resp.body) {
                if let Some(o) = v.as_obj() {
                    if let (Some(epoch), Some(st_ms), Some(tk)) = (
                        o.get("server_epoch").and_then(|x| x.as_u64()),
                        o.get("server_time_ms").and_then(|x| x.as_f64()),
                        o.get("tick").and_then(|x| x.as_u64()),
                    ) {
                        if let Ok(mut ts) = ts_shared.lock() {
                            ts.record_roundtrip(cap_w0, cap_w0 + cap_rtt_ms, st_ms, tk, epoch);
                        }
                    }
                }
            }
        }
        Err(e) => {
            eprintln!("capability handshake failed: {}", e);
            std::process::exit(1);
        }
    }

    let stop = Arc::new(AtomicBool::new(false));
    let mut fsm = OrganFsm::new(now_unix_ms());
    let _ = fsm.transition(OrganState::Discovered, "daemon_boot", now_unix_ms(), false);
    let _ = fsm.transition(OrganState::Initializing, "daemon_boot", now_unix_ms(), false);
    let _ = fsm.transition(OrganState::Ready, "cap_ok", now_unix_ms(), false);
    let _ = fsm.transition(OrganState::Streaming, "loop_start", now_unix_ms(), false);
    let fsm_shared = Arc::new(Mutex::new(fsm));
    let default_ctx = parse_sense_context(&profile.default_context);
    let identity = Arc::new(Mutex::new(SenseIdentity::new(
        body_id.clone(),
        SenseOwner::User("self".to_string()),
        default_ctx,
        None,
    )));

    let (dl_tx, dl_rx) = mpsc::channel::<DownlinkMsg>();
    let mouth_cancel_gen = Arc::new(AtomicU64::new(0));
    let mouth_speaking_flag = Arc::new(AtomicBool::new(false));
    let active_speech_id: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    let mut speak_intent_cmds: std::collections::BTreeMap<String, (ExecutableCommand, String)> =
        std::collections::BTreeMap::new();
    let mut saliency = SaliencyGate::new();
    let mut loop_counter = 0u64;
    let mut last_eye_absent_key = String::new();

    // Dedicated decoupled `1.2 s` heartbeat thread.
    let hb_stop = Arc::clone(&stop);
    let hb_t = Arc::clone(&transport);
    let hb_ts = Arc::clone(&ts_shared);
    let hb_bid = body_id.clone();
    let hb_thread = thread::spawn(move || {
        while !hb_stop.load(Ordering::Acquire) {
            let t0 = Instant::now();
            let w0 = now_unix_ms() as f64;
            let body = format!("{{\"body_id\":{},\"steady_state\":true}}", json_escape(&hb_bid));
            if let Ok(resp) = hb_t.send_heartbeat(&body) {
                let rtt_ms = t0.elapsed().as_secs_f64() * 1000.0;
                if resp.status == 200 {
                    if let Ok(v) = parse_json(&resp.body) {
                        if let Some(o) = v.as_obj() {
                            if let (Some(epoch), Some(st_ms), Some(tk)) = (
                                o.get("server_epoch").and_then(|x| x.as_u64()),
                                o.get("server_time_ms").and_then(|x| x.as_f64()),
                                o.get("server_tick").and_then(|x| x.as_u64()),
                            ) {
                                if let Ok(mut ts) = hb_ts.lock() {
                                    ts.record_roundtrip(w0, w0 + rtt_ms, st_ms, tk, epoch);
                                }
                            }
                        }
                    }
                } else {
                    eprintln!("heartbeat status={} body={}", resp.status, resp.body);
                }
            }
            thread::sleep(Duration::from_millis(HEARTBEAT_INTERVAL_MS));
        }
    });

    // Dedicated `GET /intents/wait` push/abort listener thread (intent-scoped speech abort!).
    let wait_stop = Arc::clone(&stop);
    let wait_t = Arc::clone(&transport);
    let wait_cg = Arc::clone(&mouth_cancel_gen);
    let wait_speech_id = Arc::clone(&active_speech_id);
    let wait_thread = thread::spawn(move || {
        while !wait_stop.load(Ordering::Acquire) {
            match wait_t.wait_intents(16, 500) {
                Ok(resp) if resp.status == 200 => {
                    for msg in parse_downlink_messages(&resp.body) {
                        if let DownlinkMsg::AbortIntent(ref iid) = msg {
                            if wait_speech_id.lock().ok().and_then(|g| g.clone()).as_deref() == Some(iid.as_str()) {
                                wait_cg.fetch_add(1, Ordering::AcqRel);
                            }
                        }
                        let _ = dl_tx.send(msg);
                    }
                }
                Ok(resp) => {
                    eprintln!("intents/wait status={} body={}", resp.status, resp.body);
                    thread::sleep(Duration::from_millis(500));
                }
                Err(_) => thread::sleep(Duration::from_millis(500)),
            }
        }
    });

    let (lw, lh) = get_screen_resolution();
    let mut dpi = DpiScale::from_dimensions(lw, lh, lw, lh);
    let mut desktop_backend = Win32DesktopBackend;

    let base_id = identity.lock().unwrap().clone();
    let mut eye = EyeOrgan::new(
        OrganBridgeLink::new(base_id.clone(), "eye", "local", consent.clone(), None, "CPU"),
        "screen_capture",
    );
    let mut eye_sidecar = if enable_eye_sidecar && dxgi.is_some() {
        match EyeMlSidecar::spawn(&EyeSidecarConfig {
            python_exe: eye_python_exe,
            script_path: eye_script_path,
            model_path: eye_model_path,
            depth_model: if eye_depth_model.is_dir() { Some(eye_depth_model) } else { None },
            device: eye_device,
            conf_threshold: 0.35,
            imgsz: 640,
        }) {
            Ok(sc) => Some(sc),
            Err(e) => {
                eprintln!("warning: Eye ML sidecar failed to start (continuing DSP-only): {}", e);
                None
            }
        }
    } else {
        None
    };
    let eye_ep_str = eye_sidecar
        .as_ref()
        .map(|s| s.active_ep.clone())
        .unwrap_or_else(|| "none".to_string());
    let eye_depth_ready = eye_sidecar.as_ref().is_some_and(|s| s.depth_ready);
    if let Some(ref sc) = eye_sidecar {
        eye.link.active_ep = sc.execution_provider().to_string();
    }

    // Wire `negotiation` (`CapacityState`, modality honesty, thermal governor),
    // `tf_tree` (synced with `/body/calibration`), `plugin_host`, and `diagnostics`!
    let mut capacity = CapacityState::new(4096.0, 4096.0, 100.0, 16.0);
    if dxgi.is_some() {
        let _ = capacity.sensor_channels.try_reserve(1.0);
    }
    if wasapi.is_some() {
        let _ = capacity.sensor_channels.try_reserve(1.0);
    }
    let avail_mods: Vec<&str> = {
        let mut m = Vec::new();
        if dxgi.is_some() { m.push("screen_capture"); }
        if wasapi.is_some() { m.push("mic_ambient"); }
        m
    };
    let depth_neg = negotiate_modality("depth_map", &avail_mods, false);
    let thermal_tier = thermal_c.map(|t| ThermalTier::evaluate(t, &profile.thermal_limits_c));
    let thermal_str = thermal_tier
        .map(ThermalTier::as_str)
        .unwrap_or("UNKNOWN")
        .to_string();
    let max_fps_base = (1000 / sample_interval_ms.max(50)).max(1) as u32;
    let target_fps = match thermal_tier {
        Some(tier) => effective_fps(max_fps_base, max_fps_base, tier, max_fps_base, max_fps_base),
        None => max_fps_base,
    };
    let effective_interval_ms = if target_fps == 0 {
        sample_interval_ms.max(1000)
    } else {
        (1000 / target_fps as u64).max(sample_interval_ms)
    };

    let mut tf_tree = TfTree::new();
    let mut tf_edges_count = 1usize;
    tf_tree.set_transform("world", &body_id, now_unix_ns(), Pose3D::IDENTITY);
    let sync_tf_from_runtime = |tf: &mut TfTree, t: &HttpJsonV1Transport, count: &mut usize| {
        if let Ok(resp) = t.get("/body/calibration", Duration::from_secs(2)) {
            if resp.status == 200 {
                if let Ok(v) = parse_json(&resp.body) {
                    if let Some(arr) = v
                        .as_obj()
                        .and_then(|o| o.get("calibrations"))
                        .and_then(JsonVal::as_arr)
                    {
                        for item in arr {
                            let Some(o) = item.as_obj() else { continue; };
                            let Some(child) = o.get("body_id").and_then(JsonVal::as_str) else { continue; };
                            let parent = o
                                .get("parent_frame")
                                .and_then(JsonVal::as_str)
                                .unwrap_or("world");
                            let tr = o.get("translation").and_then(JsonVal::as_arr);
                            let translation = match tr {
                                Some(a) if a.len() == 3 => [
                                    a[0].as_f64().unwrap_or(0.0),
                                    a[1].as_f64().unwrap_or(0.0),
                                    a[2].as_f64().unwrap_or(0.0),
                                ],
                                _ => [0.0, 0.0, 0.0],
                            };
                            let rotation = match o.get("rotation_rpy_deg").and_then(JsonVal::as_arr) {
                                Some(a) if a.len() == 3 => {
                                    let (hr, hp, hy) = (
                                        a[0].as_f64().unwrap_or(0.0).to_radians() * 0.5,
                                        a[1].as_f64().unwrap_or(0.0).to_radians() * 0.5,
                                        a[2].as_f64().unwrap_or(0.0).to_radians() * 0.5,
                                    );
                                    let (sr, cr) = hr.sin_cos();
                                    let (sp, cp) = hp.sin_cos();
                                    let (sy, cy) = hy.sin_cos();
                                    [
                                        sr * cp * cy - cr * sp * sy,
                                        cr * sp * cy + sr * cp * sy,
                                        cr * cp * sy - sr * sp * cy,
                                        cr * cp * cy + sr * sp * sy,
                                    ]
                                }
                                _ => match o.get("rotation_quat").and_then(JsonVal::as_arr) {
                                    Some(a) if a.len() == 4 => [
                                        a[0].as_f64().unwrap_or(0.0),
                                        a[1].as_f64().unwrap_or(0.0),
                                        a[2].as_f64().unwrap_or(0.0),
                                        a[3].as_f64().unwrap_or(1.0),
                                    ],
                                    _ => [0.0, 0.0, 0.0, 1.0],
                                },
                            };
                            tf.set_transform(parent, child, now_unix_ns(), Pose3D { translation, rotation });
                            *count += 1;
                        }
                    }
                }
            }
        }
    };
    sync_tf_from_runtime(&mut tf_tree, transport.as_ref(), &mut tf_edges_count);

    // Crash-isolated out-of-process `ULTF` sidecar plugins (`--plugin id:channel:program[:arg...]`).
    let mut plugins: Vec<SidecarPlugin> = Vec::new();
    let mut plugin_reported_down: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for spec in &plugin_specs {
        let parts: Vec<&str> = spec.split(':').collect();
        if parts.len() >= 3 {
            let pid = parts[0];
            let ch = parts[1];
            let prog = parts[2];
            let pargs: Vec<&str> = parts[3..].to_vec();
            let _ = capacity.sensor_channels.try_reserve(1.0);
            plugins.push(SidecarPlugin::spawn(pid, ch, prog, &pargs));
        } else {
            eprintln!("warning: ignoring malformed --plugin spec '{}' (expected id:channel:program[:args])", spec);
        }
    }
    let mut rtt_percentiles = LatencyPercentiles::default();
    let mut diag_seq = 0u64;
    let diag_dir = data_dir.join("diagnostics");
    let ear_sr = wasapi.as_ref().map(|w| w.info.sample_rate_hz).unwrap_or(16_000);
    let mut ear = EarOrgan::new(
        OrganBridgeLink::new(base_id.clone(), "ear", "local", consent.clone(), None, "CPU"),
        "mic_ambient",
        ear_sr,
        512,
        None,
    )
    .expect("valid ear config");
    let mut ear_sidecar = if enable_ear_sidecar && wasapi.is_some() {
        match EarMlSidecar::spawn(&EarSidecarConfig {
            python_exe: ear_python_exe,
            script_path: ear_script_path,
            vad_model: ear_vad_model,
            whisper_model: ear_whisper_model,
            device: ear_whisper_device,
            language_hint: ear_whisper_lang,
        }) {
            Ok(sc) => Some(sc),
            Err(e) => {
                eprintln!("warning: Ear ML sidecar failed to start (continuing with DSP-only ear): {}", e);
                None
            }
        }
    } else {
        None
    };
    let ear_ep_str = ear_sidecar
        .as_ref()
        .map(|s| s.active_ep.clone())
        .unwrap_or_else(|| "none".to_string());
    let mut ear_speech_buf: Vec<u8> = Vec::new();
    let mut ear_in_speech = false;
    let mut ear_silence_chunks = 0u32;
    let ear_max_speech_bytes = (ear_sr as usize).saturating_mul(2).saturating_mul(5);
    let mut ear_stt_sent = 0u64;
    let mut mouth = MouthOrgan::new(OrganBridgeLink::new(
        base_id.clone(),
        "mouth",
        "local",
        consent.clone(),
        None,
        "CPU",
    ));
    mouth.cancel_gen = mouth_cancel_gen;
    mouth.speaking_flag = mouth_speaking_flag;

    let plugin_cfg = voice_plugin_url.as_deref().map(|u| {
        let mut c = EdgeTtsPluginConfig::local_default(u);
        c.voice = voice_name.clone();
        c
    });
    let policy_path = data_dir.join(format!("{}.voice_policy.json", body_id));
    // Default fail-closed to false (`online_tts_enabled = false`) unless explicitly opted in!
    let saved_online_tts = std::fs::read_to_string(&policy_path)
        .ok()
        .and_then(|txt| parse_json(&txt).ok())
        .and_then(|v| v.as_obj().and_then(|o| o.get("online_tts_enabled")).and_then(JsonVal::as_bool))
        .unwrap_or(false);
    let mut hybrid_synth = HybridMouthSynth::with_optional_plugin(plugin_cfg);
    let piper_attached = piper_exe_path.is_file() && piper_model_path.is_file();
    if piper_attached {
        hybrid_synth = hybrid_synth.with_piper_offline(
            ultron_organ_mouth::piper_offline::PiperConfig::new(
                piper_exe_path,
                piper_model_path,
                22050,
            ),
        );
    }
    hybrid_synth.set_online_enabled(saved_online_tts);
    let persist_voice_policy = |enabled: bool| -> Result<(), String> {
        std::fs::create_dir_all(&data_dir).map_err(|e| format!("create data_dir failed: {}", e))?;
        let tmp = policy_path.with_extension(format!("{}.tmp", std::process::id()));
        {
            use std::io::Write;
            let mut f = std::fs::OpenOptions::new()
                .create(true)
                .truncate(true)
                .write(true)
                .open(&tmp)
                .map_err(|e| format!("create temp voice policy failed: {}", e))?;
            f.write_all(format!("{{\"online_tts_enabled\":{}}}", enabled).as_bytes())
                .and_then(|_| f.flush())
                .and_then(|_| f.sync_all())
                .map_err(|e| format!("write voice policy failed: {}", e))?;
        }
        std::fs::rename(&tmp, &policy_path).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            format!("rename voice policy failed: {}", e)
        })
    };

    let manip_bounds = WorkspaceBounds2D {
        min_x: 0.0,
        min_y: 0.0,
        max_x: lw.saturating_sub(1) as f64,
        max_y: lh.saturating_sub(1) as f64,
    };
    let mut manip = ManipulatorOrgan::new(
        OrganBridgeLink::new(base_id, "manipulator", "local", consent.clone(), None, "CPU"),
        manip_bounds,
    );

    println!(
        "ultron_connectord started body={} endpoint={} logical={}x{} dxgi={} wasapi={} shm={} voice_plugin={} piper={} ear_sidecar={} ear_ep={} eye_sidecar={} eye_ep={} eye_depth={} plugins={} tf_edges={} thermal={} target_fps={} depth_supported={} watcher={}",
        body_id,
        endpoint,
        lw,
        lh,
        dxgi.is_some(),
        wasapi.is_some(),
        kernel_shm.is_some(),
        voice_plugin_url.is_some(),
        piper_attached,
        ear_sidecar.is_some(),
        ear_ep_str,
        eye_sidecar.is_some(),
        eye_ep_str,
        eye_depth_ready,
        plugins.len(),
        tf_edges_count,
        thermal_str,
        target_fps,
        depth_neg.supported,
        os_watcher.is_some()
    );

    let start_instant = Instant::now();
    let mut sent_obs = 0u64;
    let mut audio_obs = 0u64;
    let mut outcomes_sent = 0u64;
    let mut last_ear_absent_key = String::new();

    loop {
        if let Some(limit) = run_ms {
            if start_instant.elapsed() >= Duration::from_millis(limit) {
                break;
            }
        }
        if is_kill_switch_pressed() {
            runner.trigger_e_stop();
            mouth.trigger_force_abort();
            let cur_tick = ts_shared.lock().map(|t| t.last_server_tick).unwrap_or(0);
            while let Ok(msg) = dl_rx.try_recv() {
                if let DownlinkMsg::Action { intent_id, .. } = msg {
                    let _ = post_outcome_report(
                        &transport,
                        &intent_id,
                        "LocalReflexOverride",
                        cur_tick,
                        Some("local_estop_kill_switch"),
                        None,
                        "{}",
                        "critical",
                    );
                }
            }
            let estop_obs = ear.link.build_absent_observation(
                "body_estop",
                "system",
                CapabilityKey::MouseKeyboard,
                "Unavailable",
                "local_estop_kill_switch",
                "kill_switch",
                now_unix_ns(),
                true,
            );
            let _ = transport.send_observe(&estop_obs);
            persist_nonce(transport.current_nonce());
            eprintln!("GLOBAL KILL-SWITCH Ctrl+Alt+Shift+X triggered — reported LocalReflexOverride & halting!");
            break;
        }

        // 1. OS hotplug & sleep/wake events (re-probe hardware & re-send honest `/capability`!).
        let mut recap_needed = false;
        if let Some(ref w) = os_watcher {
            while let Ok(ev) = w.rx.try_recv() {
                if let (Ok(mut f), Ok(mut id)) = (fsm_shared.lock(), identity.lock()) {
                    match ev {
                        OsLifecycleEvent::PowerSuspend => {
                            let _ = handle_power_event(PowerRecoveryEvent::Suspend, &mut f, &mut id, now_unix_ms());
                            ear_speech_buf.clear();
                            ear_in_speech = false;
                            ear_silence_chunks = 0;
                            if let Some(ref mut sc) = ear_sidecar {
                                let _ = sc.reset_vad();
                            }
                        }
                        OsLifecycleEvent::PowerResume => {
                            let _ = handle_power_event(PowerRecoveryEvent::Resume, &mut f, &mut id, now_unix_ms());
                            dxgi = if allow_screen && consent.get(CapabilityKey::ScreenCapture) == ConsentDecision::Allow {
                                DxgiDuplicator::open_primary().ok()
                            } else {
                                None
                            };
                            recap_needed = true;
                        }
                        OsLifecycleEvent::DeviceChange(code) => {
                            println!("hotplug WM_DEVICECHANGE wparam=0x{:x}", code);
                            recap_needed = true;
                        }
                    }
                }
            }
        }
        if recap_needed {
            let mut live_ch: Vec<&str> = Vec::new();
            if dxgi.is_some() { live_ch.push("screen_capture"); }
            if wasapi.is_some() { live_ch.push("mic_ambient"); }
            let ch_json: Vec<String> = live_ch.iter().map(|c| format!("\"{}\"", c)).collect();
            let recap_body = format!(
                "{{\"body_id\":{},\"channels\":[{}],\"primitives\":[{{\"primitive_name\":\"mouse_move\",\"reversibility\":\"Reversible\"}},{{\"primitive_name\":\"speak_tts\",\"reversibility\":\"Reversible\"}},{{\"primitive_name\":\"set_online_tts\",\"reversibility\":\"PartiallyReversible\"}}]}}",
                json_escape(&body_id),
                ch_json.join(",")
            );
            let _ = transport.send_capability(&recap_body);
            sync_tf_from_runtime(&mut tf_tree, transport.as_ref(), &mut tf_edges_count);
        }

        // Synchronize live `SenseIdentity`, `ConsentMatrix`, and `TimeSync` into all 4 organs (zero stale forks!).
        if let Ok(live_id) = identity.lock() {
            eye.link.identity = live_id.clone();
            ear.link.identity = live_id.clone();
            mouth.link.identity = live_id.clone();
            manip.link.identity = live_id.clone();
        }
        if let Ok(live_ts) = ts_shared.lock() {
            eye.link.time_sync = live_ts.clone();
            ear.link.time_sync = live_ts.clone();
            mouth.link.time_sync = live_ts.clone();
            manip.link.time_sync = live_ts.clone();
        }
        eye.link.consent = consent.clone();
        ear.link.consent = consent.clone();
        mouth.link.consent = consent.clone();
        manip.link.consent = consent.clone();

        let active_title = get_active_window_title();
        let _cursor = get_cursor_pos().ok();
        let cur_tick = ts_shared.lock().map(|t| t.last_server_tick).unwrap_or(0);
        let intra = IntraBodySignals {
            mouth_speaking: mouth.speaking_flag.load(Ordering::Acquire),
            context: eye.link.identity.context,
            ..IntraBodySignals::default()
        };

        // 2. Drain downlink, ALWAYS handle `AbortIntent` FIRST before executing anything (`docs/07 §4.7`)!
        let mut drained = Vec::new();
        while let Ok(msg) = dl_rx.try_recv() {
            drained.push(msg);
        }
        let mut non_aborts = Vec::new();
        for msg in drained {
            if let DownlinkMsg::AbortIntent(iid) = msg {
                runner.mark_aborted(iid);
            } else {
                non_aborts.push(msg);
            }
        }
        for msg in non_aborts {
            match msg {
                DownlinkMsg::AbortIntent(_) => unreachable!(),
                DownlinkMsg::Speak {
                    id,
                    text,
                    priority,
                    target_body_id,
                    is_intent,
                } => {
                    let ok = mouth.enqueue(UtteranceRequest {
                        utterance_id: id.clone(),
                        text: text.clone(),
                        priority,
                        target_body_id,
                    });
                    if ok && is_intent {
                        speak_intent_cmds.insert(
                            id.clone(),
                            (
                                ExecutableCommand {
                                    intent_id: id,
                                    actuator_id: "speaker".into(),
                                    capability: CapabilityKey::SpeakerTts,
                                    coordination_group_id: None,
                                    allow_irreversible: false,
                                    is_irreversible: false,
                                    human_confirmed: false,
                                    effort_ratio: 0.1,
                                    max_effort_ratio: 1.0,
                                    max_duration_ms: 15_000,
                                    abort_on_reflex: true,
                                    abort_policy: AbortPolicyMode::HaltImmediately,
                                },
                                text,
                            ),
                        );
                    } else if !ok && is_intent {
                        let _ = post_outcome_report(
                            &transport,
                            &id,
                            "RejectedPrecondition",
                            cur_tick,
                            Some("mouth_queue_full_or_wrong_target"),
                            None,
                            "{}",
                            "normal",
                        );
                        outcomes_sent += 1;
                    } else if !ok {
                        eprintln!("warning: dropped outbound_comm id={} (queue full or wrong target)", id);
                    }
                }
                DownlinkMsg::Action {
                    intent_id,
                    effect,
                    x,
                    y,
                    coords_physical,
                    text,
                    is_irreversible,
                    allow_irreversible,
                    max_effort,
                    max_duration_ms,
                    abort_on_reflex,
                    abort_policy,
                    coordination_group_id,
                    target_body_selection,
                } => {
                    if let Some(ref target) = target_body_selection {
                        if target != &body_id {
                            let _ = post_outcome_report(
                                &transport,
                                &intent_id,
                                "RejectedPrecondition",
                                cur_tick,
                                Some("target_body_mismatch"),
                                None,
                                "{}",
                                "normal",
                            );
                            outcomes_sent += 1;
                            continue;
                        }
                    }
                    let Some(max_effort_val) = max_effort else {
                        let _ = post_outcome_report(
                            &transport,
                            &intent_id,
                            "RejectedPrecondition",
                            cur_tick,
                            Some("missing_safety_bounds_max_effort_ratio"),
                            None,
                            "{}",
                            "normal",
                        );
                        outcomes_sent += 1;
                        continue;
                    };

                    if effect == "set_online_tts" || effect.starts_with("set_online_tts=") {
                        let raw_val = effect
                            .strip_prefix("set_online_tts=")
                            .or(text.as_deref());
                        let parsed = match raw_val {
                            Some(s) if s.eq_ignore_ascii_case("true") || s == "1" => Ok(true),
                            Some(s) if s.eq_ignore_ascii_case("false") || s == "0" => Ok(false),
                            _ => Err("invalid_online_tts_bool"),
                        };
                        match parsed {
                            Err(reason) => {
                                let _ = post_outcome_report(
                                    &transport,
                                    &intent_id,
                                    "RejectedPrecondition",
                                    cur_tick,
                                    Some(reason),
                                    None,
                                    "{}",
                                    "normal",
                                );
                                outcomes_sent += 1;
                            }
                            Ok(enabled) => {
                                let cmd = ExecutableCommand {
                                    intent_id: intent_id.clone(),
                                    actuator_id: "voice_policy".into(),
                                    capability: CapabilityKey::NetworkControl,
                                    coordination_group_id,
                                    allow_irreversible,
                                    is_irreversible,
                                    human_confirmed: false,
                                    effort_ratio: 0.1,
                                    max_effort_ratio: max_effort_val,
                                    max_duration_ms,
                                    abort_on_reflex,
                                    abort_policy,
                                };
                                let exec_res = runner.execute_in_context(
                                    &cmd,
                                    &consent,
                                    eye.link.identity.context,
                                    active_title.as_deref(),
                                    |_estop| {
                                        persist_voice_policy(enabled)?;
                                        hybrid_synth.set_online_enabled(enabled);
                                        Ok(())
                                    },
                                    || {
                                        let readback = std::fs::read_to_string(&policy_path)
                                            .ok()
                                            .and_then(|t| parse_json(&t).ok())
                                            .and_then(|v| {
                                                v.as_obj()
                                                    .and_then(|o| o.get("online_tts_enabled"))
                                                    .and_then(JsonVal::as_bool)
                                            });
                                        if readback == Some(enabled) {
                                            Some(format!("voice_policy:online_tts_enabled={}", enabled))
                                        } else {
                                            None
                                        }
                                    },
                                );
                                match exec_res {
                                    Ok(out) => {
                                        let eff_json = format!("{{\"online_tts_enabled\":{}}}", enabled);
                                        if let Ok(st) = post_outcome_report(
                                            &transport,
                                            &intent_id,
                                            out.execution_status,
                                            cur_tick,
                                            out.reflex_reason.as_deref(),
                                            out.observed_post_state_ref.as_deref(),
                                            &eff_json,
                                            out.priority,
                                        ) {
                                            if st == 200 || st == 202 {
                                                let _ = runner.mark_outcome_acked(&intent_id);
                                                outcomes_sent += 1;
                                            }
                                        }
                                    }
                                    Err(e) => {
                                        let _ = post_outcome_report(
                                            &transport,
                                            &intent_id,
                                            "Failed",
                                            cur_tick,
                                            Some(&e),
                                            None,
                                            "{}",
                                            "normal",
                                        );
                                        outcomes_sent += 1;
                                    }
                                }
                            }
                        }
                    } else if effect == "speak_tts" {
                        if let Some(t) = text {
                            let cmd = ExecutableCommand {
                                intent_id: intent_id.clone(),
                                actuator_id: "speaker".into(),
                                capability: CapabilityKey::SpeakerTts,
                                coordination_group_id,
                                allow_irreversible,
                                is_irreversible,
                                human_confirmed: false,
                                effort_ratio: 0.1,
                                max_effort_ratio: max_effort_val,
                                max_duration_ms,
                                abort_on_reflex,
                                abort_policy,
                            };
                            // Route `speak_tts` intent durably through `CommandRunner` WAL so crash never double-speaks!
                            let speak_result_meta: std::cell::RefCell<Option<(u64, &'static str, bool, Option<String>)>> =
                                std::cell::RefCell::new(None);
                            let exec_res = runner.execute_in_context(
                                &cmd,
                                &consent,
                                eye.link.identity.context,
                                active_title.as_deref(),
                                |_estop| {
                                    let ok = mouth.enqueue(UtteranceRequest {
                                        utterance_id: intent_id.clone(),
                                        text: t.clone(),
                                        priority: SpeechPriority::Normal,
                                        target_body_id: Some(body_id.clone()),
                                    });
                                    if !ok {
                                        return Err("mouth_queue_full".to_string());
                                    }
                                    hybrid_synth.privacy_sensitive = eye.link.identity.context.is_privacy_sensitive()
                                        || ultron_connector::consent::is_sensitive_window_title(active_title.as_deref());
                                    if let Ok(mut g) = active_speech_id.lock() {
                                        *g = Some(intent_id.clone());
                                    }
                                    let sr_opt = mouth.speak_next(&mut hybrid_synth, &intra);
                                    if let Ok(mut g) = active_speech_id.lock() {
                                        *g = None;
                                    }
                                    match sr_opt {
                                        Some(sr) if sr.execution_status == "ObservedEffect" => {
                                            *speak_result_meta.borrow_mut() = Some((sr.played_ms, sr.backend_used, sr.used_lightweight_voice, sr.detail));
                                            Ok(())
                                        }
                                        Some(sr) => {
                                            *speak_result_meta.borrow_mut() = Some((sr.played_ms, sr.backend_used, sr.used_lightweight_voice, sr.detail.clone()));
                                            Err(sr.detail.unwrap_or_else(|| sr.execution_status.to_string()))
                                        }
                                        None => Err("mouth_speak_missing".to_string()),
                                    }
                                },
                                || {
                                    speak_result_meta.borrow().as_ref().and_then(|(ms, bk, _, _)| {
                                        if *ms > 0 { Some(format!("audio:{}:{}ms", bk, ms)) } else { None }
                                    })
                                },
                            );
                            match exec_res {
                                Ok(out) => {
                                    let (ms, bk, lw_used, _) = speak_result_meta
                                        .borrow()
                                        .clone()
                                        .unwrap_or((0, "none", false, None));
                                    let eff_json = format!(
                                        "{{\"played_ms\":{},\"backend\":{},\"lightweight\":{}}}",
                                        ms,
                                        json_escape(bk),
                                        lw_used
                                    );
                                    if let Ok(st) = post_outcome_report(
                                        &transport,
                                        &intent_id,
                                        out.execution_status,
                                        cur_tick,
                                        out.reflex_reason.as_deref(),
                                        out.observed_post_state_ref.as_deref(),
                                        &eff_json,
                                        out.priority,
                                    ) {
                                        if st == 200 || st == 202 {
                                            let _ = runner.mark_outcome_acked(&intent_id);
                                            outcomes_sent += 1;
                                        }
                                    }
                                }
                                Err(e) => {
                                    let _ = post_outcome_report(
                                        &transport,
                                        &intent_id,
                                        "Failed",
                                        cur_tick,
                                        Some(&e),
                                        None,
                                        "{}",
                                        "normal",
                                    );
                                    outcomes_sent += 1;
                                }
                            }
                            let _ = speak_intent_cmds.remove(&intent_id);
                        } else {
                            let _ = post_outcome_report(
                                &transport,
                                &intent_id,
                                "RejectedPrecondition",
                                cur_tick,
                                Some("missing_text"),
                                None,
                                "{}",
                                "normal",
                            );
                            outcomes_sent += 1;
                        }
                    } else if effect == "mouse_move" {
                        if let (Some(rx), Some(ry)) = (x, y) {
                            let (lx, ly) = if coords_physical {
                                dpi.physical_to_logical(rx, ry)
                            } else {
                                (rx, ry)
                            };
                            let cmd = ExecutableCommand {
                                intent_id: intent_id.clone(),
                                actuator_id: "cursor".into(),
                                capability: CapabilityKey::MouseKeyboard,
                                coordination_group_id,
                                allow_irreversible,
                                is_irreversible,
                                human_confirmed: false,
                                effort_ratio: 0.2,
                                max_effort_ratio: max_effort_val,
                                max_duration_ms,
                                abort_on_reflex,
                                abort_policy,
                            };
                            match manip.execute_move(
                                &mut runner,
                                &cmd,
                                &mut desktop_backend,
                                Point2D { x: lx, y: ly },
                            ) {
                                Ok((out, steps)) => {
                                    let eff_json = format!("{{\"steps_executed\":{}}}", steps);
                                    if let Ok(st) = post_outcome_report(
                                        &transport,
                                        &intent_id,
                                        out.execution_status,
                                        cur_tick,
                                        out.reflex_reason.as_deref(),
                                        out.observed_post_state_ref.as_deref(),
                                        &eff_json,
                                        out.priority,
                                    ) {
                                        // Mark WAL Acked ONLY after HTTP 200/202 delivery succeeds!
                                        if st == 200 || st == 202 {
                                            let _ = runner.mark_outcome_acked(&intent_id);
                                            outcomes_sent += 1;
                                        }
                                    }
                                }
                                Err(e) => {
                                    let _ = post_outcome_report(
                                        &transport,
                                        &intent_id,
                                        "RejectedPrecondition",
                                        cur_tick,
                                        Some(&e),
                                        None,
                                        "{}",
                                        "normal",
                                    );
                                    outcomes_sent += 1;
                                }
                            }
                        } else {
                            let _ = post_outcome_report(
                                &transport,
                                &intent_id,
                                "RejectedPrecondition",
                                cur_tick,
                                Some("missing_xy"),
                                None,
                                "{}",
                                "normal",
                            );
                            outcomes_sent += 1;
                        }
                    } else {
                        let _ = post_outcome_report(
                            &transport,
                            &intent_id,
                            "RejectedPrecondition",
                            cur_tick,
                            Some("unsupported_effect"),
                            None,
                            "{}",
                            "normal",
                        );
                        outcomes_sent += 1;
                    }
                }
            }
        }

        // Speak next queued utterance (privacy-aware: never sends Payment/Bedroom text to cloud!).
        hybrid_synth.privacy_sensitive = eye.link.identity.context.is_privacy_sensitive()
            || ultron_connector::consent::is_sensitive_window_title(active_title.as_deref());
        if let Some(next_id) = mouth.peek_next_id().map(str::to_string) {
            if let Ok(mut g) = active_speech_id.lock() {
                *g = Some(next_id);
            }
        }
        let spoken_res = mouth.speak_next(&mut hybrid_synth, &intra);
        if let Ok(mut g) = active_speech_id.lock() {
            *g = None;
        }
        if let Some(sr) = spoken_res {
            println!(
                "mouth spoken id={} status={} backend={} lightweight={} ms={} detail={:?}",
                sr.utterance_id, sr.execution_status, sr.backend_used, sr.used_lightweight_voice, sr.played_ms, sr.detail
            );
            let _ = speak_intent_cmds.remove(&sr.utterance_id);
        }

        // 3. Real WASAPI live microphone -> `EarOrgan` (ducking + critical alarm + barge-in + AbsentSignal!).
        if let Some(ref mic) = wasapi {
            if let Ok(pcm) = mic.read_mono_i16_le() {
                if pcm.len() >= 1024 && (pcm.len() % 2 == 0) {
                    if let Ok((feat_opt, vad_state, obs_json)) = ear.process_pcm_chunk(&pcm, &intra) {
                        if feat_opt.is_some() {
                            if let Some(ref shm) = kernel_shm {
                                if pcm.len() <= 256 * 1024 {
                                    let _ = shm.write_ultf_frame(
                                        MsgType::PcmAudio,
                                        0,
                                        2,
                                        audio_obs + 1,
                                        now_unix_ns(),
                                        &pcm,
                                    );
                                }
                            }
                            // Offline Silero VAD v6 + faster-whisper speech segmentation (strictly consent-gated).
                            let mut drop_sidecar = false;
                            if let Some(ref mut sc) = ear_sidecar {
                                match sc.vad_speech_prob_le(&pcm, ear_sr) {
                                    Ok(prob) => {
                                        let allow_feed = !intra.mouth_speaking || vad_state != VadState::Silence;
                                        if prob >= 0.50 && allow_feed {
                                            let rem = ear_max_speech_bytes.saturating_sub(ear_speech_buf.len());
                                            let take = pcm.len().min(rem) & !1;
                                            if take > 0 {
                                                ear_speech_buf.extend_from_slice(&pcm[..take]);
                                            }
                                            ear_in_speech = !ear_speech_buf.is_empty();
                                            ear_silence_chunks = 0;
                                        } else if ear_in_speech {
                                            if prob < 0.35 {
                                                ear_silence_chunks = ear_silence_chunks.saturating_add(1);
                                            }
                                            if ear_silence_chunks < 2 && ear_speech_buf.len() < ear_max_speech_bytes {
                                                let rem = ear_max_speech_bytes.saturating_sub(ear_speech_buf.len());
                                                let take = pcm.len().min(rem) & !1;
                                                if take > 0 {
                                                    ear_speech_buf.extend_from_slice(&pcm[..take]);
                                                }
                                            }
                                        }
                                        let should_flush = ear_in_speech
                                            && (ear_silence_chunks >= 2 || ear_speech_buf.len() >= ear_max_speech_bytes);
                                        if should_flush {
                                            let seg = std::mem::take(&mut ear_speech_buf);
                                            ear_in_speech = false;
                                            ear_silence_chunks = 0;
                                            let _ = sc.reset_vad();
                                            match sc.transcribe_pcm_le(&seg, ear_sr) {
                                                Ok(hyp) if !hyp.text.is_empty() => {
                                                    match ear.build_language_inbound_json(&hyp, &intra) {
                                                        Ok(lang_json) => {
                                                            match transport.post_json("/language/inbound", &lang_json) {
                                                                Ok(resp) => {
                                                                    println!(
                                                                        "ear_stt text={:?} conf={:?} status={}",
                                                                        hyp.text, hyp.confidence, resp.status
                                                                    );
                                                                    if resp.status == 200 || resp.status == 202 {
                                                                        ear_stt_sent += 1;
                                                                    }
                                                                }
                                                                Err(e) => eprintln!("warning: ear_stt POST failed: {}", e),
                                                            }
                                                        }
                                                        Err(e) => eprintln!("warning: ear_stt blocked: {}", e),
                                                    }
                                                }
                                                Ok(_) => {}
                                                Err(e) => {
                                                    eprintln!("warning: ear_stt transcribe failed: {}", e);
                                                    drop_sidecar = true;
                                                }
                                            }
                                        }
                                    }
                                    Err(e) => {
                                        eprintln!("warning: ear_vad failed (disabling sidecar): {}", e);
                                        drop_sidecar = true;
                                    }
                                }
                            }
                            if drop_sidecar {
                                ear_speech_buf.clear();
                                ear_in_speech = false;
                                ear_silence_chunks = 0;
                                ear_sidecar = None;
                            }
                        } else if ear_in_speech || !ear_speech_buf.is_empty() {
                            // Never retain buffered audio after consent revocation or privacy masking!
                            ear_speech_buf.clear();
                            ear_in_speech = false;
                            ear_silence_chunks = 0;
                            if let Some(ref mut sc) = ear_sidecar {
                                let _ = sc.reset_vad();
                            }
                        }
                        if vad_state == VadState::Speech && mouth.speaking_flag.load(Ordering::Acquire) {
                            mouth.trigger_barge_in();
                        }
                        let is_absent = obs_json.contains("\"absent_signal\"");
                        let should_send = if is_absent {
                            let changed = obs_json != last_ear_absent_key;
                            last_ear_absent_key = obs_json.clone();
                            changed
                        } else {
                            last_ear_absent_key.clear();
                            vad_state != VadState::Silence
                        };
                        if should_send {
                            if let Ok(st) = ear.link.send_observation(transport.as_ref(), &obs_json) {
                                if st == 200 || st == 202 {
                                    audio_obs += 1;
                                }
                            }
                        }
                    }
                }
            }
        }

        // 4. Real DXGI Desktop Duplication -> `EyeOrgan` (consent-gated `VisionTeacher` + live `DpiScale`!).
        if let Some(ref mut dup) = dxgi {
            if thermal_tier == Some(ThermalTier::Critical) {
                // Critical thermal governor halts screen capture (`fps_cap == 0`).
            } else {
            match dup.capture_frame(100) {
                Ok(DxgiCaptureOutcome::Frame(frame)) => {
                    dpi = DpiScale::from_dimensions(lw, lh, frame.width, frame.height);
                    let teacher_opt = eye_sidecar
                        .as_mut()
                        .map(|s| s as &mut dyn VisionTeacher);
                    let eye_res = eye.process_frame_with_teacher(
                        &frame.as_raw_image(),
                        CapabilityKey::ScreenCapture,
                        active_title,
                        &intra,
                        teacher_opt,
                    );
                    if let Ok((sum_opt, _dets, obs_json)) = eye_res {
                        let is_absent = obs_json.contains("\"absent_signal\"");
                        let should_send = match sum_opt {
                            None => {
                                let changed = obs_json != last_eye_absent_key;
                                last_eye_absent_key = obs_json.clone();
                                changed
                            }
                            Some(ref sum) if sum.is_occluded || is_absent => {
                                let changed = obs_json != last_eye_absent_key;
                                last_eye_absent_key = obs_json.clone();
                                changed
                            }
                            Some(ref sum) => {
                                last_eye_absent_key.clear();
                                saliency.should_forward_frame(
                                    "screen_capture",
                                    &frame.bgra_bytes,
                                    sum.scene_diff_ratio,
                                    0.001,
                                )
                            }
                        };
                        if should_send {
                            if let Ok(st) = eye.link.send_observation(transport.as_ref(), &obs_json) {
                                if st == 200 || st == 202 {
                                    sent_obs += 1;
                                }
                            }
                        }
                    }
                }
                Ok(DxgiCaptureOutcome::Timeout) => {}
                Ok(DxgiCaptureOutcome::AccessLost) => {
                    eprintln!("DXGI_ERROR_ACCESS_LOST — reinitializing duplicator");
                    dxgi = DxgiDuplicator::open_primary().ok();
                }
                Err(e) => {
                    eprintln!("DXGI error: {}", e);
                }
            }
            }
        }

        // 5. Crash-isolated `plugin_host` polling (`ULTF` framed sidecars).
        for plug in &mut plugins {
            if matches!(plug.health, PluginChannelHealth::Unavailable(_)) {
                if plugin_reported_down.insert(plug.plugin_id.clone()) {
                    let abs = ear.link.build_absent_observation(
                        "plugin_channel",
                        &plug.channel_name,
                        CapabilityKey::ScreenCapture,
                        "Unavailable",
                        "sidecar_plugin_unavailable",
                        "plugin_host",
                        now_unix_ns(),
                        false,
                    );
                    let _ = ear.link.send_observation(transport.as_ref(), &abs);
                }
                continue;
            }
            if let Some(frame) = plug.try_read_frame() {
                let obs = ear.link.build_observation(
                    "plugin_frame",
                    &plug.channel_name,
                    CapabilityKey::ScreenCapture,
                    None,
                    now_unix_ns(),
                    None,
                    ultron_connector::registry::TriggerWhy::PeriodicDiff,
                    "plugin_host",
                    format!("{{\"payload_bytes\":{},\"seq\":{}}}", frame.payload.len(), frame.header.body_seq),
                    false,
                );
                if let Ok(j) = obs {
                    let _ = ear.link.send_observation(transport.as_ref(), &j);
                }
            } else if matches!(plug.health, PluginChannelHealth::Unavailable(_)) {
                if plugin_reported_down.insert(plug.plugin_id.clone()) {
                    let abs = ear.link.build_absent_observation(
                        "plugin_channel",
                        &plug.channel_name,
                        CapabilityKey::ScreenCapture,
                        "Unavailable",
                        "sidecar_plugin_fault",
                        "plugin_host",
                        now_unix_ns(),
                        false,
                    );
                    let _ = ear.link.send_observation(transport.as_ref(), &abs);
                }
            }
        }

        loop_counter = loop_counter.saturating_add(1);
        if let Ok(ts) = ts_shared.lock() {
            rtt_percentiles.record(ts.last_rtt_ms);
        }
        if loop_counter % 5 == 0 {
            persist_nonce(transport.current_nonce());
        }
        if loop_counter % 10 == 0 {
            diag_seq = diag_seq.saturating_add(1);
            let elapsed_s = start_instant.elapsed().as_secs_f64().max(0.001);
            let (p50, _p95, _p99) = rtt_percentiles.summary();
            let snap = OrganTelemetrySnapshot {
                organ_id: body_id.clone(),
                focus_region: None,
                ignored_count: saliency.skipped_duplicates,
                noise_floor_db: None,
                fatigue_score: 0.0,
                actual_fps: (sent_obs as f64) / elapsed_s,
                target_fps: target_fps as f64,
                calibration_drift: None,
                thermal_tier: thermal_str.clone(),
                rtt_ms: p50,
                dropped_frames: 0,
                active_ep: if eye_sidecar.is_some() { eye_ep_str.clone() } else { ear_ep_str.clone() },
                fsm_state: "Streaming".to_string(),
            };
            let _ = write_rolling_report(&diag_dir, "connector", diag_seq, &snap.to_json());
        }
        thread::sleep(Duration::from_millis(effective_interval_ms));
    }

    stop.store(true, Ordering::Release);
    let _ = hb_thread.join();
    let _ = wait_thread.join();
    if let Some(w) = os_watcher {
        w.stop();
    }
    persist_nonce(transport.current_nonce());
    for plug in &mut plugins {
        plug.kill_and_reap();
    }
    if let Ok(ts) = ts_shared.lock() {
        let med = ts.median_rtt_ms();
        diag_seq = diag_seq.saturating_add(1);
        let elapsed_s = start_instant.elapsed().as_secs_f64().max(0.001);
        let (p50, _p95, _p99) = rtt_percentiles.summary();
        let snap = OrganTelemetrySnapshot {
            organ_id: body_id.clone(),
            focus_region: None,
            ignored_count: saliency.skipped_duplicates,
            noise_floor_db: None,
            fatigue_score: 0.0,
            actual_fps: (sent_obs as f64) / elapsed_s,
            target_fps: target_fps as f64,
            calibration_drift: None,
            thermal_tier: thermal_str.clone(),
            rtt_ms: p50,
            dropped_frames: 0,
            active_ep: if eye_sidecar.is_some() { eye_ep_str.clone() } else { ear_ep_str.clone() },
            fsm_state: "Stopped".to_string(),
        };
        let _ = write_rolling_report(&diag_dir, "connector", diag_seq, &snap.to_json());
        omem.put(
            &body_id,
            "connector",
            "default",
            OrganHwPreset::Link(LinkHwStats {
                last_endpoint: endpoint.clone(),
                avg_rtt_ms: ts.last_rtt_ms,
                median_rtt_ms: med,
                uptime_ratio: 1.0,
            }),
        );
        let _ = omem.save_atomic(&omem_path);
    }
    println!(
        "ultron_connectord stopped cleanly screen_obs={} audio_obs={} ear_stt={} outcomes={} dpi={:.2}x{:.2} skipped_static={} nonce={}",
        sent_obs, audio_obs, ear_stt_sent, outcomes_sent, dpi.scale_x, dpi.scale_y, saliency.skipped_duplicates, transport.current_nonce()
    );
}
