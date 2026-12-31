//! Non-destructive live hardware tests on this Windows machine (never moves the user's cursor
//! or injects keystrokes!).

#[cfg(windows)]
mod win_tests {
    use ultron_connector::wire::{MsgType, now_unix_ns};
    use ultron_organ_manipulator::ActuatorBackend;
    use ultron_win32_bridge::audio_wasapi::list_active_capture_endpoint_ids;
    use ultron_win32_bridge::csprng::csprng_secret_hex_32;
    use ultron_win32_bridge::desktop::{
        Win32DesktopBackend, get_active_window_title, get_cursor_pos, get_idle_ms,
        get_screen_resolution, is_kill_switch_pressed,
    };
    use ultron_win32_bridge::power_hotplug::OsEventWatcher;
    use ultron_win32_bridge::screen_dxgi::{DxgiCaptureOutcome, DxgiDuplicator};
    use ultron_win32_bridge::shm_win32::OsShmChannel;

    #[test]
    fn test_live_win32_desktop_probes_and_csprng() {
        let (w, h) = get_screen_resolution();
        assert!(w > 0 && h > 0, "invalid screen resolution {}x{}", w, h);
        let (cx, cy) = get_cursor_pos().unwrap();
        println!("LIVE desktop={}x{} cursor=({},{}) idle_ms={} title={:?} kill={}",
            w, h, cx, cy, get_idle_ms(), get_active_window_title(), is_kill_switch_pressed());
        let backend = Win32DesktopBackend::default();
        let pose = backend.read_pose().unwrap();
        assert!(pose.is_finite());

        let s1 = csprng_secret_hex_32().unwrap();
        let s2 = csprng_secret_hex_32().unwrap();
        assert_eq!(s1.len(), 64);
        assert_ne!(s1, s2);

        let dpi = ultron_win32_bridge::desktop::DpiScale::from_dimensions(1536, 960, 1920, 1200);
        assert!((dpi.scale_x - 1.25).abs() < 1e-9 && (dpi.scale_y - 1.25).abs() < 1e-9);
        assert_eq!(dpi.physical_to_logical(1000.0, 500.0), (800.0, 400.0));
        assert_eq!(dpi.logical_to_physical(800.0, 400.0), (1000.0, 500.0));
    }

    #[test]
    fn test_live_dacl_restricted_kernel_shm_roundtrip() {
        let name = format!("Local\\ultron_test_shm_{}", std::process::id());
        let mut writer = OsShmChannel::create_restricted(&name, 4096).unwrap();
        let reader = OsShmChannel::open_existing(&name, 4096).unwrap();
        assert!(reader.read_ultf_frame().unwrap().is_none());
        let payload = br#"{"hello":"kernel_shm"}"#;
        writer
            .write_ultf_frame(MsgType::JsonControl, 0, 1, 99, now_unix_ns(), payload)
            .unwrap();
        let got = reader.read_ultf_frame().unwrap().unwrap();
        assert_eq!(got.header.body_seq, 99);
        assert_eq!(got.payload, payload);
    }

    #[test]
    fn test_live_wasapi_dxgi_and_os_event_watcher() {
        match list_active_capture_endpoint_ids() {
            Ok(ids) => println!("LIVE WASAPI capture endpoints count={}", ids.len()),
            Err(e) => println!("LIVE WASAPI unavailable honestly: {}", e),
        }
        match DxgiDuplicator::open_primary() {
            Ok(mut dup) => match dup.capture_frame(200) {
                Ok(DxgiCaptureOutcome::Frame(f)) => {
                    println!("LIVE DXGI frame={}x{} pitch={} bytes={}", f.width, f.height, f.row_pitch, f.bgra_bytes.len());
                    assert!(f.width > 0 && f.height > 0 && f.row_pitch >= (f.width as usize) * 4);
                }
                Ok(DxgiCaptureOutcome::Timeout) => println!("LIVE DXGI Timeout (idle desktop)"),
                Ok(DxgiCaptureOutcome::AccessLost) => println!("LIVE DXGI AccessLost (honestly surfaced)"),
                Err(e) => println!("LIVE DXGI capture error honestly: {}", e),
            },
            Err(e) => println!("LIVE DXGI unavailable honestly: {}", e),
        }
        let watcher = OsEventWatcher::start().unwrap();
        watcher.stop();
    }

