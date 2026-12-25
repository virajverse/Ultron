//! Offline Native **Piper VITS** Neural TTS Adapter (`piper.exe`, zero internet, zero Python!).
//!
//! Invokes `piper.exe` directly via stdin (injection-safe — text never touches a shell!),
//! verifies non-empty audio bytes before playback/success (zero assumed success), and pipes
//! raw PCM to killable `ffplay` so barge-in halts immediately (`<= 5 ms`).

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use crate::SpeechSynthesizer;

#[derive(Clone, Debug)]
pub struct PiperConfig {
    pub piper_exe: PathBuf,
    pub model_onnx: PathBuf,
    pub sample_rate_hz: u32,
}

impl PiperConfig {
    pub fn new(piper_exe: impl Into<PathBuf>, model_onnx: impl Into<PathBuf>, sample_rate_hz: u32) -> Self {
        Self {
            piper_exe: piper_exe.into(),
            model_onnx: model_onnx.into(),
            sample_rate_hz: sample_rate_hz.max(8_000),
        }
    }

    pub fn is_available(&self) -> bool {
        self.piper_exe.is_file() && self.model_onnx.is_file()
    }
}

pub struct PiperOfflineSynth {
    pub cfg: PiperConfig,
}

impl PiperOfflineSynth {
    pub fn new(cfg: PiperConfig) -> Self {
        Self { cfg }
    }

    /// Synthesizes text strictly offline into a WAV file (safe for verification without speakers).
    pub fn synthesize_to_wav(&self, text: &str, out_wav: impl AsRef<Path>) -> Result<u64, String> {
        if !self.cfg.is_available() {
            return Err(format!(
                "Piper binary or model missing (exe='{}', model='{}')",
                self.cfg.piper_exe.display(),
                self.cfg.model_onnx.display()
            ));
        }
        let out_path = out_wav.as_ref();
        let mut child = Command::new(&self.cfg.piper_exe)
            .args([
                "--model",
                self.cfg.model_onnx.to_str().ok_or("non-UTF8 model path")?,
                "--output_file",
                out_path.to_str().ok_or("non-UTF8 wav path")?,
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("spawn piper.exe failed: {}", e))?;

        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(text.as_bytes())
                .and_then(|_| stdin.write_all(b"\n"))
                .map_err(|e| format!("write text to piper stdin failed: {}", e))?;
        }
        let out = child
            .wait_with_output()
            .map_err(|e| format!("wait piper.exe failed: {}", e))?;
        if !out.status.success() {
            return Err(format!(
                "piper.exe exited {}: {}",
                out.status,
                String::from_utf8_lossy(&out.stderr)
            ));
        }
        let bytes = std::fs::metadata(out_path)
            .map_err(|e| format!("missing output WAV: {}", e))?
            .len();
        if bytes <= 44 {
            return Err(format!("piper.exe produced empty/header-only WAV ({} bytes)", bytes));
        }
        Ok(bytes)
    }

    /// Synthesizes raw signed 16-bit mono PCM bytes strictly offline.
    pub fn synthesize_raw_pcm(&self, text: &str) -> Result<Vec<u8>, String> {
        if !self.cfg.is_available() {
            return Err("Piper binary or model missing".to_string());
        }
        let mut child = Command::new(&self.cfg.piper_exe)
            .args([
                "--model",
                self.cfg.model_onnx.to_str().ok_or("non-UTF8 model path")?,
                "--output-raw",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("spawn piper.exe failed: {}", e))?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(text.as_bytes())
                .and_then(|_| stdin.write_all(b"\n"))
                .map_err(|e| format!("write piper stdin failed: {}", e))?;
        }
        let out = child
            .wait_with_output()
            .map_err(|e| format!("wait piper.exe failed: {}", e))?;
        if !out.status.success() {
            return Err(format!(
                "piper.exe exited {}: {}",
                out.status,
                String::from_utf8_lossy(&out.stderr)
            ));
        }
        if out.stdout.len() < 32 {
            return Err(format!("piper.exe produced empty raw PCM ({} bytes)", out.stdout.len()));
        }
        Ok(out.stdout)
    }
}

impl SpeechSynthesizer for PiperOfflineSynth {
    fn speak(
        &mut self,
        text: &str,
        _lightweight: bool,
        cancel_gen: &AtomicU64,
        expected_gen: u64,
    ) -> Result<u64, (u64, String)> {
        if cancel_gen.load(Ordering::Acquire) != expected_gen {
            return Err((0, "cancelled_before_speak".to_string()));
        }
        let t0 = Instant::now();
        let pcm = self.synthesize_raw_pcm(text).map_err(|e| (0, e))?;
        if cancel_gen.load(Ordering::Acquire) != expected_gen {
            return Err((t0.elapsed().as_millis() as u64, "barge_in_cancelled".to_string()));
        }
        let rate_str = self.cfg.sample_rate_hz.to_string();
        let mut player = Command::new("ffplay")
            .args([
                "-nodisp",
                "-autoexit",
                "-loglevel",
                "quiet",
                "-f",
                "s16le",
                "-ar",
                &rate_str,
                "-ac",
                "1",
                "-i",
                "pipe:0",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| (0, format!("ffplay spawn failed: {}", e)))?;
        if let Some(mut stdin) = player.stdin.take() {
            let _ = stdin.write_all(&pcm);
            drop(stdin);
        }
        loop {
            if cancel_gen.load(Ordering::Acquire) != expected_gen {
                let _ = player.kill();
                let _ = player.wait();
                return Err((t0.elapsed().as_millis() as u64, "barge_in_cancelled".to_string()));
            }
            match player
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
}
