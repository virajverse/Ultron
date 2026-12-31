//! `ultron-organ-eye` — Transduction-only visual organ.
//! Enforces `ConsentMatrix` BEFORE publishing raw pixels to the media ring OR emitting
//! occlusion status (zero UPI/banking/denied frame leaks!).

#![forbid(unsafe_code)]

pub mod local_vision_sidecar;
pub mod optics;
pub mod retina;
pub mod teacher;

use std::collections::{BTreeMap, BTreeSet};

use ultron_connector::consent::{CapabilityKey, PrivacyCheck};
use ultron_connector::coupling::IntraBodySignals;
use ultron_connector::json::{json_escape, json_num};
use ultron_connector::registry::TriggerWhy;
use ultron_connector::sensory_bridge::SaliencyGate;
use ultron_connector::wire::{MsgType, now_unix_ns};
use ultron_organ_common::OrganBridgeLink;

use crate::retina::{PixelFormat, RawImage, RetinaProcessor, RetinaSummary};

/// Metadata describing any dynamically attached visual stream (USB/UVC webcam, CSI camera,
/// RTSP/ULTF stream, depth sensor, or desktop display — zero per-camera module sprawl!).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EyeSourceDescriptor {
    pub source_id: String,
    pub friendly_name: String,
    pub channel_name: String,
    pub capability: CapabilityKey,
    pub entity_id: String,
    pub how_link: String,
    pub hardware_body_id: Option<String>,
}

/// Frame outcome returned by a dynamically attached `EyeStreamSource`.
#[derive(Debug)]
pub enum EyeCaptureFrame {
    Frame {
        width: u32,
        height: u32,
        row_pitch: usize,
        format: PixelFormat,
        bytes: Vec<u8>,
    },
    Idle,
    AccessLost,
}

/// Universal dynamic visual source contract: any OS/hardware visual provider discovers active
/// feeds and plugs them directly into `EyeOrgan` without custom daemon loops.
pub trait EyeStreamSource {
    fn descriptor(&self) -> &EyeSourceDescriptor;
    fn poll_frame(&mut self) -> Result<EyeCaptureFrame, String>;
}

/// Processed output emitted for one dynamically attached `EyeStreamSource` during `poll_sources`.
#[derive(Debug)]
pub struct EyePolledObservation {
    pub source_id: String,
    pub channel_name: String,
    pub frame_dimensions: Option<(u32, u32)>,
    pub summary: Option<RetinaSummary>,
    pub detections: Vec<crate::teacher::VisionDetection>,
    pub observation_json: Option<String>,
    pub access_lost: bool,
}

struct AttachedEyeStream {
    source: Box<dyn EyeStreamSource>,
    retina: RetinaProcessor,
    saliency: SaliencyGate,
    last_absent_key: String,
}

pub struct EyeOrgan {
    pub retina: RetinaProcessor,
    pub link: OrganBridgeLink,
    pub channel_name: String,
    pub motion_cell_threshold: f64,
    pub last_shm_error: Option<String>,
    pub last_teacher_error: Option<String>,
    streams: BTreeMap<String, AttachedEyeStream>,
}

impl EyeOrgan {
    pub fn new(link: OrganBridgeLink, channel_name: impl Into<String>) -> Self {
        Self {
            retina: RetinaProcessor::new(16, 12),
            link,
            channel_name: channel_name.into(),
            motion_cell_threshold: 0.04,
            last_shm_error: None,
            last_teacher_error: None,
            streams: BTreeMap::new(),
        }
    }

    /// Dynamically attaches or replaces a visual stream directly on `EyeOrgan`.
    pub fn attach_source(&mut self, source: Box<dyn EyeStreamSource>) {
        let sid = source.descriptor().source_id.clone();
        self.streams.insert(
            sid,
            AttachedEyeStream {
                source,
                retina: RetinaProcessor::new(16, 12),
                saliency: SaliencyGate::new(),
                last_absent_key: String::new(),
            },
        );
    }

