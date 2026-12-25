//! Real Windows **WASAPI** audio endpoint discovery and shared-mode microphone capture.

#[cfg(windows)]
use windows::Win32::Media::Audio::{
    AUDCLNT_SHAREMODE_SHARED, DEVICE_STATE_ACTIVE, IAudioCaptureClient, IAudioClient,
    IMMDeviceEnumerator, MMDeviceEnumerator, eCapture, eConsole,
};
#[cfg(windows)]
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
    CoUninitialize,
};

#[cfg(windows)]
struct ComGuard(bool);
#[cfg(windows)]
impl ComGuard {
    unsafe fn init() -> Self {
        let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        // Only pair `CoUninitialize` when `CoInitializeEx` succeeded (`S_OK` or `S_FALSE`).
        Self(hr.is_ok())
    }
}
#[cfg(windows)]
impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.0 {
            unsafe {
                CoUninitialize();
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct AudioEndpointInfo {
    pub id: String,
    pub sample_rate_hz: u32,
    pub channels: u16,
    pub bits_per_sample: u16,
}

#[cfg(windows)]
pub fn list_active_capture_endpoint_ids() -> Result<Vec<String>, String> {
    unsafe {
        let _com = ComGuard::init();
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                .map_err(|e| format!("MMDeviceEnumerator failed: {}", e))?;
        let coll = enumerator
            .EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE)
            .map_err(|e| format!("EnumAudioEndpoints failed: {}", e))?;
        let count = coll
            .GetCount()
            .map_err(|e| format!("GetCount failed: {}", e))?;
        let mut out = Vec::with_capacity(count as usize);
        for i in 0..count {
            let dev = coll
                .Item(i)
                .map_err(|e| format!("Item({}) failed: {}", i, e))?;
            if let Ok(pwstr) = dev.GetId() {
                let s = pwstr.to_string().unwrap_or_default();
                CoTaskMemFree(Some(pwstr.0 as *const _));
                if !s.is_empty() {
                    out.push(s);
                }
            }
        }
        Ok(out)
    }
}

#[cfg(windows)]
pub struct WasapiCapture {
    pub info: AudioEndpointInfo,
    client: IAudioClient,
    capture: IAudioCaptureClient,
    _com: ComGuard,
}

#[cfg(windows)]
impl WasapiCapture {
    pub fn open_default_mic() -> Result<Self, String> {
        unsafe {
            let com = ComGuard::init();
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                    .map_err(|e| format!("MMDeviceEnumerator failed: {}", e))?;
            let dev = enumerator
                .GetDefaultAudioEndpoint(eCapture, eConsole)
                .map_err(|e| format!("no default capture mic: {}", e))?;
            let id_str = match dev.GetId() {
                Ok(pw) => {
                    let s = pw.to_string().unwrap_or_default();
                    CoTaskMemFree(Some(pw.0 as *const _));
                    s
                }
                Err(_) => "default_mic".to_string(),
            };
            let client: IAudioClient = dev
                .Activate(CLSCTX_ALL, None)
                .map_err(|e| format!("Activate IAudioClient failed: {}", e))?;
            let fmt_ptr = client
                .GetMixFormat()
                .map_err(|e| format!("GetMixFormat failed: {}", e))?;
            if fmt_ptr.is_null() {
                return Err("GetMixFormat returned null pointer".to_string());
            }
            let fmt = *fmt_ptr;
            // Enlarge shared-mode buffer to 1s (10_000_000 * 100ns) so 500ms loop intervals don't drop 80% of audio (`AUD-H31`)!
            let info = AudioEndpointInfo {
                id: id_str,
                sample_rate_hz: fmt.nSamplesPerSec,
                channels: fmt.nChannels,
                bits_per_sample: fmt.wBitsPerSample,
            };
            client
                .Initialize(AUDCLNT_SHAREMODE_SHARED, 0, 10_000_000, 0, fmt_ptr, None)
                .map_err(|e| {
                    CoTaskMemFree(Some(fmt_ptr as *const _));
                    format!("IAudioClient::Initialize failed: {}", e)
                })?;
            CoTaskMemFree(Some(fmt_ptr as *const _));
            let capture: IAudioCaptureClient = client
                .GetService()
                .map_err(|e| format!("GetService IAudioCaptureClient failed: {}", e))?;
            client
                .Start()
                .map_err(|e| format!("IAudioClient::Start failed: {}", e))?;
            Ok(Self {
                info,
                client,
                capture,
                _com: com,
            })
        }
    }

    /// Reads any currently queued real microphone samples converted cleanly to mono `PCM i16 LE`!
    pub fn read_mono_i16_le(&self) -> Result<Vec<u8>, String> {
        unsafe {
            let mut out = Vec::new();
            let channels = self.info.channels.max(1) as usize;
            let bps = self.info.bits_per_sample;
            const MAX_PACKETS_PER_READ: usize = 64;
            for _ in 0..MAX_PACKETS_PER_READ {
                let pkt = self
                    .capture
                    .GetNextPacketSize()
                    .map_err(|e| format!("GetNextPacketSize failed: {}", e))?;
                if pkt == 0 {
                    break;
                }
                let mut data_ptr = std::ptr::null_mut();
                let mut frames = 0u32;
                let mut flags = 0u32;
                self.capture
                    .GetBuffer(&mut data_ptr, &mut frames, &mut flags, None, None)
                    .map_err(|e| format!("GetBuffer failed: {}", e))?;
                let samples = (frames as usize)
                    .checked_mul(channels)
                    .ok_or("WASAPI frame*channel overflow")?;
                let silent = (flags & 0x2) != 0; // AUDCLNT_BUFFERFLAGS_SILENT
                if silent || data_ptr.is_null() {
                    out.resize(out.len() + (frames as usize) * 2, 0u8);
                } else if bps == 32 {
                    let bytes = std::slice::from_raw_parts(data_ptr as *const u8, samples * 4);
                    for frame in bytes.chunks_exact(channels * 4) {
                        let mut sum = 0.0f32;
                        for ch in frame.chunks_exact(4) {
                            let f = f32::from_le_bytes([ch[0], ch[1], ch[2], ch[3]]);
                            if f.is_finite() {
                                sum += f;
                            }
                        }
                        let m = sum / channels as f32;
                        let s = (m.clamp(-1.0, 1.0) * 32767.0) as i16;
                        out.extend_from_slice(&s.to_le_bytes());
                    }
                } else if bps == 24 {
                    let bytes = std::slice::from_raw_parts(data_ptr as *const u8, samples * 3);
                    for frame in bytes.chunks_exact(channels * 3) {
                        let mut sum: i64 = 0;
                        for ch in frame.chunks_exact(3) {
                            let raw = ((ch[0] as i32) | ((ch[1] as i32) << 8) | ((ch[2] as i32) << 16)) << 8 >> 8;
                            sum += raw as i64;
                        }
                        let avg = (sum / channels as i64) >> 8;
                        out.extend_from_slice(&(avg.clamp(-32768, 32767) as i16).to_le_bytes());
                    }
                } else if bps == 16 {
                    let bytes = std::slice::from_raw_parts(data_ptr as *const u8, samples * 2);
                    for frame in bytes.chunks_exact(channels * 2) {
                        let mut sum: i32 = 0;
                        for ch in frame.chunks_exact(2) {
                            sum += i16::from_le_bytes([ch[0], ch[1]]) as i32;
                        }
                        let s = (sum / channels as i32) as i16;
                        out.extend_from_slice(&s.to_le_bytes());
                    }
                } else {
                    let _ = self.capture.ReleaseBuffer(frames);
                    return Err(format!("unsupported WASAPI bits_per_sample {}", bps));
                }
                self.capture
                    .ReleaseBuffer(frames)
                    .map_err(|e| format!("ReleaseBuffer failed: {}", e))?;
            }
            Ok(out)
        }
    }
}

#[cfg(windows)]
impl Drop for WasapiCapture {
    fn drop(&mut self) {
        unsafe {
            let _ = self.client.Stop();
        }
    }
}
