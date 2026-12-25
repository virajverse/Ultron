//! Strictly optional **`ultron voice` (`edge-tts`) HTTP Plugin Adapter** (`SpeechSynthesizer`).
//!
//! Plugin contract ("rahe ya na rahe, ek barabar hai"):
//! - If `ultron voice` (`http://127.0.0.1:5050`) is offline, unreachable, returns non-200,
//!   returns `0`/truncated MP3 bytes (fixing `server.js:146`'s silent HTTP-200 bug!), or
//!   `ffplay` is absent -> cleanly falls back to offline `WindowsSapiSynth`!
//! - Privacy law: when `privacy_sensitive == true` (`Payment` / `Bedroom`), cloud `edge-tts`
//!   is NEVER called — goes straight to offline local `WindowsSapiSynth`!

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use ultron_connector::json::json_escape;

use crate::piper_offline::{PiperConfig, PiperOfflineSynth};
use crate::{SpeechSynthesizer, WindowsSapiSynth};

const MIN_VALID_MP3_BYTES: usize = 128;
const MAX_MP3_BYTES: usize = 8 * 1024 * 1024;

pub struct EdgeTtsPluginConfig {
    /// Host:port endpoint (e.g. `"127.0.0.1:5050"` or `"http://127.0.0.1:5050"`).
    pub endpoint: String,
    pub voice: String,
    pub rate: String,
    pub pitch: String,
    pub connect_timeout: Duration,
    pub read_timeout: Duration,
}

impl EdgeTtsPluginConfig {
    pub fn local_default(endpoint: impl Into<String>) -> Self {
        Self {
            endpoint: endpoint.into(),
            voice: "en-US-ChristopherNeural".to_string(),
            rate: "+0%".to_string(),
            pitch: "+0Hz".to_string(),
            connect_timeout: Duration::from_millis(350),
            read_timeout: Duration::from_secs(10),
        }
    }
}

/// Decodes HTTP/1.1 `Transfer-Encoding: chunked` body bytes safely with a strict size cap.
pub fn decode_chunked_body(raw: &[u8], max_bytes: usize) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    loop {
        let Some(rel_end) = raw[pos..].windows(2).position(|w| w == b"\r\n") else {
            return Err("truncated chunk size line".to_string());
        };
        let size_line = std::str::from_utf8(&raw[pos..pos + rel_end])
            .map_err(|_| "invalid chunk size UTF-8")?;
        let hex_part = size_line.split(';').next().unwrap_or("").trim();
        let chunk_len =
            usize::from_str_radix(hex_part, 16).map_err(|_| "invalid hex chunk size")?;
        pos += rel_end + 2;
        if chunk_len == 0 {
            return Ok(out);
        }
        if out.len().saturating_add(chunk_len) > max_bytes {
            return Err("chunked MP3 exceeded MAX_MP3_BYTES".to_string());
        }
        if pos + chunk_len > raw.len() {
            return Err("truncated chunk payload".to_string());
        }
        out.extend_from_slice(&raw[pos..pos + chunk_len]);
        pos += chunk_len;
        if raw.get(pos..pos + 2) != Some(b"\r\n") {
            return Err("missing CRLF after chunk payload".to_string());
        }
        pos += 2;
    }
}