    /// Detaches a visual stream by `source_id`, returning an honest `Unavailable` `AbsentSignal`
    /// observation JSON so the Brain never holds stale beliefs from an unplugged camera.
    pub fn detach_source(&mut self, source_id: &str, reason: &str) -> Option<String> {
        let removed = self.streams.remove(source_id)?;
        let desc = removed.source.descriptor();
        Some(self.link.build_absent_observation(
            &desc.entity_id,
            &desc.channel_name,
            desc.capability,
            "Unavailable",
            reason,
            &desc.how_link,
            now_unix_ns(),
            false,
        ))
    }

    /// Drops all currently attached dynamic streams (e.g., on OS suspend) and returns `Unavailable` notifications.
    pub fn clear_sources(&mut self, reason: &str) -> Vec<String> {
        let ids: Vec<String> = self.streams.keys().cloned().collect();
        let mut out = Vec::with_capacity(ids.len());
        for id in ids {
            if let Some(obs) = self.detach_source(&id, reason) {
                out.push(obs);
            }
        }
        out
    }

    pub fn attached_source_count(&self) -> usize {
        self.streams.len()
    }

    pub fn source_descriptors(&self) -> Vec<EyeSourceDescriptor> {
        self.streams
            .values()
            .map(|s| s.source.descriptor().clone())
            .collect()
    }

    /// Deduplicated sorted list of live visual channels currently attached & permitted on `EyeOrgan`
    /// (e.g. `["camera_rgb"]` on a camera-only device, `["camera_rgb", "screen_capture"]` on a laptop).
    pub fn advertised_channels(&self) -> Vec<String> {
        let mut set = BTreeSet::new();
        for s in self.streams.values() {
            let desc = s.source.descriptor();
            if self.link.consent.get(desc.capability)
                == ultron_connector::consent::ConsentDecision::Allow
            {
                set.insert(desc.channel_name.clone());
            }
        }
        set.into_iter().collect()
    }

    /// Returns the first deterministic hardware-derived `body_id` from attached camera hardware
    /// (used when registering a pure standalone camera body without a manual `--body-id`).
    pub fn primary_hardware_body_id(&self) -> Option<String> {
        self.streams
            .values()
            .find_map(|s| s.source.descriptor().hardware_body_id.clone())
    }

    pub fn skipped_static_frames(&self) -> u64 {
        self.streams
            .values()
            .map(|s| s.saliency.skipped_duplicates)
            .sum()
    }

