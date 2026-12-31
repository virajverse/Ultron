use std::f64::consts::PI;
use std::sync::Arc;

use ultron_connector::consent::{CapabilityKey, ConsentDecision, ConsentMatrix};
use ultron_connector::coupling::IntraBodySignals;
use ultron_connector::ipc_shm::MediaShmRing;
use ultron_connector::registry::{SenseContext, SenseIdentity, SenseOwner};
use ultron_organ_common::OrganBridgeLink;
use ultron_organ_ear::EarOrgan;
use ultron_organ_ear::fft::power_spectrum;
use ultron_organ_ear::spatial::estimate_stereo_azimuth_rad;
use ultron_organ_ear::vad::VadState;

#[test]
fn test_fft_parseval_itd_sign_dead_mic_and_sub_sample() {
    let sr = 16_000u32;
    let n = 512usize;
    let sig: Vec<f64> = (0..n)
        .map(|i| 0.5 * (2.0 * PI * 1000.0 * (i as f64) / (sr as f64)).sin())
        .collect();
    let td_energy: f64 = sig.iter().map(|s| s * s).sum();
    let spec = power_spectrum(&sig, false).unwrap();
    let mut fd_energy = spec[0] + spec[n / 2];
    for k in 1..(n / 2) {
        fd_energy += 2.0 * spec[k];
    }
    fd_energy /= n as f64;
    assert!((td_energy - fd_energy).abs() < 1e-6);

    // RIGHT ear receives pulse FIRST at i=100, LEFT ear receives it delayed at i=104 -> POSITIVE azimuth!
    let right: Vec<f64> = (0..512).map(|i| (-((i as f64 - 100.0).powi(2)) / 20.0).exp()).collect();
    let left: Vec<f64> = (0..512).map(|i| (-((i as f64 - 104.0).powi(2)) / 20.0).exp()).collect();
    let az_right = estimate_stereo_azimuth_rad(&left, &right, sr, Some(0.20)).unwrap();
    let expected = (343.0 * (4.0 / sr as f64) / 0.20).asin();
    assert!(az_right > 0.0, "expected positive when right ear leads, got {}", az_right);
    assert!((az_right - expected).abs() < 1e-3, "got {} vs {}", az_right, expected);

    // LEFT ear leads -> NEGATIVE azimuth!
    let az_left = estimate_stereo_azimuth_rad(&right, &left, sr, Some(0.20)).unwrap();
    assert!(az_left < 0.0 && (az_left + expected).abs() < 1e-3);

    // Dead right mic MUST return None (never fabricate -90 deg!).
    let dead = vec![0.0f64; 512];
    assert!(estimate_stereo_azimuth_rad(&left, &dead, sr, Some(0.20)).is_none());
    assert!(estimate_stereo_azimuth_rad(&dead, &right, sr, Some(0.20)).is_none());
    assert!(estimate_stereo_azimuth_rad(&left, &right, sr, None).is_none());
}