pub fn fetch_edge_mp3(cfg: &EdgeTtsPluginConfig, text: &str) -> Result<Vec<u8>, String> {
    let clean = cfg
        .endpoint
        .trim()
        .trim_start_matches("http://")
        .trim_end_matches('/');
    if cfg.endpoint.trim().starts_with("https://") {
        return Err("HTTPS unsupported in zero-dep EdgeTtsPlugin".to_string());
    }
    let addr: SocketAddr = clean
        .to_socket_addrs()
        .map_err(|e| format!("resolve '{}' failed: {}", clean, e))?
        .next()
        .ok_or_else(|| format!("no addr for '{}'", clean))?;
    let mut stream = TcpStream::connect_timeout(&addr, cfg.connect_timeout)
        .map_err(|e| format!("connect '{}' failed: {}", clean, e))?;
    let _ = stream.set_read_timeout(Some(cfg.read_timeout));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(3)));

    let json_body = format!(
        "{{\"text\":{},\"voice\":{},\"rate\":{},\"pitch\":{},\"volume\":\"+0%\"}}",
        json_escape(text),
        json_escape(&cfg.voice),
        json_escape(&cfg.rate),
        json_escape(&cfg.pitch),
    );
    let req = format!(
        "POST /api/synthesize HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        clean,
        json_body.len(),
        json_body
    );
    stream
        .write_all(req.as_bytes())
        .map_err(|e| format!("write synthesize failed: {}", e))?;

    let mut raw = Vec::new();
    stream
        .take((MAX_MP3_BYTES + 65536) as u64)
        .read_to_end(&mut raw)
        .map_err(|e| format!("read synthesize failed: {}", e))?;
    let Some(split) = raw.windows(4).position(|w| w == b"\r\n\r\n") else {
        return Err("malformed HTTP response from voice plugin".to_string());
    };
    let head = std::str::from_utf8(&raw[..split]).map_err(|_| "invalid HTTP header UTF-8")?;
    let status = head
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse::<u16>().ok())
        .ok_or("invalid HTTP status line")?;
    if status != 200 {
        return Err(format!("voice plugin returned HTTP {}", status));
    }
    let body_raw = &raw[split + 4..];
    let mp3 = if head.to_ascii_lowercase().contains("transfer-encoding: chunked") {
        decode_chunked_body(body_raw, MAX_MP3_BYTES)?
    } else {
        if body_raw.len() > MAX_MP3_BYTES {
            return Err("MP3 response exceeded MAX_MP3_BYTES".to_string());
        }
        body_raw.to_vec()
    };
    // Guard against `server.js:146` returning HTTP 200 with 0 bytes on Edge failure!
    if mp3.len() < MIN_VALID_MP3_BYTES {
        return Err(format!(
            "voice plugin returned empty/tiny MP3 ({} bytes)",
            mp3.len()
        ));
    }
    Ok(mp3)
}

fn play_mp3_killable(
    mp3_bytes: &[u8],
    cancel_gen: &AtomicU64,
    expected_gen: u64,
) -> Result<u64, (u64, String)> {
    let t0 = Instant::now();
    let mut child = Command::new("ffplay")
        .args(["-nodisp", "-autoexit", "-loglevel", "quiet", "-i", "pipe:0"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| (0, format!("ffplay unavailable: {}", e)))?;

    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(mp3_bytes);
        drop(stdin);
    }
    loop {
        if cancel_gen.load(Ordering::Acquire) != expected_gen {
            let _ = child.kill();
            let _ = child.wait();
            return Err((t0.elapsed().as_millis() as u64, "barge_in_cancelled".to_string()));
        }
        match child
            .try_wait()
            .map_err(|e| (t0.elapsed().as_millis() as u64, format!("ffplay wait failed: {}", e)))?
        {
            Some(st) if st.success() => return Ok(t0.elapsed().as_millis() as u64),
            Some(st) => {
                return Err((
                    t0.elapsed().as_millis() as u64,
                    format!("ffplay exited {}", st),
                ));
            }
            None => std::thread::sleep(Duration::from_millis(5)),
        }
    }
}

/// Optional plugin-first synthesizer:
/// - Tries `ultron voice` (`edge-tts`) ONLY when configured AND `!privacy_sensitive` AND `!lightweight`.
/// - On ANY plugin absence, error, timeout, 0-byte MP3, or missing `ffplay`, transparently falls
///   back to local offline `WindowsSapiSynth`!
pub struct HybridMouthSynth {
    pub plugin: Option<EdgeTtsPluginConfig>,
    pub piper: Option<PiperConfig>,
    pub online_enabled: bool,
    pub privacy_sensitive: bool,
    pub last_backend_used: &'static str,
    offline: WindowsSapiSynth,
}

