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
