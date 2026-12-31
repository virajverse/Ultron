//! Native Win32 desktop sensing & actuation (`GetCursorPos`, `SetCursorPos`, `SendInput`,
//! `GetForegroundWindow` + `GetWindowTextW`, `GetSystemMetrics`, `GetLastInputInfo`, and
//! global E-stop hotkey `Ctrl+Alt+Shift+X`).

#[cfg(windows)]
use windows::Win32::Foundation::POINT;
#[cfg(windows)]
use windows::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};
#[cfg(windows)]
use windows::Win32::System::SystemInformation::GetTickCount;
#[cfg(windows)]
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetLastInputInfo, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE,
    KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, LASTINPUTINFO, MOUSEEVENTF_ABSOLUTE,
    MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MOVE, MOUSEEVENTF_RIGHTDOWN,
    MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_VIRTUALDESK, MOUSEINPUT, SendInput, VK_CONTROL, VK_MENU,
    VK_SHIFT,
};
#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, GetForegroundWindow, GetSystemMetrics, GetWindowTextW, SM_CXSCREEN,
    SM_CXVIRTUALSCREEN, SM_CYSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
    SetCursorPos, SetProcessDPIAware,
};
#[cfg(windows)]
use windows::core::s;

use ultron_connector::consent::CapabilityKey;
use ultron_connector::json::json_escape;
use ultron_organ_manipulator::trajectory::{AxisBound, Point2D};
use ultron_organ_manipulator::{
    ActuationRequest, ActuationVerification, ActuatorBackend, PrimitiveSpec,
    UniversalActuatorBackend,
};

/// Enables Per-Monitor DPI Awareness V2 (`DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2 = -4`)
/// before any Win32 window/metric/DXGI call so physical screen pixels and cursor coordinates
/// align 1:1 with zero 125%/150% DWM virtualization drift.
pub fn enable_per_monitor_dpi_awareness() -> bool {
    #[cfg(windows)]
    unsafe {
        if let Ok(user32) = GetModuleHandleA(s!("user32.dll")) {
            if let Some(proc_addr) = GetProcAddress(user32, s!("SetProcessDpiAwarenessContext")) {
                type FnSetDpiCtx = unsafe extern "system" fn(isize) -> i32;
                let set_ctx: FnSetDpiCtx = std::mem::transmute(proc_addr);
                // -4 = PER_MONITOR_AWARE_V2, -3 = PER_MONITOR_AWARE
                if set_ctx(-4) != 0 || set_ctx(-3) != 0 {
                    return true;
                }
            }
        }
        SetProcessDPIAware().as_bool()
    }
    #[cfg(not(windows))]
    {
        false
    }
}

pub fn get_screen_resolution() -> (u32, u32) {
    #[cfg(windows)]
    unsafe {
        let w = GetSystemMetrics(SM_CXSCREEN).max(1) as u32;
        let h = GetSystemMetrics(SM_CYSCREEN).max(1) as u32;
        (w, h)
    }
    #[cfg(not(windows))]
    {
        (0, 0)
    }
}

/// Exact mapping between DPI-scaled Win32 logical coords (e.g. `1536x960`) and
/// DXGI physical framebuffer pixels (e.g. `1920x1200`, `1.25x` scaling).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DpiScale {
    pub logical_w: u32,
    pub logical_h: u32,
    pub physical_w: u32,
    pub physical_h: u32,
    pub scale_x: f64,
    pub scale_y: f64,
}

impl DpiScale {
    pub fn from_dimensions(logical_w: u32, logical_h: u32, physical_w: u32, physical_h: u32) -> Self {
        let lw = logical_w.max(1);
        let lh = logical_h.max(1);
        let pw = physical_w.max(1);
        let ph = physical_h.max(1);
        Self {
            logical_w: lw,
            logical_h: lh,
            physical_w: pw,
            physical_h: ph,
            scale_x: pw as f64 / lw as f64,
            scale_y: ph as f64 / lh as f64,
        }
    }

