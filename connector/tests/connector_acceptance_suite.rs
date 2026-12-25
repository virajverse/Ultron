//! Zero-mock adversarial acceptance tests for `ultron-connector` (`docs/07 §6`),
//! including a real process-to-process live integration test against `ultron-runtime.exe`.

use std::collections::BTreeMap;
use std::fs;
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use ultron_connector::command_runner::{AbortPolicyMode, CommandRunner, ExecutableCommand};
use ultron_connector::consent::{CapabilityKey, ConsentDecision, ConsentMatrix, PrivacyCheck};
use ultron_connector::coupling::{IntraBodySignals, evaluate_coupling};
use ultron_connector::diagnostics::{
    LatencyPercentiles, MAX_ROLLING_REPORTS, OrganTelemetrySnapshot, verify_sha256_manifest,
    write_rolling_report,
};
use ultron_connector::discovery::{HotplugDebouncer, PowerRecoveryEvent, handle_power_event};
use ultron_connector::ipc_shm::MediaShmRing;
use ultron_connector::json::parse_json;
use ultron_connector::lifecycle::{OrganFsm, OrganState};
use ultron_connector::negotiation::{
    CapacityState, ThermalTier, effective_fps, negotiate_modality, select_execution_provider,
};
use ultron_connector::organ_memory::{CameraHwPreset, OrganHwPreset, OrganMemoryStore};
use ultron_connector::plugin_host::{PluginChannelHealth, SidecarPlugin};
use ultron_connector::registry::{
    BodyProfile, HardwareFingerprint, NodeKind, RegisteredEndpoint, SenseContext, SenseIdentity,
    SenseOwner, SenseRegistry, TriggerWhy,
};
use ultron_connector::sensory_bridge::{
    AudioGateDecision, BridgeAuthority, CriticalAlert, ObservationDraft, OfflineAlertRing,
    SaliencyGate, build_observe_json,
};
use ultron_connector::tf_tree::{Pose3D, TfTree};
use ultron_connector::time_sync::TimeSync;
use ultron_connector::transport::{ConnectorTransport, HttpAuthConfig, HttpJsonV1Transport};
use ultron_connector::wire::{
    MsgType, TensorDescriptor, decode_ultf_frame, encode_hex_lower, encode_ultf_frame,
    now_unix_ms, now_unix_ns, sha256_hex, validate_jpeg_pre_decode,
    validate_ws_client_frame_header,
};

static SEQ: AtomicU64 = AtomicU64::new(1);

