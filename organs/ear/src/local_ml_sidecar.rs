//! Isolated out-of-process offline **Silero VAD v6 + faster-whisper** sidecar adapter (`EarOrgan`).
//!
//! - Zero external crates (`std` + `ultron-connector::json`, `#![forbid(unsafe_code)]`).
//! - Communicates over private stdin/stdout JSONL (no TCP port, `HF_HUB_OFFLINE=1`, zero internet!).
//! - Sidecar crash NEVER crashes `EarOrgan` or `ultron_connectord`.
//! - Transcripts remain strictly fallible `TranscriptHypothesis` (`confidence: Option<f64>`).

use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::thread;
use std::time::Duration;

const MAX_SIDECAR_LINE_BYTES: usize = 1024 * 1024;
const MAX_SIDECAR_STDERR_BYTES: usize = 8192;
const SIDECAR_HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(90);
const SIDECAR_RPC_TIMEOUT: Duration = Duration::from_secs(30);

fn format_stderr_tail(buf: &Arc<Mutex<VecDeque<u8>>>) -> String {
    let Ok(g) = buf.lock() else {
        return String::new();
    };
    if g.is_empty() {
        return String::new();
    }
    let bytes: Vec<u8> = g.iter().copied().collect();
    let s = String::from_utf8_lossy(&bytes).trim().to_string();
    if s.is_empty() {
        String::new()
    } else {
        format!(" [stderr: {}]", s)
    }
}

use ultron_connector::json::{JsonVal, json_escape, parse_json};

use crate::stt::{OfflineSttEngine, TranscriptHypothesis};