#[test]
fn test_ear_honest_aec_alarm_bypass_stereo_and_privacy() {
    let mut consent = ConsentMatrix::default();
    consent.set(CapabilityKey::MicAmbient, ConsentDecision::Allow);
    let ring = Arc::new(MediaShmRing::new(4, "sid:viraj").unwrap());
    let id = SenseIdentity::new("ear_body", SenseOwner::SelfOwned, SenseContext::Office, None);
    let link = OrganBridgeLink::new(id, "ear", "sid:viraj", consent, Some(ring.clone()), "CPU");
    let mut ear = EarOrgan::new(link, "mic_ambient", 16_000, 512, Some(0.15)).unwrap();

    // Establish ~ -50 dB quiet floor.
    let quiet: Vec<u8> = (0..512).flat_map(|i| (((i as f64 * 0.1).sin() * 100.0) as i16).to_le_bytes()).collect();
    let (fq, vq, _) = ear.process_pcm_chunk(&quiet, &IntraBodySignals::default()).unwrap();
    assert_eq!(vq, VadState::Silence);
    assert!(fq.unwrap().noise_floor_db < -40.0);

    // Odd trailing byte rejected!
    assert!(ear.process_pcm_chunk(&[0u8; 3], &IntraBodySignals::default()).is_err());

    // HONEST AEC TEST: EXACT SAME 0.008 amp (~ -45 dB vs -50 dB? No, use 0.03 = -33 dB -> +17 dB SNR!)
    // At +17 dB SNR: speaking=false -> Speech; speaking=true (-12 dB duck -> +5 dB SNR < 10) -> Silence!
    let make_tone = |amp: f64| -> Vec<u8> {
        (0..512)
            .flat_map(|i| ((amp * (2.0 * PI * 1000.0 * (i as f64) / 16_000.0).sin() * 32767.0) as i16).to_le_bytes())
            .collect()
    };
    let same_tone = make_tone(0.025);
    let (_, v_quiet_mouth, _) = ear.process_pcm_chunk(&same_tone, &IntraBodySignals { mouth_speaking: false, ..IntraBodySignals::default() }).unwrap();
    assert_eq!(v_quiet_mouth, VadState::Speech, "same tone without Mouth must trigger Speech");

    let mut consent_aec = ConsentMatrix::default();
    consent_aec.set(CapabilityKey::MicAmbient, ConsentDecision::Allow);
    let mut ear_aec = EarOrgan::new(
        OrganBridgeLink::new(
            SenseIdentity::new("ear_aec", SenseOwner::SelfOwned, SenseContext::Office, None),
            "ear", "sid:viraj", consent_aec, None, "CPU",
        ),
        "mic_ambient", 16_000, 512, None,
    ).unwrap();
    let _ = ear_aec.process_pcm_chunk(&quiet, &IntraBodySignals::default()).unwrap();
    let (_, v_speaking_mouth, obs_aec) = ear_aec.process_pcm_chunk(
        &same_tone,
        &IntraBodySignals { mouth_speaking: true, ..IntraBodySignals::default() },
    ).unwrap();
    assert_eq!(v_speaking_mouth, VadState::Silence, "12 dB AEC duck must suppress the exact same tone!");
    assert!(obs_aec.contains("\"ducking_active\":true"));

    // SAFETY: loud siren while Mouth speaks MUST STILL fire CriticalTransient!
    let siren = make_tone(0.95);
    let (_, v_alarm, obs_alarm) = ear_aec.process_pcm_chunk(
        &siren,
        &IntraBodySignals { mouth_speaking: true, ..IntraBodySignals::default() },
    ).unwrap();
    assert_eq!(v_alarm, VadState::CriticalTransient);
    assert!(obs_alarm.contains("\"priority\":\"critical\""));
    // Next silent frame after alarm MUST NOT falsely report Speech hangover!
    let (_, v_after, _) = ear_aec.process_pcm_chunk(&quiet, &IntraBodySignals::default()).unwrap();
    assert_eq!(v_after, VadState::Silence);

    // Stereo chunk computes non-null azimuth_rad!
    let mut stereo_bytes = Vec::with_capacity(512 * 4);
    for i in 0..512 {
        let r = ((-((i as f64 - 100.0).powi(2)) / 20.0).exp() * 20000.0) as i16;
        let l = ((-((i as f64 - 103.0).powi(2)) / 20.0).exp() * 20000.0) as i16;
        stereo_bytes.extend_from_slice(&l.to_le_bytes());
        stereo_bytes.extend_from_slice(&r.to_le_bytes());
    }
    let (_, _, az_opt, obs_st) = ear.process_stereo_pcm_chunk(&stereo_bytes, &IntraBodySignals::default()).unwrap();
    assert!(az_opt.unwrap() > 0.0);
    assert!(!obs_st.contains("\"azimuth_rad\":null"));

    // Denied consent blocks media ring leak!
    let mut denied = ConsentMatrix::default();
    denied.revoke(CapabilityKey::MicAmbient);
    let ring_d = Arc::new(MediaShmRing::new(4, "sid:viraj").unwrap());
    let mut ear_d = EarOrgan::new(
        OrganBridgeLink::new(
            SenseIdentity::new("ear_d", SenseOwner::SelfOwned, SenseContext::Office, None),
            "ear", "sid:viraj", denied, Some(ring_d.clone()), "CPU",
        ),
        "mic_ambient", 16_000, 512, None,
    ).unwrap();
    let (fd, _, obsd) = ear_d.process_pcm_chunk(&siren, &IntraBodySignals::default()).unwrap();
    assert!(fd.is_none());
    assert!(obsd.contains("consent_revoked"));
    assert!(ring_d.consume_frame("sid:viraj").unwrap().is_none());
}