    /// Processes a raw frame safely:
    /// 1. Check consent/privacy FIRST — masked or denied frames NEVER enter the media ring or leak occlusion!
    /// 2. Publish permitted raw frames with explicit error surfacing (`last_shm_error`).
    /// 3. Emit flat scalar observation JSON compatible with `ultron-runtime`.
    pub fn process_frame(
        &mut self,
        img: &RawImage<'_>,
        capability: CapabilityKey,
        active_window_title: Option<String>,
        intra: &IntraBodySignals,
    ) -> Result<(Option<RetinaSummary>, String), String> {
        let ts = now_unix_ns();
        self.last_shm_error = None;

        // 1. Consent & privacy gate FIRST using live `intra.context` + `mask_screen_and_ocr`!
        let coup = self.link.coupling_now(intra);
        if coup.mask_screen_and_ocr {
            let obs = self.link.build_absent_observation(
                "visual_field",
                &self.channel_name,
                capability,
                "Occluded",
                "privacy_masked",
                "raw_frame",
                ts,
                false,
            );
            return Ok((None, obs));
        }
        match self.link.check_capture_consent_in_context(
            capability,
            intra.context,
            active_window_title.as_deref(),
        ) {
            PrivacyCheck::Permitted => {}
            PrivacyCheck::Masked {
                channel_health,
                reason,
            } => {
                let obs = self.link.build_absent_observation(
                    "visual_field",
                    &self.channel_name,
                    capability,
                    channel_health,
                    reason,
                    "raw_frame",
                    ts,
                    false,
                );
                return Ok((None, obs));
            }
            PrivacyCheck::Denied { reason } => {
                let obs = self.link.build_absent_observation(
                    "visual_field",
                    &self.channel_name,
                    capability,
                    "Unavailable",
                    reason,
                    "raw_frame",
                    ts,
                    false,
                );
                return Ok((None, obs));
            }
        }

        // 2. Permitted -> run Retina DSP & publish to media ring (surface error honestly).
        let summary = self.retina.process(
            img,
            coup.camera_blur_health_threshold * 0.01,
            self.motion_cell_threshold,
        )?;
        if let Err(e) = self.link.publish_raw_media(
            capability,
            intra.context,
            active_window_title.as_deref(),
            MsgType::TensorBlob,
            1,
            ts,
            img.data,
        ) {
            self.last_shm_error = Some(e);
        }

        if summary.is_occluded {
            let reason = if capability == CapabilityKey::ScreenCapture {
                "solid_uniform_frame"
            } else {
                "lens_occluded_or_solid_cover"
            };
            let obs = self.link.build_absent_observation(
                "visual_field",
                &self.channel_name,
                capability,
                "Occluded",
                reason,
                "raw_frame",
                ts,
                false,
            );
            return Ok((Some(summary), obs));
        }

        let (fx, fy, fw, fh, fp) = match summary.focus_region {
            Some(f) => (
                json_num(f.x),
                json_num(f.y),
                json_num(f.w),
                json_num(f.h),
                json_num(f.peak_delta),
            ),
            None => (
                "null".to_string(),
                "null".to_string(),
                "null".to_string(),
                "null".to_string(),
                "null".to_string(),
            ),
        };
        let features = format!(
            "{{\"mean_luma\":{},\"luma_variance\":{},\"sharpness\":{},\"scene_diff_ratio\":{},\"is_glare\":{},\"is_blurry\":{},\"luma_bucket\":{},\"fast_shutter_hint\":{},\"focus_x\":{},\"focus_y\":{},\"focus_w\":{},\"focus_h\":{},\"focus_peak_delta\":{}}}",
            json_num(summary.mean_luma),
            json_num(summary.luma_variance),
            json_num(summary.sharpness_laplacian),
            json_num(summary.scene_diff_ratio),
            summary.is_glare,
            summary.is_blurry,
            json_escape(summary.luma_bucket),
            coup.camera_fast_shutter_hint,
            fx,
            fy,
            fw,
            fh,
            fp
        );
        let why = if summary.focus_region.is_some() {
            TriggerWhy::MotionSalience
        } else {
            TriggerWhy::PeriodicDiff
        };
        let obs = self.link.build_observation(
            "visual_field",
            &self.channel_name,
            capability,
            active_window_title,
            ts,
            None,
            why,
            "raw_frame",
            features,
            false,
        )?;
        Ok((Some(summary), obs))
    }

    /// Consent-gated Vision ML variant: NEVER invokes `teacher` on masked/denied/Payment/Bedroom
    /// frames! Appends fallible `detections[]` only when capture is permitted and not occluded.
    pub fn process_frame_with_teacher(
        &mut self,
        img: &RawImage<'_>,
        capability: CapabilityKey,
        active_window_title: Option<String>,
        intra: &IntraBodySignals,
        teacher: Option<&mut dyn crate::teacher::VisionTeacher>,
    ) -> Result<(Option<RetinaSummary>, Vec<crate::teacher::VisionDetection>, String), String> {
        let (sum_opt, obs) = self.process_frame(img, capability, active_window_title, intra)?;
        let permitted = match sum_opt {
            Some(ref s) => !s.is_occluded,
            None => false,
        };
        if !permitted {
            return Ok((sum_opt, Vec::new(), obs));
        }
        let Some(t) = teacher else {
            return Ok((sum_opt, Vec::new(), obs));
        };
        let dets = match t.detect(img) {
            Ok(d) => d,
            Err(e) => {
                self.last_teacher_error = Some(e);
                return Ok((sum_opt, Vec::new(), obs));
            }
        };
        if dets.is_empty() {
            return Ok((sum_opt, dets, obs));
        }
        let det_json: Vec<String> = dets
            .iter()
            .map(|d| {
                let c_json = d
                    .confidence
                    .filter(|c| c.is_finite())
                    .map(|c| json_num(c.clamp(0.0, 1.0)))
                    .unwrap_or_else(|| "null".to_string());
                let d_json = d
                    .depth_rel_norm
                    .filter(|v| v.is_finite())
                    .map(|v| json_num(v.clamp(0.0, 1.0)))
                    .unwrap_or_else(|| "null".to_string());
                let occ_json = d
                    .occluded_by
                    .as_deref()
                    .map(json_escape)
                    .unwrap_or_else(|| "null".to_string());
                format!(
                    "{{\"label\":{},\"confidence\":{},\"bbox_norm\":[{},{},{},{}],\"depth_rel_norm\":{},\"depth_is_metric\":{},\"occluded_by\":{}}}",
                    json_escape(&d.label),
                    c_json,
                    json_num(d.bbox_norm[0]),
                    json_num(d.bbox_norm[1]),
                    json_num(d.bbox_norm[2]),
                    json_num(d.bbox_norm[3]),
                    d_json,
                    d.depth_is_metric,
                    occ_json,
                )
            })
            .collect();
        // Inject `detections` cleanly into the observation's `features` JSON object.
        let marker = "\"focus_peak_delta\":";
        let enriched = if let Some(pos) = obs.find(marker) {
            if let Some(end_rel) = obs[pos..].find('}') {
                let end = pos + end_rel;
                format!(
                    "{},\"vision_ep\":{},\"detections\":[{}]{}",
                    &obs[..end],
                    json_escape(t.execution_provider()),
                    det_json.join(","),
                    &obs[end..]
                )
            } else {
                obs
            }
        } else {
            obs
        };
        Ok((sum_opt, dets, enriched))
    }

