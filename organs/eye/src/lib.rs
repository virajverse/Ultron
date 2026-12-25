//! `ultron-organ-eye` — Transduction-only visual organ.
//! Enforces `ConsentMatrix` BEFORE publishing raw pixels to the media ring OR emitting
//! occlusion status (zero UPI/banking/denied frame leaks!).

#![forbid(unsafe_code)]

pub mod local_vision_sidecar;
pub mod optics;
pub mod retina;
pub mod teacher;

use ultron_connector::consent::{CapabilityKey, PrivacyCheck};
use ultron_connector::coupling::IntraBodySignals;
use ultron_connector::json::{json_escape, json_num};
use ultron_connector::registry::TriggerWhy;
use ultron_connector::wire::{MsgType, now_unix_ns};
use ultron_organ_common::OrganBridgeLink;

use crate::retina::{RawImage, RetinaProcessor, RetinaSummary};

pub struct EyeOrgan {
    pub retina: RetinaProcessor,
    pub link: OrganBridgeLink,
    pub channel_name: String,
    pub motion_cell_threshold: f64,
    pub last_shm_error: Option<String>,
}

impl EyeOrgan {
    pub fn new(link: OrganBridgeLink, channel_name: impl Into<String>) -> Self {
        Self {
            retina: RetinaProcessor::new(16, 12),
            link,
            channel_name: channel_name.into(),
            motion_cell_threshold: 0.04,
            last_shm_error: None,
        }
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
        let dets = t.detect(img)?;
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
}
