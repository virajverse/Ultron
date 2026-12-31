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
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use ultron_connector::command_runner::{CommandRunner, ExecutableCommand};
use ultron_connector::consent::{CapabilityKey, ConsentDecision, ConsentMatrix, PrivacyCheck};
use ultron_connector::coupling::IntraBodySignals;
use ultron_connector::diagnostics::{LatencyPercentiles, OrganTelemetrySnapshot, write_rolling_report};
use ultron_connector::discovery::{HotplugDebouncer, PowerRecoveryEvent, handle_power_event};
use ultron_connector::json::{JsonVal, json_escape, parse_json};
use ultron_connector::lifecycle::{HEARTBEAT_INTERVAL_MS, OrganFsm, OrganState};
use ultron_connector::negotiation::{CapacityState, ThermalTier, effective_fps, negotiate_modality};
use ultron_connector::organ_memory::{LinkHwStats, OrganHwPreset, OrganMemoryStore};
use ultron_connector::plugin_host::{PluginChannelHealth, SidecarPlugin};
use ultron_connector::registry::{BodyProfile, SenseIdentity, SenseOwner};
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
use ultron_organ_mouth::{MouthOrgan, SpeechPriority, SpeechResult, UtteranceRequest};
use ultron_win32_bridge::audio_wasapi::WasapiCapture;
use ultron_win32_bridge::daemon_proto::{
    DownlinkMsg, decode_hex, parse_downlink_messages, parse_sense_context, validate_body_id,
};
use ultron_win32_bridge::desktop::{
    DpiScale, Win32DesktopBackend, enable_per_monitor_dpi_awareness, get_active_window_title,
    get_cursor_pos, get_screen_resolution, is_kill_switch_pressed, send_mouse_click,
    send_unicode_text,
};
use ultron_win32_bridge::power_hotplug::{OsEventWatcher, OsLifecycleEvent};
use ultron_win32_bridge::screen_dxgi::{DxgiCaptureOutcome, DxgiDuplicator};
use ultron_win32_bridge::shm_win32::OsShmChannel;

struct LiveMouthEnv {
    identity: SenseIdentity,
    consent: ConsentMatrix,
    time_sync: TimeSync,
    privacy_sensitive: bool,
    intra: IntraBodySignals,
}

