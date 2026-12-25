//! Crash-Isolated Out-of-Process Sidecar Plugin Host (`docs/07 §4.2`).
//! Third-party sensors/actuators speak `ULTF` framing over a child process pipe — if a plugin
//! crashes, ONLY its channel flips to `Unavailable`; all other organs keep running!
//!
//! Uses a dedicated background reader thread + bounded `mpsc::sync_channel` so
//! `try_read_frame()` NEVER blocks the daemon main loop even on silent/stalled sidecars!

use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread::{self, JoinHandle};

use crate::wire::{DecodedUltfFrame, ULTF_HEADER_BYTES, decode_ultf_frame};

const PLUGIN_FRAME_QUEUE_CAP: usize = 8;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PluginChannelHealth {
    Ok,
    Unavailable(String),
}

enum PluginMsg {
    Frame(DecodedUltfFrame),
    Fault(String),
}

pub struct SidecarPlugin {
    pub plugin_id: String,
    pub channel_name: String,
    child: Option<Child>,
    rx: Option<Receiver<PluginMsg>>,
    reader_thread: Option<JoinHandle<()>>,
    pub health: PluginChannelHealth,
}

impl SidecarPlugin {
    pub fn spawn(
        plugin_id: impl Into<String>,
        channel_name: impl Into<String>,
        program: &str,
        args: &[&str],
    ) -> Self {
        let pid = plugin_id.into();
        let ch = channel_name.into();
        match Command::new(program)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(mut child) => {
                let Some(mut stdout) = child.stdout.take() else {
                    return Self {
                        plugin_id: pid,
                        channel_name: ch,
                        child: Some(child),
                        rx: None,
                        reader_thread: None,
                        health: PluginChannelHealth::Unavailable("missing_stdout".to_string()),
                    };
                };
                let (tx, rx) = mpsc::sync_channel::<PluginMsg>(PLUGIN_FRAME_QUEUE_CAP);
                let reader_thread = thread::spawn(move || {
                    loop {
                        let mut hdr = [0u8; ULTF_HEADER_BYTES];
                        if let Err(e) = stdout.read_exact(&mut hdr) {
                            let _ = tx.send(PluginMsg::Fault(format!("plugin_exit_or_eof:{}", e)));
                            break;
                        }
                        if &hdr[0..4] != b"ULTF" {
                            let _ = tx.try_send(PluginMsg::Fault("bad_ultf_magic".to_string()));
                            break;
                        }
                        let payload_len =
                            u32::from_le_bytes(hdr[30..34].try_into().unwrap()) as usize;
                        // Verify header CRC-32C BEFORE allocating untrusted payload_len (`AUD-H27`)!
                        let hdr_crc_stored =
                            u32::from_le_bytes(hdr[34..38].try_into().unwrap());
                        if payload_len > 8 * 1024 * 1024 || crate::wire::crc32c(&hdr[0..34]) != hdr_crc_stored {
                            let _ = tx.try_send(PluginMsg::Fault("bad_header_crc_or_len".to_string()));
                            break;
                        }
                        let mut frame = Vec::with_capacity(ULTF_HEADER_BYTES + payload_len);
                        frame.extend_from_slice(&hdr);
                        let mut payload = vec![0u8; payload_len];
                        if let Err(e) = stdout.read_exact(&mut payload) {
                            let _ = tx.send(PluginMsg::Fault(format!(
                                "plugin_truncated_payload:{}",
                                e
                            )));
                            break;
                        }
                        frame.extend_from_slice(&payload);
                        match decode_ultf_frame(&frame) {
                            Ok(decoded) => {
                                // Drop oldest/backpressure cleanly if consumer fell behind; stop on disconnect.
                                if let Err(mpsc::TrySendError::Disconnected(_)) =
                                    tx.try_send(PluginMsg::Frame(decoded))
                                {
                                    break;
                                }
                            }
                            Err(err) => {
                                let _ = tx.send(PluginMsg::Fault(format!("bad_frame:{}", err)));
                                break;
                            }
                        }
                    }
                });
                Self {
                    plugin_id: pid,
                    channel_name: ch,
                    child: Some(child),
                    rx: Some(rx),
                    reader_thread: Some(reader_thread),
                    health: PluginChannelHealth::Ok,
                }
            }
            Err(e) => Self {
                plugin_id: pid,
                channel_name: ch,
                child: None,
                rx: None,
                reader_thread: None,
                health: PluginChannelHealth::Unavailable(format!("spawn_failed:{}", e)),
            },
        }
    }

    /// Non-blocking poll for daemon loops: NEVER blocks waiting for a silent sidecar!
    pub fn try_read_frame(&mut self) -> Option<DecodedUltfFrame> {
        let rx = self.rx.as_ref()?;
        match rx.try_recv() {
            Ok(PluginMsg::Frame(f)) => {
                self.health = PluginChannelHealth::Ok;
                Some(f)
            }
            Ok(PluginMsg::Fault(reason)) => {
                self.health = PluginChannelHealth::Unavailable(reason);
                self.reap_child_only();
                None
            }
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                if matches!(self.health, PluginChannelHealth::Ok) {
                    self.health = PluginChannelHealth::Unavailable("reader_disconnected".to_string());
                }
                self.reap_child_only();
                None
            }
        }
    }

    /// Blocking read for single-frame tests/handshakes (waits until a frame or EOF/fault arrives).
    pub fn read_next_frame(&mut self) -> Option<DecodedUltfFrame> {
        let msg = self.rx.as_ref()?.recv().ok();
        match msg {
            Some(PluginMsg::Frame(f)) => {
                self.health = PluginChannelHealth::Ok;
                Some(f)
            }
            Some(PluginMsg::Fault(reason)) => {
                self.health = PluginChannelHealth::Unavailable(reason);
                self.reap_child_only();
                None
            }
            None => {
                if matches!(self.health, PluginChannelHealth::Ok) {
                    self.health = PluginChannelHealth::Unavailable("reader_disconnected".to_string());
                }
                self.reap_child_only();
                None
            }
        }
    }

    fn reap_child_only(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }

    pub fn kill_and_reap(&mut self) {
        self.rx.take();
        self.reap_child_only();
        if let Some(h) = self.reader_thread.take() {
            let _ = h.join();
        }
        self.health = PluginChannelHealth::Unavailable("terminated".to_string());
    }
}

impl Drop for SidecarPlugin {
    fn drop(&mut self) {
        self.kill_and_reap();
    }
}
