use std::fs;
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use ultron_connector::consent::{CapabilityKey, ConsentDecision, ConsentMatrix};
use ultron_connector::coupling::IntraBodySignals;
use ultron_connector::ipc_shm::MediaShmRing;
use ultron_connector::registry::{SenseContext, SenseIdentity, SenseOwner};
use ultron_connector::tf_tree::{Pose3D, TfTree};
use ultron_connector::transport::{ConnectorTransport, HttpAuthConfig, HttpJsonV1Transport};
use ultron_connector::wire::encode_hex_lower;
use ultron_organ_common::OrganBridgeLink;
use ultron_organ_eye::EyeOrgan;
use ultron_organ_eye::optics::CameraIntrinsics;
use ultron_organ_eye::retina::{PixelFormat, RawImage};

static SEQ: AtomicU64 = AtomicU64::new(1);
struct TempDir(PathBuf);
impl TempDir {
    fn new(tag: &str) -> Self {
        let p = std::env::temp_dir().join(format!("ultron_eye_{}_{}_{}", tag, std::process::id(), SEQ.fetch_add(1, Ordering::Relaxed)));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        Self(p)
    }
}
impl Drop for TempDir {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}
struct ChildGuard(Child);
impl Drop for ChildGuard {
    fn drop(&mut self) { let _ = self.0.kill(); let _ = self.0.wait(); }
}

#[test]
fn test_eye_optics_convergence_bounds_and_tf_projection() {
    let mono = CameraIntrinsics::pinhole(500.0, 500.0, 320.0, 240.0);
    assert!(mono.stereo_depth_m(12.0).is_none());
    let bad = CameraIntrinsics::pinhole(0.0, 500.0, 320.0, 240.0);
    assert!(bad.undistort_normalized(320.0, 240.0).is_err());

    let mut stereo = CameraIntrinsics::pinhole(500.0, 500.0, 320.0, 240.0);
    stereo.stereo_baseline_m = Some(0.1);
    assert!((stereo.stereo_depth_m(25.0).unwrap() - 2.0).abs() < 1e-9);
    // Tiny disparity noise below `min_disparity_px` MUST return None (no 250 km spikes!).
    assert!(stereo.stereo_depth_m(0.0002).is_none());

    let mut dist = CameraIntrinsics::pinhole(600.0, 600.0, 320.0, 240.0);
    dist.k1 = -0.12;
    dist.k2 = 0.03;
    let (true_x, true_y) = (0.25, -0.15);
    let r2 = true_x * true_x + true_y * true_y;
    let rad = 1.0 + dist.k1 * r2 + dist.k2 * r2 * r2;
    let u = dist.fx * (true_x * rad) + dist.cx;
    let v = dist.fy * (true_y * rad) + dist.cy;
    let (ux, uy) = dist.undistort_normalized(u, v).unwrap();
    assert!((ux - true_x).abs() < 1e-7 && (uy - true_y).abs() < 1e-7);

    let mut tf = TfTree::new();
    tf.set_transform("world", "cam", 10, Pose3D { translation: [1.0, 2.0, 0.5], rotation: [0.0, 0.0, 0.0, 1.0] });
    let wp = mono.pixel_to_world_point(320.0, 240.0, 3.0, "cam", "world", &tf, 10).unwrap();
    assert!((wp[0] - 1.0).abs() < 1e-9 && (wp[1] - 2.0).abs() < 1e-9 && (wp[2] - 3.5).abs() < 1e-9);
}