    /// Dynamically polls and processes EVERY visual stream attached to `EyeOrgan`:
    /// - Enforces `ConsentMatrix` & privacy context BEFORE calling `poll_frame()` on any hardware!
    /// - Maintains an independent `RetinaProcessor` & `SaliencyGate` per attached stream so
    ///   multiple cameras + screen capture never cross-corrupt motion saliency!
    pub fn poll_and_process_sources(
        &mut self,
        active_window_title: Option<&str>,
        intra: &IntraBodySignals,
        mut teacher: Option<&mut (dyn crate::teacher::VisionTeacher + '_)>,
    ) -> Vec<EyePolledObservation> {
        let source_ids: Vec<String> = self.streams.keys().cloned().collect();
        let mut results = Vec::with_capacity(source_ids.len());
        let coup = self.link.coupling_now(intra);

        for sid in source_ids {
            let Some(mut entry) = self.streams.remove(&sid) else {
                continue;
            };
            let desc = entry.source.descriptor().clone();
            // Screen capture masks on sensitive foreground window titles; physical camera masks
            // strictly on sensitive contexts (`Payment` / `Bedroom`) or revoked `CameraRgb` consent!
            let effective_title = if desc.capability == CapabilityKey::ScreenCapture {
                active_window_title
            } else {
                None
            };
            let consent_check = if desc.capability == CapabilityKey::ScreenCapture
                && coup.mask_screen_and_ocr
            {
                PrivacyCheck::Masked {
                    channel_health: "Occluded",
                    reason: "privacy_masked",
                }
            } else {
                self.link.check_capture_consent_in_context(
                    desc.capability,
                    intra.context,
                    effective_title,
                )
            };

            if consent_check != PrivacyCheck::Permitted {
                entry.saliency = SaliencyGate::new();
                let (health_str, reason_str) = match consent_check {
                    PrivacyCheck::Masked {
                        channel_health,
                        reason,
                    } => (channel_health, reason),
                    PrivacyCheck::Denied { reason } => ("Unavailable", reason),
                    PrivacyCheck::Permitted => unreachable!(),
                };
                let abs = self.link.build_absent_observation(
                    &desc.entity_id,
                    &desc.channel_name,
                    desc.capability,
                    health_str,
                    reason_str,
                    &desc.how_link,
                    now_unix_ns(),
                    false,
                );
                let obs_opt = if abs != entry.last_absent_key {
                    entry.last_absent_key = abs.clone();
                    Some(abs)
                } else {
                    None
                };
                self.streams.insert(sid.clone(), entry);
                results.push(EyePolledObservation {
                    source_id: sid,
                    channel_name: desc.channel_name,
                    frame_dimensions: None,
                    summary: None,
                    detections: Vec::new(),
                    observation_json: obs_opt,
                    access_lost: false,
                });
                continue;
            }

            match entry.source.poll_frame() {
                Ok(EyeCaptureFrame::Idle) => {
                    self.streams.insert(sid, entry);
                }
                Ok(EyeCaptureFrame::AccessLost) => {
                    let abs = self.link.build_absent_observation(
                        &desc.entity_id,
                        &desc.channel_name,
                        desc.capability,
                        "Unavailable",
                        "device_access_lost",
                        &desc.how_link,
                        now_unix_ns(),
                        false,
                    );
                    results.push(EyePolledObservation {
                        source_id: sid,
                        channel_name: desc.channel_name,
                        frame_dimensions: None,
                        summary: None,
                        detections: Vec::new(),
                        observation_json: Some(abs),
                        access_lost: true,
                    });
                }
                Err(_err) => {
                    let abs = self.link.build_absent_observation(
                        &desc.entity_id,
                        &desc.channel_name,
                        desc.capability,
                        "Degraded",
                        "capture_read_error",
                        &desc.how_link,
                        now_unix_ns(),
                        false,
                    );
                    let obs_opt = if abs != entry.last_absent_key {
                        entry.last_absent_key = abs.clone();
                        Some(abs)
                    } else {
                        None
                    };
                    self.streams.insert(sid.clone(), entry);
                    results.push(EyePolledObservation {
                        source_id: sid,
                        channel_name: desc.channel_name,
                        frame_dimensions: None,
                        summary: None,
                        detections: Vec::new(),
                        observation_json: obs_opt,
                        access_lost: false,
                    });
                }
                Ok(EyeCaptureFrame::Frame {
                    width,
                    height,
                    row_pitch,
                    format,
                    bytes,
                }) => {
                    let raw_img = RawImage {
                        width,
                        height,
                        row_pitch: Some(row_pitch),
                        format,
                        data: &bytes,
                    };
                    // Swap stream's dedicated `RetinaProcessor` & channel metadata in for processing!
                    let prev_ch = std::mem::replace(&mut self.channel_name, desc.channel_name.clone());
                    std::mem::swap(&mut self.retina, &mut entry.retina);
                    let title_owned = effective_title.map(str::to_string);
                    let proc_res = self.process_frame_with_teacher(
                        &raw_img,
                        desc.capability,
                        title_owned,
                        intra,
                        match teacher {
                            Some(ref mut t) => Some(&mut **t),
                            None => None,
                        },
                    );
                    std::mem::swap(&mut self.retina, &mut entry.retina);
                    self.channel_name = prev_ch;

                    match proc_res {
                        Ok((sum_opt, dets, mut obs_json)) => {
                            if desc.entity_id != "visual_field" {
                                obs_json = obs_json.replacen(
                                    "\"entity_id\":\"visual_field\",\"entity_key\":\"visual_field\"",
                                    &format!(
                                        "\"entity_id\":{},\"entity_key\":{}",
                                        json_escape(&desc.entity_id),
                                        json_escape(&desc.entity_id)
                                    ),
                                    1,
                                );
                            }
                            let is_absent = obs_json.contains("\"absent_signal\"");
                            let forward = match sum_opt {
                                None => {
                                    let changed = obs_json != entry.last_absent_key;
                                    entry.last_absent_key = obs_json.clone();
                                    changed
                                }
                                Some(ref sum) if sum.is_occluded || is_absent => {
                                    let changed = obs_json != entry.last_absent_key;
                                    entry.last_absent_key = obs_json.clone();
                                    changed
                                }
                                Some(ref sum) => {
                                    entry.last_absent_key.clear();
                                    entry.saliency.should_forward_frame(
                                        &desc.source_id,
                                        &bytes,
                                        sum.scene_diff_ratio,
                                        0.001,
                                    )
                                }
                            };
                            self.streams.insert(sid.clone(), entry);
                            results.push(EyePolledObservation {
                                source_id: sid,
                                channel_name: desc.channel_name,
                                frame_dimensions: Some((width, height)),
                                summary: sum_opt,
                                detections: dets,
                                observation_json: forward.then_some(obs_json),
                                access_lost: false,
                            });
                        }
                        Err(_) => {
                            self.streams.insert(sid, entry);
                        }
                    }
                }
            }
        }
        results
    }
}