    pub fn physical_to_logical(&self, px: f64, py: f64) -> (f64, f64) {
        (
            (px / self.scale_x).clamp(0.0, self.logical_w.saturating_sub(1) as f64),
            (py / self.scale_y).clamp(0.0, self.logical_h.saturating_sub(1) as f64),
        )
    }

    pub fn logical_to_physical(&self, lx: f64, ly: f64) -> (f64, f64) {
        (
            (lx * self.scale_x).clamp(0.0, self.physical_w.saturating_sub(1) as f64),
            (ly * self.scale_y).clamp(0.0, self.physical_h.saturating_sub(1) as f64),
        )
    }
}

pub fn get_cursor_pos() -> Result<(i32, i32), String> {
    #[cfg(windows)]
    unsafe {
        let mut pt = POINT::default();
        GetCursorPos(&mut pt).map_err(|e| format!("GetCursorPos failed: {}", e))?;
        Ok((pt.x, pt.y))
    }
    #[cfg(not(windows))]
    Err("not supported on this OS".to_string())
}

pub fn set_cursor_pos(x: i32, y: i32) -> Result<(), String> {
    #[cfg(windows)]
    unsafe {
        SetCursorPos(x, y).map_err(|e| format!("SetCursorPos failed: {}", e))
    }
    #[cfg(not(windows))]
    Err("not supported on this OS".to_string())
}

pub fn send_mouse_move_abs(x: i32, y: i32) -> Result<(), String> {
    #[cfg(windows)]
    unsafe {
        let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1);
        let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1);
        let clamped_x = x.clamp(vx, vx + vw - 1);
        let clamped_y = y.clamp(vy, vy + vh - 1);
        let nx = (((clamped_x - vx) as i64) * 65535) / ((vw - 1).max(1) as i64);
        let ny = (((clamped_y - vy) as i64) * 65535) / ((vh - 1).max(1) as i64);
        let input = INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dx: nx as i32,
                    dy: ny as i32,
                    mouseData: 0,
                    dwFlags: MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };
        let sent = SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
        if sent == 1 {
            Ok(())
        } else {
            Err("SendInput mouse move returned 0".to_string())
        }
    }
    #[cfg(not(windows))]
    Err("not supported on this OS".to_string())
}

pub fn send_mouse_click(right_button: bool) -> Result<(), String> {
    #[cfg(windows)]
    unsafe {
        let (down, up) = if right_button {
            (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP)
        } else {
            (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP)
        };
        let inputs = [
            INPUT {
                r#type: INPUT_MOUSE,
                Anonymous: INPUT_0 {
                    mi: MOUSEINPUT {
                        dx: 0,
                        dy: 0,
                        mouseData: 0,
                        dwFlags: down,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            },
            INPUT {
                r#type: INPUT_MOUSE,
                Anonymous: INPUT_0 {
                    mi: MOUSEINPUT {
                        dx: 0,
                        dy: 0,
                        mouseData: 0,
                        dwFlags: up,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            },
        ];
        let sent = SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
        if sent == 2 {
            Ok(())
        } else {
            Err(format!("SendInput click sent {}/2 events", sent))
        }
    }
    #[cfg(not(windows))]
    Err("not supported on this OS".to_string())
}

pub fn send_unicode_text(text: &str) -> Result<usize, String> {
    #[cfg(windows)]
    unsafe {
        let mut inputs = Vec::with_capacity(text.len() * 2);
        for unit in text.encode_utf16() {
            inputs.push(INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: Default::default(),
                        wScan: unit,
                        dwFlags: KEYEVENTF_UNICODE,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            });
            inputs.push(INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: Default::default(),
                        wScan: unit,
                        dwFlags: KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            });
        }
        if inputs.is_empty() {
            return Ok(0);
        }
        let sent = SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) as usize;
        if sent == inputs.len() {
            Ok(sent / 2)
        } else {
            Err(format!("SendInput unicode sent {}/{}", sent, inputs.len()))
        }
    }
    #[cfg(not(windows))]
    Err("not supported on this OS".to_string())
}

pub fn get_active_window_title() -> Option<String> {
    #[cfg(windows)]
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return None;
        }
        // Dynamically size up to 4096 UTF-16 units so long banking/password titles cannot evade redaction (`AUD-H34`).
        let mut buf = vec![0u16; 4096];
        let len = GetWindowTextW(hwnd, &mut buf);
        if len <= 0 {
            return None;
        }
        let mut title = String::from_utf16_lossy(&buf[..len as usize]);
        if (len as usize) >= buf.len() - 1 {
            // Fail closed on extreme truncation by tagging sensitive privacy marker.
            title.push_str(" password");
        }
        Some(title)
    }
    #[cfg(not(windows))]
    None
}

