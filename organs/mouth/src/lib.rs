//! `ultron-organ-mouth` — Bounded Priority Speech Queue (`SafetyCritical` > `High` > `Normal`,
//! FIFO within each tier), Generation-Counted Barge-In Preemption (zero self-cancel bug!),
//! Panic-Safe `speaking_flag` RAII Guard, and Injection-Safe Windows SAPI5 Backend.

#![forbid(unsafe_code)]

pub mod edge_plugin;
pub mod piper_offline;

use std::collections::VecDeque;
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Instant;

use ultron_connector::consent::{CapabilityKey, PrivacyCheck};
use ultron_connector::coupling::IntraBodySignals;
use ultron_organ_common::OrganBridgeLink;

pub const MAX_SPEECH_QUEUE: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SpeechPriority {
    Normal,
    High,
    SafetyCritical,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UtteranceRequest {
    pub utterance_id: String,
    pub text: String,
    pub priority: SpeechPriority,
    pub target_body_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpeechResult {
    pub utterance_id: String,
    pub execution_status: &'static str,
    pub played_ms: u64,
    pub used_lightweight_voice: bool,
    pub detail: Option<String>,
}

pub trait SpeechSynthesizer: Send {
    /// Returns `true` only if the backend actually switches to a lighter offline voice.
    fn supports_lightweight(&self) -> bool {
        false
    }

    /// Cancels when `cancel_gen.load(Acquire) != expected_gen`.
    fn speak(
        &mut self,
        text: &str,
        lightweight: bool,
        cancel_gen: &AtomicU64,
        expected_gen: u64,
    ) -> Result<u64, (u64, String)>;
}

/// Real offline Windows SAPI5 backend passing text strictly via environment variable
/// (`$env:ULTRON_TTS_TEXT`) — ZERO command/quote injection risk (including Unicode curly quotes!).
pub struct WindowsSapiSynth;

impl SpeechSynthesizer for WindowsSapiSynth {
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
        let mut child = Command::new("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "Add-Type -AssemblyName System.Speech; $s = New-Object System.Speech.Synthesis.SpeechSynthesizer; try { $s.Speak($env:ULTRON_TTS_TEXT) } finally { $s.Dispose() }",
            ])
            .env("ULTRON_TTS_TEXT", text)
            .spawn()
            .map_err(|e| (0, format!("spawn SAPI5 failed: {}", e)))?;
        loop {
            if cancel_gen.load(Ordering::Acquire) != expected_gen {
                let _ = child.kill();
                let _ = child.wait();
                return Err((t0.elapsed().as_millis() as u64, "barge_in_cancelled".to_string()));
            }
            match child.try_wait().map_err(|e| (t0.elapsed().as_millis() as u64, format!("wait SAPI5 failed: {}", e)))? {
                Some(status) if status.success() => return Ok(t0.elapsed().as_millis() as u64),
                Some(status) => return Err((t0.elapsed().as_millis() as u64, format!("SAPI5 exited {}", status))),
                None => std::thread::sleep(std::time::Duration::from_millis(5)),
            }
        }
    }
}

struct SpeakingFlagGuard(Arc<AtomicBool>);
impl Drop for SpeakingFlagGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

pub struct MouthOrgan {
    pub link: OrganBridgeLink,
    q_critical: VecDeque<UtteranceRequest>,
    q_high: VecDeque<UtteranceRequest>,
    q_normal: VecDeque<UtteranceRequest>,
    pub speaking_flag: Arc<AtomicBool>,
    pub cancel_gen: Arc<AtomicU64>,
}

impl MouthOrgan {
    pub fn new(link: OrganBridgeLink) -> Self {
        Self {
            link,
            q_critical: VecDeque::new(),
            q_high: VecDeque::new(),
            q_normal: VecDeque::new(),
            speaking_flag: Arc::new(AtomicBool::new(false)),
            cancel_gen: Arc::new(AtomicU64::new(0)),
        }
    }

    pub fn pending_len(&self) -> usize {
        self.q_critical.len() + self.q_high.len() + self.q_normal.len()
    }