#[test]
fn test_eye_privacy_blocks_shm_occlusion_stride_and_live_e2e() {
    let mut consent = ConsentMatrix::default();
    consent.set(CapabilityKey::CameraRgb, ConsentDecision::Allow);
    consent.set(CapabilityKey::ScreenCapture, ConsentDecision::Allow);
    let ring = Arc::new(MediaShmRing::new(4, "sid:viraj").unwrap());
    let id = SenseIdentity::new("eye_body", SenseOwner::User("viraj".into()), SenseContext::Office, None);
    let link = OrganBridgeLink::new(id, "eye", "sid:viraj", consent, Some(ring.clone()), "CPU");
    let mut eye = EyeOrgan::new(link, "camera_rgb");
    let intra = IntraBodySignals::default();

    // 1. CRITICAL: UPI window frame MUST NEVER enter media ring!
    let secret_frame = vec![200u8; 64 * 48 * 3];
    let (sum_upi, obs_upi) = eye.process_frame(
        &RawImage { width: 64, height: 48, row_pitch: None, format: PixelFormat::Rgb24, data: &secret_frame },
        CapabilityKey::ScreenCapture,
        Some("Paytm UPI Checkout".into()),
        &intra,
    ).unwrap();
    assert!(sum_upi.is_none());
    assert!(obs_upi.contains("privacy_masked"));
    assert!(ring.consume_frame("sid:viraj").unwrap().is_none(), "UPI frame leaked into media ring!");

    // 2. Solid WHITE lens cover MUST detect Occluded (not just black!).
    let white = vec![255u8; 64 * 48 * 3];
    let (sum_w, obs_w) = eye.process_frame(
        &RawImage { width: 64, height: 48, row_pitch: None, format: PixelFormat::Rgb24, data: &white },
        CapabilityKey::CameraRgb,
        None,
        &intra,
    ).unwrap();
    let sw = sum_w.unwrap();
    assert!(sw.is_occluded);
    // Frame 0 MUST report honest 0.0 diff (not fake 1.0!).
    assert_eq!(sw.scene_diff_ratio, 0.0);
    assert!(obs_w.contains("\"channel_health\":\"Occluded\""));
    assert!(ring.consume_frame("sid:viraj").unwrap().is_some());

    // 3. DXGI RowPitch padding > width * 4 handled cleanly without skew!
    // Feed dark-gray baseline first, THEN brighten bottom-right quadrant so the true delta is bottom-right!
    let padded_pitch = 64 * 4 + 32;
    let mut bgra = vec![90u8; padded_pitch * 48];
    let _ = eye.process_frame(
        &RawImage { width: 64, height: 48, row_pitch: Some(padded_pitch), format: PixelFormat::Bgra32, data: &bgra },
        CapabilityKey::CameraRgb,
        Some("VS Code".into()),
        &intra,
    ).unwrap();
    for y in 24..48 {
        for x in 32..64 {
            let off = y * padded_pitch + x * 4;
            bgra[off] = 250; bgra[off + 1] = 250; bgra[off + 2] = 250; bgra[off + 3] = 255;
        }
    }
    let (sum_2, obs_2) = eye.process_frame(
        &RawImage { width: 64, height: 48, row_pitch: Some(padded_pitch), format: PixelFormat::Bgra32, data: &bgra },
        CapabilityKey::CameraRgb,
        Some("VS Code".into()),
        &intra,
    ).unwrap();
    let f = sum_2.unwrap().focus_region.expect("expected local focus box");
    assert!(f.x >= 0.35 && f.y >= 0.35, "focus box wrong: {:?}", f);

    // 4. Live E2E with real `POST /capability` + `/observe` + `/events` verification!
    let bin = std::env::var("ULTRON_RUNTIME_BIN")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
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
    let dir = TempDir::new("rt");
    let p = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = p.local_addr().unwrap().to_string();
    drop(p);
    let _child = ChildGuard(
        Command::new(&bin)
            .args(["--bind", &addr, "--data-dir", dir.0.to_str().unwrap(), "--workers", "2"])
            .env("ULTRON_API_TOKEN", "eye-op")
            .stdout(Stdio::null()).stderr(Stdio::null())
            .spawn().unwrap(),
    );
    let op = HttpJsonV1Transport::new(vec![addr.clone()], Some(HttpAuthConfig {
        bearer_token: Some("eye-op".into()), body_id: "op".into(), key_id: None, hmac_secret: None,
    }), 0).unwrap();
    let t0 = Instant::now();
    while op.get("/health", Duration::from_secs(1)).map(|r| r.status).unwrap_or(0) != 200 {
        assert!(t0.elapsed() < Duration::from_secs(8));
        thread::sleep(Duration::from_millis(40));
    }
    let sec = b"0123456789abcdef0123456789abcdef";
    op.post_json("/body/auth/register", &format!(r#"{{"body_id":"eye_body","kid":"k1","secret_hex":"{}"}}"#, encode_hex_lower(sec))).unwrap();
    let conn = HttpJsonV1Transport::new(vec![addr], Some(HttpAuthConfig {
        bearer_token: Some("eye-op".into()), body_id: "eye_body".into(), key_id: Some("k1".into()), hmac_secret: Some(sec.to_vec()),
    }), 0).unwrap();
    assert_eq!(conn.send_capability(r#"{"body_id":"eye_body","channels":["camera_rgb"]}"#).unwrap().status, 200);
    assert_eq!(eye.link.send_observation(&conn, &obs_2).unwrap(), 200, "{}", obs_2);
    assert_eq!(eye.link.send_observation(&conn, &obs_w).unwrap(), 200, "{}", obs_w);
    assert_eq!(eye.link.send_observation(&conn, &obs_upi).unwrap(), 200, "{}", obs_upi);
    let ev = op.get("/events?from_seq=1&limit=20", Duration::from_secs(2)).unwrap();
    assert_eq!(ev.status, 200);
    assert!(
        ev.body.contains("WorldEntityUpserted") && ev.body.contains("eye_body"),
        "expected real persisted eye_body WorldEntityUpserted events: {}",
        ev.body
    );
}

#[test]
fn test_eye_ml_sidecar_privacy_gate_and_real_yolov8_probe() {
    use ultron_organ_eye::local_vision_sidecar::{EyeMlSidecar, EyeSidecarConfig};
    use ultron_organ_eye::teacher::VisionTeacher;

    let py = PathBuf::from(r"E:\Taliyo Tech\VirajVerse\Brain_Mind\.venv\Scripts\python.exe");
    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("sidecar").join("eye_ml_sidecar.py");
    let model = PathBuf::from(r"E:\Taliyo Tech\VirajVerse\Brain_Mind\models\weights\vision\yolov8x.pt");
    if !(py.is_file() && script.is_file() && model.is_file()) {
        return;
    }

    let depth_dir = PathBuf::from(r"E:\ULTRON\models\eye\depth-anything-v2-small");
    let depth_opt = if depth_dir.is_dir() { Some(depth_dir) } else { None };
    let expect_depth = depth_opt.is_some();
    let mut sidecar = EyeMlSidecar::spawn(&EyeSidecarConfig {
        python_exe: py,
        script_path: script,
        model_path: model,
        depth_model: depth_opt,
        device: "auto".to_string(),
        conf_threshold: 0.35,
        imgsz: 320,
    })
    .expect("spawn EyeMlSidecar");
    println!(
        "EYE_VISION_EP={} MODEL={} DEPTH_READY={} DEPTH_EP={:?}",
        sidecar.active_ep, sidecar.model_id, sidecar.depth_ready, sidecar.depth_ep
    );
    assert!(sidecar.execution_provider() == "CUDA" || sidecar.execution_provider() == "CPU");
    if expect_depth {
        assert!(sidecar.depth_ready, "Depth-Anything-V2-Small failed to initialize");
    }

    // 1. Direct inference on padded BGRA image must succeed without crash or skew.
    let stride = 64 * 4 + 16;
    let mut bgra = vec![40u8; stride * 64];
    for y in 10..54 {
        for x in 10..54 {
            let o = y * stride + x * 4;
            bgra[o] = 180; bgra[o + 1] = 120; bgra[o + 2] = 60; bgra[o + 3] = 255;
        }
    }
    let img = RawImage { width: 64, height: 64, row_pitch: Some(stride), format: PixelFormat::Bgra32, data: &bgra };
    let dets = sidecar.detect(&img).expect("YOLO detect");
    println!("EYE_DETS_COUNT={}", dets.len());

    // 1b. AUD-T03: Real multi-object photo probe (bundled ultralytics sample `bus.jpg` or ULTRON_EYE_TEST_IMAGE)
    //     verifying non-empty detections, bounded p2/p98 `depth_rel_norm`, and `depth_is_metric == false`!
    let sample_img = std::env::var_os("ULTRON_EYE_TEST_IMAGE")
        .map(PathBuf::from)
        .filter(|p| p.is_file())
        .or_else(|| {
            let p = PathBuf::from(
                r"E:\Taliyo Tech\VirajVerse\Brain_Mind\.venv\Lib\site-packages\ultralytics\assets\bus.jpg",
            );
            p.is_file().then_some(p)
        });
    if let Some(ref img_path) = sample_img {
        let py_conv = std::process::Command::new(
            r"E:\Taliyo Tech\VirajVerse\Brain_Mind\.venv\Scripts\python.exe",
        )
        .args([
            "-c",
            "import sys; from PIL import Image; im=Image.open(sys.argv[1]).convert('RGB'); im.thumbnail((640,640)); sys.stdout.buffer.write(im.width.to_bytes(4,'little')+im.height.to_bytes(4,'little')+im.tobytes())",
            img_path.to_str().unwrap(),
        ])
        .output()
        .expect("decode sample image");
        assert!(py_conv.status.success() && py_conv.stdout.len() > 8);
        let sw = u32::from_le_bytes(py_conv.stdout[0..4].try_into().unwrap());
        let sh = u32::from_le_bytes(py_conv.stdout[4..8].try_into().unwrap());
        let rgb = &py_conv.stdout[8..];
        let real_img = RawImage {
            width: sw,
            height: sh,
            row_pitch: None,
            format: PixelFormat::Rgb24,
            data: rgb,
        };
        let real_dets = sidecar.detect(&real_img).expect("YOLO+Depth detect on multi-object photo");
        println!(
            "EYE_REAL_DETS_COUNT={} SAMPLE_SIZE={}x{}",
            real_dets.len(),
            sw,
            sh
        );
        assert!(
            real_dets.len() >= 2,
            "expected >=2 detections on multi-object photo, got {:?}",
            real_dets
        );
        for d in &real_dets {
            assert!(!d.depth_is_metric, "monocular depth must NEVER claim metric");
            if expect_depth {
                let dr = d.depth_rel_norm.expect("depth_rel_norm expected when Depth-Anything-V2 loaded");
                assert!((0.0..=1.0).contains(&dr), "depth_rel_norm out of [0,1]: {}", dr);
            }
        }
    }

    // 2. Payment / UPI context MUST NEVER invoke VisionTeacher!
    let mut allow_c = ConsentMatrix::default();
    allow_c.set(CapabilityKey::ScreenCapture, ConsentDecision::Allow);
    let mut eye = EyeOrgan::new(
        OrganBridgeLink::new(
            SenseIdentity::new("eye_priv", SenseOwner::User("viraj".into()), SenseContext::Office, None),
            "eye", "sid:viraj", allow_c, None, sidecar.execution_provider(),
        ),
        "screen_capture",
    );
    let (sum_upi, dets_upi, obs_upi) = eye.process_frame_with_teacher(
        &img,
        CapabilityKey::ScreenCapture,
        Some("HDFC NetBanking Payment".into()),
        &IntraBodySignals { context: SenseContext::Payment, ..IntraBodySignals::default() },
        Some(&mut sidecar),
    ).unwrap();
    assert!(sum_upi.is_none());
    assert!(dets_upi.is_empty());
    assert!(obs_upi.contains("privacy_masked"));

    // 3. F12: Fresh cold-start `YOLO_CONFIG_DIR` (where Ultralytics prints settings banners
    //    during import) MUST NOT corrupt line-1 JSON handshake on stdout!
    drop(sidecar);
    let fresh_yolo_cfg = TempDir::new("yolo_cold_cfg");
    let py2 = PathBuf::from(r"E:\Taliyo Tech\VirajVerse\Brain_Mind\.venv\Scripts\python.exe");
    let script2 = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("sidecar").join("eye_ml_sidecar.py");
    let model2 = PathBuf::from(r"E:\Taliyo Tech\VirajVerse\Brain_Mind\models\weights\vision\yolov8x.pt");
    let mut cold_child = Command::new(&py2)
        .args([
            script2.to_str().unwrap(),
            "--model",
            model2.to_str().unwrap(),
            "--device",
            "cpu",
            "--imgsz",
            "320",
        ])
        .env("YOLO_CONFIG_DIR", &fresh_yolo_cfg.0)
        .env("PYTHONVERBOSE", "0")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn cold-start eye sidecar");
    {
        use std::io::{BufRead, BufReader};
        let mut line1 = String::new();
        let mut reader = BufReader::new(cold_child.stdout.take().unwrap());
        reader.read_line(&mut line1).expect("read cold-start line 1");
        let parsed_l1 = ultron_connector::json::parse_json(line1.trim())
            .expect("cold-start line 1 must be valid JSON (F12)");
        assert_eq!(
            parsed_l1
                .as_obj()
                .and_then(|o| o.get("ready"))
                .and_then(|v| v.as_bool()),
            Some(true),
            "cold-start stdout handshake unexpected payload (F12): {:?}",
            line1
        );
    }
    let _ = cold_child.kill();
    let _ = cold_child.wait();
}

#[test]
fn test_dynamic_eye_stream_registry_multi_source_consent_pregate_and_hot_detach() {
    use std::sync::atomic::AtomicUsize;
    use ultron_organ_eye::{EyeCaptureFrame, EyeSourceDescriptor, EyeStreamSource};

    struct SyntheticEyeFeed {
        desc: EyeSourceDescriptor,
        frames: Vec<Vec<u8>>,
        cursor: usize,
        poll_count: Arc<AtomicUsize>,
    }

    impl EyeStreamSource for SyntheticEyeFeed {
        fn descriptor(&self) -> &EyeSourceDescriptor {
            &self.desc
        }

        fn poll_frame(&mut self) -> Result<EyeCaptureFrame, String> {
            self.poll_count.fetch_add(1, Ordering::SeqCst);
            if self.frames.is_empty() {
                return Ok(EyeCaptureFrame::Idle);
            }
            let idx = self.cursor.min(self.frames.len() - 1);
            self.cursor = self.cursor.saturating_add(1);
            Ok(EyeCaptureFrame::Frame {
                width: 64,
                height: 48,
                row_pitch: 64 * 4,
                format: PixelFormat::Bgra32,
                bytes: self.frames[idx].clone(),
            })
        }
    }

    let mut frame_a = vec![70u8; 64 * 48 * 4];
    for y in 0..24 {
        for x in 0..32 {
            let o = (y * 64 + x) * 4;
            frame_a[o] = 210;
            frame_a[o + 1] = 190;
            frame_a[o + 2] = 140;
            frame_a[o + 3] = 255;
        }
    }
    let mut frame_b = frame_a.clone();
    for y in 24..48 {
        for x in 32..64 {
            let o = (y * 64 + x) * 4;
            frame_b[o] = 245;
            frame_b[o + 1] = 245;
            frame_b[o + 2] = 245;
            frame_b[o + 3] = 255;
        }
    }

    let cam_polls = Arc::new(AtomicUsize::new(0));
    let scr_polls = Arc::new(AtomicUsize::new(0));

    let mut consent = ConsentMatrix::default();
    consent.set(CapabilityKey::CameraRgb, ConsentDecision::Allow);
    consent.set(CapabilityKey::ScreenCapture, ConsentDecision::Allow);
    let id = SenseIdentity::new(
        "body_cam0123456789ab",
        SenseOwner::User("viraj".into()),
        SenseContext::Office,
        None,
    );
    let mut eye = EyeOrgan::new(
        OrganBridgeLink::new(id, "eye", "sid:viraj", consent, None, "CPU"),
        "camera_rgb",
    );

    eye.attach_source(Box::new(SyntheticEyeFeed {
        desc: EyeSourceDescriptor {
            source_id: "webcam_0".into(),
            friendly_name: "USB FHD Webcam".into(),
            channel_name: "camera_rgb".into(),
            capability: CapabilityKey::CameraRgb,
            entity_id: "visual_field:webcam_0".into(),
            how_link: "mediafoundation_uvc".into(),
            hardware_body_id: Some("body_cam0123456789ab".into()),
        },
        frames: vec![frame_a.clone(), frame_b],
        cursor: 0,
        poll_count: Arc::clone(&cam_polls),
    }));
    eye.attach_source(Box::new(SyntheticEyeFeed {
        desc: EyeSourceDescriptor {
            source_id: "display_primary".into(),
            friendly_name: "Primary Display".into(),
            channel_name: "screen_capture".into(),
            capability: CapabilityKey::ScreenCapture,
            entity_id: "visual_field".into(),
            how_link: "dxgi".into(),
            hardware_body_id: None,
        },
        frames: vec![frame_a.clone(), frame_a],
        cursor: 0,
        poll_count: Arc::clone(&scr_polls),
    }));

    assert_eq!(eye.attached_source_count(), 2);
    assert_eq!(
        eye.primary_hardware_body_id().as_deref(),
        Some("body_cam0123456789ab")
    );
    assert_eq!(
        eye.advertised_channels(),
        vec!["camera_rgb".to_string(), "screen_capture".to_string()]
    );

    // Tick 1: both streams forward initial non-uniform scene independently.
    let intra = IntraBodySignals::default();
    let p1 = eye.poll_and_process_sources(Some("VS Code"), &intra, None);
    assert_eq!(p1.len(), 2);
    assert!(p1.iter().all(|o| o.observation_json.is_some()));

    // Tick 2: webcam_0 has real motion -> forwarded; display_primary is identical -> deduplicated!
    let p2 = eye.poll_and_process_sources(Some("VS Code"), &intra, None);
    let cam_p2 = p2.iter().find(|o| o.source_id == "webcam_0").unwrap();
    let scr_p2 = p2.iter().find(|o| o.source_id == "display_primary").unwrap();
    assert!(
        cam_p2
            .observation_json
            .as_deref()
            .unwrap()
            .contains("\"entity_id\":\"visual_field:webcam_0\"")
    );
    assert!(scr_p2.observation_json.is_none());
    assert_eq!(eye.skipped_static_frames(), 1);

    // Tick 3: Sensitive banking foreground window masks `ScreenCapture` BEFORE polling DXGI,
    // while physical `CameraRgb` in `Office` is NOT blocked by window title!
    let scr_before = scr_polls.load(Ordering::SeqCst);
    let cam_before = cam_polls.load(Ordering::SeqCst);
    let p3 = eye.poll_and_process_sources(Some("HDFC NetBanking Payment"), &intra, None);
    assert_eq!(scr_polls.load(Ordering::SeqCst), scr_before);
    assert_eq!(cam_polls.load(Ordering::SeqCst), cam_before + 1);
    let scr_p3 = p3.iter().find(|o| o.source_id == "display_primary").unwrap();
    assert!(
        scr_p3
            .observation_json
            .as_deref()
            .unwrap()
            .contains("privacy_masked")
    );

    // Tick 4: Revoking `CameraRgb` consent stops `poll_frame` on `webcam_0` immediately and drops advertised channel!
    eye.link.consent.revoke(CapabilityKey::CameraRgb);
    assert_eq!(eye.advertised_channels(), vec!["screen_capture".to_string()]);
    let cam_before_revoke = cam_polls.load(Ordering::SeqCst);
    let p4 = eye.poll_and_process_sources(Some("VS Code"), &intra, None);
    assert_eq!(cam_polls.load(Ordering::SeqCst), cam_before_revoke);
    let cam_p4 = p4.iter().find(|o| o.source_id == "webcam_0").unwrap();
    assert!(
        cam_p4
            .observation_json
            .as_deref()
            .unwrap()
            .contains("\"channel_health\":\"Unavailable\"")
    );

    // Hot detach emits honest `Unavailable` observation and shrinks registry cleanly.
    let detach_obs = eye.detach_source("webcam_0", "usb_unplugged").unwrap();
    assert!(detach_obs.contains("usb_unplugged") && detach_obs.contains("Unavailable"));
    assert_eq!(eye.attached_source_count(), 1);
}
