//! `ultron-organ-mouth` — Bounded Priority Speech Queue (`SafetyCritical` > `High` > `Normal`,
//! FIFO within each tier), Generation-Counted Barge-In Preemption (zero self-cancel bug!),
//! Panic-Safe `speaking_flag` RAII Guard, and Injection-Safe Windows SAPI5 Backend.

#![forbid(unsafe_code)]

pub mod edge_plugin;
pub mod piper_offline;

use std::collections::VecDeque;
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};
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
    pub backend_used: &'static str,
    pub detail: Option<String>,
}

pub trait SpeechSynthesizer: Send {
    /// Returns `true` only if the backend actually switches to a lighter offline voice.
    fn supports_lightweight(&self) -> bool {
        false
    }

    /// Reports the actual backend name & optional fallback error from the most recent `speak()` call.
    fn last_outcome_meta(&self) -> (&'static str, Option<String>) {
        ("custom", None)
    }

    /// Reports whether the most recent `speak()` call actually ran a lightweight voice.
    fn last_used_lightweight(&self, requested_lightweight: bool) -> bool {
        requested_lightweight && self.supports_lightweight()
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
    active_priority: Arc<AtomicU8>,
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
            active_priority: Arc::new(AtomicU8::new(0)),
        }
    }

    fn prio_code(p: SpeechPriority) -> u8 {
        match p {
            SpeechPriority::Normal => 0,
            SpeechPriority::High => 1,
            SpeechPriority::SafetyCritical => 2,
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
            // Drop oldest Normal before High; enforce strict cap on SafetyCritical too!
            if req.priority == SpeechPriority::SafetyCritical {
                if self.q_normal.pop_front().is_some() || self.q_high.pop_front().is_some() {
                    self.link.dropped_frames.fetch_add(1, Ordering::Relaxed);
                } else {
                    self.link.dropped_frames.fetch_add(1, Ordering::Relaxed);
                    return false;
                }
            } else {
                self.link.dropped_frames.fetch_add(1, Ordering::Relaxed);
                return false;
            }
        }
        match req.priority {
            SpeechPriority::SafetyCritical => {
                if self.speaking_flag.load(Ordering::Acquire) {
                    self.trigger_force_abort();
                }
                self.q_critical.push_back(req);
            }
            SpeechPriority::High => self.q_high.push_back(req),
            SpeechPriority::Normal => self.q_normal.push_back(req),
        }
        true
    }

    pub fn peek_next_id(&self) -> Option<&str> {
        self.q_critical
            .front()
            .or_else(|| self.q_high.front())
            .or_else(|| self.q_normal.front())
            .map(|r| r.utterance_id.as_str())
    }

    fn pop_next(&mut self) -> Option<UtteranceRequest> {
        self.q_critical
            .pop_front()
            .or_else(|| self.q_high.pop_front())
            .or_else(|| self.q_normal.pop_front())
    }

    /// Advances generation token for normal speech barge-in — does NOT cancel `SafetyCritical`!
    pub fn trigger_barge_in(&self) {
        if self.active_priority.load(Ordering::Acquire) < Self::prio_code(SpeechPriority::SafetyCritical) {
            self.cancel_gen.fetch_add(1, Ordering::AcqRel);
        }
    }

    /// Forced abort for operator E-stop, explicit Brain `aborted_intents`, or incoming `SafetyCritical`.
    pub fn trigger_force_abort(&self) {
        self.cancel_gen.fetch_add(1, Ordering::AcqRel);
    }

    /// Exposes shared `active_priority` atomic so external threads (e.g. live WASAPI VAD) can
    /// perform non-`SafetyCritical` barge-in while `speak_next` runs on a dedicated worker thread.
    pub fn active_priority_handle(&self) -> Arc<AtomicU8> {
        Arc::clone(&self.active_priority)
    }

    /// Returns `true` if `SafetyCritical` speech is NOT currently playing (safe to barge in).
    pub fn trigger_barge_in_shared(active_priority: &AtomicU8, cancel_gen: &AtomicU64) {
        if active_priority.load(Ordering::Acquire) < Self::prio_code(SpeechPriority::SafetyCritical)
        {
            cancel_gen.fetch_add(1, Ordering::AcqRel);
        }
    }

    pub fn cancel_queued(&mut self, utterance_id: &str) -> bool {
        let before = self.pending_len();
        self.q_critical.retain(|r| r.utterance_id != utterance_id);
        self.q_high.retain(|r| r.utterance_id != utterance_id);
        self.q_normal.retain(|r| r.utterance_id != utterance_id);
        self.pending_len() < before
    }

    pub fn speak_next<S: SpeechSynthesizer>(
        &mut self,
        synth: &mut S,
        intra: &IntraBodySignals,
    ) -> Option<SpeechResult> {
        self.speak_next_with_gen(synth, intra, None)
    }

    /// Speaks the next queued utterance while honoring an optional pre-captured `expected_gen`
    /// so an abort arriving between peeking the utterance ID and entering playback is never lost (`AUD-H02`).
    pub fn speak_next_with_gen<S: SpeechSynthesizer>(
        &mut self,
        synth: &mut S,
        intra: &IntraBodySignals,
        expected_gen_override: Option<u64>,
    ) -> Option<SpeechResult> {
        let req = self.pop_next()?;
        let consent = self.link.consent.check_actuation_in_context(
            CapabilityKey::SpeakerTts,
            false,
            false,
            intra.context,
            None,
        );
        if consent != PrivacyCheck::Permitted {
            let reason = match consent {
                PrivacyCheck::Denied { reason } => reason,
                PrivacyCheck::Masked { reason, .. } => reason,
                PrivacyCheck::Permitted => unreachable!(),
            };
            return Some(SpeechResult {
                utterance_id: req.utterance_id,
                execution_status: "RejectedPrecondition",
                played_ms: 0,
                used_lightweight_voice: false,
                backend_used: "none",
                detail: Some(reason.to_string()),
            });
        }
        let coup = self.link.coupling_now(intra);
        let req_lightweight = coup.tts_use_lightweight_voice;
        // Set `active_priority` BEFORE checking/reading `expected_gen` so `trigger_barge_in` cannot cancel `SafetyCritical` (`AUD-M42`, `AUD-H02`)!
        self.active_priority
            .store(Self::prio_code(req.priority), Ordering::Release);
        let expected_gen = expected_gen_override.unwrap_or_else(|| self.cancel_gen.load(Ordering::Acquire));
        if self.cancel_gen.load(Ordering::Acquire) != expected_gen {
            self.active_priority.store(0, Ordering::Release);
            return Some(SpeechResult {
                utterance_id: req.utterance_id,
                execution_status: "Cancelled",
                played_ms: 0,
                used_lightweight_voice: false,
                backend_used: "none",
                detail: Some("cancelled_before_speak".to_string()),
            });
        }
        self.speaking_flag.store(true, Ordering::Release);
        let _guard = SpeakingFlagGuard(Arc::clone(&self.speaking_flag));
        let res = synth.speak(&req.text, req_lightweight, &self.cancel_gen, expected_gen);
        let cancelled_after = self.cancel_gen.load(Ordering::Acquire) != expected_gen;
        self.active_priority.store(0, Ordering::Release);
        let (backend_used, fallback_detail) = synth.last_outcome_meta();
        let actual_lightweight = synth.last_used_lightweight(req_lightweight);

        match res {
            Ok(ms) if !cancelled_after && ms > 0 => Some(SpeechResult {
                utterance_id: req.utterance_id,
                execution_status: "ObservedEffect",
                played_ms: ms,
                used_lightweight_voice: actual_lightweight,
                backend_used,
                detail: fallback_detail,
            }),
            Ok(ms) if !cancelled_after => Some(SpeechResult {
                utterance_id: req.utterance_id,
                execution_status: "NoObservableChange",
                played_ms: ms,
                used_lightweight_voice: actual_lightweight,
                backend_used,
                detail: fallback_detail.or_else(|| Some("zero_playback_ms".to_string())),
            }),
            Ok(ms) => Some(SpeechResult {
                utterance_id: req.utterance_id,
                execution_status: "Cancelled",
                played_ms: ms,
                used_lightweight_voice: actual_lightweight,
                backend_used,
                detail: Some("barge_in_cancelled".to_string()),
            }),
            Err((ms, e)) if e.contains("cancelled") => Some(SpeechResult {
                utterance_id: req.utterance_id,
                execution_status: "Cancelled",
                played_ms: ms,
                used_lightweight_voice: actual_lightweight,
                backend_used,
                detail: Some(e),
            }),
            Err((ms, e)) => Some(SpeechResult {
                utterance_id: req.utterance_id,
                execution_status: "Failed",
                played_ms: ms,
                used_lightweight_voice: actual_lightweight,
                backend_used,
                detail: Some(e),
            }),
        }
    }
}