#[test]
fn test_real_offline_silero_vad_and_faster_whisper_roundtrip() {
    use std::path::PathBuf;
    use ultron_organ_ear::local_ml_sidecar::{EarMlSidecar, EarSidecarConfig};

    let py = PathBuf::from(r"E:\Taliyo Tech\VirajVerse\Brain_Mind\.venv\Scripts\python.exe");
    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("sidecar").join("ear_ml_sidecar.py");
    let vad = PathBuf::from(r"E:\ULTRON\models\ear\silero_vad\silero_vad_v6.onnx");
    let whisper = PathBuf::from(r"E:\ULTRON\models\ear\faster-whisper-tiny");
    let piper_exe = PathBuf::from(r"E:\ULTRON\models\piper\piper\piper.exe");
    let piper_en = PathBuf::from(r"E:\ULTRON\models\piper\voices\en_US-lessac-medium.onnx");
    if !(py.is_file() && script.is_file() && vad.is_file() && whisper.is_dir() && piper_exe.is_file() && piper_en.is_file()) {
        return;
    }

    // Generate real offline English speech via Piper (zero speaker blast, zero internet!).
    let tmp_wav = std::env::temp_dir().join(format!("ultron_ear_rt_{}.wav", std::process::id()));
    let mut p = std::process::Command::new(&piper_exe)
        .args(["--model", piper_en.to_str().unwrap(), "--output_file", tmp_wav.to_str().unwrap()])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    {
        use std::io::Write;
        let mut sin = p.stdin.take().unwrap();
        sin.write_all(b"Hello Viraj, the offline ear system is listening now.\n").unwrap();
    }
    assert!(p.wait().unwrap().success());
    let wav_bytes = std::fs::read(&tmp_wav).unwrap();
    let _ = std::fs::remove_file(&tmp_wav);
    assert!(wav_bytes.len() > 20_000, "unexpected tiny wav: {}", wav_bytes.len());
    // Standard 16-bit mono PCM WAV payload after 44-byte header (22050 Hz).
    let speech_pcm = &wav_bytes[44..];

    let mut sidecar = EarMlSidecar::spawn(&EarSidecarConfig {
        python_exe: py,
        script_path: script,
        vad_model: vad,
        whisper_model: whisper,
        device: "auto".to_string(),
        compute_type: None,
        language_hint: Some("en".to_string()),
    })
    .expect("spawn EarMlSidecar");
    assert!(sidecar.vad_ready, "Silero VAD failed to load");
    assert!(sidecar.stt_ready, "faster-whisper failed to load");

    // 1. Silence -> low Silero speech probability.
    let silence = vec![0u8; 3200]; // 100 ms @ 16 kHz i16
    let p_sil = sidecar.vad_speech_prob_le(&silence, 16_000).unwrap();
    assert!(p_sil < 0.25, "expected silence < 0.25, got {}", p_sil);

    // 2. Real speech -> high Silero speech probability.
    sidecar.reset_vad().unwrap();
    let p_sp = sidecar.vad_speech_prob_le(speech_pcm, 22_050).unwrap();
    assert!(p_sp > 0.50, "expected real speech > 0.50, got {}", p_sp);

    // 3. Real offline Whisper transcription -> honest Hypothesis!
    let hyp = sidecar.transcribe_pcm_le(speech_pcm, 22_050).unwrap();
    println!(
        "VAD_SIL={:.4} VAD_SPEECH={:.4} WHISPER_EP={} CONF={:?} LANG={:?} TEXT='{}'",
        p_sil, p_sp, sidecar.active_ep, hyp.confidence, hyp.language, hyp.text
    );
    let low = hyp.text.to_ascii_lowercase();
    assert!(
        (low.contains("hello") || low.contains("offline") || low.contains("system"))
            && low.contains("listening"),
        "unexpected transcript: '{}' (ep={})",
        hyp.text,
        sidecar.active_ep
    );
    if let Some(c) = hyp.confidence {
        assert!((0.0..=1.0).contains(&c));
    }
    // Verify consent gating on `build_language_inbound_json`.
    let denied_ear = EarOrgan::new(
        OrganBridgeLink::new(
            SenseIdentity::new("ear_priv", SenseOwner::SelfOwned, SenseContext::Office, None),
            "ear", "sid:viraj", ConsentMatrix::default(), None, "CPU",
        ),
        "mic_ambient", 16_000, 512, None,
    ).unwrap();
    assert!(denied_ear.build_language_inbound_json(&hyp, &IntraBodySignals::default()).is_err());

    let mut ambient_only = ConsentMatrix::default();
    ambient_only.set(CapabilityKey::MicAmbient, ConsentDecision::Allow);
    let ambient_ear = EarOrgan::new(
        OrganBridgeLink::new(
            SenseIdentity::new("ear_amb_only", SenseOwner::SelfOwned, SenseContext::Office, None),
            "ear", "sid:viraj", ambient_only, None, "CPU",
        ),
        "mic_ambient", 16_000, 512, None,
    ).unwrap();
    // MicAmbient alone MUST NOT emit transcripts without MicStt consent (`AUD-H19`).
    assert!(ambient_ear.build_language_inbound_json(&hyp, &IntraBodySignals::default()).is_err());

    let mut allow_c = ConsentMatrix::default();
    allow_c.set(CapabilityKey::MicAmbient, ConsentDecision::Allow);
    allow_c.set(CapabilityKey::MicStt, ConsentDecision::Allow);
    let ok_ear = EarOrgan::new(
        OrganBridgeLink::new(
            SenseIdentity::new("ear_ok", SenseOwner::SelfOwned, SenseContext::Office, None),
            "ear", "sid:viraj", allow_c, None, "CPU",
        ),
        "mic_ambient", 16_000, 512, None,
    ).unwrap();
    let body = ok_ear.build_language_inbound_json(&hyp, &IntraBodySignals::default()).unwrap();
    assert!(body.contains("\"is_external_claim\":true"));
    // Payment context MUST block transcript emission even if MicAmbient is Allow!
    assert!(ok_ear.build_language_inbound_json(&hyp, &IntraBodySignals { context: SenseContext::Payment, ..IntraBodySignals::default() }).is_err());
}

