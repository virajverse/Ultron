//! Real Windows hidden message-only window pumping `WM_DEVICECHANGE` (hotplug) and
//! `WM_POWERBROADCAST` (Sleep/Hibernate/Resume) events cleanly into a channel!

#[cfg(windows)]
use std::collections::BTreeMap;
#[cfg(windows)]
use std::sync::mpsc::{self, Receiver, Sender};
#[cfg(windows)]
use std::sync::{Mutex, OnceLock};
#[cfg(windows)]
use std::thread::{self, JoinHandle};
#[cfg(windows)]
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
#[cfg(windows)]
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, MSG,
    PBT_APMRESUMEAUTOMATIC, PBT_APMRESUMESUSPEND, PBT_APMSUSPEND, PostMessageW, RegisterClassW,
    TranslateMessage, WM_CLOSE, WM_DEVICECHANGE, WM_POWERBROADCAST, WNDCLASSW, WS_OVERLAPPED,
};
#[cfg(windows)]
use windows::core::PCWSTR;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OsLifecycleEvent {
    DeviceChange(usize),
    PowerSuspend,
    PowerResume,
}

#[cfg(windows)]
static EVENT_TX_MAP: OnceLock<Mutex<BTreeMap<usize, Sender<OsLifecycleEvent>>>> = OnceLock::new();

#[cfg(windows)]
unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let res = std::panic::catch_unwind(|| {
        let emit = |ev: OsLifecycleEvent| {
            if let Some(lock) = EVENT_TX_MAP.get() {
                if let Ok(g) = lock.lock() {
                    if let Some(tx) = g.get(&(hwnd.0 as usize)) {
                        let _ = tx.send(ev);
                    }
                }
            }
        };
        match msg {
            WM_DEVICECHANGE => emit(OsLifecycleEvent::DeviceChange(wparam.0)),
            WM_POWERBROADCAST => {
                let p = wparam.0 as u32;
                if p == PBT_APMSUSPEND {
                    emit(OsLifecycleEvent::PowerSuspend);
                } else if p == PBT_APMRESUMESUSPEND || p == PBT_APMRESUMEAUTOMATIC {
                    emit(OsLifecycleEvent::PowerResume);
                }
            }
            WM_CLOSE => unsafe {
                let _ = windows::Win32::UI::WindowsAndMessaging::DestroyWindow(hwnd);
                windows::Win32::UI::WindowsAndMessaging::PostQuitMessage(0);
                return Some(LRESULT(0));
            },
            _ => {}
        }
        None
    });
    if let Ok(Some(early)) = res {
        return early;
    }
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

#[cfg(windows)]
pub struct OsEventWatcher {
    hwnd_raw: usize,
    thread: Option<JoinHandle<()>>,
    pub rx: Receiver<OsLifecycleEvent>,
}

#[cfg(windows)]
impl OsEventWatcher {
    pub fn start() -> Result<Self, String> {
        let (tx, rx) = mpsc::channel();
        let (ready_tx, ready_rx) = mpsc::channel::<Result<usize, String>>();
        let handle = thread::spawn(move || unsafe {
            let class_name: Vec<u16> = "UltronOsEventWatcher\0".encode_utf16().collect();
            let hinst = GetModuleHandleW(None).unwrap_or_default();
            let wc = WNDCLASSW {
                lpfnWndProc: Some(wnd_proc),
                hInstance: hinst.into(),
                lpszClassName: PCWSTR(class_name.as_ptr()),
                ..Default::default()
            };
            let _ = RegisterClassW(&wc);
            // Hidden top-level window (NOT `HWND_MESSAGE`) so Windows delivers broadcast
            // `WM_POWERBROADCAST` & `WM_DEVICECHANGE` messages (`AUD-C13`)!
            let hwnd = CreateWindowExW(
                Default::default(),
                PCWSTR(class_name.as_ptr()),
                PCWSTR(class_name.as_ptr()),
                WS_OVERLAPPED,
                0,
                0,
                0,
                0,
                None,
                None,
                Some(hinst.into()),
                None,
            );
            let hwnd = match hwnd {
                Ok(h) if !h.0.is_null() => h,
                Ok(_) => {
                    let _ = ready_tx.send(Err("CreateWindowExW returned null HWND".to_string()));
                    return;
                }
                Err(e) => {
                    let _ = ready_tx.send(Err(format!("CreateWindowExW failed: {}", e)));
                    return;
                }
            };
            let key = hwnd.0 as usize;
            let map = EVENT_TX_MAP.get_or_init(|| Mutex::new(BTreeMap::new()));
            if let Ok(mut g) = map.lock() {
                g.insert(key, tx);
            }
            let _ = ready_tx.send(Ok(key));
            let mut msg = MSG::default();
            // Stop cleanly on both `0` (WM_QUIT) AND `-1` (Win32 error) — no 100% CPU spin (`AUD-H37`)!
            loop {
                let ret = GetMessageW(&mut msg, None, 0, 0);
                if ret.0 <= 0 {
                    break;
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            if let Ok(mut g) = map.lock() {
                g.remove(&key);
            }
        });
        let hwnd_raw = ready_rx
            .recv()
            .map_err(|_| "watcher thread exited before ready".to_string())??;
        Ok(Self {
            hwnd_raw,
            thread: Some(handle),
            rx,
        })
    }

    pub fn stop(mut self) {
        self.shutdown_inner();
    }

    fn shutdown_inner(&mut self) {
        if let Some(th) = self.thread.take() {
            unsafe {
                let hwnd = HWND(self.hwnd_raw as *mut _);
                let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
            let _ = th.join();
        }
        if let Some(lock) = EVENT_TX_MAP.get() {
            if let Ok(mut g) = lock.lock() {
                g.remove(&self.hwnd_raw);
            }
        }
    }
}

#[cfg(windows)]
impl Drop for OsEventWatcher {
    fn drop(&mut self) {
        self.shutdown_inner();
    }
}