struct TempDir(PathBuf);
impl TempDir {
    fn new(tag: &str) -> Self {
        let p = std::env::temp_dir().join(format!(
            "ultron_conn_{}_{}_{}",
            tag,
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        Self(p)
    }
}
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Builds a tiny valid JPEG byte sequence containing an SOF0 marker with `(w, h)`.
fn synthetic_jpeg_sof0(w: u16, h: u16) -> Vec<u8> {
    let mut b = vec![0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x0B, 0x08];
    b.extend_from_slice(&h.to_be_bytes());
    b.extend_from_slice(&w.to_be_bytes());
    b.extend_from_slice(&[0x01, 0x01, 0x11, 0x00, 0xFF, 0xD9]);
    b
}

#[test]
fn test_all_11_profiles_identity_registry_and_consent_redaction() {
    let prof_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("profiles");
    let expected = [
        "windows_laptop",
        "gaming_laptop",
        "android_phone",
        "android_tablet",
        "robot",
        "drone",
        "jetson",
        "raspberry_pi",
        "mini_pc",
        "cloud_vm",
        "docker",
    ];
    for name in expected {
        let p = BodyProfile::load_from_path(prof_dir.join(format!("{}.json", name))).unwrap();
        assert_eq!(p.profile_id, name);
        assert!(!p.default_channels.is_empty());
    }

    let fp1 = HardwareFingerprint {
        vendor: "Lenovo".into(),
        product: "Legion".into(),
        serial: "SN-998877".into(),
        body_type: "gaming_laptop".into(),
        capabilities_root: "v1".into(),
    };
    let fp2 = HardwareFingerprint {
        serial: "".into(),
        ..fp1.clone()
    };
    assert_eq!(fp1.derive_body_id(), fp1.derive_body_id());
    assert!(fp2.derive_body_id().is_none());

    let mut reg = SenseRegistry::new();
    let id = SenseIdentity::new(
        fp1.derive_body_id().unwrap(),
        SenseOwner::User("viraj".into()),
        SenseContext::Office,
        Some("desk".into()),
    );
    let bid = id.body_id.clone();
    reg.register_body(id.clone());
    reg.register_endpoint(RegisteredEndpoint {
        body_id: bid.clone(),
        organ_id: "eye".into(),
        driver_id: "dxgi".into(),
        adapter_id: "adapter0".into(),
        endpoint_id: "screen0".into(),
        channel_name: "screen_capture".into(),
        frame_id: "screen0".into(),
        kind: NodeKind::Sensor,
        link_type: "dxgi".into(),
        nominal_reliability: None,
        online: true,
    })
    .unwrap();
    assert_eq!(reg.set_organ_online(&bid, "eye", false), 1);
    assert!(!reg.qualified_channels_for_body(&bid)[0].online);

    // Consent + payment/password/bedroom auto-redaction
    let mut consent = ConsentMatrix::default();
    consent.set(CapabilityKey::ScreenCapture, ConsentDecision::Allow);
    assert_eq!(
        consent.check_capture(CapabilityKey::ScreenCapture, SenseContext::Office, Some("VS Code")),
        PrivacyCheck::Permitted
    );
    assert_eq!(
        consent.check_capture(
            CapabilityKey::ScreenCapture,
            SenseContext::Office,
            Some("HDFC NetBanking - OTP Verification")
        ),
        PrivacyCheck::Masked {
            channel_health: "Occluded",
            reason: "privacy_masked"
        }
    );
    assert_eq!(
        consent.check_capture(CapabilityKey::ScreenCapture, SenseContext::Bedroom, None),
        PrivacyCheck::Masked {
            channel_health: "Occluded",
            reason: "privacy_masked"
        }
    );
    consent.revoke(CapabilityKey::ScreenCapture);
    assert_eq!(
        consent.check_capture(CapabilityKey::ScreenCapture, SenseContext::Office, None),
        PrivacyCheck::Denied {
            reason: "consent_revoked"
        }
    );
}

#[test]
fn test_typed_organ_memory_rejects_unknown_fields_and_detects_tamper() {
    let dir = TempDir::new("omem");
    let path = dir.0.join("laptop.omem");
    let mut store = OrganMemoryStore::new();
    store.put(
        "body_1",
        "eye",
        "low_light",
        OrganHwPreset::Camera(CameraHwPreset {
            exposure_ms: 16.5,
            gain: 2.2,
            white_balance: 4800,
            fov_deg: 78.0,
            preferred_res: (1280, 720),
            preferred_fps: 30,
        }),
    );
    store.save_atomic(&path).unwrap();
    let loaded = OrganMemoryStore::load_verified(&path).unwrap();
    assert_eq!(loaded, store);
    assert!(loaded.get("body_1", "eye", "bright_day").is_none());

    // Reject semantic / unknown field injection (`deny_unknown_fields`).
    let bad = r#"{"schema_ver":1,"presets":{"body_1::eye::low_light":{"kind":"camera","exposure_ms":16.5,"gain":2.2,"white_balance":4800,"fov_deg":78.0,"preferred_res":[1280,720],"preferred_fps":30,"user_belief":"hallucinated"}}}"#;
    assert!(OrganMemoryStore::from_json(bad).is_err());

    // Tamper 1 byte -> CRC-32C rejection!
    let mut raw = fs::read(&path).unwrap();
    let last = raw.len() - 1;
    raw[last] ^= 0xFF;
    fs::write(&path, raw).unwrap();
    assert!(OrganMemoryStore::load_verified(&path).is_err());
}

#[test]
fn test_dual_domain_timesync_and_kinematic_tf_tree() {
    let mut ts = TimeSync::new();
    ts.record_roundtrip(1000.0, 1080.0, 1140.0, 5, 111); // rtt=80ms, local_mid=1040, offset=+100ms
    assert!((ts.last_rtt_ms - 80.0).abs() < 1e-6);
    assert!((ts.clock_offset_ms() - 100.0).abs() < 1e-6);
    assert_eq!(ts.last_server_tick, 5);
    assert!(!ts.take_restart_flag());

    // Outlier RTT spike (>500ms) does NOT poison offset!
    ts.record_roundtrip(2000.0, 2900.0, 5000.0, 6, 111);
    assert!((ts.clock_offset_ms() - 100.0).abs() < 1e-6);
    assert_eq!(ts.last_server_tick, 6);

    // Server epoch change flags restart immediately!
    ts.record_roundtrip(3000.0, 3080.0, 3140.0, 1, 222);
    assert!(ts.take_restart_flag());

    // Kinematic TF tree: world -> neck (rotated 90 deg around Z) -> eye_l (translated +0.1 along X)
    let mut tf = TfTree::new();
    let s = (std::f64::consts::FRAC_PI_4).sin();
    let c = (std::f64::consts::FRAC_PI_4).cos();
    tf.set_transform(
        "world",
        "neck",
        100,
        Pose3D {
            translation: [0.0, 0.0, 1.5],
            rotation: [0.0, 0.0, s, c],
        },
    );
    tf.set_transform(
        "neck",
        "eye_l",
        100,
        Pose3D {
            translation: [0.1, 0.0, 0.0],
            rotation: [0.0, 0.0, 0.0, 1.0],
        },
    );
    let p_world = tf.transform_point_to("eye_l", "world", [1.0, 0.0, 0.0], 100).unwrap();
    // (1.1, 0, 0) rotated +90 deg Z -> (0, 1.1, 1.5)
    assert!(p_world[0].abs() < 1e-6 && (p_world[1] - 1.1).abs() < 1e-6 && (p_world[2] - 1.5).abs() < 1e-6);
}

#[test]
fn test_negotiation_thermal_coupling_fsm_power_and_hotplug() {
    let mut cap = CapacityState::new(16_000.0, 8_000.0, 100.0, 8.0);
    assert!(cap.vram_mb.try_reserve(4_000.0));
    assert!(!cap.vram_mb.try_reserve(5_000.0));
    cap.vram_mb.release(2_000.0);
    assert!(cap.vram_mb.try_reserve(5_000.0));

    let neg = negotiate_modality("depth_map", &["camera_rgb"], false);
    assert!(!neg.supported);
    assert!(neg.fallback_options.contains(&"monocular_proxy_uncalibrated".to_string()));

    let limits = ultron_connector::registry::ThermalLimitsC {
        warm: 70.0,
        hot: 78.0,
        critical: 85.0,
        emergency: 92.0,
    };
    assert_eq!(ThermalTier::evaluate(80.0, &limits), ThermalTier::Hot);
    assert_eq!(effective_fps(30, 20, ThermalTier::Warm, 30, 30), 15);
    assert_eq!(select_execution_provider(false, true, true), "CUDA_12.8+");
    assert_eq!(select_execution_provider(false, false, true), "DirectML");

    let coup = evaluate_coupling(&IntraBodySignals {
        mouth_speaking: true,
        high_motion_imu: true,
        thermal_tier: ThermalTier::Hot,
        battery_pct: Some(15.0),
        context: SenseContext::Payment,
    });
    assert!(coup.mic_aec_active);
    assert!(coup.camera_fast_shutter_hint);
    assert!(coup.throttle_heavy_teachers);
    assert!(coup.tts_use_lightweight_voice);
    assert!(coup.mask_screen_and_ocr);

    // Strict 11-state FSM rejects illegal jumps AND blocks FAILED->OFFLINE->DISCOVERED->INITIALIZING bypass!
    let mut fsm = OrganFsm::new(0);
    assert!(fsm.transition(OrganState::Streaming, "illegal", 1, false).is_err());
    fsm.transition(OrganState::Discovered, "probe", 2, false).unwrap();
    fsm.transition(OrganState::Initializing, "init", 3, false).unwrap();
    fsm.transition(OrganState::Ready, "ok", 4, false).unwrap();
    fsm.transition(OrganState::Streaming, "start", 5, false).unwrap();

    let mut id = SenseIdentity::new("b1", SenseOwner::SelfOwned, SenseContext::Office, None);
    let old_sess = id.session_id.clone();
    assert_eq!(handle_power_event(PowerRecoveryEvent::Suspend, &mut fsm, &mut id, 10).unwrap(), OrganState::Suspended);
    assert_eq!(handle_power_event(PowerRecoveryEvent::Resume, &mut fsm, &mut id, 20).unwrap(), OrganState::Ready);
    assert_ne!(id.session_id, old_sess);
    // Resume from invalid state (already Ready) MUST NOT mutate session_id!
    let stable_sess = id.session_id.clone();
    assert!(handle_power_event(PowerRecoveryEvent::Resume, &mut fsm, &mut id, 21).is_err());
    assert_eq!(id.session_id, stable_sess);
    fsm.transition(OrganState::Streaming, "resume", 25, false).unwrap();
    assert_eq!(handle_power_event(PowerRecoveryEvent::DxgiAccessLost, &mut fsm, &mut id, 30).unwrap(), OrganState::Recovering);
    fsm.transition(OrganState::Failed, "unrecoverable", 40, false).unwrap();
    assert!(fsm.transition(OrganState::Initializing, "auto", 50, false).is_err());
    fsm.transition(OrganState::Offline, "drop", 51, false).unwrap();
    fsm.transition(OrganState::Discovered, "reprobe", 52, false).unwrap();
    assert!(fsm.transition(OrganState::Initializing, "bypass_attempt", 53, false).is_err());
    assert!(fsm.transition(OrganState::Initializing, "manual", 54, true).is_ok());
    // NaN thermal MUST fail-safe to Critical!
    assert_eq!(ThermalTier::evaluate(f64::NAN, &limits), ThermalTier::Critical);
    assert_eq!(ThermalTier::Warm.fps_cap(0), 0);

    let mut b = OrganFsm::new(0);
    assert_eq!(b.next_backoff_ms(), Some(1000));
    assert_eq!(b.next_backoff_ms(), Some(2000));
    assert_eq!(b.next_backoff_ms(), Some(4000));
    assert_eq!(b.next_backoff_ms(), Some(8000));
    assert_eq!(b.next_backoff_ms(), Some(8000));
    assert_eq!(b.next_backoff_ms(), None);

    let mut hp = HotplugDebouncer::new();
    hp.notify("usb_cam_1", true, 100);
    hp.notify("usb_cam_1", false, 150);
    assert!(hp.flush_settled(300).is_empty());
    assert_eq!(hp.flush_settled(400), vec![("usb_cam_1".to_string(), false)]);
}

#[test]
fn test_bridge_guard_saliency_ttl_ring_and_durable_command_runner() {
    let auth = BridgeAuthority::new();
    let g1 = auth.acquire("b1", "conn_a").unwrap();
    assert!(auth.acquire("b1", "conn_b").is_err());
    drop(g1);
    assert!(auth.acquire("b1", "conn_b").is_ok());

    let mut gate = SaliencyGate::new();
    assert!(gate.should_forward_frame("cam", b"frameA", 1.0, 0.02));
    assert!(!gate.should_forward_frame("cam", b"frameA", 0.0, 0.02));
    assert!(gate.should_forward_frame("cam", b"frameB", 0.1, 0.02));

    let silent = vec![0u8; 64];
    assert_eq!(SaliencyGate::evaluate_audio_rms(&silent, 0.02, 0.5), AudioGateDecision::Silence);
    let loud: Vec<u8> = (0..32).flat_map(|_| (28000i16).to_le_bytes()).collect();
    assert!(matches!(SaliencyGate::evaluate_audio_rms(&loud, 0.02, 0.5), AudioGateDecision::CriticalTransient(_)));

    let mut ring = OfflineAlertRing::new(4);
    ring.push(CriticalAlert {
        alert_id: "old".into(),
        channel: "cliff".into(),
        detail: "stale".into(),
        created_unix_ms: 1000,
        max_alert_age_ms: 5000,
    });
    ring.push(CriticalAlert {
        alert_id: "fresh".into(),
        channel: "smoke".into(),
        detail: "active".into(),
        created_unix_ms: 9000,
        max_alert_age_ms: 10_000,
    });
    let (fresh, stale) = ring.drain_fresh(10_000);
    assert_eq!(stale, 1);
    assert_eq!(fresh.len(), 1);
    assert_eq!(fresh[0].alert_id, "fresh");

    // Durable crash-idempotency WAL + safety_bounds + barrier + E-stop + mandatory re-observe!
    let dir = TempDir::new("cmdwal");
    let wal_path = dir.0.join("intent_wal.bin");
    let mut consent = ConsentMatrix::default();
    consent.set(CapabilityKey::MouseKeyboard, ConsentDecision::Allow);
    consent.set(CapabilityKey::IrreversibleActuation, ConsentDecision::Allow);

    let irrev_cmd = ExecutableCommand {
        intent_id: "int_pay_1".into(),
        actuator_id: "mouse".into(),
        capability: CapabilityKey::MouseKeyboard,
        coordination_group_id: Some("grp_1".into()),
        allow_irreversible: true,
        is_irreversible: true,
        human_confirmed: true,
        effort_ratio: 0.2,
        max_effort_ratio: 0.5,
        max_duration_ms: 500,
        abort_on_reflex: true,
        abort_policy: AbortPolicyMode::HaltImmediately,
    };

    let exec_count = std::sync::Arc::new(AtomicU64::new(0));
    {
        let mut runner = CommandRunner::new(&wal_path).unwrap();
        let ec = exec_count.clone();
        let out = runner
            .execute(
                &irrev_cmd,
                &consent,
                |_| {
                    ec.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                },
                || Some("obs_post_1".to_string()),
            )
            .unwrap();
        assert_eq!(out.execution_status, "ObservedEffect");
        assert!(!out.skipped_duplicate);
        // Simulate crash BEFORE `mark_outcome_acked`!
    }
    {
        // Cold restart: same irreversible intent_id MUST NOT execute twice!
        let mut runner = CommandRunner::new(&wal_path).unwrap();
        let ec = exec_count.clone();
        let out = runner
            .execute(
                &irrev_cmd,
                &consent,
                |_| {
                    ec.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                },
                || Some("obs_post_2".to_string()),
            )
            .unwrap();
        assert_eq!(exec_count.load(Ordering::SeqCst), 1);
        assert!(out.skipped_duplicate);
        assert_eq!(out.execution_status, "ObservedEffect");

        // Disallowed irreversible returns RejectedPrecondition.
        let mut bad = irrev_cmd.clone();
        bad.intent_id = "int_bad".into();
        bad.allow_irreversible = false;
        assert_eq!(
            runner.execute(&bad, &consent, |_| Ok(()), || Some("x".into())).unwrap().execution_status,
            "RejectedPrecondition"
        );

        // NoObservableChange when re_observe returns None -> trips coordination_group barrier!
        let step1 = ExecutableCommand {
            intent_id: "g_step1".into(),
            is_irreversible: false,
            coordination_group_id: Some("grp_abort".into()),
            ..irrev_cmd.clone()
        };
        let step2 = ExecutableCommand {
            intent_id: "g_step2".into(),
            ..step1.clone()
        };
        assert_eq!(
            runner.execute(&step1, &consent, |_| Ok(()), || None).unwrap().execution_status,
            "NoObservableChange"
        );
        assert_eq!(
            runner.execute(&step2, &consent, |_| Ok(()), || Some("never".into())).unwrap().execution_status,
            "Cancelled"
        );

        // E-stop yields LocalReflexOverride (critical).
        runner.trigger_e_stop();
        let estop_cmd = ExecutableCommand {
            intent_id: "int_estop".into(),
            coordination_group_id: None,
            is_irreversible: false,
            ..irrev_cmd.clone()
        };
        let eo = runner.execute(&estop_cmd, &consent, |_| Ok(()), || Some("x".into())).unwrap();
        assert_eq!(eo.execution_status, "LocalReflexOverride");
        assert_eq!(eo.priority, "critical");
        let _ = AtomicBool::new(false);
    }
}

#[test]
fn test_ultf_wire_dos_guards_shm_dacl_plugin_containment_and_diagnostics() {
    let valid_jpg = synthetic_jpeg_sof0(640, 480);
    assert_eq!(validate_jpeg_pre_decode(&valid_jpg).unwrap(), (640, 480));
    let bomb_jpg = synthetic_jpeg_sof0(8000, 8000); // 64 MP > 16 MP cap!
    assert!(validate_jpeg_pre_decode(&bomb_jpg).is_err());

    let mut frame = encode_ultf_frame(MsgType::CameraJpeg, 0, 1, 42, now_unix_ns(), &valid_jpg).unwrap();
    let decoded = decode_ultf_frame(&frame).unwrap();
    assert_eq!(decoded.header.body_seq, 42);
    assert_eq!(decoded.payload, valid_jpg);
    frame[10] ^= 0x01; // corrupt header byte -> CRC rejection!
    assert!(decode_ultf_frame(&frame).is_err());

    // RFC 6455 unmasked client frame MUST fail.
    assert!(validate_ws_client_frame_header(&[0x82, 0x05]).is_err());
    assert!(validate_ws_client_frame_header(&[0x82, 0x85]).is_ok());

    // TensorDescriptor round-trip.
    let mut stats = BTreeMap::new();
    stats.insert("mean_v".into(), 0.25);
    let td = TensorDescriptor {
        schema_ver: 1,
        sense_kind: "dvs_events".into(),
        dtype: "f32".into(),
        shape: vec![128, 128, 2],
        unit: "events".into(),
        frame_id: "dvs0".into(),
        encoding: "raw_le".into(),
        stats_summary: stats,
        blob_ref: Some("shm://ring/0".into()),
    };
    let td2 = TensorDescriptor::from_json(&td.to_json()).unwrap();
    assert_eq!(td2, td);

    // MediaShmRing DACL owner check + seqlock read/write.
    let ring = MediaShmRing::new(4, "sid:viraj").unwrap();
    assert!(ring.publish_frame("sid:other", MsgType::CameraJpeg, 0, 1, 1, 1, &valid_jpg).is_err());
    ring.publish_frame("sid:viraj", MsgType::CameraJpeg, 0, 1, 7, 123, &valid_jpg).unwrap();
    assert!(ring.consume_frame("sid:other").is_err());
    assert_eq!(ring.consume_frame("sid:viraj").unwrap().unwrap().header.body_seq, 7);

    // Real out-of-process sidecar crash containment!
    let mut bad_plugin = if cfg!(windows) {
        SidecarPlugin::spawn("lidar_bad", "lidar", "cmd", &["/C", "exit", "1"])
    } else {
        SidecarPlugin::spawn("lidar_bad", "lidar", "sh", &["-c", "exit 1"])
    };
    assert!(bad_plugin.read_next_frame().is_none());
    assert!(matches!(bad_plugin.health, PluginChannelHealth::Unavailable(_)));

    // Rolling-20 reports + numeric sort + path traversal block + latency percentiles + SHA-256 manifest.
    let dir = TempDir::new("diag");
    assert!(write_rolling_report(&dir.0, "../escape", 1, "{}").is_err());
    for seq in 0..25 {
        write_rolling_report(&dir.0, "crashes", seq, r#"{"ok":true}"#).unwrap();
    }
    let kept = fs::read_dir(dir.0.join("crashes")).unwrap().count();
    assert_eq!(kept, MAX_ROLLING_REPORTS);
    // Strict RFC 8259 JSON rejects leading zeros & trailing decimal dot.
    assert!(parse_json("01").is_err());
    assert!(parse_json("1.").is_err());
    // RFC 6455 reserved opcode & non-zero RSV rejected.
    assert!(validate_ws_client_frame_header(&[0xC2, 0x85]).is_err());
    assert!(validate_ws_client_frame_header(&[0x83, 0x85]).is_err());
    assert!(validate_ws_client_frame_header(&[0x09, 0x80]).is_err());
    // Explicit ConsentDecision::Deny on IrreversibleActuation CANNOT be bypassed by human_confirmed!
    let deny_consent = ConsentMatrix::default();
    assert!(matches!(
        deny_consent.check_actuation(CapabilityKey::IrreversibleActuation, true, true),
        PrivacyCheck::Denied { .. }
    ));
    // HttpJsonV1Transport rejects HTTPS explicitly.
    assert!(HttpJsonV1Transport::new(vec!["https://example.com".into()], None, 0).is_err());

    let mut pct = LatencyPercentiles::default();
    for v in 1..=100 {
        pct.record(v as f64);
    }
    let (p50, p95, p99) = pct.summary();
    assert!(p50 >= 49.0 && p95 >= 94.0 && p99 >= 98.0);

    let model_file = dir.0.join("dummy.bin");
    fs::write(&model_file, b"ultron-integrity-check").unwrap();
    let expected_hex = sha256_hex(b"ultron-integrity-check");
    let mut manifest = BTreeMap::new();
    manifest.insert(model_file.clone(), expected_hex);
    assert!(verify_sha256_manifest(&manifest).is_ok());
    fs::write(&model_file, b"tampered!").unwrap();
    assert!(verify_sha256_manifest(&manifest).is_err());

    let snap = OrganTelemetrySnapshot {
        organ_id: "eye".into(),
        focus_region: Some("center".into()),
        ignored_count: 12,
        noise_floor_db: None,
        fatigue_score: 0.1,
        actual_fps: 29.8,
        target_fps: 30.0,
        calibration_drift: None,
        thermal_tier: "NORMAL".into(),
        rtt_ms: 1.2,
        dropped_frames: 0,
        active_ep: "CUDA_12.8+".into(),
        fsm_state: "STREAMING".into(),
    };
    assert!(snap.to_json().contains("\"active_ep\":\"CUDA_12.8+\""));
}

#[test]
fn test_live_connector_to_real_ultron_runtime_process_e2e() {
    let bin = std::env::var("ULTRON_RUNTIME_BIN")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .join("target")
                .join("debug")
                .join(if cfg!(windows) {
                    "ultron-runtime.exe"
                } else {
                    "ultron-runtime"
                })
        });
    assert!(
        bin.exists(),
        "real binary '{}' must be built before running live E2E test",
        bin.display()
    );

    let dir = TempDir::new("e2e_rt");
    let port_probe = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = port_probe.local_addr().unwrap();
    drop(port_probe);
    let addr_str = addr.to_string();
    let op_tok = "conn-e2e-op-token";
    let body_id = "laptop_e2e";
    let secret = b"0123456789abcdef0123456789abcdef";
    let secret_hex = encode_hex_lower(secret);

    let child = Command::new(&bin)
        .args([
            "--bind",
            &addr_str,
            "--data-dir",
            dir.0.to_str().unwrap(),
            "--self-id",
            "ultron-conn-e2e",
            "--workers",
            "2",
        ])
        .env("ULTRON_API_TOKEN", op_tok)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();

    // Ensure child is always reaped on panic.
    struct ChildGuard(std::process::Child);
    impl Drop for ChildGuard {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    let _guard = ChildGuard(child);

    // Wait for real HTTP server readiness.
    let op_client = HttpJsonV1Transport::new(
        vec![addr_str.clone()],
        Some(HttpAuthConfig {
            bearer_token: Some(op_tok.to_string()),
            body_id: "operator".into(),
            key_id: None,
            hmac_secret: None,
        }),
        0,
    )
    .unwrap();
    let start = Instant::now();
    loop {
        if let Ok(r) = op_client.get("/health", Duration::from_secs(1)) {
            if r.status == 200 {
                break;
            }
        }
        assert!(start.elapsed() < Duration::from_secs(8), "ultron-runtime failed to start");
        thread::sleep(Duration::from_millis(50));
    }

    // 1. Register body HMAC key `k1`.
    let reg = op_client
        .post_json(
            "/body/auth/register",
            &format!(
                r#"{{"body_id":"{}","kid":"k1","secret_hex":"{}"}}"#,
                body_id, secret_hex
            ),
        )
        .unwrap();
    assert_eq!(reg.status, 200, "{}", reg.body);

    // 2. Real Connector transport with Bearer + HMAC-SHA256 + `kid`.
    let conn = HttpJsonV1Transport::new(
        vec![addr_str.clone()],
        Some(HttpAuthConfig {
            bearer_token: Some(op_tok.to_string()),
            body_id: body_id.into(),
            key_id: Some("k1".into()),
            hmac_secret: Some(secret.to_vec()),
        }),
        0,
    )
    .unwrap();

    // 3. Capability + Heartbeat -> Dual-Domain TimeSync.
    let mut ts = TimeSync::new();
    let cap_r = conn
        .send_capability(&format!(
            r#"{{"body_id":"{}","channels":["screen_capture","camera_rgb"]}}"#,
            body_id
        ))
        .unwrap();
    assert_eq!(cap_r.status, 200, "{}", cap_r.body);
    let cap_j = parse_json(&cap_r.body).unwrap();
    let epoch = cap_j.as_obj().unwrap().get("server_epoch").unwrap().as_u64().unwrap();

    let t0 = now_unix_ms() as f64;
    let hb_r = conn
        .send_heartbeat(&format!(r#"{{"body_id":"{}","steady_state":true}}"#, body_id))
        .unwrap();
    let t1 = now_unix_ms() as f64;
    assert_eq!(hb_r.status, 200, "{}", hb_r.body);
    let hb_j = parse_json(&hb_r.body).unwrap();
    let hb_o = hb_j.as_obj().unwrap();
    ts.record_roundtrip(
        t0,
        t1,
        hb_o.get("server_time_ms").unwrap().as_f64().unwrap(),
        hb_o.get("server_tick").unwrap().as_u64().unwrap(),
        hb_o.get("server_epoch").unwrap().as_u64().unwrap(),
    );
    assert_eq!(ts.server_epoch, Some(epoch));

    // 4. Permitted observation via SensoryBridge -> accepted 200!
    let identity = SenseIdentity::new(body_id, SenseOwner::User("viraj".into()), SenseContext::Office, None);
    let mut consent = ConsentMatrix::default();
    consent.set(CapabilityKey::ScreenCapture, ConsentDecision::Allow);
    let obs_ok = build_observe_json(
        &identity,
        &consent,
        ts.last_server_tick,
        &ObservationDraft {
            entity_key: "desktop_window".into(),
            channel: "screen_capture".into(),
            capability: CapabilityKey::ScreenCapture,
            active_window_title: Some("Terminal".into()),
            capture_unix_ns: now_unix_ns(),
            delivery_latency_ms: 1.5,
            confidence: Some(0.9),
            why: TriggerWhy::PeriodicDiff,
            how_link: "dxgi".into(),
            features_json: r#"{"active":true,"diff_ratio":0.18}"#.into(),
            priority_critical: false,
        },
    )
    .unwrap();
    let obs_r = conn.send_observe(&obs_ok).unwrap();
    assert_eq!(obs_r.status, 200, "{}", obs_r.body);

    // 5. Banking window auto-redacts to `absent_signal` + `Occluded` -> still accepted cleanly!
    let obs_masked = build_observe_json(
        &identity,
        &consent,
        ts.last_server_tick,
        &ObservationDraft {
            entity_key: "desktop_window".into(),
            channel: "screen_capture".into(),
            capability: CapabilityKey::ScreenCapture,
            active_window_title: Some("UPI Checkout".into()),
            capture_unix_ns: now_unix_ns(),
            delivery_latency_ms: 1.0,
            confidence: None,
            why: TriggerWhy::PeriodicDiff,
            how_link: "dxgi".into(),
            features_json: r#"{"secret":"MUST_NOT_LEAK"}"#.into(),
            priority_critical: false,
        },
    )
    .unwrap();
    assert!(!obs_masked.contains("MUST_NOT_LEAK"));
    assert!(obs_masked.contains("privacy_masked"));
    let obs_m_r = conn.send_observe(&obs_masked).unwrap();
    assert_eq!(obs_m_r.status, 200, "{}", obs_m_r.body);

    // 6. Long-poll `/intents/wait` returns cleanly on short timeout.
    let wait_r = conn.wait_intents(8, 100).unwrap();
    assert_eq!(wait_r.status, 200, "{}", wait_r.body);
    assert!(wait_r.body.contains("\"outbound_intents\":[]"));

    // 7. Operator revokes body -> next heartbeat from Connector rejected with 403!
    let del_r = op_client.get("/body/auth/status", Duration::from_secs(2)).unwrap();
    assert_eq!(del_r.status, 200);
    // Use raw DELETE via tiny TCP call (or check revocation via direct HTTP).
    let mut s = std::net::TcpStream::connect(addr).unwrap();
    use std::io::{Read, Write};
    let req = format!(
        "DELETE /body/auth/{} HTTP/1.1\r\nHost: {}\r\nAuthorization: Bearer {}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        body_id, addr_str, op_tok
    );
    s.write_all(req.as_bytes()).unwrap();
    let mut resp = String::new();
    s.read_to_string(&mut resp).unwrap();
    assert!(resp.starts_with("HTTP/1.1 200"), "{}", resp);

    let after_revoke = conn
        .send_heartbeat(&format!(r#"{{"body_id":"{}","steady_state":true}}"#, body_id))
        .unwrap();
    assert_eq!(after_revoke.status, 403, "revoked body must be rejected: {}", after_revoke.body);
}

#[test]
fn test_audit_regressions_consent_unicode_micstt_and_plugin_bad_crc() {
    // 1. AUD-H25: Zero-width, fullwidth ASCII, Devanagari, and MicStt window-title masking.
    let mut consent = ConsentMatrix::default();
    consent.set(CapabilityKey::MicStt, ConsentDecision::Allow);
    consent.set(CapabilityKey::ScreenCapture, ConsentDecision::Allow);
    for title in [
        "H\u{200B}DFC NetBanking",
        "\u{FF30}\u{FF41}\u{FF53}\u{FF53}\u{FF57}\u{FF4F}\u{FF52}\u{FF44} Manager",
        "बैंक खाता लॉगिन",
        "Enter पासवर्ड",
        "Private Browsing",
    ] {
        assert_eq!(
            consent.check_capture(CapabilityKey::ScreenCapture, SenseContext::Office, Some(title)),
            PrivacyCheck::Masked {
                channel_health: "Occluded",
                reason: "privacy_masked"
            },
            "failed to mask title: {:?}",
            title
        );
        assert_eq!(
            consent.check_capture(CapabilityKey::MicStt, SenseContext::Office, Some(title)),
            PrivacyCheck::Masked {
                channel_health: "Occluded",
                reason: "privacy_masked"
            },
            "failed to mask MicStt for title: {:?}",
            title
        );
    }

    // 2. AUD-H27: Malicious SidecarPlugin emitting invalid ULTF magic/CRC + huge payload_len
    //    must fail cleanly without allocating payload_len or hanging.
    let mut fake_hdr = [0u8; 38];
    fake_hdr[0..4].copy_from_slice(b"BAD!");
    fake_hdr[30..34].copy_from_slice(&7_500_000u32.to_le_bytes());
    let script = format!(
        "import sys; sys.stdout.buffer.write(bytes.fromhex('{}')); sys.stdout.buffer.flush()",
        encode_hex_lower(&fake_hdr)
    );
    let mut bad = SidecarPlugin::spawn("evil_plug", "custom", "python", &["-c", &script]);
    let frame = bad.read_next_frame();
    assert!(frame.is_none());
    assert!(matches!(bad.health, PluginChannelHealth::Unavailable(_)));
}

#[test]
fn test_aborted_intents_evicts_fifo_not_alphabetically() {
    use ultron_connector::command_runner::CommandRunner;
    let dir = TempDir::new("abort_fifo");
    let mut runner = CommandRunner::new(&dir.0.join("wal.bin")).unwrap();
    // Insert "zzz_first" FIRST, then 1024 entries starting with "a...", verifying "zzz_first" is evicted FIFO!
    runner.mark_aborted("zzz_first");
    for i in 0..1024u32 {
        runner.mark_aborted(format!("a_{:04}", i));
    }
    let mut c = ConsentMatrix::default();
    c.set(CapabilityKey::MouseKeyboard, ConsentDecision::Allow);
    let mk_cmd = |id: &str| ExecutableCommand {
        intent_id: id.into(),
        actuator_id: "cursor".into(),
        capability: CapabilityKey::MouseKeyboard,
        coordination_group_id: None,
        allow_irreversible: false,
        is_irreversible: false,
        human_confirmed: false,
        effort_ratio: 0.1,
        max_effort_ratio: 0.5,
        max_duration_ms: 500,
        abort_on_reflex: true,
        abort_policy: AbortPolicyMode::HaltImmediately,
    };
    let out_old = runner
        .begin_async_intent(&mk_cmd("zzz_first"), &c, SenseContext::Office, None)
        .unwrap();
    assert!(out_old.is_none(), "FIFO oldest 'zzz_first' should have been evicted");
    let out_new = runner
        .begin_async_intent(&mk_cmd("a_1023"), &c, SenseContext::Office, None)
        .unwrap()
        .expect("newest 'a_1023' must stay aborted");
    assert_eq!(out_new.execution_status, "Cancelled");
}