#[test]
fn test_hung_sidecar_rpc_times_out_and_kills_child() {
    use std::path::PathBuf;
    use std::time::{Duration, Instant};
    use ultron_organ_ear::local_ml_sidecar::{EarMlSidecar, EarSidecarConfig};

    let script = std::env::temp_dir().join(format!("ultron_hang_probe_{}.py", std::process::id()));
    std::fs::write(
        &script,
        "import json,sys,time\nsys.stdout.write(json.dumps({'ok':True,'model_id':'hang','active_ep':'CPU','stt_ready':True,'vad_ready':True})+'\\n')\nsys.stdout.flush()\n_=sys.stdin.readline()\ntime.sleep(120)\n",
    )
    .unwrap();
    let vad = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("sidecar").join("ear_ml_sidecar.py");
    let whisper = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let py = std::env::var_os("ULTRON_PYTHON")
        .map(PathBuf::from)
        .filter(|p| p.is_file())
        .or_else(|| {
            let p = PathBuf::from(r"E:\Taliyo Tech\VirajVerse\Brain_Mind\.venv\Scripts\python.exe");
            p.is_file().then_some(p)
        })
        .unwrap_or_else(|| PathBuf::from("python"));

    let mut sc = EarMlSidecar::spawn_with_timeouts(
        &EarSidecarConfig {
            python_exe: py,
            script_path: script.clone(),
            vad_model: vad,
            whisper_model: whisper,
            device: "cpu".to_string(),
            compute_type: None,
            language_hint: None,
        },
        Duration::from_secs(5),
        Duration::from_millis(600),
    )
    .expect("spawn fake hang sidecar");
    let t0 = Instant::now();
    let res = sc.vad_speech_prob_le(&vec![0u8; 320], 16_000);
    let elapsed = t0.elapsed();
    let _ = std::fs::remove_file(&script);
    assert!(res.is_err(), "hung sidecar MUST error on timeout");
    assert!(res.unwrap_err().contains("timed out"));
    assert!(elapsed < Duration::from_secs(4), "timeout took too long: {:?}", elapsed);
}
