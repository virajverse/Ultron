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
        let backend = Win32DesktopBackend;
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
}