/// Real global E-stop kill-switch check: `Ctrl + Alt + Shift + X`.
pub fn is_kill_switch_pressed() -> bool {
    #[cfg(windows)]
    unsafe {
        let ctrl = (GetAsyncKeyState(VK_CONTROL.0 as i32) as u16 & 0x8000) != 0;
        let alt = (GetAsyncKeyState(VK_MENU.0 as i32) as u16 & 0x8000) != 0;
        let shift = (GetAsyncKeyState(VK_SHIFT.0 as i32) as u16 & 0x8000) != 0;
        let x = (GetAsyncKeyState('X' as i32) as u16 & 0x8000) != 0;
        ctrl && alt && shift && x
    }
    #[cfg(not(windows))]
    false
}

pub fn get_idle_ms() -> u64 {
    #[cfg(windows)]
    unsafe {
        let mut info = LASTINPUTINFO {
            cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        if GetLastInputInfo(&mut info).as_bool() {
            GetTickCount().wrapping_sub(info.dwTime) as u64
        } else {
            0
        }
    }
    #[cfg(not(windows))]
    0
}

/// Real Win32 `ActuatorBackend` + N-DoF `UniversalActuatorBackend` for `ManipulatorOrgan`!
/// Dynamically filters its advertised `PrimitiveSpec`s from the active `BodyProfile`
/// so camera-only or restricted bodies advertise ZERO phantom desktop primitives!
pub struct Win32DesktopBackend {
    axes: Vec<AxisBound>,
    primitives: Vec<PrimitiveSpec>,
    last_typed_units: usize,
}

impl Default for Win32DesktopBackend {
    fn default() -> Self {
        let (w, h) = get_screen_resolution();
        Self::new_with_allowed_primitives(w, h, None)
    }
}

impl Win32DesktopBackend {
    pub fn new_with_allowed_primitives(
        screen_w: u32,
        screen_h: u32,
        allowed_filter: Option<&[String]>,
    ) -> Self {
        let axes = vec![
            AxisBound {
                name: "x".into(),
                min: 0.0,
                max: screen_w.saturating_sub(1) as f64,
                max_step: 24.0,
                tolerance: 4.0,
            },
            AxisBound {
                name: "y".into(),
                min: 0.0,
                max: screen_h.saturating_sub(1) as f64,
                max_step: 24.0,
                tolerance: 4.0,
            },
        ];
        let catalog = vec![
            PrimitiveSpec {
                primitive_name: "mouse_move".into(),
                actuator_id: "cursor".into(),
                capability: CapabilityKey::MouseKeyboard,
                reversibility: "Reversible",
                nominal_effort: 0.20,
                uses_trajectory_axes: true,
            },
            PrimitiveSpec {
                primitive_name: "mouse_click".into(),
                actuator_id: "cursor".into(),
                capability: CapabilityKey::MouseKeyboard,
                reversibility: "PartiallyReversible",
                nominal_effort: 0.25,
                uses_trajectory_axes: false,
            },
            PrimitiveSpec {
                primitive_name: "key_type".into(),
                actuator_id: "keyboard".into(),
                capability: CapabilityKey::MouseKeyboard,
                reversibility: "PartiallyReversible",
                nominal_effort: 0.25,
                uses_trajectory_axes: false,
            },
        ];
        let primitives = match allowed_filter {
            Some(allowed) => catalog
                .into_iter()
                .filter(|p| allowed.iter().any(|a| a == &p.primitive_name))
                .collect(),
            None => catalog,
        };
        Self {
            axes,
            primitives,
            last_typed_units: 0,
        }
    }
}

impl ActuatorBackend for Win32DesktopBackend {
    fn read_pose(&self) -> Result<Point2D, String> {
        let (x, y) = get_cursor_pos()?;
        Ok(Point2D {
            x: x as f64,
            y: y as f64,
        })
    }

    fn move_to_waypoint(&mut self, p: Point2D) -> Result<(), String> {
        set_cursor_pos(p.x.round() as i32, p.y.round() as i32)
    }

    fn active_window_title(&self) -> Option<String> {
        get_active_window_title()
    }
}

impl UniversalActuatorBackend for Win32DesktopBackend {
    fn advertised_primitives(&self) -> &[PrimitiveSpec] {
        &self.primitives
    }

    fn axes(&self) -> &[AxisBound] {
        &self.axes
    }

    fn validate_request(&self, req: &ActuationRequest) -> Result<(), String> {
        if req.primitive_name == "key_type" {
            let text = req
                .parameters
                .get("text")
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "missing_text".to_string())?;
            if text.chars().count() > 512 {
                return Err("text_exceeds_512_chars".to_string());
            }
        }
        Ok(())
    }

    fn read_axes(&self) -> Result<Vec<f64>, String> {
        let (x, y) = get_cursor_pos()?;
        Ok(vec![x as f64, y as f64])
    }

    fn move_to_axes(&mut self, waypoint: &[f64]) -> Result<(), String> {
        if waypoint.len() < 2 {
            return Err("Win32DesktopBackend expects 2 axes [x, y]".to_string());
        }
        set_cursor_pos(waypoint[0].round() as i32, waypoint[1].round() as i32)
    }

    fn invoke_primitive(
        &mut self,
        req: &ActuationRequest,
        e_stop: &std::sync::atomic::AtomicBool,
    ) -> Result<(), String> {
        use std::sync::atomic::Ordering;
        self.last_typed_units = 0;
        if e_stop.load(Ordering::Acquire) {
            return Ok(());
        }
        match req.primitive_name.as_str() {
            "mouse_move" => Ok(()),
            "mouse_click" => {
                let right = req
                    .parameters
                    .get("button")
                    .is_some_and(|b| b.eq_ignore_ascii_case("right"));
                send_mouse_click(right)
            }
            "key_type" => {
                let text = req
                    .parameters
                    .get("text")
                    .filter(|s| !s.is_empty())
                    .ok_or_else(|| "missing_text".to_string())?;
                if text.chars().count() > 512 {
                    return Err("text_exceeds_512_chars".to_string());
                }
                let n = send_unicode_text(text)?;
                self.last_typed_units = n;
                Ok(())
            }
            other => Err(format!("unsupported_primitive:{}", other)),
        }
    }

    fn verify_effect(&self, req: &ActuationRequest) -> Option<ActuationVerification> {
        match req.primitive_name.as_str() {
            "mouse_move" => {
                let (cx, cy) = get_cursor_pos().ok()?;
                Some(ActuationVerification {
                    post_state_ref: format!("pose:{},{}", cx, cy),
                    observed_effects_json: String::new(),
                })
            }
            "mouse_click" => {
                let (cx, cy) = get_cursor_pos().ok()?;
                let btn = if req
                    .parameters
                    .get("button")
                    .is_some_and(|b| b.eq_ignore_ascii_case("right"))
                {
                    "right"
                } else {
                    "left"
                };
                Some(ActuationVerification {
                    post_state_ref: format!("click:{}:cursor={},{}", btn, cx, cy),
                    observed_effects_json: format!("{{\"button\":{}}}", json_escape(btn)),
                })
            }
            "key_type" => {
                if self.last_typed_units > 0 {
                    Some(ActuationVerification {
                        post_state_ref: format!(
                            "keyboard:typed_utf16_units={}",
                            self.last_typed_units
                        ),
                        observed_effects_json: format!(
                            "{{\"typed_units\":{}}}",
                            self.last_typed_units
                        ),
                    })
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    fn active_privacy_label(&self) -> Option<String> {
        get_active_window_title()
    }
}