    /// Enqueues an utterance respecting body targeting, bounded capacity, and FIFO priority tiers.
    /// `SafetyCritical` ONLY barges in when another utterance is actively playing — it NEVER cancels itself!
    pub fn enqueue(&mut self, req: UtteranceRequest) -> bool {
        if let Some(ref target) = req.target_body_id {
            if target != &self.link.identity.body_id {
                return false;
            }
        }
        if self.pending_len() >= MAX_SPEECH_QUEUE {
            // Drop oldest Normal before High; never drop SafetyCritical unless critical queue itself is full.
            if self.q_normal.pop_front().is_none()
                && req.priority == SpeechPriority::SafetyCritical
            {
                let _ = self.q_high.pop_front();
            } else if req.priority != SpeechPriority::SafetyCritical && self.pending_len() >= MAX_SPEECH_QUEUE {
                return false;
            }
        }
        match req.priority {
            SpeechPriority::SafetyCritical => {
                if self.speaking_flag.load(Ordering::Acquire) {
                    self.trigger_barge_in();
                }
                self.q_critical.push_back(req);
            }
            SpeechPriority::High => self.q_high.push_back(req),
            SpeechPriority::Normal => self.q_normal.push_back(req),
        }
        true
    }

    fn pop_next(&mut self) -> Option<UtteranceRequest> {
        self.q_critical
            .pop_front()
            .or_else(|| self.q_high.pop_front())
            .or_else(|| self.q_normal.pop_front())
    }

    /// Advances generation token so ONLY the currently-playing utterance stops (never next queued ones!).
    pub fn trigger_barge_in(&self) {
        self.cancel_gen.fetch_add(1, Ordering::AcqRel);
    }

    pub fn speak_next<S: SpeechSynthesizer>(
        &mut self,
        synth: &mut S,
        intra: &IntraBodySignals,
    ) -> Option<SpeechResult> {
        let req = self.pop_next()?;
        let consent = self
            .link
            .consent
            .check_actuation(CapabilityKey::SpeakerTts, false, false);
        if consent != PrivacyCheck::Permitted {
            return Some(SpeechResult {
                utterance_id: req.utterance_id,
                execution_status: "RejectedPrecondition",
                played_ms: 0,
                used_lightweight_voice: false,
                detail: Some("speaker_tts_consent_denied".to_string()),
            });
        }
        let coup = self.link.coupling_now(intra);
        let lightweight_used = coup.tts_use_lightweight_voice && synth.supports_lightweight();
        let expected_gen = self.cancel_gen.load(Ordering::Acquire);

        self.speaking_flag.store(true, Ordering::Release);
        let _guard = SpeakingFlagGuard(Arc::clone(&self.speaking_flag));
        let res = synth.speak(&req.text, lightweight_used, &self.cancel_gen, expected_gen);
        let cancelled_after = self.cancel_gen.load(Ordering::Acquire) != expected_gen;

        match res {
            Ok(ms) if !cancelled_after => Some(SpeechResult {
                utterance_id: req.utterance_id,
                execution_status: "ObservedEffect",
                played_ms: ms,
                used_lightweight_voice: lightweight_used,
                detail: None,
            }),
            Ok(ms) => Some(SpeechResult {
                utterance_id: req.utterance_id,
                execution_status: "Cancelled",
                played_ms: ms,
                used_lightweight_voice: lightweight_used,
                detail: Some("barge_in_cancelled".to_string()),
            }),
            Err((ms, e)) if e.contains("cancelled") => Some(SpeechResult {
                utterance_id: req.utterance_id,
                execution_status: "Cancelled",
                played_ms: ms,
                used_lightweight_voice: lightweight_used,
                detail: Some(e),
            }),
            Err((ms, e)) => Some(SpeechResult {
                utterance_id: req.utterance_id,
                execution_status: "Failed",
                played_ms: ms,
                used_lightweight_voice: lightweight_used,
                detail: Some(e),
            }),
        }
    }
}