    #[test]
    fn test_live_webcam_discovery_direct_eye_organ_capture_and_standalone_camera_e2e() {
        use std::fs;
        use std::net::TcpListener;
        use std::path::PathBuf;
        use std::process::{Child, Command, Stdio};
        use std::thread;
        use std::time::{Duration, Instant};
        use ultron_connector::consent::{CapabilityKey, ConsentDecision, ConsentMatrix};
        use ultron_connector::coupling::IntraBodySignals;
        use ultron_connector::json::{JsonVal, parse_json};
        use ultron_connector::registry::{SenseContext, SenseIdentity, SenseOwner};
        use ultron_connector::transport::{ConnectorTransport, HttpAuthConfig, HttpJsonV1Transport};
        use ultron_connector::wire::encode_hex_lower;
        use ultron_organ_common::OrganBridgeLink;
        use ultron_organ_eye::EyeOrgan;
        use ultron_win32_bridge::screen_dxgi::{
            discover_win32_eye_sources, enumerate_win32_webcams,
        };

        struct ChildKillGuard(Child);
        impl Drop for ChildKillGuard {
            fn drop(&mut self) {
                let _ = self.0.kill();
                let _ = self.0.wait();
            }
        }

        // 1. Enumerate physical UVC webcams on this Windows machine.
        let cams = enumerate_win32_webcams().expect("enumerate_win32_webcams");
        println!("LIVE discovered webcams count={}: {:?}", cams.len(), cams);
        let Some(rgb_cam) = cams
            .iter()
            .find(|c| !c.is_ir_sensor && c.derived_body_id.is_some())
            .or_else(|| cams.iter().find(|c| c.derived_body_id.is_some()))
        else {
            println!("No physical UVC webcam present on this host; skipping live webcam capture");
            return;
        };
        let expected_cam_body_id = rgb_cam.derived_body_id.clone().unwrap();
        assert!(
            expected_cam_body_id.starts_with("body_") && expected_cam_body_id.len() == 21,
            "unexpected derived camera body_id: {}",
            expected_cam_body_id
        );

        // 2. Attach real physical webcam directly to `EyeOrgan` via `EyeStreamSource` (zero extra camera modules!).
        let mut consent = ConsentMatrix::default();
        consent.set(CapabilityKey::CameraRgb, ConsentDecision::Allow);
        consent.set(CapabilityKey::ScreenCapture, ConsentDecision::Deny);
        let mut eye = EyeOrgan::new(
            OrganBridgeLink::new(
                SenseIdentity::new(
                    &expected_cam_body_id,
                    SenseOwner::User("viraj".into()),
                    SenseContext::Office,
                    None,
                ),
                "eye",
                "local",
                consent.clone(),
                None,
                "CPU",
            ),
            "camera_rgb",
        );
        let sources = discover_win32_eye_sources(
            &consent,
            &["camera_rgb".to_string()],
            true,
            false,
            None,
        );
        assert!(
            !sources.is_empty(),
            "expected at least 1 live MediaFoundation webcam source for '{}'",
            rgb_cam.friendly_name
        );
        for s in sources {
            eye.attach_source(s);
        }
        assert_eq!(eye.advertised_channels(), vec!["camera_rgb".to_string()]);
        assert_eq!(
            eye.primary_hardware_body_id().as_deref(),
            Some(expected_cam_body_id.as_str())
        );

        let intra = IntraBodySignals::default();
        let mut captured_dims = None;
        let mut first_obs = None;
        for _ in 0..25 {
            let polled = eye.poll_and_process_sources(None, &intra, None);
            for p in polled {
                if let Some(d) = p.frame_dimensions {
                    captured_dims = Some(d);
                }
                if p.observation_json.is_some() {
                    first_obs = p.observation_json;
                }
            }
            if captured_dims.is_some() && first_obs.is_some() {
                break;
            }
            thread::sleep(Duration::from_millis(50));
        }
        let (cw, ch) = captured_dims.expect("expected live BGRA32 frame from physical webcam");
        let obs_txt = first_obs.expect("expected EyeOrgan observation JSON from live webcam");
        println!(
            "LIVE WEBCAM '{}' body_id={} frame={}x{} obs_len={}",
            rgb_cam.friendly_name,
            expected_cam_body_id,
            cw,
            ch,
            obs_txt.len()
        );
        assert!(cw >= 160 && ch >= 120, "unexpected webcam frame {}x{}", cw, ch);
        assert!(obs_txt.contains("\"channel\":\"camera_rgb\""));
        // Drop `EyeOrgan` BEFORE spawning `ultron_connectord` so exclusive UVC handle & LED release cleanly!
        drop(eye);
        thread::sleep(Duration::from_millis(250));

        // 3. Full live E2E: `ultron-runtime` + `ultron_pair --from-webcam` + `ultron_connectord --camera-only`
        //    WITHOUT passing `--body-id`, proving automatic webcam registration AND `primitives: []`!
        let rt_bin = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("target")
            .join("debug")
            .join("ultron-runtime.exe");
        if !rt_bin.is_file() {
            println!("ultron-runtime.exe not built yet at {}; skipping subprocess E2E", rt_bin.display());
            return;
        }
        let tmp_dir = std::env::temp_dir().join(format!("ultron_cam_e2e_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp_dir);
        fs::create_dir_all(&tmp_dir).unwrap();

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        drop(listener);

        let rt_data = tmp_dir.join("rt");
        let _rt_guard = ChildKillGuard(
            Command::new(&rt_bin)
                .args([
                    "--bind",
                    &addr,
                    "--data-dir",
                    rt_data.to_str().unwrap(),
                    "--workers",
                    "2",
                ])
                .env("ULTRON_API_TOKEN", "cam-e2e-op")
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .expect("spawn ultron-runtime"),
        );

        let op = HttpJsonV1Transport::new(
            vec![addr.clone()],
            Some(HttpAuthConfig {
                bearer_token: Some("cam-e2e-op".into()),
                body_id: "operator".into(),
                key_id: None,
                hmac_secret: None,
            }),
            0,
        )
        .unwrap();
        let t0 = Instant::now();
        while op
            .get("/health", Duration::from_secs(1))
            .map(|r| r.status)
            .unwrap_or(0)
            != 200
        {
            assert!(t0.elapsed() < Duration::from_secs(8), "runtime health timeout");
            thread::sleep(Duration::from_millis(40));
        }

        // Pair automatically from the physical webcam (`--from-webcam`, no `--body-id`!).
        let pair_bin = env!("CARGO_BIN_EXE_ultron_pair");
        let pair_out = Command::new(pair_bin)
            .args(["--from-webcam", "--register", &addr, "--print-secret"])
            .env("ULTRON_API_TOKEN", "cam-e2e-op")
            .output()
            .expect("run ultron_pair --from-webcam");
        assert!(
            pair_out.status.success(),
            "ultron_pair failed: stdout={} stderr={}",
            String::from_utf8_lossy(&pair_out.stdout),
            String::from_utf8_lossy(&pair_out.stderr)
        );
        let pair_stdout = String::from_utf8_lossy(&pair_out.stdout);
        let mut paired_body_id = String::new();
        let mut paired_secret = String::new();
        for line in pair_stdout.lines() {
            if let Some(v) = line.trim().strip_prefix("ULTRON_BODY_ID=") {
                paired_body_id = v.to_string();
            } else if let Some(v) = line.trim().strip_prefix("ULTRON_BODY_SECRET_HEX=") {
                paired_secret = v.to_string();
            }
        }
        assert_eq!(paired_body_id, expected_cam_body_id);
        assert_eq!(paired_secret.len(), 64);

        // Launch `ultron_connectord --camera-only` WITHOUT `--body-id` and WITHOUT `ULTRON_BODY_ID`!
        let daemon_bin = env!("CARGO_BIN_EXE_ultron_connectord");
        let conn_data = tmp_dir.join("conn");
        let daemon_out = Command::new(daemon_bin)
            .args([
                "--endpoint",
                &addr,
                "--camera-only",
                "--data-dir",
                conn_data.to_str().unwrap(),
                "--interval-ms",
                "120",
                "--run-ms",
                "1800",
            ])
            .env_remove("ULTRON_BODY_ID")
            .env_remove("ULTRON_API_TOKEN")
            .env("ULTRON_KEY_ID", "k1")
            .env("ULTRON_BODY_SECRET_HEX", &paired_secret)
            .output()
            .expect("run ultron_connectord --camera-only");
        let d_stdout = String::from_utf8_lossy(&daemon_out.stdout);
        let d_stderr = String::from_utf8_lossy(&daemon_out.stderr);
        println!("CAMERA_ONLY_DAEMON stdout:\n{}\nstderr:\n{}", d_stdout, d_stderr);
        assert!(
            daemon_out.status.success(),
            "camera-only daemon failed: {:?}\nstdout={}\nstderr={}",
            daemon_out.status,
            d_stdout,
            d_stderr
        );

        // Verify in `GET /state` that the camera registered with `channels: ["camera_rgb"]`
        // and `primitives: []` (ZERO hardcoded mouse/keyboard/TTS primitives!).
        let st_resp = op.get("/state", Duration::from_secs(2)).unwrap();
        assert_eq!(st_resp.status, 200);
        let st_val = parse_json(&st_resp.body).expect("parse /state");
        let bodies = st_val
            .as_obj()
            .and_then(|o| o.get("bodies"))
            .and_then(JsonVal::as_arr)
            .expect("bodies array");
        let cam_entry = bodies
            .iter()
            .find(|b| {
                b.as_obj()
                    .and_then(|o| o.get("body_id"))
                    .and_then(JsonVal::as_str)
                    == Some(expected_cam_body_id.as_str())
            })
            .expect("camera body must be registered in UltronRuntime");
        let cam_obj = cam_entry.as_obj().unwrap();
        let chs: Vec<&str> = cam_obj
            .get("channels")
            .and_then(JsonVal::as_arr)
            .unwrap()
            .iter()
            .filter_map(JsonVal::as_str)
            .collect();
        let prs = cam_obj
            .get("primitives")
            .and_then(JsonVal::as_arr)
            .unwrap();
        assert_eq!(chs, vec!["camera_rgb"]);
        assert!(
            prs.is_empty(),
            "standalone camera MUST advertise 0 primitives, got {:?}",
            prs
        );

        // Verify real webcam observation reached `SingleWorld` in `/events`.
        let ev_resp = op.get("/events?from_seq=1&limit=50", Duration::from_secs(2)).unwrap();
        assert_eq!(ev_resp.status, 200);
        assert!(
            ev_resp.body.contains("WorldEntityUpserted")
                && ev_resp.body.contains(&expected_cam_body_id),
            "expected persisted WorldEntityUpserted from live webcam body {}: {}",
            expected_cam_body_id,
            ev_resp.body
        );

        // Verify One-Self-Many-Bodies routing: when an actuator body attaches alongside the
        // camera-only body, motor intents NEVER route to the `primitives: []` camera!
        let act_sec = b"abcdef0123456789abcdef0123456789";
        assert_eq!(
            op.post_json(
                "/body/auth/register",
                &format!(
                    r#"{{"body_id":"arm_unit_1","kid":"k1","secret_hex":"{}"}}"#,
                    encode_hex_lower(act_sec)
                )
            )
            .unwrap()
            .status,
            200
        );
        let arm_conn = HttpJsonV1Transport::new(
            vec![addr.clone()],
            Some(HttpAuthConfig {
                bearer_token: None,
                body_id: "arm_unit_1".into(),
                key_id: Some("k1".into()),
                hmac_secret: Some(act_sec.to_vec()),
            }),
            0,
        )
        .unwrap();
        assert_eq!(
            arm_conn
                .send_capability(
                    r#"{"body_id":"arm_unit_1","channels":[],"trust_tier":0.95,"primitives":[{"primitive_name":"pan_gimbal","reversibility":"Reversible"}]}"#
                )
                .unwrap()
                .status,
            200
        );
        let dec_resp = op
            .post_json(
                "/decision",
                r#"{"action":"decide","candidates":[{"action_name":"pan_gimbal","required_primitive":"pan_gimbal","is_epistemic_probe":true,"reversibility":"Reversible"}]}"#,
            )
            .unwrap();
        assert_eq!(dec_resp.status, 200, "decision failed: {}", dec_resp.body);
        let cam_sec_bytes = ultron_win32_bridge::daemon_proto::decode_hex(&paired_secret).unwrap();
        let cam_conn = HttpJsonV1Transport::new(
            vec![addr],
            Some(HttpAuthConfig {
                bearer_token: None,
                body_id: expected_cam_body_id,
                key_id: Some("k1".into()),
                hmac_secret: Some(cam_sec_bytes),
            }),
            9000,
        )
        .unwrap();
        let cam_wait = cam_conn.wait_intents(8, 60).unwrap();
        assert_eq!(cam_wait.status, 200);
        assert!(
            cam_wait.body.contains("\"outbound_intents\":[]"),
            "camera-only body MUST receive 0 motor intents, got: {}",
            cam_wait.body
        );
        let arm_wait = arm_conn.wait_intents(8, 60).unwrap();
        assert_eq!(arm_wait.status, 200);
        assert!(
            arm_wait.body.contains("\"desired_effect\":\"pan_gimbal\""),
            "actuator body must receive pan_gimbal intent: {}",
            arm_wait.body
        );

        let _ = fs::remove_dir_all(&tmp_dir);
    }
}
