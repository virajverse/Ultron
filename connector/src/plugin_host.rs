//! Crash-Isolated Out-of-Process Sidecar Plugin Host (`docs/07 §4.2`).
//! Third-party sensors/actuators speak `ULTF` framing over a child process pipe — if a plugin
//! crashes, ONLY its channel flips to `Unavailable`; all other organs keep running!

use std::io::Read;
use std::process::{Child, Command, Stdio};

use crate::wire::{DecodedUltfFrame, ULTF_HEADER_BYTES, decode_ultf_frame};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PluginChannelHealth {
    Ok,
    Unavailable(String),
}

pub struct SidecarPlugin {
    pub plugin_id: String,
    pub channel_name: String,
    child: Option<Child>,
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
            Ok(child) => Self {
                plugin_id: pid,
                channel_name: ch,
                child: Some(child),
                health: PluginChannelHealth::Ok,
            },
            Err(e) => Self {
                plugin_id: pid,
                channel_name: ch,
                child: None,
                health: PluginChannelHealth::Unavailable(format!("spawn_failed:{}", e)),
            },
        }
    }

    /// Reads one `ULTF` frame from the sidecar stdout. Any EOF/exit/corrupt frame isolates
    /// the fault to this plugin only and marks its channel `Unavailable`.
    pub fn read_next_frame(&mut self) -> Option<DecodedUltfFrame> {
        let Some(ref mut child) = self.child else {
            return None;
        };
        let Some(stdout) = child.stdout.as_mut() else {
            self.health = PluginChannelHealth::Unavailable("missing_stdout".to_string());
            return None;
        };
        let mut hdr = [0u8; ULTF_HEADER_BYTES];
        if let Err(e) = stdout.read_exact(&mut hdr) {
            self.health = PluginChannelHealth::Unavailable(format!("plugin_exit_or_eof:{}", e));
            let _ = child.wait();
            self.child = None;
            return None;
        }
        let payload_len = u32::from_le_bytes(hdr[30..34].try_into().unwrap()) as usize;
        if payload_len > 8 * 1024 * 1024 {
            self.health = PluginChannelHealth::Unavailable("plugin_payload_too_large".to_string());
            let _ = child.kill();
            let _ = child.wait();
            self.child = None;
            return None;
        }
        let mut frame = Vec::with_capacity(ULTF_HEADER_BYTES + payload_len);
        frame.extend_from_slice(&hdr);
        let mut payload = vec![0u8; payload_len];
        if let Err(e) = stdout.read_exact(&mut payload) {
            self.health = PluginChannelHealth::Unavailable(format!("plugin_truncated_payload:{}", e));
            let _ = child.kill();
            let _ = child.wait();
            self.child = None;
            return None;
        }
        frame.extend_from_slice(&payload);
        match decode_ultf_frame(&frame) {
            Ok(decoded) => {
                self.health = PluginChannelHealth::Ok;
                Some(decoded)
            }
            Err(err) => {
                self.health = PluginChannelHealth::Unavailable(format!("bad_frame:{}", err));
                None
            }
        }
    }

    pub fn kill_and_reap(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
        self.health = PluginChannelHealth::Unavailable("terminated".to_string());
    }
}

impl Drop for SidecarPlugin {
    fn drop(&mut self) {
        self.kill_and_reap();
    }
}
