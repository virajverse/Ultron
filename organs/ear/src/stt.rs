//! Pluggable offline STT trait slot ready for `sherpa-onnx` Whisper / streaming ASR.

#[derive(Clone, Debug, PartialEq)]
pub struct TranscriptHypothesis {
    pub text: String,
    pub language: Option<String>,
    pub confidence: Option<f64>,
}

pub trait OfflineSttEngine: Send + Sync {
    fn model_id(&self) -> &str;
    fn transcribe_pcm_i16(&mut self, pcm_i16: &[i16], sample_rate_hz: u32) -> Result<TranscriptHypothesis, String>;
}
