use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicU64, Ordering};

use ultron_connector::consent::{CapabilityKey, ConsentDecision, ConsentMatrix};
use ultron_connector::coupling::IntraBodySignals;
use ultron_connector::negotiation::ThermalTier;
use ultron_connector::registry::{SenseContext, SenseIdentity, SenseOwner};
use ultron_organ_common::OrganBridgeLink;
use ultron_organ_mouth::{MouthOrgan, SpeechPriority, SpeechSynthesizer, UtteranceRequest};

struct RecordingSink {
    spoken: Vec<String>,
    bump_gen_on_speak: bool,
    should_panic: bool,
}

impl SpeechSynthesizer for RecordingSink {
    fn speak(
        &mut self,
        text: &str,
        _lightweight: bool,
        cancel_gen: &AtomicU64,
        expected_gen: u64,
    ) -> Result<u64, (u64, String)> {
        if self.should_panic {
            panic!("simulated synth panic");
        }
        if self.bump_gen_on_speak {
            cancel_gen.fetch_add(1, Ordering::AcqRel);
        }
        if cancel_gen.load(Ordering::Acquire) != expected_gen {
            return Err((42, "barge_in_cancelled".to_string()));
        }
        self.spoken.push(text.to_string());
        Ok(120)
    }
}

#[test]
fn test_mouth_no_self_cancel_fifo_priority_honest_lightweight_and_panic_guard() {
    let mut consent = ConsentMatrix::default();
    consent.set(CapabilityKey::SpeakerTts, ConsentDecision::Allow);
    let id = SenseIdentity::new("phone_1", SenseOwner::User("viraj".into()), SenseContext::Office, None);
    let link = OrganBridgeLink::new(id, "mouth", "sid:viraj", consent, None, "CPU");
    let mut mouth = MouthOrgan::new(link);
    let mut sink = RecordingSink { spoken: Vec::new(), bump_gen_on_speak: false, should_panic: false };

    assert!(!mouth.enqueue(UtteranceRequest {
        utterance_id: "u_wrong".into(),
        text: "wrong device".into(),
        priority: SpeechPriority::Normal,
        target_body_id: Some("laptop_1".into()),
    }));

    // Enqueue Normal, High, SafetyCritical1, SafetyCritical2 (NO clear_barge_in hack!).
    assert!(mouth.enqueue(UtteranceRequest { utterance_id: "n1".into(), text: "n".into(), priority: SpeechPriority::Normal, target_body_id: Some("phone_1".into()) }));
    assert!(mouth.enqueue(UtteranceRequest { utterance_id: "h1".into(), text: "h".into(), priority: SpeechPriority::High, target_body_id: Some("phone_1".into()) }));
    assert!(mouth.enqueue(UtteranceRequest { utterance_id: "s1".into(), text: "s1".into(), priority: SpeechPriority::SafetyCritical, target_body_id: Some("phone_1".into()) }));
    assert!(mouth.enqueue(UtteranceRequest { utterance_id: "s2".into(), text: "s2".into(), priority: SpeechPriority::SafetyCritical, target_body_id: Some("phone_1".into()) }));

    // Hot thermal + backend without lightweight support MUST report `used_lightweight_voice == false`!
    let hot = IntraBodySignals { thermal_tier: ThermalTier::Hot, ..IntraBodySignals::default() };
    let r1 = mouth.speak_next(&mut sink, &hot).unwrap();
    assert_eq!(r1.utterance_id, "s1");
    assert_eq!(r1.execution_status, "ObservedEffect");
    assert!(!r1.used_lightweight_voice);
    assert_eq!(mouth.speak_next(&mut sink, &hot).unwrap().utterance_id, "s2");
    assert_eq!(mouth.speak_next(&mut sink, &hot).unwrap().utterance_id, "h1");

    // Mid-utterance barge-in preserves partial played_ms (42 ms, NOT hardcoded 0!).
    sink.bump_gen_on_speak = true;
    let rn = mouth.speak_next(&mut sink, &IntraBodySignals::default()).unwrap();
    assert_eq!(rn.utterance_id, "n1");
    assert_eq!(rn.execution_status, "Cancelled");
    assert_eq!(rn.played_ms, 42);
    assert!(!mouth.speaking_flag.load(Ordering::Acquire));

    // Panic inside synthesizer MUST still reset `speaking_flag` via RAII guard!
    assert!(mouth.enqueue(UtteranceRequest { utterance_id: "p1".into(), text: "boom".into(), priority: SpeechPriority::Normal, target_body_id: None }));
    sink.bump_gen_on_speak = false;
    sink.should_panic = true;
    let panicked = catch_unwind(AssertUnwindSafe(|| mouth.speak_next(&mut sink, &IntraBodySignals::default())));
    assert!(panicked.is_err());
    assert!(!mouth.speaking_flag.load(Ordering::Acquire));

    // Real ephemeral TCP server proving privacy block, live runtime toggle, 0-byte HTTP-200
    // fallback, HTTP-500 rejection, and real chunked MP3 decoding (NO weak asserts!).
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::Arc;
    use std::sync::atomic::AtomicUsize;
    use ultron_organ_mouth::edge_plugin::{EdgeTtsPluginConfig, HybridMouthSynth, decode_chunked_body};

    let chunked = b"5\r\nhello\r\n6\r\n world\r\n0\r\n\r\n";
    assert_eq!(decode_chunked_body(chunked, 1024).unwrap(), b"hello world");
    assert!(decode_chunked_body(b"5\r\nabc", 1024).is_err());
    assert!(decode_chunked_body(b"5\r\nhello\r\n0\r\n\r\n", 3).is_err());

    let spawn_once = |resp_bytes: Vec<u8>| {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        let hits = Arc::new(AtomicUsize::new(0));
        let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let h_c = Arc::clone(&hits);
        let s_c = Arc::clone(&stop);
        let th = std::thread::spawn(move || {
            while !s_c.load(Ordering::Acquire) {
                match listener.accept() {
                    Ok((mut sock, _)) => {
                        h_c.fetch_add(1, Ordering::AcqRel);
                        let mut buf = [0u8; 1024];
                        let _ = sock.read(&mut buf);
                        let _ = sock.write_all(&resp_bytes);
                        let _ = sock.flush();
                        let _ = sock.shutdown(std::net::Shutdown::Write);
                        // Drain/ignore client close so Windows TCP doesn't emit RST (10053) mid-read.
                        let _ = sock.read(&mut buf);
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(std::time::Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });
        (addr, hits, stop, th)
    };

    // 1. Fail-closed defaults MUST block network, privacy, AND non-loopback HTTP!
    let (addr_p, hits_p, stop_p, th_p) = spawn_once(b"HTTP/1.1 500 Err\r\nContent-Length: 0\r\n\r\n".to_vec());
    let mut hybrid = HybridMouthSynth::with_optional_plugin(Some(EdgeTtsPluginConfig::local_default(&addr_p)));
    assert!(!hybrid.online_enabled, "cloud TTS MUST default fail-closed to false!");
    assert!(hybrid.privacy_sensitive, "privacy_sensitive MUST default fail-closed to true!");
    assert!(hybrid.try_fetch_online_mp3("OTP 9999", false).unwrap().is_none());
    hybrid.privacy_sensitive = false;
    hybrid.set_online_enabled(false);
    assert!(hybrid.try_fetch_online_mp3("hello", false).unwrap().is_none());
    assert!(!hybrid.supports_lightweight());
    std::thread::sleep(std::time::Duration::from_millis(30));
    assert_eq!(hits_p.load(Ordering::Acquire), 0, "private or disabled call MUST NOT hit server!");
    stop_p.store(true, Ordering::Release);
    let _ = th_p.join();

    // Non-loopback plaintext HTTP rejected!
    let mut bad_remote = HybridMouthSynth::with_optional_plugin(Some(EdgeTtsPluginConfig::local_default("example.com:5050")));
    bad_remote.privacy_sensitive = false;
    bad_remote.set_online_enabled(true);
    assert!(bad_remote.try_fetch_online_mp3("secret", false).is_err());

    // 2. Re-enable -> `HTTP 200` + `0-byte` chunked body (`server.js:146` bug) returns Err!
    let (addr_z, hits_z, stop_z, th_z) = spawn_once(
        b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n\r\n".to_vec(),
    );
    hybrid.plugin = Some(EdgeTtsPluginConfig::local_default(&addr_z));
    hybrid.set_online_enabled(true);
    assert!(hybrid.try_fetch_online_mp3("hello", false).is_err());
    assert_eq!(hits_z.load(Ordering::Acquire), 1);
    stop_z.store(true, Ordering::Release);
    let _ = th_z.join();

    // 3. Valid chunked MP3 (>= 128 B) decodes identically!
    let mp3_payload = vec![0xAAu8; 200];
    let mut wire_resp = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\nc8\r\n".to_vec();
    wire_resp.extend_from_slice(&mp3_payload);
    wire_resp.extend_from_slice(b"\r\n0\r\n\r\n");
    let (addr_ok, hits_ok, stop_ok, th_ok) = spawn_once(wire_resp);
    hybrid.plugin = Some(EdgeTtsPluginConfig::local_default(&addr_ok));
    let got_mp3 = hybrid.try_fetch_online_mp3("hello", false).unwrap().unwrap();
    assert_eq!(got_mp3, mp3_payload);
    assert_eq!(hits_ok.load(Ordering::Acquire), 1);
    stop_ok.store(true, Ordering::Release);
    let _ = th_ok.join();

    // 4. Pre-cancelled speak never touches network or SAPI5.
    let cg = AtomicU64::new(5);
    assert!(hybrid.speak("hi", false, &cg, 4).is_err());

    // 5. Real offline native Piper VITS synthesis test (English + Hindi WAVs — zero internet, zero speaker blast!).
    let piper_exe = std::path::PathBuf::from(r"E:\ULTRON\models\piper\piper\piper.exe");
    let en_model = std::path::PathBuf::from(r"E:\ULTRON\models\piper\voices\en_US-lessac-medium.onnx");
    let hi_model = std::path::PathBuf::from(r"E:\ULTRON\models\piper\voices\hi_IN-pratham-medium.onnx");
    if piper_exe.is_file() && en_model.is_file() && hi_model.is_file() {
        use ultron_organ_mouth::piper_offline::{PiperConfig, PiperOfflineSynth};
        let en = PiperOfflineSynth::new(PiperConfig::new(&piper_exe, &en_model, 22050));
        let en_wav = std::env::temp_dir().join(format!("ultron_piper_en_{}.wav", std::process::id()));
        let en_bytes = en.synthesize_to_wav("ULTRON offline voice system ready.", &en_wav).unwrap();
        let en_hdr = std::fs::read(&en_wav).unwrap();
        assert_eq!(&en_hdr[0..4], b"RIFF");
        assert_eq!(&en_hdr[8..12], b"WAVE");
        assert!(en_bytes > 10_000, "English WAV too small: {}", en_bytes);
        let _ = std::fs::remove_file(&en_wav);

        let hi = PiperOfflineSynth::new(PiperConfig::new(&piper_exe, &hi_model, 22050));
        let hi_wav = std::env::temp_dir().join(format!("ultron_piper_hi_{}.wav", std::process::id()));
        let hi_bytes = hi.synthesize_to_wav("नमस्ते, अल्ट्रॉन ऑफ़लाइन आवाज़ तैयार है।", &hi_wav).unwrap();
        let hi_hdr = std::fs::read(&hi_wav).unwrap();
        assert_eq!(&hi_hdr[0..4], b"RIFF");
        assert_eq!(&hi_hdr[8..12], b"WAVE");
        assert!(hi_bytes > 10_000, "Hindi WAV too small: {}", hi_bytes);
        let _ = std::fs::remove_file(&hi_wav);
    }
}

#[test]
fn test_cancel_queued_and_pre_captured_expected_gen() {
    let mut c = ConsentMatrix::default();
    c.set(CapabilityKey::SpeakerTts, ConsentDecision::Allow);
    let mut mouth = MouthOrgan::new(OrganBridgeLink::new(
        SenseIdentity::new("b1", SenseOwner::User("viraj".into()), SenseContext::Office, None),
        "mouth",
        "local",
        c,
        None,
        "CPU",
    ));
    let intra = IntraBodySignals::default();
    assert!(mouth.enqueue(UtteranceRequest {
        utterance_id: "q1".into(),
        text: "first".into(),
        priority: SpeechPriority::Normal,
        target_body_id: None,
    }));
    assert!(mouth.enqueue(UtteranceRequest {
        utterance_id: "q2".into(),
        text: "second".into(),
        priority: SpeechPriority::Normal,
        target_body_id: None,
    }));
    assert!(mouth.cancel_queued("q1"), "queued q1 must cancel cleanly");
    assert_eq!(mouth.peek_next_id(), Some("q2"));

    let mut sink = RecordingSink {
        spoken: Vec::new(),
        bump_gen_on_speak: false,
        should_panic: false,
    };
    let stale_gen = mouth.cancel_gen.load(Ordering::Acquire);
    mouth.trigger_force_abort();
    let cancelled = mouth
        .speak_next_with_gen(&mut sink, &intra, Some(stale_gen))
        .expect("must return Cancelled outcome");
    assert_eq!(cancelled.execution_status, "Cancelled");
    assert!(sink.spoken.is_empty(), "aborted utterance must NEVER invoke synthesizer");
}