fn encode_base64(data: &[u8]) -> String {
    const TBL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((data.len() + 2) / 3 * 4);
    let mut i = 0;
    while i < data.len() {
        let b0 = data[i] as u32;
        let b1 = if i + 1 < data.len() { data[i + 1] as u32 } else { 0 };
        let b2 = if i + 2 < data.len() { data[i + 2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TBL[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TBL[((triple >> 12) & 0x3F) as usize] as char);
        out.push(if i + 1 < data.len() {
            TBL[((triple >> 6) & 0x3F) as usize] as char
        } else {
            '='
        });
        out.push(if i + 2 < data.len() {
            TBL[(triple & 0x3F) as usize] as char
        } else {
            '='
        });
        i += 3;
    }
    out
}

#[derive(Clone, Debug)]
pub struct EarSidecarConfig {
    pub python_exe: PathBuf,
    pub script_path: PathBuf,
    pub vad_model: PathBuf,
    pub whisper_model: PathBuf,
    pub device: String,
    pub compute_type: Option<String>,
    pub language_hint: Option<String>,
}

impl EarSidecarConfig {
    pub fn is_available(&self) -> bool {
        self.python_exe.is_file()
            && self.script_path.is_file()
            && self.vad_model.is_file()
            && self.whisper_model.is_dir()
    }
}

pub struct EarMlSidecar {
    child: Child,
    write_tx: SyncSender<String>,
    write_ack_rx: Mutex<Receiver<Result<(), String>>>,
    line_rx: Mutex<Receiver<Result<String, String>>>,
    stderr_tail: Arc<Mutex<VecDeque<u8>>>,
    timed_out: bool,
    rpc_timeout: Duration,
    pub model_id: String,
    pub active_ep: String,
    pub stt_ready: bool,
    pub vad_ready: bool,
    pub language_hint: Option<String>,
}

impl EarMlSidecar {
    pub fn spawn(cfg: &EarSidecarConfig) -> Result<Self, String> {
        Self::spawn_with_timeouts(cfg, SIDECAR_HANDSHAKE_TIMEOUT, SIDECAR_RPC_TIMEOUT)
    }

    pub fn spawn_with_timeouts(
        cfg: &EarSidecarConfig,
        handshake_timeout: Duration,
        rpc_timeout: Duration,
    ) -> Result<Self, String> {
        if !cfg.is_available() {
            return Err(format!(
                "Ear ML sidecar prerequisites missing (py='{}', script='{}', vad='{}', whisper='{}')",
                cfg.python_exe.display(),
                cfg.script_path.display(),
                cfg.vad_model.display(),
                cfg.whisper_model.display()
            ));
        }
        let mut args = vec![
            path_str(&cfg.script_path)?.to_string(),
            "--vad-model".to_string(),
            path_str(&cfg.vad_model)?.to_string(),
            "--whisper-model".to_string(),
            path_str(&cfg.whisper_model)?.to_string(),
            "--device".to_string(),
            cfg.device.clone(),
        ];
        if let Some(ref ct) = cfg.compute_type {
            if matches!(ct.as_str(), "auto" | "int8_float16" | "float16" | "int8") {
                args.push("--compute-type".to_string());
                args.push(ct.clone());
            }
        }
        let mut child = Command::new(&cfg.python_exe)
            .args(&args)
            .env("HF_HUB_OFFLINE", "1")
            .env("TRANSFORMERS_OFFLINE", "1")
            .env("PYTHONUTF8", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("spawn ear_ml_sidecar failed: {}", e))?;

        let mut stdin_raw = match child.stdin.take() {
            Some(s) => s,
            None => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("missing sidecar stdin".to_string());
            }
        };
        let stdout_raw = match child.stdout.take() {
            Some(s) => s,
            None => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("missing sidecar stdout".to_string());
            }
        };
        let stderr_tail = Arc::new(Mutex::new(VecDeque::with_capacity(MAX_SIDECAR_STDERR_BYTES)));
        if let Some(mut stderr_raw) = child.stderr.take() {
            let tail_ref = Arc::clone(&stderr_tail);
            thread::spawn(move || {
                let mut buf = [0u8; 1024];
                loop {
                    match stderr_raw.read(&mut buf) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => {
                            if let Ok(mut g) = tail_ref.lock() {
                                for &b in &buf[..n] {
                                    if g.len() >= MAX_SIDECAR_STDERR_BYTES {
                                        g.pop_front();
                                    }
                                    g.push_back(b);
                                }
                            }
                        }
                    }
                }
            });
        }
        // Dedicated stdin writer thread so a wedged child pipe NEVER blocks `roundtrip` past `rpc_timeout` (`AUD-C01`)!
        let (write_tx, write_rx) = mpsc::sync_channel::<String>(1);
        let (write_ack_tx, write_ack_rx) = mpsc::sync_channel::<Result<(), String>>(1);
        thread::spawn(move || {
            while let Ok(payload) = write_rx.recv() {
                let res = stdin_raw
                    .write_all(payload.as_bytes())
                    .and_then(|_| stdin_raw.write_all(b"\n"))
                    .and_then(|_| stdin_raw.flush())
                    .map_err(|e| format!("write ear sidecar failed: {}", e));
                let failed = res.is_err();
                let _ = write_ack_tx.try_send(res);
                if failed {
                    break;
                }
            }
        });
        // Dedicated bounded reader thread so hung Python/CUDA inference NEVER freezes `ultron_connectord` (`AUD-C09`)!
        let (line_tx, line_rx) = mpsc::sync_channel::<Result<String, String>>(4);
        thread::spawn(move || {
            let mut reader = BufReader::new(stdout_raw);
            loop {
                let mut line = String::new();
                let res = (&mut reader)
                    .take((MAX_SIDECAR_LINE_BYTES + 1) as u64)
                    .read_line(&mut line);
                match res {
                    Ok(0) => break,
                    Ok(n) if n > MAX_SIDECAR_LINE_BYTES => {
                        let _ = line_tx.try_send(Err("ear sidecar line exceeded MAX_SIDECAR_LINE_BYTES".to_string()));
                        break;
                    }
                    Ok(_) => {
                        if line_tx.send(Ok(line)).is_err() {
                            break;
                        }
                    }
                    Err(e) => {
                        let _ = line_tx.try_send(Err(format!("read ear sidecar failed: {}", e)));
                        break;
                    }
                }
            }
        });

        let line = match line_rx.recv_timeout(handshake_timeout) {
            Ok(Ok(l)) => l,
            Ok(Err(e)) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("{}{}", e, format_stderr_tail(&stderr_tail)));
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!(
                    "ear_ml_sidecar handshake timed out{}",
                    format_stderr_tail(&stderr_tail)
                ));
            }
        };
        let val = match parse_json(line.trim()) {
            Ok(v) => v,
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(e);
            }
        };
        let Some(obj) = val.as_obj() else {
            let _ = child.kill();
            let _ = child.wait();
            return Err("sidecar handshake not JSON object".to_string());
        };
        if obj.get("ok").and_then(JsonVal::as_bool) != Some(true) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("sidecar handshake rejected: {}", line.trim()));
        }
        let model_id = obj
            .get("model_id")
            .and_then(JsonVal::as_str)
            .unwrap_or("faster-whisper")
            .to_string();
        let active_ep = obj
            .get("active_ep")
            .and_then(JsonVal::as_str)
            .unwrap_or("unknown")
            .to_string();
        let stt_ready = obj.get("stt_ready").and_then(JsonVal::as_bool).unwrap_or(false);
        let vad_ready = obj.get("vad_ready").and_then(JsonVal::as_bool).unwrap_or(false);
        Ok(Self {
            child,
            write_tx,
            write_ack_rx: Mutex::new(write_ack_rx),
            line_rx: Mutex::new(line_rx),
            stderr_tail,
            timed_out: false,
            rpc_timeout,
            model_id,
            active_ep,
            stt_ready,
            vad_ready,
            language_hint: cfg.language_hint.clone(),
        })
    }

    fn roundtrip(&mut self, req_json: &str) -> Result<JsonVal, String> {
        if self.timed_out {
            return Err("ear_ml_sidecar disabled after prior timeout".to_string());
        }
        if let Err(e) = self.write_tx.try_send(req_json.to_string()) {
            let _ = self.child.kill();
            let _ = self.child.wait();
            self.timed_out = true;
            return Err(format!(
                "ear_ml_sidecar stdin unavailable ({}); child killed{}",
                e,
                format_stderr_tail(&self.stderr_tail)
            ));
        }
        let write_res = {
            let rx = self
                .write_ack_rx
                .lock()
                .map_err(|_| "ear sidecar write_ack lock poisoned".to_string())?;
            rx.recv_timeout(self.rpc_timeout)
        };
        match write_res {
            Ok(Ok(())) => {}
            Ok(Err(e)) => {
                let _ = self.child.kill();
                let _ = self.child.wait();
                self.timed_out = true;
                return Err(format!("{}{}", e, format_stderr_tail(&self.stderr_tail)));
            }
            Err(_) => {
                let _ = self.child.kill();
                let _ = self.child.wait();
                self.timed_out = true;
                return Err(format!(
                    "ear_ml_sidecar stdin write timed out; child killed{}",
                    format_stderr_tail(&self.stderr_tail)
                ));
            }
        }
        let rx_res = {
            let rx = self
                .line_rx
                .lock()
                .map_err(|_| "ear sidecar rx lock poisoned".to_string())?;
            rx.recv_timeout(self.rpc_timeout)
        };
        let line = match rx_res {
            Ok(Ok(l)) => l,
            Ok(Err(e)) => {
                let _ = self.child.kill();
                let _ = self.child.wait();
                self.timed_out = true;
                return Err(format!("{}{}", e, format_stderr_tail(&self.stderr_tail)));
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                let _ = self.child.kill();
                let _ = self.child.wait();
                self.timed_out = true;
                return Err(format!(
                    "ear_ml_sidecar roundtrip timed out; child killed{}",
                    format_stderr_tail(&self.stderr_tail)
                ));
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                let _ = self.child.kill();
                let _ = self.child.wait();
                self.timed_out = true;
                return Err(format!(
                    "ear_ml_sidecar closed stdout (process exited){}",
                    format_stderr_tail(&self.stderr_tail)
                ));
            }
        };
        let val = parse_json(line.trim())?;
        let obj = val.as_obj().ok_or("sidecar response not JSON object")?;
        if obj.get("ok").and_then(JsonVal::as_bool) != Some(true) {
            let err = obj
                .get("error")
                .and_then(JsonVal::as_str)
                .unwrap_or("sidecar_error");
            return Err(err.to_string());
        }
        Ok(val)
    }

    pub fn vad_speech_prob_le(&mut self, pcm_i16_le: &[u8], sample_rate_hz: u32) -> Result<f64, String> {
        if pcm_i16_le.len() % 2 != 0 {
            return Err("odd PCM byte length".to_string());
        }
        let b64 = encode_base64(pcm_i16_le);
        let req = format!(
            "{{\"op\":\"vad\",\"sample_rate_hz\":{},\"pcm_b64\":{}}}",
            sample_rate_hz,
            json_escape(&b64)
        );
        let val = self.roundtrip(&req)?;
        let prob = val
            .as_obj()
            .and_then(|o| o.get("speech_prob"))
            .and_then(JsonVal::as_f64)
            .ok_or("missing speech_prob in VAD response")?;
        if !prob.is_finite() {
            return Err("non-finite speech_prob".to_string());
        }
        Ok(prob.clamp(0.0, 1.0))
    }

    pub fn transcribe_pcm_le(
        &mut self,
        pcm_i16_le: &[u8],
        sample_rate_hz: u32,
    ) -> Result<TranscriptHypothesis, String> {
        if pcm_i16_le.len() % 2 != 0 {
            return Err("odd PCM byte length".to_string());
        }
        let b64 = encode_base64(pcm_i16_le);
        let lang_json = self
            .language_hint
            .as_deref()
            .map(json_escape)
            .unwrap_or_else(|| "null".to_string());
        let req = format!(
            "{{\"op\":\"transcribe\",\"sample_rate_hz\":{},\"language\":{},\"pcm_b64\":{}}}",
            sample_rate_hz,
            lang_json,
            json_escape(&b64)
        );
        let val = self.roundtrip(&req)?;
        let obj = val.as_obj().ok_or("bad transcribe response")?;
        let text = obj
            .get("text")
            .and_then(JsonVal::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        let language = obj.get("language").and_then(JsonVal::as_str).map(str::to_string);
        let confidence = obj
            .get("confidence")
            .and_then(JsonVal::as_f64)
            .filter(|c| c.is_finite())
            .map(|c| c.clamp(0.0, 1.0));
        Ok(TranscriptHypothesis {
            text,
            language,
            confidence,
        })
    }

    pub fn reset_vad(&mut self) -> Result<(), String> {
        let _ = self.roundtrip("{\"op\":\"reset_vad\"}")?;
        Ok(())
    }
}

impl OfflineSttEngine for EarMlSidecar {
    fn model_id(&self) -> &str {
        &self.model_id
    }

    fn transcribe_pcm_i16(
        &mut self,
        pcm_i16: &[i16],
        sample_rate_hz: u32,
    ) -> Result<TranscriptHypothesis, String> {
        let mut le = Vec::with_capacity(pcm_i16.len() * 2);
        for s in pcm_i16 {
            le.extend_from_slice(&s.to_le_bytes());
        }
        self.transcribe_pcm_le(&le, sample_rate_hz)
    }
}

impl Drop for EarMlSidecar {
    fn drop(&mut self) {
        if !self.timed_out {
            let _ = self.write_tx.try_send("{\"op\":\"shutdown\"}".to_string());
            for _ in 0..10 {
                if self.child.try_wait().ok().flatten().is_some() {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn path_str(p: &Path) -> Result<&str, String> {
    p.to_str().ok_or_else(|| format!("non-UTF8 path '{}'", p.display()))
}