enum MouthCmd {
    Enqueue {
        req: UtteranceRequest,
    },
    Cancel(String),
    Stop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OutcomeAck {
    Applied,
    AlreadySettledDuplicate,
    Rejected(u16),
}

fn post_outcome_report(
    transport: &HttpJsonV1Transport,
    intent_id: &str,
    status: &str,
    _tick: u64,
    reflex_reason: Option<&str>,
    observed_post_state_ref: Option<&str>,
    observed_effects_json: &str,
    priority: &str,
) -> Result<OutcomeAck, String> {
    let reason_json = reflex_reason.map(json_escape).unwrap_or_else(|| "null".to_string());
    let post_ref_json = observed_post_state_ref.map(json_escape).unwrap_or_else(|| "null".to_string());
    let body = format!(
        "{{\"intent_id\":{},\"execution_status\":{},\"reflex_reason\":{},\"observed_post_state_ref\":{},\"observed_effects\":{},\"priority\":{}}}",
        json_escape(intent_id),
        json_escape(status),
        reason_json,
        post_ref_json,
        observed_effects_json,
        json_escape(priority),
    );
    let resp = transport.send_outcome(&body)?;
    if resp.status == 200 || resp.status == 202 {
        Ok(OutcomeAck::Applied)
    } else if resp.status == 409 && resp.body.contains("duplicate_already_settled") {
        Ok(OutcomeAck::AlreadySettledDuplicate)
    } else {
        Ok(OutcomeAck::Rejected(resp.status))
    }
}

fn main() {
    let _dpi_aware = enable_per_monitor_dpi_awareness();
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
    let mut vram_budget_mb = 7168.0f64;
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
            "--vram-mb" if i + 1 < args.len() => {
                if let Ok(v) = args[i + 1].parse::<f64>() {
                    if v.is_finite() && v >= 0.0 {
                        vram_budget_mb = v;
                    }
                }
                i += 2;
            }
            "--plugin" if i + 1 < args.len() => { plugin_specs.push(args[i + 1].clone()); i += 2; }
            "--allow-screen" => { allow_screen = true; i += 1; }
            "--allow-mic" => { allow_mic = true; i += 1; }
            "--allow-actuate" => { allow_actuate = true; i += 1; }
            other => {
                eprintln!("unknown or incomplete CLI argument '{}'", other);
                std::process::exit(2);
            }
        }
    }

    // Reject path traversal / namespace injection inside `body_id` (`AUD-H38d`)!
    if !validate_body_id(&body_id) {
        eprintln!("invalid --body-id '{}' (allowed: 1..64 of [A-Za-z0-9_-])", body_id);
        std::process::exit(2);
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

    // Validate credentials BEFORE creating `data_dir` or writing `.consent` to disk.
    let bearer = std::env::var("ULTRON_API_TOKEN").ok().filter(|s| !s.is_empty());
    let hmac_secret = match std::env::var("ULTRON_BODY_SECRET_HEX") {
        Ok(h) if !h.trim().is_empty() => match decode_hex(&h) {
            Some(sec) => Some(sec),
            None => {
                eprintln!("invalid ULTRON_BODY_SECRET_HEX (expected non-empty even-length hex); refusing silent unauthenticated downgrade");
                std::process::exit(2);
            }
        },
        _ => None,
    };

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
        if let Err(e) = consent.save_atomic(&consent_path) {
            eprintln!("warning: consent.save_atomic failed: {}", e);
        }
    }
    let mut last_consent_mtime = std::fs::metadata(&consent_path)
        .and_then(|m| m.modified())
        .ok();

    let omem_path = data_dir.join(format!("{}.omem", body_id));
    let mut omem_corrupt = false;
    let mut omem = if omem_path.exists() {
        match OrganMemoryStore::load_verified(&omem_path) {
            Ok(store) => store,
            Err(e) => {
                eprintln!(
                    "warning: corrupt OrganMemoryStore '{}' ({}); preserving file without overwriting",
                    omem_path.display(),
                    e
                );
                omem_corrupt = true;
                OrganMemoryStore::new()
            }
        }
    } else {
        OrganMemoryStore::new()
    };

    let nonce_path = data_dir.join(format!("{}.nonce", body_id));
    let initial_nonce = std::fs::read_to_string(&nonce_path)
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .unwrap_or(0);
    static TMP_SEQ: AtomicU64 = AtomicU64::new(1);
    let persist_nonce = |n: u64| {
        if let Err(e) = std::fs::create_dir_all(&data_dir) {
            eprintln!("warning: create data_dir for nonce failed: {}", e);
            return;
        }
        let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp = nonce_path.with_extension(format!("{}.{}.tmp", std::process::id(), seq));
        let write_res = (|| -> std::io::Result<()> {
            use std::io::Write;
            let mut f = std::fs::OpenOptions::new()
                .create(true)
                .truncate(true)
                .write(true)
                .open(&tmp)?;
            f.write_all(n.to_string().as_bytes())?;
            f.flush()?;
            f.sync_all()
        })();
        if let Err(e) = write_res {
            let _ = std::fs::remove_file(&tmp);
            eprintln!("warning: write nonce temp failed: {}", e);
            return;
        }
        if let Err(e) = std::fs::rename(&tmp, &nonce_path) {
            let _ = std::fs::remove_file(&tmp);
            eprintln!("warning: rename nonce file failed: {}", e);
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
    let mut wasapi = if allow_mic && consent.get(CapabilityKey::MicAmbient) == ConsentDecision::Allow {
        WasapiCapture::open_default_mic().ok()
    } else {
        None
    };
    let mut kernel_shm = OsShmChannel::create_restricted(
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
        "{{\"body_id\":{},\"channels\":[{}],\"primitives\":[{{\"primitive_name\":\"mouse_move\",\"reversibility\":\"Reversible\"}},{{\"primitive_name\":\"mouse_click\",\"reversibility\":\"PartiallyReversible\"}},{{\"primitive_name\":\"key_type\",\"reversibility\":\"PartiallyReversible\"}},{{\"primitive_name\":\"speak_tts\",\"reversibility\":\"Reversible\"}},{{\"primitive_name\":\"set_online_tts\",\"reversibility\":\"PartiallyReversible\"}}]}}",
        json_escape(&body_id),
        cap_channels.join(",")
    );
    let ts_shared = Arc::new(Mutex::new(TimeSync::new()));
    let cap_t0 = Instant::now();
    let cap_w0 = now_unix_ms() as f64;
    match transport.send_capability(&cap_body) {
        Ok(resp) if resp.status == 200 || resp.status == 202 => {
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
        Ok(resp) => {
            eprintln!(
                "capability handshake rejected status={} body={}",
                resp.status, resp.body
            );
            std::process::exit(1);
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
    let active_speech_id: Arc<Mutex<Option<(String, u64)>>> = Arc::new(Mutex::new(None));
    let mut in_flight_speak_intents: std::collections::BTreeMap<String, ExecutableCommand> =
        std::collections::BTreeMap::new();
    let mut saliency = SaliencyGate::new();
    let mut loop_counter = 0u64;
    let mut last_eye_absent_key = String::new();

    // Dedicated decoupled `1.2 s` heartbeat thread.
    let estop_latched = Arc::new(AtomicBool::new(false));
    let estop_stop = Arc::clone(&stop);
    let estop_flag = Arc::clone(&estop_latched);
    let motor_estop = Arc::clone(&runner.e_stop);
    let estop_cg = Arc::clone(&mouth_cancel_gen);
    let estop_thread = thread::spawn(move || {
        while !estop_stop.load(Ordering::Acquire) {
            if is_kill_switch_pressed() {
                motor_estop.store(true, Ordering::Release);
                estop_flag.store(true, Ordering::Release);
                estop_cg.fetch_add(1, Ordering::AcqRel);
                break;
            }
            thread::sleep(Duration::from_millis(1));
        }
    });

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
                            let cur_gen = wait_cg.load(Ordering::Acquire);
                            if let Ok(g) = wait_speech_id.lock() {
                                if let Some((ref sid, expected_gen)) = *g {
                                    if sid == iid && cur_gen == expected_gen {
                                        wait_cg.fetch_add(1, Ordering::AcqRel);
                                    }
                                }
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
    // Reserve VRAM budget cleanly BEFORE spawning co-located GPU sidecars (`AUD-H03`, 8 GB RTX 5060 headroom).
    const EYE_YOLO_DEPTH_VRAM_MB: f64 = 1800.0;
    const EAR_INT8_VRAM_MB: f64 = 1100.0;
    const EAR_FP16_VRAM_MB: f64 = 1800.0;
    let mut capacity = CapacityState::new(4096.0, vram_budget_mb, 100.0, 16.0);
    let mut eye_vram_reserved = 0.0f64;
    let mut ear_vram_reserved = 0.0f64;
    let mut eye_sidecar = if enable_eye_sidecar && dxgi.is_some() {
        let want_eye_gpu = eye_device != "cpu";
        let can_spawn_eye = !want_eye_gpu || capacity.vram_mb.try_reserve(EYE_YOLO_DEPTH_VRAM_MB);
        if !can_spawn_eye {
            eprintln!(
                "warning: insufficient VRAM budget ({:.0} MB free) for Eye ML sidecar; continuing DSP-only",
                capacity.vram_mb.available()
            );
            None
        } else {
            if want_eye_gpu {
                eye_vram_reserved = EYE_YOLO_DEPTH_VRAM_MB;
            }
            match EyeMlSidecar::spawn(&EyeSidecarConfig {
                python_exe: eye_python_exe,
                script_path: eye_script_path,
                model_path: eye_model_path,
                depth_model: if eye_depth_model.is_dir() { Some(eye_depth_model) } else { None },
                device: eye_device,
                conf_threshold: 0.35,
                imgsz: 640,
            }) {
                Ok(sc) => {
                    if !sc.active_ep.starts_with("CUDA") && eye_vram_reserved > 0.0 {
                        capacity.vram_mb.release(eye_vram_reserved);
                        eye_vram_reserved = 0.0;
                    }
                    Some(sc)
                }
                Err(e) => {
                    if eye_vram_reserved > 0.0 {
                        capacity.vram_mb.release(eye_vram_reserved);
                        eye_vram_reserved = 0.0;
                    }
                    eprintln!("warning: Eye ML sidecar failed to start (continuing DSP-only): {}", e);
                    None
                }
            }
        }
    } else {
        None
    };
    let mut eye_ep_str = eye_sidecar
        .as_ref()
        .map(|s| s.active_ep.clone())
        .unwrap_or_else(|| "none".to_string());
    let eye_depth_ready = eye_sidecar.as_ref().is_some_and(|s| s.depth_ready);
    if let Some(ref sc) = eye_sidecar {
        eye.link.active_ep = sc.execution_provider().to_string();
    }

    // Wire `negotiation` (`CapacityState`, modality honesty, thermal governor),
    // `tf_tree` (synced with `/body/calibration`), `plugin_host`, and `diagnostics`!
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
        // Use `splitn(3, ':')` so Windows drive letters (`C:\...`) are preserved (`AUD-H36`)!
        let mut it = spec.splitn(3, ':');
        if let (Some(pid), Some(ch), Some(prog)) = (it.next(), it.next(), it.next()) {
            if !pid.is_empty() && !ch.is_empty() && !prog.is_empty() {
                let _ = capacity.sensor_channels.try_reserve(1.0);
                plugins.push(SidecarPlugin::spawn(pid, ch, prog, &[]));
            } else {
                eprintln!("warning: ignoring malformed --plugin spec '{}' (empty field)", spec);
            }
        } else {
            eprintln!("warning: ignoring malformed --plugin spec '{}' (expected id:channel:program)", spec);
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
        // Default co-located Whisper to `int8_float16` when Vision GPU sidecar is active (`AUD-H03`).
        let colocated_gpu = eye_vram_reserved > 0.0;
        let need_ear_vram = if colocated_gpu {
            EAR_INT8_VRAM_MB
        } else {
            EAR_FP16_VRAM_MB
        };
        let (eff_dev, eff_ct) = if ear_whisper_device == "cpu" {
            ("cpu".to_string(), Some("int8".to_string()))
        } else if capacity.vram_mb.try_reserve(need_ear_vram) {
            ear_vram_reserved = need_ear_vram;
            (
                ear_whisper_device.clone(),
                if colocated_gpu {
                    Some("int8_float16".to_string())
                } else {
                    None
                },
            )
        } else {
            eprintln!(
                "warning: insufficient VRAM budget ({:.0} MB free) for Whisper GPU; falling back to CPU int8",
                capacity.vram_mb.available()
            );
            ("cpu".to_string(), Some("int8".to_string()))
        };
        match EarMlSidecar::spawn(&EarSidecarConfig {
            python_exe: ear_python_exe,
            script_path: ear_script_path,
            vad_model: ear_vad_model,
            whisper_model: ear_whisper_model,
            device: eff_dev,
            compute_type: eff_ct,
            language_hint: ear_whisper_lang,
        }) {
            Ok(sc) => {
                if !sc.active_ep.starts_with("cuda") && ear_vram_reserved > 0.0 {
                    capacity.vram_mb.release(ear_vram_reserved);
                    ear_vram_reserved = 0.0;
                }
                Some(sc)
            }
            Err(e) => {
                if ear_vram_reserved > 0.0 {
                    capacity.vram_mb.release(ear_vram_reserved);
                    ear_vram_reserved = 0.0;
                }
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
    mouth.cancel_gen = Arc::clone(&mouth_cancel_gen);
    mouth.speaking_flag = Arc::clone(&mouth_speaking_flag);
    let mouth_active_prio: Arc<AtomicU8> = mouth.active_priority_handle();
    let mouth_dropped = Arc::new(AtomicU64::new(0));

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
    let online_tts_flag = Arc::new(AtomicBool::new(saved_online_tts));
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
        let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp = policy_path.with_extension(format!("{}.{}.tmp", std::process::id(), seq));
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

    // Dedicated shared live environment for `Mouth` so consent revocation & privacy masking
    // apply atomically with ZERO dropped `UpdateEnv` messages (`AUD-H02`)!
    let mouth_live_env = Arc::new(Mutex::new(LiveMouthEnv {
        identity: eye.link.identity.clone(),
        consent: consent.clone(),
        time_sync: eye.link.time_sync.clone(),
        privacy_sensitive: true,
        intra: IntraBodySignals::default(),
    }));
    let mouth_env_worker = Arc::clone(&mouth_live_env);
    // Dedicated async `Mouth` worker thread so slow Piper/SAPI5/Edge TTS NEVER starves
    // DXGI, 100 ms WASAPI capture, VAD barge-in, `AbortIntent`, or `PowerSuspend` (`AUD-C08`)!
    let (mouth_cmd_tx, mouth_cmd_rx) = mpsc::sync_channel::<MouthCmd>(32);
    let (mouth_res_tx, mouth_res_rx) = mpsc::channel::<SpeechResult>();
    let mouth_stop = Arc::clone(&stop);
    let mouth_online = Arc::clone(&online_tts_flag);
    let mouth_speech_id = Arc::clone(&active_speech_id);
    let mouth_cg_worker = Arc::clone(&mouth_cancel_gen);
    let mouth_dropped_worker = Arc::clone(&mouth_dropped);
    let mouth_thread = thread::spawn(move || {
        let mut prev_internal_drops = 0u64;
        let handle_cmd = |cmd: MouthCmd, mouth: &mut MouthOrgan, res_tx: &mpsc::Sender<SpeechResult>| -> bool {
            match cmd {
                MouthCmd::Enqueue { req } => {
                    let uid = req.utterance_id.clone();
                    if !mouth.enqueue(req) {
                        eprintln!("warning: mouth worker queue full or wrong target; dropped utterance");
                        let _ = res_tx.send(SpeechResult {
                            utterance_id: uid,
                            execution_status: "RejectedPrecondition",
                            played_ms: 0,
                            used_lightweight_voice: false,
                            backend_used: "none",
                            detail: Some("mouth_queue_full_or_wrong_target".to_string()),
                        });
                    }
                    true
                }
                MouthCmd::Cancel(uid) => {
                    if mouth.cancel_queued(&uid) {
                        let _ = res_tx.send(SpeechResult {
                            utterance_id: uid,
                            execution_status: "Cancelled",
                            played_ms: 0,
                            used_lightweight_voice: false,
                            backend_used: "none",
                            detail: Some("aborted_while_queued".to_string()),
                        });
                    }
                    true
                }
                MouthCmd::Stop => false,
            }
        };
        while !mouth_stop.load(Ordering::Acquire) {
            loop {
                match mouth_cmd_rx.try_recv() {
                    Ok(cmd) => {
                        if !handle_cmd(cmd, &mut mouth, &mouth_res_tx) {
                            return;
                        }
                    }
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => return,
                }
            }
            if mouth.pending_len() == 0 {
                match mouth_cmd_rx.recv_timeout(Duration::from_millis(25)) {
                    Ok(cmd) => {
                        if !handle_cmd(cmd, &mut mouth, &mouth_res_tx) {
                            return;
                        }
                    }
                    Err(mpsc::RecvTimeoutError::Timeout) => continue,
                    Err(mpsc::RecvTimeoutError::Disconnected) => return,
                }
            }
            let cur_internal_drops = mouth.link.dropped_frames.load(Ordering::Relaxed);
            if cur_internal_drops > prev_internal_drops {
                mouth_dropped_worker
                    .fetch_add(cur_internal_drops - prev_internal_drops, Ordering::Relaxed);
                prev_internal_drops = cur_internal_drops;
            }
            let cur_intra = if let Ok(env) = mouth_env_worker.lock() {
                mouth.link.identity = env.identity.clone();
                mouth.link.consent = env.consent.clone();
                mouth.link.time_sync = env.time_sync.clone();
                hybrid_synth.privacy_sensitive = env.privacy_sensitive;
                env.intra.clone()
            } else {
                // Lock poisoned -> fail closed to Deny!
                let mut deny_all = ConsentMatrix::default();
                for cap in CapabilityKey::ALL {
                    deny_all.set(cap, ConsentDecision::Deny);
                }
                mouth.link.consent = deny_all;
                hybrid_synth.privacy_sensitive = true;
                IntraBodySignals::default()
            };
            hybrid_synth.set_online_enabled(mouth_online.load(Ordering::Acquire));
            let expected_gen = mouth_cg_worker.load(Ordering::Acquire);
            if let Some(next_id) = mouth.peek_next_id().map(str::to_string) {
                if let Ok(mut g) = mouth_speech_id.lock() {
                    *g = Some((next_id, expected_gen));
                }
            }
            let spoken_res = mouth.speak_next_with_gen(&mut hybrid_synth, &cur_intra, Some(expected_gen));
            if let Ok(mut g) = mouth_speech_id.lock() {
                *g = None;
            }
            if let Some(sr) = spoken_res {
                let _ = mouth_res_tx.send(sr);
            }
        }
    });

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
    let mut suspended = false;
    let mut last_noise_floor_db: Option<f64> = None;
    let mut last_focus_region: Option<String> = None;
    let mut hotplug_debouncer = HotplugDebouncer::new();

    loop {
        if estop_latched.load(Ordering::Acquire) || is_kill_switch_pressed() {
            estop_latched.store(true, Ordering::Release);
            runner.trigger_e_stop();
            mouth_cancel_gen.fetch_add(1, Ordering::AcqRel);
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
            // Flush in-flight async `speak_tts` WAL entries so they never stay stuck as `Dispatched` (`AUD-H02`).
            for (iid, cmd) in std::mem::take(&mut in_flight_speak_intents) {
                if let Ok(out) = runner.complete_async_intent(
                    &cmd,
                    "LocalReflexOverride",
                    None,
                    Some("local_estop_kill_switch".to_string()),
                    "critical",
                ) {
                    if let Ok(ack) = post_outcome_report(
                        &transport,
                        &iid,
                        out.execution_status,
                        cur_tick,
                        out.reflex_reason.as_deref(),
                        out.observed_post_state_ref.as_deref(),
                        "{}",
                        out.priority,
                    ) {
                        if matches!(ack, OutcomeAck::Applied | OutcomeAck::AlreadySettledDuplicate) {
                            let _ = runner.mark_outcome_acked(&iid);
                        }
                    }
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
        if let Some(limit) = run_ms {
            if start_instant.elapsed() >= Duration::from_millis(limit) {
                break;
            }
        }

        // Live consent reload on EVERY loop iteration (cheap local metadata check; fail closed on corruption!).
        {
            let cur_mtime = std::fs::metadata(&consent_path)
                .and_then(|m| m.modified())
                .ok();
            if cur_mtime.is_some() && cur_mtime != last_consent_mtime {
                last_consent_mtime = cur_mtime;
                match ConsentMatrix::load_verified(&consent_path) {
                    Ok(new_c) => {
                        consent = new_c;
                        println!("reloaded live ConsentMatrix from '{}'", consent_path.display());
                    }
                    Err(e) => {
                        eprintln!(
                            "CRITICAL: corrupt live consent reload '{}' ({}); failing closed to ALL Deny",
                            consent_path.display(),
                            e
                        );
                        let mut deny_all = ConsentMatrix::default();
                        for cap in CapabilityKey::ALL {
                            deny_all.set(cap, ConsentDecision::Deny);
                        }
                        consent = deny_all;
                    }
                }
            }
        }

        // 1. OS hotplug & sleep/wake events (re-probe hardware & re-send honest `/capability`!).
        let mut recap_needed = false;
        if let Some(ref w) = os_watcher {
            while let Ok(ev) = w.rx.try_recv() {
                if let (Ok(mut f), Ok(mut id)) = (fsm_shared.lock(), identity.lock()) {
                    match ev {
                        OsLifecycleEvent::PowerSuspend => {
                            let _ = handle_power_event(PowerRecoveryEvent::Suspend, &mut f, &mut id, now_unix_ms());
                            suspended = true;
                            mouth_cancel_gen.fetch_add(1, Ordering::AcqRel);
                            if dxgi.take().is_some() {
                                capacity.sensor_channels.release(1.0);
                            }
                            if wasapi.take().is_some() {
                                capacity.sensor_channels.release(1.0);
                            }
                            ear_speech_buf.clear();
                            ear_in_speech = false;
                            ear_silence_chunks = 0;
                            if let Some(ref mut sc) = ear_sidecar {
                                let _ = sc.reset_vad();
                            }
                            recap_needed = true;
                        }
                        OsLifecycleEvent::PowerResume => {
                            let _ = handle_power_event(PowerRecoveryEvent::Resume, &mut f, &mut id, now_unix_ms());
                            suspended = false;
                            if dxgi.is_none()
                                && allow_screen
                                && consent.get(CapabilityKey::ScreenCapture) == ConsentDecision::Allow
                            {
                                dxgi = DxgiDuplicator::open_primary().ok();
                                if dxgi.is_some() {
                                    let _ = capacity.sensor_channels.try_reserve(1.0);
                                }
                            }
                            if wasapi.is_none()
                                && allow_mic
                                && consent.get(CapabilityKey::MicAmbient) == ConsentDecision::Allow
                            {
                                wasapi = WasapiCapture::open_default_mic().ok();
                                if wasapi.is_some() {
                                    let _ = capacity.sensor_channels.try_reserve(1.0);
                                }
                            }
                            let _ = f.transition(OrganState::Streaming, "resume", now_unix_ms(), false);
                            recap_needed = true;
                        }
                        OsLifecycleEvent::DeviceChange(code) => {
                            println!("hotplug WM_DEVICECHANGE wparam=0x{:x} (debounced)", code);
                            hotplug_debouncer.notify("usb_hotplug", true, now_unix_ms());
                        }
                    }
                }
            }
        }
        for (_dev, _plugged) in hotplug_debouncer.flush_settled(now_unix_ms()) {
            if !suspended {
                if dxgi.is_none()
                    && allow_screen
                    && consent.get(CapabilityKey::ScreenCapture) == ConsentDecision::Allow
                {
                    dxgi = DxgiDuplicator::open_primary().ok();
                    if dxgi.is_some() {
                        let _ = capacity.sensor_channels.try_reserve(1.0);
                    }
                }
                if wasapi.is_none()
                    && allow_mic
                    && consent.get(CapabilityKey::MicAmbient) == ConsentDecision::Allow
                {
                    wasapi = WasapiCapture::open_default_mic().ok();
                    if wasapi.is_some() {
                        let _ = capacity.sensor_channels.try_reserve(1.0);
                    }
                }
            }
            recap_needed = true;
        }
        if recap_needed {
            let mut live_ch: Vec<&str> = Vec::new();
            if dxgi.is_some() { live_ch.push("screen_capture"); }
            if wasapi.is_some() { live_ch.push("mic_ambient"); }
            let ch_json: Vec<String> = live_ch.iter().map(|c| format!("\"{}\"", c)).collect();
            let recap_body = format!(
                "{{\"body_id\":{},\"channels\":[{}],\"primitives\":[{{\"primitive_name\":\"mouse_move\",\"reversibility\":\"Reversible\"}},{{\"primitive_name\":\"mouse_click\",\"reversibility\":\"PartiallyReversible\"}},{{\"primitive_name\":\"key_type\",\"reversibility\":\"PartiallyReversible\"}},{{\"primitive_name\":\"speak_tts\",\"reversibility\":\"Reversible\"}},{{\"primitive_name\":\"set_online_tts\",\"reversibility\":\"PartiallyReversible\"}}]}}",
                json_escape(&body_id),
                ch_json.join(",")
            );
            let recap_t0 = Instant::now();
            let recap_w0 = now_unix_ms() as f64;
            match transport.send_capability(&recap_body) {
                Ok(resp) if resp.status == 200 => {
                    let rtt_ms = recap_t0.elapsed().as_secs_f64() * 1000.0;
                    if let Ok(v) = parse_json(&resp.body) {
                        if let Some(o) = v.as_obj() {
                            if let (Some(epoch), Some(st_ms), Some(tk)) = (
                                o.get("server_epoch").and_then(JsonVal::as_u64),
                                o.get("server_time_ms").and_then(JsonVal::as_f64),
                                o.get("server_tick").and_then(JsonVal::as_u64),
                            ) {
                                if let Ok(mut ts) = ts_shared.lock() {
                                    ts.record_roundtrip(recap_w0, recap_w0 + rtt_ms, st_ms, tk, epoch);
                                }
                            }
                        }
                    }
                }
                Ok(resp) => {
                    eprintln!("warning: recap /capability rejected HTTP {} body={}", resp.status, resp.body);
                }
                Err(e) => {
                    eprintln!("warning: recap /capability failed: {}", e);
                }
            }
            sync_tf_from_runtime(&mut tf_tree, transport.as_ref(), &mut tf_edges_count);
        }

        // Synchronize live `SenseIdentity`, `ConsentMatrix`, and `TimeSync` into all 4 organs (zero stale forks!).
        if let Ok(live_id) = identity.lock() {
            eye.link.identity = live_id.clone();
            ear.link.identity = live_id.clone();
            manip.link.identity = live_id.clone();
        }
        if let Ok(live_ts) = ts_shared.lock() {
            eye.link.time_sync = live_ts.clone();
            ear.link.time_sync = live_ts.clone();
            manip.link.time_sync = live_ts.clone();
        }
        eye.link.consent = consent.clone();
        ear.link.consent = consent.clone();
        manip.link.consent = consent.clone();

        let active_title = get_active_window_title();
        let _cursor = get_cursor_pos().ok();
        let cur_tick = ts_shared.lock().map(|t| t.last_server_tick).unwrap_or(0);
        let intra = IntraBodySignals {
            mouth_speaking: mouth_speaking_flag.load(Ordering::Acquire),
            context: eye.link.identity.context,
            ..IntraBodySignals::default()
        };
        let cur_privacy = eye.link.identity.context.is_privacy_sensitive()
            || ultron_connector::consent::is_sensitive_window_title(active_title.as_deref());
        // Cancel active speech immediately when `SpeakerTts` consent is revoked (`AUD-H02`).
        if consent.get(CapabilityKey::SpeakerTts) != ConsentDecision::Allow
            && mouth_speaking_flag.load(Ordering::Acquire)
        {
            mouth_cancel_gen.fetch_add(1, Ordering::AcqRel);
        }
        if let Ok(mut env) = mouth_live_env.lock() {
            env.identity = eye.link.identity.clone();
            env.consent = consent.clone();
            env.time_sync = eye.link.time_sync.clone();
            env.privacy_sensitive = cur_privacy;
            env.intra = intra.clone();
        }

        // Drain completed utterances from the async `Mouth` worker thread and finish WAL/outcomes!
        while let Ok(sr) = mouth_res_rx.try_recv() {
            println!(
                "mouth spoken id={} status={} backend={} lightweight={} ms={} detail={:?}",
                sr.utterance_id, sr.execution_status, sr.backend_used, sr.used_lightweight_voice, sr.played_ms, sr.detail
            );
            if let Some(cmd) = in_flight_speak_intents.remove(&sr.utterance_id) {
                let raw_status = match sr.execution_status {
                    "ObservedEffect" => "ObservedEffect",
                    "NoObservableChange" => "NoObservableChange",
                    "RejectedPrecondition" => "RejectedPrecondition",
                    "Cancelled" => "Cancelled",
                    "Failed" => "Failed",
                    _ => "Unknown",
                };
                let post_ref = if sr.played_ms > 0 {
                    Some(format!("audio:{}:{}ms", sr.backend_used, sr.played_ms))
                } else {
                    None
                };
                match runner.complete_async_intent(
                    &cmd,
                    raw_status,
                    post_ref,
                    sr.detail.clone(),
                    if raw_status == "Cancelled" { "critical" } else { "normal" },
                ) {
                    Ok(out) => {
                        let eff_json = format!(
                            "{{\"played_ms\":{},\"backend\":{},\"lightweight\":{}}}",
                            sr.played_ms,
                            json_escape(sr.backend_used),
                            sr.used_lightweight_voice
                        );
                        if let Ok(ack) = post_outcome_report(
                            &transport,
                            &cmd.intent_id,
                            out.execution_status,
                            cur_tick,
                            out.reflex_reason.as_deref(),
                            out.observed_post_state_ref.as_deref(),
                            &eff_json,
                            out.priority,
                        ) {
                            match ack {
                                OutcomeAck::Applied => {
                                    let _ = runner.mark_outcome_acked(&cmd.intent_id);
                                    outcomes_sent += 1;
                                }
                                OutcomeAck::AlreadySettledDuplicate => {
                                    let _ = runner.mark_outcome_acked(&cmd.intent_id);
                                }
                                OutcomeAck::Rejected(_) => {}
                            }
                        }
                    }
                    Err(e) => eprintln!("warning: complete_async_intent '{}' failed: {}", cmd.intent_id, e),
                }
            }
        }

        // 2. Drain downlink, ALWAYS handle `AbortIntent` FIRST before executing anything (`docs/07 §4.7`)!
        let mut drained = Vec::new();
        while let Ok(msg) = dl_rx.try_recv() {
            drained.push(msg);
        }
        let mut non_aborts = Vec::new();
        for msg in drained {
            if let DownlinkMsg::AbortIntent(iid) = msg {
                let _ = mouth_cmd_tx.try_send(MouthCmd::Cancel(iid.clone()));
                runner.mark_aborted(iid);
            } else {
                non_aborts.push(msg);
            }
        }
        for msg in non_aborts {
            if estop_latched.load(Ordering::Acquire) || is_kill_switch_pressed() {
                estop_latched.store(true, Ordering::Release);
                mouth_cancel_gen.fetch_add(1, Ordering::AcqRel);
                break;
            }
            match msg {
                DownlinkMsg::AbortIntent(_) => unreachable!(),
                DownlinkMsg::Speak {
                    id,
                    text,
                    priority,
                    target_body_id,
                } => {
                    if let Err(e) = mouth_cmd_tx.try_send(MouthCmd::Enqueue {
                        req: UtteranceRequest {
                            utterance_id: id.clone(),
                            text,
                            priority,
                            target_body_id,
                        },
                    }) {
                        mouth_dropped.fetch_add(1, Ordering::Relaxed);
                        eprintln!("warning: dropped outbound_comm id={} ({})", id, e);
                    }
                }
                DownlinkMsg::Action {
                    intent_id,
                    effect,
                    x,
                    y,
                    coords_physical,
                    button,
                    text,
                    issued_at_tick: _,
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
                            if let Ok(OutcomeAck::Applied) = post_outcome_report(
                                &transport,
                                &intent_id,
                                "RejectedPrecondition",
                                cur_tick,
                                Some("target_body_mismatch"),
                                None,
                                "{}",
                                "normal",
                            ) {
                                outcomes_sent += 1;
                            }
                            continue;
                        }
                    }
                    let Some(max_effort_val) = max_effort else {
                        if let Ok(OutcomeAck::Applied) = post_outcome_report(
                            &transport,
                            &intent_id,
                            "RejectedPrecondition",
                            cur_tick,
                            Some("missing_safety_bounds_max_effort_ratio"),
                            None,
                            "{}",
                            "normal",
                        ) {
                            outcomes_sent += 1;
                        }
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
                                if let Ok(OutcomeAck::Applied) = post_outcome_report(
                                    &transport,
                                    &intent_id,
                                    "RejectedPrecondition",
                                    cur_tick,
                                    Some(reason),
                                    None,
                                    "{}",
                                    "normal",
                                ) {
                                    outcomes_sent += 1;
                                }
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
                                        online_tts_flag.store(enabled, Ordering::Release);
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
                                        if let Ok(ack) = post_outcome_report(
                                            &transport,
                                            &intent_id,
                                            out.execution_status,
                                            cur_tick,
                                            out.reflex_reason.as_deref(),
                                            out.observed_post_state_ref.as_deref(),
                                            &eff_json,
                                            out.priority,
                                        ) {
                                            match ack {
                                                OutcomeAck::Applied => {
                                                    let _ = runner.mark_outcome_acked(&intent_id);
                                                    outcomes_sent += 1;
                                                }
                                                OutcomeAck::AlreadySettledDuplicate => {
                                                    let _ = runner.mark_outcome_acked(&intent_id);
                                                }
                                                OutcomeAck::Rejected(_) => {}
                                            }
                                        }
                                    }
                                    Err(e) => {
                                        if let Ok(OutcomeAck::Applied) = post_outcome_report(
                                            &transport,
                                            &intent_id,
                                            "Failed",
                                            cur_tick,
                                            Some(&e),
                                            None,
                                            "{}",
                                            "normal",
                                        ) {
                                            outcomes_sent += 1;
                                        }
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
                            // Phase 1 durable WAL check + async dispatch to `mouth_thread` (`AUD-C08`, `AUD-H35`).
                            match runner.begin_async_intent(
                                &cmd,
                                &consent,
                                eye.link.identity.context,
                                active_title.as_deref(),
                            ) {
                                Ok(Some(early)) => {
                                    if let Ok(OutcomeAck::Applied) = post_outcome_report(
                                        &transport,
                                        &intent_id,
                                        early.execution_status,
                                        cur_tick,
                                        early.reflex_reason.as_deref(),
                                        early.observed_post_state_ref.as_deref(),
                                        "{}",
                                        early.priority,
                                    ) {
                                        outcomes_sent += 1;
                                    }
                                }
                                Ok(None) => {
                                    match mouth_cmd_tx.try_send(MouthCmd::Enqueue {
                                        req: UtteranceRequest {
                                            utterance_id: intent_id.clone(),
                                            text: t,
                                            priority: SpeechPriority::Normal,
                                            target_body_id: Some(body_id.clone()),
                                        },
                                    }) {
                                        Ok(()) => {
                                            in_flight_speak_intents.insert(intent_id, cmd);
                                        }
                                        Err(_) => {
                                            mouth_dropped.fetch_add(1, Ordering::Relaxed);
                                            if let Ok(out) = runner.complete_async_intent(
                                                &cmd,
                                                "RejectedPrecondition",
                                                None,
                                                Some("mouth_worker_queue_full".to_string()),
                                                "normal",
                                            ) {
                                                if let Ok(ack) = post_outcome_report(
                                                    &transport,
                                                    &intent_id,
                                                    out.execution_status,
                                                    cur_tick,
                                                    out.reflex_reason.as_deref(),
                                                    None,
                                                    "{}",
                                                    out.priority,
                                                ) {
                                                    match ack {
                                                        OutcomeAck::Applied => {
                                                            let _ = runner.mark_outcome_acked(&intent_id);
                                                            outcomes_sent += 1;
                                                        }
                                                        OutcomeAck::AlreadySettledDuplicate => {
                                                            let _ = runner.mark_outcome_acked(&intent_id);
                                                        }
                                                        OutcomeAck::Rejected(_) => {}
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                Err(e) => {
                                    if let Ok(OutcomeAck::Applied) = post_outcome_report(
                                        &transport,
                                        &intent_id,
                                        "Failed",
                                        cur_tick,
                                        Some(&e),
                                        None,
                                        "{}",
                                        "normal",
                                    ) {
                                        outcomes_sent += 1;
                                    }
                                }
                            }
                        } else {
                            if let Ok(OutcomeAck::Applied) = post_outcome_report(
                                &transport,
                                &intent_id,
                                "RejectedPrecondition",
                                cur_tick,
                                Some("missing_text"),
                                None,
                                "{}",
                                "normal",
                            ) {
                                outcomes_sent += 1;
                            }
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
                                    if let Ok(ack) = post_outcome_report(
                                        &transport,
                                        &intent_id,
                                        out.execution_status,
                                        cur_tick,
                                        out.reflex_reason.as_deref(),
                                        out.observed_post_state_ref.as_deref(),
                                        &eff_json,
                                        out.priority,
                                    ) {
                                        match ack {
                                            OutcomeAck::Applied => {
                                                let _ = runner.mark_outcome_acked(&intent_id);
                                                outcomes_sent += 1;
                                            }
                                            OutcomeAck::AlreadySettledDuplicate => {
                                                let _ = runner.mark_outcome_acked(&intent_id);
                                            }
                                            OutcomeAck::Rejected(_) => {}
                                        }
                                    }
                                }
                                Err(e) => {
                                    if let Ok(OutcomeAck::Applied) = post_outcome_report(
                                        &transport,
                                        &intent_id,
                                        "RejectedPrecondition",
                                        cur_tick,
                                        Some(&e),
                                        None,
                                        "{}",
                                        "normal",
                                    ) {
                                        outcomes_sent += 1;
                                    }
                                }
                            }
                        } else {
                            if let Ok(OutcomeAck::Applied) = post_outcome_report(
                                &transport,
                                &intent_id,
                                "RejectedPrecondition",
                                cur_tick,
                                Some("missing_xy"),
                                None,
                                "{}",
                                "normal",
                            ) {
                                outcomes_sent += 1;
                            }
                        }
                    } else if effect == "mouse_click" {
                        let right_btn = button
                            .as_deref()
                            .is_some_and(|b| b.eq_ignore_ascii_case("right"));
                        let target_xy = match (x, y) {
                            (Some(rx), Some(ry)) => Some(if coords_physical {
                                dpi.physical_to_logical(rx, ry)
                            } else {
                                (rx, ry)
                            }),
                            _ => None,
                        };
                        let cmd = ExecutableCommand {
                            intent_id: intent_id.clone(),
                            actuator_id: "cursor".into(),
                            capability: CapabilityKey::MouseKeyboard,
                            coordination_group_id,
                            allow_irreversible,
                            is_irreversible,
                            human_confirmed: false,
                            effort_ratio: 0.25,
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
                            |estop| {
                                if let Some((tx, ty)) = target_xy {
                                    ultron_win32_bridge::desktop::set_cursor_pos(
                                        tx.round() as i32,
                                        ty.round() as i32,
                                    )?;
                                }
                                if estop.load(Ordering::Acquire) {
                                    return Err("local_estop_kill_switch".to_string());
                                }
                                send_mouse_click(right_btn)
                            },
                            || {
                                let (cx, cy) = get_cursor_pos().ok()?;
                                if let Some((tx, ty)) = target_xy {
                                    if (cx as f64 - tx).abs() > 4.0
                                        || (cy as f64 - ty).abs() > 4.0
                                    {
                                        return None;
                                    }
                                }
                                Some(format!(
                                    "click:{}:cursor={},{}",
                                    if right_btn { "right" } else { "left" },
                                    cx,
                                    cy
                                ))
                            },
                        );
                        match exec_res {
                            Ok(out) => {
                                let eff_json = format!(
                                    "{{\"button\":{}}}",
                                    json_escape(if right_btn { "right" } else { "left" })
                                );
                                if let Ok(ack) = post_outcome_report(
                                    &transport,
                                    &intent_id,
                                    out.execution_status,
                                    cur_tick,
                                    out.reflex_reason.as_deref(),
                                    out.observed_post_state_ref.as_deref(),
                                    &eff_json,
                                    out.priority,
                                ) {
                                    match ack {
                                        OutcomeAck::Applied => {
                                            let _ = runner.mark_outcome_acked(&intent_id);
                                            outcomes_sent += 1;
                                        }
                                        OutcomeAck::AlreadySettledDuplicate => {
                                            let _ = runner.mark_outcome_acked(&intent_id);
                                        }
                                        OutcomeAck::Rejected(_) => {}
                                    }
                                }
                            }
                            Err(e) => {
                                if let Ok(OutcomeAck::Applied) = post_outcome_report(
                                    &transport,
                                    &intent_id,
                                    "Failed",
                                    cur_tick,
                                    Some(&e),
                                    None,
                                    "{}",
                                    "normal",
                                ) {
                                    outcomes_sent += 1;
                                }
                            }
                        }
                    } else if effect == "key_type" {
                        match text.filter(|s| !s.is_empty()) {
                            None => {
                                if let Ok(OutcomeAck::Applied) = post_outcome_report(
                                    &transport,
                                    &intent_id,
                                    "RejectedPrecondition",
                                    cur_tick,
                                    Some("missing_text"),
                                    None,
                                    "{}",
                                    "normal",
                                ) {
                                    outcomes_sent += 1;
                                }
                            }
                            Some(ref t) if t.chars().count() > 512 => {
                                if let Ok(OutcomeAck::Applied) = post_outcome_report(
                                    &transport,
                                    &intent_id,
                                    "RejectedPrecondition",
                                    cur_tick,
                                    Some("text_exceeds_512_chars"),
                                    None,
                                    "{}",
                                    "normal",
                                ) {
                                    outcomes_sent += 1;
                                }
                            }
                            Some(t) => {
                                let cmd = ExecutableCommand {
                                    intent_id: intent_id.clone(),
                                    actuator_id: "keyboard".into(),
                                    capability: CapabilityKey::MouseKeyboard,
                                    coordination_group_id,
                                    allow_irreversible,
                                    is_irreversible,
                                    human_confirmed: false,
                                    effort_ratio: 0.25,
                                    max_effort_ratio: max_effort_val,
                                    max_duration_ms,
                                    abort_on_reflex,
                                    abort_policy,
                                };
                                let typed_units = Arc::new(AtomicU64::new(0));
                                let typed_read = Arc::clone(&typed_units);
                                let exec_res = runner.execute_in_context(
                                    &cmd,
                                    &consent,
                                    eye.link.identity.context,
                                    active_title.as_deref(),
                                    |estop| {
                                        if estop.load(Ordering::Acquire) {
                                            return Err("local_estop_kill_switch".to_string());
                                        }
                                        let n = send_unicode_text(&t)?;
                                        typed_units.store(n as u64, Ordering::Release);
                                        Ok(())
                                    },
                                    || {
                                        let n = typed_read.load(Ordering::Acquire);
                                        if n > 0 {
                                            Some(format!("keyboard:typed_utf16_units={}", n))
                                        } else {
                                            None
                                        }
                                    },
                                );
                                match exec_res {
                                    Ok(out) => {
                                        let n = typed_units.load(Ordering::Acquire);
                                        let eff_json = format!("{{\"typed_units\":{}}}", n);
                                        if let Ok(ack) = post_outcome_report(
                                            &transport,
                                            &intent_id,
                                            out.execution_status,
                                            cur_tick,
                                            out.reflex_reason.as_deref(),
                                            out.observed_post_state_ref.as_deref(),
                                            &eff_json,
                                            out.priority,
                                        ) {
                                            match ack {
                                                OutcomeAck::Applied => {
                                                    let _ = runner.mark_outcome_acked(&intent_id);
                                                    outcomes_sent += 1;
                                                }
                                                OutcomeAck::AlreadySettledDuplicate => {
                                                    let _ = runner.mark_outcome_acked(&intent_id);
                                                }
                                                OutcomeAck::Rejected(_) => {}
                                            }
                                        }
                                    }
                                    Err(e) => {
                                        if let Ok(OutcomeAck::Applied) = post_outcome_report(
                                            &transport,
                                            &intent_id,
                                            "Failed",
                                            cur_tick,
                                            Some(&e),
                                            None,
                                            "{}",
                                            "normal",
                                        ) {
                                            outcomes_sent += 1;
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        if let Ok(OutcomeAck::Applied) = post_outcome_report(
                            &transport,
                            &intent_id,
                            "RejectedPrecondition",
                            cur_tick,
                            Some("unsupported_effect"),
                            None,
                            "{}",
                            "normal",
                        ) {
                            outcomes_sent += 1;
                        }
                    }
                }
            }
        }

        // 3. Real WASAPI live microphone -> `EarOrgan` (ducking + critical alarm + barge-in + AbsentSignal!).
        if !suspended {
        if let Some(ref mic) = wasapi {
            if let Ok(pcm) = mic.read_mono_i16_le() {
                if pcm.len() >= 1024 && (pcm.len() % 2 == 0) {
                    if let Ok((feat_opt, vad_state, obs_json)) =
                        ear.process_pcm_chunk_with_title(&pcm, &intra, active_title.as_deref())
                    {
                        if let Some(ref feat) = feat_opt {
                            last_noise_floor_db = Some(feat.noise_floor_db);
                        }
                        if feat_opt.is_some() {
                            if let Some(ref mut shm) = kernel_shm {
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
                            // Strictly gate buffering + Whisper transcription on live `MicStt` consent (`AUD-C03`)!
                            let stt_permitted = ear.link.check_capture_consent_in_context(
                                CapabilityKey::MicStt,
                                intra.context,
                                active_title.as_deref(),
                            ) == PrivacyCheck::Permitted;
                            let mut drop_sidecar = false;
                            if !stt_permitted {
                                if ear_in_speech || !ear_speech_buf.is_empty() {
                                    ear_speech_buf.clear();
                                    ear_in_speech = false;
                                    ear_silence_chunks = 0;
                                    if let Some(ref mut sc) = ear_sidecar {
                                        let _ = sc.reset_vad();
                                    }
                                }
                            } else if let Some(ref mut sc) = ear_sidecar {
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
                                                    match ear.build_language_inbound_json_with_title(&hyp, &intra, active_title.as_deref()) {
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
                                if ear_vram_reserved > 0.0 {
                                    capacity.vram_mb.release(ear_vram_reserved);
                                    ear_vram_reserved = 0.0;
                                }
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
                        if vad_state == VadState::Speech
                            && mouth_speaking_flag.load(Ordering::Acquire)
                        {
                            MouthOrgan::trigger_barge_in_shared(
                                mouth_active_prio.as_ref(),
                                mouth_cancel_gen.as_ref(),
                            );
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
        }
        if !suspended {
        if let Some(ref mut dup) = dxgi {
            let screen_check = eye.link.check_capture_consent_in_context(
                CapabilityKey::ScreenCapture,
                intra.context,
                active_title.as_deref(),
            );
            if thermal_tier == Some(ThermalTier::Critical) {
                // Critical thermal governor halts screen capture (`fps_cap == 0`).
            } else if screen_check != PrivacyCheck::Permitted {
                // Never acquire raw DXGI framebuffer after consent revocation or sensitive window mask (`F06`)!
                saliency = SaliencyGate::new();
                let (health_str, reason_str) = match screen_check {
                    PrivacyCheck::Masked { reason, .. } => ("Occluded", reason),
                    PrivacyCheck::Denied { reason } => ("Unavailable", reason),
                    PrivacyCheck::Permitted => unreachable!(),
                };
                let abs_json = eye.link.build_absent_observation(
                    "screen_frame",
                    "screen_capture",
                    CapabilityKey::ScreenCapture,
                    health_str,
                    reason_str,
                    "consent_guard",
                    now_unix_ns(),
                    false,
                );
                if abs_json != last_eye_absent_key {
                    last_eye_absent_key = abs_json.clone();
                    if let Ok(st) = eye.link.send_observation(transport.as_ref(), &abs_json) {
                        if st == 200 || st == 202 {
                            sent_obs += 1;
                        }
                    }
                }
            } else {
            match dup.capture_frame(100) {
                Ok(DxgiCaptureOutcome::Frame(frame)) => {
                    dpi = DpiScale::from_dimensions(lw, lh, frame.width, frame.height);
                    let teacher_opt = eye_sidecar
                        .as_mut()
                        .map(|s| s as &mut dyn VisionTeacher);
                    let mut eye_res = eye.process_frame_with_teacher(
                        &frame.as_raw_image(),
                        CapabilityKey::ScreenCapture,
                        active_title.clone(),
                        &intra,
                        teacher_opt,
                    );
                    if let Err(ref e) = eye_res {
                        if eye_sidecar.is_some() {
                            eprintln!(
                                "warning: eye_sidecar failed ({}); disabling sidecar and falling back to DSP",
                                e
                            );
                            eye_sidecar = None;
                            if eye_vram_reserved > 0.0 {
                                capacity.vram_mb.release(eye_vram_reserved);
                                eye_vram_reserved = 0.0;
                            }
                            eye_ep_str = "CPU".to_string();
                            eye.link.active_ep = "CPU".to_string();
                            eye_res = eye.process_frame_with_teacher(
                                &frame.as_raw_image(),
                                CapabilityKey::ScreenCapture,
                                active_title,
                                &intra,
                                None,
                            );
                        } else {
                            eprintln!("warning: eye DSP process_frame failed: {}", e);
                        }
                    }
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
                                last_focus_region = sum
                                    .focus_region
                                    .map(|f| format!("{:.2},{:.2},{:.2},{:.2}", f.x, f.y, f.w, f.h));
                                saliency.should_forward_frame(
                                    "screen_capture",
                                    &frame.bgra_bytes,
                                    sum.scene_diff_ratio,
                                    0.001,
                                )
                            }
                        };
                        if should_send {
                            match eye.link.send_observation(transport.as_ref(), &obs_json) {
                                Ok(st) if st == 200 || st == 202 => {
                                    sent_obs += 1;
                                }
                                Ok(st) => {
                                    eprintln!("warning: eye send_observation rejected HTTP {}", st);
                                }
                                Err(e) => {
                                    eprintln!("warning: eye send_observation error: {}", e);
                                }
                            }
                        }
                    }
                }
                Ok(DxgiCaptureOutcome::Timeout) => {}
                Ok(DxgiCaptureOutcome::AccessLost) => {
                    eprintln!("DXGI_ERROR_ACCESS_LOST — releasing slot & reinitializing duplicator");
                    drop(dxgi.take());
                    capacity.sensor_channels.release(1.0);
                    if let Ok(mut f) = fsm_shared.lock() {
                        let _ = f.transition(OrganState::Recovering, "dxgi_access_lost", now_unix_ms(), false);
                    }
                    dxgi = DxgiDuplicator::open_primary().ok();
                    if dxgi.is_some() {
                        let _ = capacity.sensor_channels.try_reserve(1.0);
                        if let Ok(mut f) = fsm_shared.lock() {
                            let _ = f.transition(OrganState::Streaming, "dxgi_recovered", now_unix_ms(), false);
                        }
                    }
                }
                Err(e) => {
                    eprintln!("DXGI error: {}", e);
                }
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
            // Retry durable `OutcomePendingAck` WAL entries so transient network drops never wedge WAL (`AUD-H38b`).
            for entry in runner.pending_ack_entries().into_iter().take(4) {
                if let Ok(ack) = post_outcome_report(
                    &transport,
                    &entry.intent_id,
                    &entry.final_outcome_status,
                    cur_tick,
                    Some("wal_retry_ack"),
                    entry.observed_post_state_ref.as_deref(),
                    "{}",
                    "normal",
                ) {
                    match ack {
                        OutcomeAck::Applied => {
                            let _ = runner.mark_outcome_acked(&entry.intent_id);
                            outcomes_sent += 1;
                        }
                        OutcomeAck::AlreadySettledDuplicate => {
                            let _ = runner.mark_outcome_acked(&entry.intent_id);
                        }
                        OutcomeAck::Rejected(_) => {}
                    }
                }
            }
            diag_seq = diag_seq.saturating_add(1);
            let elapsed_s = start_instant.elapsed().as_secs_f64().max(0.001);
            let (p50, _p95, _p99) = rtt_percentiles.summary();
            let fsm_str = fsm_shared
                .lock()
                .map(|f| f.state().as_str().to_string())
                .unwrap_or_else(|_| "UNKNOWN".to_string());
            let snap = OrganTelemetrySnapshot {
                organ_id: body_id.clone(),
                focus_region: last_focus_region.clone(),
                ignored_count: saliency.skipped_duplicates,
                noise_floor_db: last_noise_floor_db,
                fatigue_score: 0.0,
                actual_fps: (sent_obs as f64) / elapsed_s,
                target_fps: target_fps as f64,
                calibration_drift: None,
                thermal_tier: thermal_str.clone(),
                rtt_ms: p50,
                dropped_frames: eye
                    .link
                    .dropped_frames
                    .load(Ordering::Relaxed)
                    .saturating_add(ear.link.dropped_frames.load(Ordering::Relaxed))
                    .saturating_add(mouth_dropped.load(Ordering::Relaxed))
                    .saturating_add(manip.link.dropped_frames.load(Ordering::Relaxed)),
                active_ep: if eye_sidecar.is_some() { eye_ep_str.clone() } else { ear_ep_str.clone() },
                fsm_state: fsm_str,
            };
            let _ = write_rolling_report(&diag_dir, "connector", diag_seq, &snap.to_json());
        }
        thread::sleep(Duration::from_millis(effective_interval_ms));
    }

    stop.store(true, Ordering::Release);
    let _ = mouth_cmd_tx.try_send(MouthCmd::Stop);
    let _ = estop_thread.join();
    let _ = mouth_thread.join();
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
            focus_region: last_focus_region.clone(),
            ignored_count: saliency.skipped_duplicates,
            noise_floor_db: last_noise_floor_db,
            fatigue_score: 0.0,
            actual_fps: (sent_obs as f64) / elapsed_s,
            target_fps: target_fps as f64,
            calibration_drift: None,
            thermal_tier: thermal_str.clone(),
            rtt_ms: p50,
            dropped_frames: eye
                .link
                .dropped_frames
                .load(Ordering::Relaxed)
                .saturating_add(ear.link.dropped_frames.load(Ordering::Relaxed))
                .saturating_add(mouth_dropped.load(Ordering::Relaxed))
                .saturating_add(manip.link.dropped_frames.load(Ordering::Relaxed)),
            active_ep: if eye_sidecar.is_some() { eye_ep_str.clone() } else { ear_ep_str.clone() },
            fsm_state: "STOPPED".to_string(),
        };
        let _ = write_rolling_report(&diag_dir, "connector", diag_seq, &snap.to_json());
        if !omem_corrupt {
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
            if let Err(e) = omem.save_atomic(&omem_path) {
                eprintln!("warning: omem.save_atomic failed: {}", e);
            }
        }
    }
    println!(
        "ultron_connectord stopped cleanly screen_obs={} audio_obs={} ear_stt={} outcomes={} dpi={:.2}x{:.2} skipped_static={} nonce={}",
        sent_obs, audio_obs, ear_stt_sent, outcomes_sent, dpi.scale_x, dpi.scale_y, saliency.skipped_duplicates, transport.current_nonce()
    );
}
