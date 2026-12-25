//! Isolated out-of-process offline **Silero VAD v6 + faster-whisper** sidecar adapter (`EarOrgan`).
//!
//! - Zero external crates (`std` + `ultron-connector::json`, `#![forbid(unsafe_code)]`).
//! - Communicates over private stdin/stdout JSONL (no TCP port, `HF_HUB_OFFLINE=1`, zero internet!).
//! - Sidecar crash NEVER crashes `EarOrgan` or `ultron_connectord`.
//! - Transcripts remain strictly fallible `TranscriptHypothesis` (`confidence: Option<f64>`).

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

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
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    pub model_id: String,
    pub active_ep: String,
    pub stt_ready: bool,
    pub vad_ready: bool,
    pub language_hint: Option<String>,
}

impl EarMlSidecar {
    pub fn spawn(cfg: &EarSidecarConfig) -> Result<Self, String> {
        if !cfg.is_available() {
            return Err(format!(
                "Ear ML sidecar prerequisites missing (py='{}', script='{}', vad='{}', whisper='{}')",
                cfg.python_exe.display(),
                cfg.script_path.display(),
                cfg.vad_model.display(),
                cfg.whisper_model.display()
            ));
        }
        let mut child = Command::new(&cfg.python_exe)
            .arg(&cfg.script_path)
            .args([
                "--vad-model",
                path_str(&cfg.vad_model)?,
                "--whisper-model",
                path_str(&cfg.whisper_model)?,
                "--device",
                &cfg.device,
            ])
            .env("HF_HUB_OFFLINE", "1")
            .env("TRANSFORMERS_OFFLINE", "1")
            .env("PYTHONUTF8", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("spawn ear_ml_sidecar failed: {}", e))?;

        let stdin = child.stdin.take().ok_or("missing sidecar stdin")?;
        let stdout_raw = child.stdout.take().ok_or("missing sidecar stdout")?;
        let mut stdout = BufReader::new(stdout_raw);

        let mut line = String::new();
        let n = stdout
            .read_line(&mut line)
            .map_err(|e| format!("read sidecar handshake failed: {}", e))?;
        if n == 0 {
            let _ = child.kill();
            let _ = child.wait();
            return Err("ear_ml_sidecar exited before ready handshake".to_string());
        }
        let val = parse_json(line.trim())?;
        let obj = val.as_obj().ok_or("sidecar handshake not JSON object")?;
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
            stdin,
            stdout,
            model_id,
            active_ep,
            stt_ready,
            vad_ready,
            language_hint: cfg.language_hint.clone(),
        })
    }

    fn roundtrip(&mut self, req_json: &str) -> Result<JsonVal, String> {
        self.stdin
            .write_all(req_json.as_bytes())
            .and_then(|_| self.stdin.write_all(b"\n"))
            .and_then(|_| self.stdin.flush())
            .map_err(|e| format!("write ear sidecar failed: {}", e))?;
        let mut line = String::new();
        let n = self
            .stdout
            .read_line(&mut line)
            .map_err(|e| format!("read ear sidecar failed: {}", e))?;
        if n == 0 {
            return Err("ear_ml_sidecar closed stdout (process exited)".to_string());
        }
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
        let _ = self.stdin.write_all(b"{\"op\":\"shutdown\"}\n");
        let _ = self.stdin.flush();
        for _ in 0..10 {
            if self.child.try_wait().ok().flatten().is_some() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn path_str(p: &Path) -> Result<&str, String> {
    p.to_str().ok_or_else(|| format!("non-UTF8 path '{}'", p.display()))
}