impl HybridMouthSynth {
    pub fn offline_only() -> Self {
        Self {
            plugin: None,
            piper: None,
            online_enabled: false,
            privacy_sensitive: false,
            last_backend_used: "none",
            offline: WindowsSapiSynth,
        }
    }

    pub fn with_optional_plugin(plugin: Option<EdgeTtsPluginConfig>) -> Self {
        let enabled = plugin.is_some();
        Self {
            plugin,
            piper: None,
            online_enabled: enabled,
            privacy_sensitive: false,
            last_backend_used: "none",
            offline: WindowsSapiSynth,
        }
    }

    pub fn with_piper_offline(mut self, cfg: PiperConfig) -> Self {
        self.piper = Some(cfg);
        self
    }

    /// Returns `true` strictly when the online plugin is configured, enabled, non-private,
    /// and not throttled by thermal/battery lightweight mode.
    pub fn should_try_online(&self, lightweight: bool) -> bool {
        self.online_enabled && !self.privacy_sensitive && !lightweight && self.plugin.is_some()
    }

    /// Live runtime toggle (`"band karo online TTS"` -> `false`, zero restart required!).
    pub fn set_online_enabled(&mut self, enabled: bool) {
        self.online_enabled = enabled;
    }

    /// Attempts to fetch MP3 from optional online plugin while honoring ALL privacy/toggle gates.
    /// Returns `Ok(None)` without touching the network if disabled or privacy-sensitive.
    pub fn try_fetch_online_mp3(
        &mut self,
        text: &str,
        lightweight: bool,
    ) -> Result<Option<Vec<u8>>, String> {
        if !self.should_try_online(lightweight) {
            self.last_backend_used = "windows_sapi5_offline";
            return Ok(None);
        }
        let cfg = self.plugin.as_ref().expect("checked in should_try_online");
        fetch_edge_mp3(cfg, text).map(Some)
    }
}

impl SpeechSynthesizer for HybridMouthSynth {
    fn supports_lightweight(&self) -> bool {
        // When thermal/battery pressure sets lightweight=true, we really switch from online plugin -> offline SAPI5!
        self.plugin.is_some() && self.online_enabled
    }

    fn speak(
        &mut self,
        text: &str,
        lightweight: bool,
        cancel_gen: &AtomicU64,
        expected_gen: u64,
    ) -> Result<u64, (u64, String)> {
        if cancel_gen.load(Ordering::Acquire) != expected_gen {
            return Err((0, "cancelled_before_speak".to_string()));
        }
        if let Ok(Some(mp3)) = self.try_fetch_online_mp3(text, lightweight) {
            if cancel_gen.load(Ordering::Acquire) != expected_gen {
                return Err((0, "barge_in_cancelled".to_string()));
            }
            match play_mp3_killable(&mp3, cancel_gen, expected_gen) {
                Ok(ms) => {
                    self.last_backend_used = "edge_tts_plugin";
                    return Ok(ms);
                }
                Err((ms, e)) if e.contains("cancelled") => {
                    self.last_backend_used = "edge_tts_plugin";
                    return Err((ms, e));
                }
                Err(_) => {
                    // `ffplay` failed -> fall through seamlessly to offline SAPI5!
                }
            }
        }
        // Prefer local offline neural Piper VITS if downloaded; fall back to Windows SAPI5!
        if let Some(ref pcfg) = self.piper {
            if pcfg.is_available() {
                let mut piper = PiperOfflineSynth::new(pcfg.clone());
                match piper.speak(text, true, cancel_gen, expected_gen) {
                    Ok(ms) => {
                        self.last_backend_used = "piper_vits_offline";
                        return Ok(ms);
                    }
                    Err((ms, e)) if e.contains("cancelled") => {
                        self.last_backend_used = "piper_vits_offline";
                        return Err((ms, e));
                    }
                    Err(_) => {}
                }
            }
        }
        self.last_backend_used = "windows_sapi5_offline";
        self.offline.speak(text, true, cancel_gen, expected_gen)
    }
}
