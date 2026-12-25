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
use ultron_connector::discovery::{PowerRecoveryEvent, handle_power_event};
use ultron_connector::json::{JsonVal, json_escape, parse_json};
use ultron_connector::lifecycle::{HEARTBEAT_INTERVAL_MS, OrganFsm, OrganState};
use ultron_connector::organ_memory::OrganMemoryStore;
use ultron_connector::registry::{BodyProfile, SenseContext, SenseIdentity, SenseOwner};
use ultron_connector::time_sync::TimeSync;
use ultron_connector::transport::{HttpAuthConfig, HttpJsonV1Transport};
use ultron_connector::wire::{MsgType, now_unix_ms, now_unix_ns};
use ultron_organ_common::OrganBridgeLink;
use ultron_organ_ear::EarOrgan;
use ultron_organ_ear::vad::VadState;
use ultron_organ_eye::EyeOrgan;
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
    },
    Action {
        intent_id: String,
        effect: String,
        x: Option<f64>,
        y: Option<f64>,
        coords_physical: bool,
        text: Option<String>,
        allow_irreversible: bool,
        max_effort: f64,
    },
}

fn parse_downlink_messages(json_text: &str) -> Vec<DownlinkMsg> {
    let Ok(val) = parse_json(json_text) else {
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
            let text = co
                .get("question_to_ask")
                .and_then(JsonVal::as_str)
                .map(str::to_string)
                .or_else(|| {
                    co.get("grounded_claims")
                        .and_then(JsonVal::as_arr)
                        .and_then(|a| a.first())
                        .and_then(JsonVal::as_obj)
                        .and_then(|o| o.get("statement"))
                        .and_then(JsonVal::as_str)
                        .map(str::to_string)
                });
            if let Some(t) = text {
                let priority = if kind == "RefuseSafeHold" {
                    SpeechPriority::SafetyCritical
                } else {
                    SpeechPriority::Normal
                };
                out.push(DownlinkMsg::Speak {
                    id: format!("comm_{}_{}", now_unix_ms(), idx),
                    text: t,
                    priority,
                    target_body_id: target,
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
            let sb = io.get("safety_bounds").and_then(JsonVal::as_obj);
            let allow_irrev = sb.and_then(|s| s.get("allow_irreversible")).and_then(JsonVal::as_bool).unwrap_or(false);
            let max_effort = sb.and_then(|s| s.get("max_effort_ratio")).and_then(JsonVal::as_f64).unwrap_or(1.0);
            out.push(DownlinkMsg::Action {
                intent_id: iid.to_string(),
                effect: effect.to_string(),
                x: num_param("x"),
                y: num_param("y"),
                coords_physical,
                text: str_param("text"),
                allow_irreversible: allow_irrev,
                max_effort,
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
) {
    let reason_json = reflex_reason.map(json_escape).unwrap_or_else(|| "null".to_string());
    let body = format!(
        "{{\"intent_id\":{},\"execution_status\":{},\"completion_clock\":{},\"reflex_reason\":{},\"observed_effects\":{{}}}}",
        json_escape(intent_id),
        json_escape(status),
        tick,
        reason_json
    );
    let _ = transport.send_outcome(&body);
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

    let consent_path = data_dir.join(format!("{}.consent", body_id));
    let mut consent = if consent_path.exists() {
        ConsentMatrix::load_verified(&consent_path).unwrap_or_else(|e| {
            eprintln!("warning: corrupt consent store ({}), using profile defaults", e);
            ConsentMatrix::from_profile_defaults(&profile.consent_defaults)
        })
    } else {
        ConsentMatrix::from_profile_defaults(&profile.consent_defaults)
    };
    if allow_screen { consent.set(CapabilityKey::ScreenCapture, ConsentDecision::Allow); }
    if allow_mic { consent.set(CapabilityKey::MicAmbient, ConsentDecision::Allow); }
    if allow_actuate { consent.set(CapabilityKey::MouseKeyboard, ConsentDecision::Allow); }
    let _ = consent.save_atomic(&consent_path);

    let omem_path = data_dir.join(format!("{}.omem", body_id));
    let _omem = if omem_path.exists() {
        OrganMemoryStore::load_verified(&omem_path).unwrap_or_default()
    } else {
        OrganMemoryStore::new()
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
            0,
        ) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("transport init failed: {}", e);
                std::process::exit(2);
            }
        },
    );

    let cap_channels: Vec<String> = profile.default_channels.iter().map(|c| format!("\"{}\"", c)).collect();
    let cap_body = format!("{{\"body_id\":\"{}\",\"channels\":[{}]}}", body_id, cap_channels.join(","));
    let ts_shared = Arc::new(Mutex::new(TimeSync::new()));
    match transport.send_capability(&cap_body) {
        Ok(resp) => {
            println!("capability status={} body={}", resp.status, resp.body);
            if let Ok(v) = parse_json(&resp.body) {
                if let Some(o) = v.as_obj() {
                    if let (Some(epoch), Some(st_ms), Some(tk)) = (
                        o.get("server_epoch").and_then(|x| x.as_u64()),
                        o.get("server_time_ms").and_then(|x| x.as_f64()),
                        o.get("tick").and_then(|x| x.as_u64()),
                    ) {
                        let now = now_unix_ms() as f64;
                        if let Ok(mut ts) = ts_shared.lock() {
                            ts.record_roundtrip(now, now, st_ms, tk, epoch);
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
    let identity = Arc::new(Mutex::new(SenseIdentity::new(
        body_id.clone(),
        SenseOwner::User("self".to_string()),
        SenseContext::Office,
        None,
    )));

    let (dl_tx, dl_rx) = mpsc::channel::<DownlinkMsg>();
    let mouth_cancel_gen = Arc::new(AtomicU64::new(0));
    let mouth_speaking_flag = Arc::new(AtomicBool::new(false));

    // Dedicated decoupled `1.2 s` heartbeat thread.
    let hb_stop = Arc::clone(&stop);
    let hb_t = Arc::clone(&transport);
    let hb_ts = Arc::clone(&ts_shared);
    let hb_bid = body_id.clone();
    let hb_thread = thread::spawn(move || {
        while !hb_stop.load(Ordering::Acquire) {
            let t0 = Instant::now();
            let w0 = now_unix_ms() as f64;
            let body = format!("{{\"body_id\":\"{}\",\"steady_state\":true}}", hb_bid);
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

    // Dedicated `GET /intents/wait` push/abort listener thread.
    let wait_stop = Arc::clone(&stop);
    let wait_t = Arc::clone(&transport);
    let wait_cg = Arc::clone(&mouth_cancel_gen);
    let wait_thread = thread::spawn(move || {
        while !wait_stop.load(Ordering::Acquire) {
            match wait_t.wait_intents(16, 500) {
                Ok(resp) if resp.status == 200 => {
                    for msg in parse_downlink_messages(&resp.body) {
                        if matches!(msg, DownlinkMsg::AbortIntent(_)) {
                            wait_cg.fetch_add(1, Ordering::AcqRel);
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

    // Real Win32 power/hotplug watcher, DXGI screen, WASAPI mic, DACL kernel SHM!
    let os_watcher = OsEventWatcher::start().ok();
    let mut dxgi = if allow_screen { DxgiDuplicator::open_primary().ok() } else { None };
    let wasapi = if allow_mic { WasapiCapture::open_default_mic().ok() } else { None };
    let kernel_shm = OsShmChannel::create_restricted(
        &format!("Local\\ultron_{}_media", body_id),
        1024 * 1024,
    )
    .ok();

    let (lw, lh) = get_screen_resolution();
    let mut dpi = DpiScale::from_dimensions(lw, lh, lw, lh);
    let mut desktop_backend = Win32DesktopBackend;

    let base_id = identity.lock().unwrap().clone();
    let mut eye = EyeOrgan::new(
        OrganBridgeLink::new(base_id.clone(), "eye", "local", consent.clone(), None, "CPU"),
        "screen_capture",
    );
    let ear_sr = wasapi.as_ref().map(|w| w.info.sample_rate_hz).unwrap_or(16_000);
    let mut ear = EarOrgan::new(
        OrganBridgeLink::new(base_id.clone(), "ear", "local", consent.clone(), None, "CPU"),
        "mic_ambient",
        ear_sr,
        512,
        None,
    )
    .expect("valid ear config");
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
    let saved_online_tts = std::fs::read_to_string(&policy_path)
        .ok()
        .and_then(|txt| parse_json(&txt).ok())
        .and_then(|v| v.as_obj().and_then(|o| o.get("online_tts_enabled")).and_then(JsonVal::as_bool))
        .unwrap_or(true);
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
    if !saved_online_tts {
        hybrid_synth.set_online_enabled(false);
    }
    let persist_voice_policy = |enabled: bool| {
        let _ = std::fs::create_dir_all(&data_dir);
        let _ = std::fs::write(
            &policy_path,
            format!("{{\"online_tts_enabled\":{}}}", enabled),
        );
    };

    let manip_bounds = WorkspaceBounds2D {
        min_x: 0.0,
        min_y: 0.0,
        max_x: lw.saturating_sub(1) as f64,
        max_y: lh.saturating_sub(1) as f64,
    };
    let manip = ManipulatorOrgan::new(
        OrganBridgeLink::new(base_id, "manipulator", "local", consent.clone(), None, "CPU"),
        manip_bounds,
    );

    println!(
        "ultron_connectord started body={} endpoint={} logical={}x{} dxgi={} wasapi={} shm={} voice_plugin={} piper={} watcher={}",
        body_id,
        endpoint,
        lw,
        lh,
        dxgi.is_some(),
        wasapi.is_some(),
        kernel_shm.is_some(),
        voice_plugin_url.is_some(),
        piper_attached,
        os_watcher.is_some()
    );

    let start_instant = Instant::now();
    let mut sent_obs = 0u64;
    let mut audio_obs = 0u64;
    let mut outcomes_sent = 0u64;

    loop {
        if let Some(limit) = run_ms {
            if start_instant.elapsed() >= Duration::from_millis(limit) {
                break;
            }
        }
        if is_kill_switch_pressed() {
            runner.trigger_e_stop();
            mouth.trigger_barge_in();
            eprintln!("GLOBAL KILL-SWITCH Ctrl+Alt+Shift+X triggered — halting connector!");
            break;
        }

        // 1. OS hotplug & sleep/wake events.
        if let Some(ref w) = os_watcher {
            while let Ok(ev) = w.rx.try_recv() {
                if let (Ok(mut f), Ok(mut id)) = (fsm_shared.lock(), identity.lock()) {
                    match ev {
                        OsLifecycleEvent::PowerSuspend => {
                            let _ = handle_power_event(PowerRecoveryEvent::Suspend, &mut f, &mut id, now_unix_ms());
                        }
                        OsLifecycleEvent::PowerResume => {
                            let _ = handle_power_event(PowerRecoveryEvent::Resume, &mut f, &mut id, now_unix_ms());
                            dxgi = if allow_screen { DxgiDuplicator::open_primary().ok() } else { None };
                        }
                        OsLifecycleEvent::DeviceChange(code) => {
                            println!("hotplug WM_DEVICECHANGE wparam=0x{:x}", code);
                        }
                    }
                }
            }
        }

        let active_title = get_active_window_title();
        let _cursor = get_cursor_pos().ok();
        let cur_tick = ts_shared.lock().map(|t| t.last_server_tick).unwrap_or(0);
        let intra = IntraBodySignals {
            mouth_speaking: mouth.speaking_flag.load(Ordering::Acquire),
            context: eye.link.identity.context,
            ..IntraBodySignals::default()
        };

        // 2. Drain downlink intents, aborts, and speech commands.
        while let Ok(msg) = dl_rx.try_recv() {
            match msg {
                DownlinkMsg::AbortIntent(iid) => {
                    runner.mark_aborted(iid);
                }
                DownlinkMsg::Speak {
                    id,
                    text,
                    priority,
                    target_body_id,
                } => {
                    mouth.enqueue(UtteranceRequest {
                        utterance_id: id,
                        text,
                        priority,
                        target_body_id,
                    });
                }
                DownlinkMsg::Action {
                    intent_id,
                    effect,
                    x,
                    y,
                    coords_physical,
                    text,
                    allow_irreversible,
                    max_effort,
                } => {
                    if effect == "set_online_tts" {
                        let enabled = text
                            .as_deref()
                            .map(|s| s.eq_ignore_ascii_case("true") || s == "1")
                            .unwrap_or(false);
                        hybrid_synth.set_online_enabled(enabled);
                        persist_voice_policy(enabled);
                        println!("voice_policy updated online_tts_enabled={}", enabled);
                        post_outcome_report(
                            &transport,
                            &intent_id,
                            "ObservedEffect",
                            cur_tick,
                            None,
                        );
                        outcomes_sent += 1;
                    } else if effect == "speak_tts" {
                        if let Some(t) = text {
                            mouth.enqueue(UtteranceRequest {
                                utterance_id: intent_id,
                                text: t,
                                priority: SpeechPriority::Normal,
                                target_body_id: Some(body_id.clone()),
                            });
                        } else {
                            post_outcome_report(&transport, &intent_id, "RejectedPrecondition", cur_tick, Some("missing_text"));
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
                                coordination_group_id: None,
                                allow_irreversible,
                                is_irreversible: false,
                                human_confirmed: false,
                                effort_ratio: 0.2,
                                max_effort_ratio: max_effort,
                                max_duration_ms: 1500,
                                abort_on_reflex: true,
                                abort_policy: AbortPolicyMode::HaltImmediately,
                            };
                            if let Ok((out, _)) = manip.execute_move(
                                &mut runner,
                                &cmd,
                                &mut desktop_backend,
                                Point2D { x: lx, y: ly },
                            ) {
                                post_outcome_report(
                                    &transport,
                                    &intent_id,
                                    out.execution_status,
                                    cur_tick,
                                    out.reflex_reason.as_deref(),
                                );
                                let _ = runner.mark_outcome_acked(&intent_id);
                                outcomes_sent += 1;
                            }
                        } else {
                            post_outcome_report(&transport, &intent_id, "RejectedPrecondition", cur_tick, Some("missing_xy"));
                            outcomes_sent += 1;
                        }
                    }
                }
            }
        }

        // Speak next queued utterance (privacy-aware: never sends Payment/Bedroom text to cloud!).
        hybrid_synth.privacy_sensitive = eye.link.identity.context.is_privacy_sensitive()
            || ultron_connector::consent::is_sensitive_window_title(active_title.as_deref());
        if let Some(sr) = mouth.speak_next(&mut hybrid_synth, &intra) {
            println!(
                "mouth spoken id={} status={} backend={} ms={}",
                sr.utterance_id, sr.execution_status, hybrid_synth.last_backend_used, sr.played_ms
            );
        }

        // 3. Real WASAPI live microphone -> `EarOrgan` (AEC + critical alarm + barge-in!).
        if let Some(ref mic) = wasapi {
            if let Ok(pcm) = mic.read_mono_i16_le() {
                if pcm.len() >= 1024 && (pcm.len() % 2 == 0) {
                    ear.link.time_sync.last_server_tick = cur_tick;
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
                        }
                        if vad_state == VadState::Speech && mouth.speaking_flag.load(Ordering::Acquire) {
                            mouth.trigger_barge_in();
                        }
                        if vad_state != VadState::Silence {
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

        // 4. Real DXGI Desktop Duplication -> `EyeOrgan` (updates live `DpiScale`!).
        if let Some(ref mut dup) = dxgi {
            match dup.capture_frame(100) {
                Ok(DxgiCaptureOutcome::Frame(frame)) => {
                    dpi = DpiScale::from_dimensions(lw, lh, frame.width, frame.height);
                    eye.link.time_sync.last_server_tick = cur_tick;
                    if let Ok((_, obs_json)) = eye.process_frame(
                        &frame.as_raw_image(),
                        CapabilityKey::ScreenCapture,
                        active_title,
                        &intra,
                    ) {
                        if let Ok(st) = eye.link.send_observation(transport.as_ref(), &obs_json) {
                            if st == 200 || st == 202 {
                                sent_obs += 1;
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
        thread::sleep(Duration::from_millis(sample_interval_ms));
    }

    stop.store(true, Ordering::Release);
    let _ = hb_thread.join();
    let _ = wait_thread.join();
    if let Some(w) = os_watcher {
        w.stop();
    }
    println!(
        "ultron_connectord stopped cleanly screen_obs={} audio_obs={} outcomes={} dpi={:.2}x{:.2}",
        sent_obs, audio_obs, outcomes_sent, dpi.scale_x, dpi.scale_y
    );
}
