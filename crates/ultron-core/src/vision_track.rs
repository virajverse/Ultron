//! Pure `#![no_std]` Multi-Object Visual Tracker & Object Permanence Bridge (`AUD-C01`).
//!
//! Zero external crates, zero hardcoded class labels, zero fabricated metric 3D coordinates:
//! - Matches incoming 2D normalized detections across frames via label match + IoU + center proximity.
//! - Maintains persistent `track_id` -> `EntityId("vis_track:<id>")` identity through temporary occlusion.
//! - Tracks image-space velocity `(du/dt, dv/dt)` and `depth_rel_norm` strictly flagged `depth_is_metric: false`.
//! - Preserves `None` (`Unknown`) without fabricating confidence, depth, or occlusion strings.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use ultron_contracts::{EntityId, FeatureMap, FeatureValue, MonotonicTick, Sha256, safe_clamp};

pub const MAX_VISUAL_TRACKS: usize = 128;
pub const MAX_ABSENT_TICKS_VISIBLE: u64 = 12;
pub const MAX_ABSENT_TICKS_OCCLUDED: u64 = 48;

/// Normalized 2D detection input (`bbox = [x1, y1, x2, y2]` in `[0.0, 1.0]`).
#[derive(Clone, Debug, PartialEq)]
pub struct VisualDetection {
    pub label: String,
    pub bbox_norm: [f64; 4],
    pub confidence: Option<f64>,
    pub depth_rel_norm: Option<f64>,
    pub occluded_by: Option<String>,
}

/// Persistent tracked visual object across frames with honest non-metric uncertainty.
#[derive(Clone, Debug, PartialEq)]
pub struct TrackedVisualObject {
    pub track_id: u64,
    pub label: String,
    pub bbox_norm: [f64; 4],
    pub velocity_norm: [f64; 2],
    pub confidence: Option<f64>,
    pub depth_rel_norm: Option<f64>,
    pub occluded_by: Option<String>,
    pub last_seen_tick: MonotonicTick,
    pub hits: u64,
    pub missed_ticks: u64,
    pub is_occluded: bool,
}

impl TrackedVisualObject {
    pub fn entity_id(&self) -> EntityId {
        EntityId::new(format!("vis_track:{}", self.track_id))
    }

    pub fn center(&self) -> [f64; 2] {
        [
            0.5 * (self.bbox_norm[0] + self.bbox_norm[2]),
            0.5 * (self.bbox_norm[1] + self.bbox_norm[3]),
        ]
    }

    /// Exports strictly honest typed features (`depth_is_metric = false`, zero fabricated values).
    pub fn to_features(&self) -> FeatureMap {
        let mut fm = FeatureMap::new();
        fm.insert("vis_active".into(), FeatureValue::Bool(true));
        fm.insert("vis_label".into(), FeatureValue::Cat(self.label.clone()));
        fm.insert("vis_track_id".into(), FeatureValue::Num(self.track_id as f64));
        fm.insert("vis_hits".into(), FeatureValue::Num(self.hits as f64));
        fm.insert("vis_missed_ticks".into(), FeatureValue::Num(self.missed_ticks as f64));
        fm.insert("vis_last_seen_tick".into(), FeatureValue::Num(self.last_seen_tick.0 as f64));
        fm.insert("vis_occluded".into(), FeatureValue::Bool(self.is_occluded));
        fm.insert("vis_depth_is_metric".into(), FeatureValue::Bool(false));
        let [cx, cy] = self.center();
        fm.insert("vis_cx".into(), FeatureValue::Num(cx));
        fm.insert("vis_cy".into(), FeatureValue::Num(cy));
        fm.insert("vis_bbox_x1".into(), FeatureValue::Num(self.bbox_norm[0]));
        fm.insert("vis_bbox_y1".into(), FeatureValue::Num(self.bbox_norm[1]));
        fm.insert("vis_bbox_x2".into(), FeatureValue::Num(self.bbox_norm[2]));
        fm.insert("vis_bbox_y2".into(), FeatureValue::Num(self.bbox_norm[3]));
        fm.insert("vis_vx".into(), FeatureValue::Num(self.velocity_norm[0]));
        fm.insert("vis_vy".into(), FeatureValue::Num(self.velocity_norm[1]));
        if let Some(c) = self.confidence.filter(|x| x.is_finite()) {
            fm.insert("vis_confidence".into(), FeatureValue::Num(c));
        }
        if let Some(d) = self.depth_rel_norm.filter(|x| x.is_finite()) {
            fm.insert("vis_depth_rel_norm".into(), FeatureValue::Num(d));
        }
        if let Some(ref occ) = self.occluded_by {
            fm.insert("vis_occluded_by".into(), FeatureValue::Cat(occ.clone()));
        }
        fm
    }
}

fn valid_bbox(b: [f64; 4]) -> bool {
    b.iter().all(|v| v.is_finite())
        && b[0] >= 0.0
        && b[1] >= 0.0
        && b[2] <= 1.0
        && b[3] <= 1.0
        && b[2] > b[0]
        && b[3] > b[1]
}

fn bbox_iou(a: [f64; 4], b: [f64; 4]) -> f64 {
    let ix1 = a[0].max(b[0]);
    let iy1 = a[1].max(b[1]);
    let ix2 = a[2].min(b[2]);
    let iy2 = a[3].min(b[3]);
    let iw = (ix2 - ix1).max(0.0);
    let ih = (iy2 - iy1).max(0.0);
    let inter = iw * ih;
    if inter <= 0.0 {
        return 0.0;
    }
    let area_a = (a[2] - a[0]) * (a[3] - a[1]);
    let area_b = (b[2] - b[0]) * (b[3] - b[1]);
    let union = area_a + area_b - inter;
    if union <= 1e-12 {
        0.0
    } else {
        safe_clamp(inter / union, 0.0, 1.0, 0.0)
    }
}

fn center_dist_sq(a: [f64; 4], b: [f64; 4]) -> f64 {
    let dx = 0.5 * (a[0] + a[2]) - 0.5 * (b[0] + b[2]);
    let dy = 0.5 * (a[1] + a[3]) - 0.5 * (b[1] + b[3]);
    dx * dx + dy * dy
}

#[derive(Clone, Debug, Default)]
pub struct VisualObjectTracker {
    next_track_id: u64,
    tracks: BTreeMap<u64, TrackedVisualObject>,
}

impl VisualObjectTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn tracks(&self) -> impl Iterator<Item = &TrackedVisualObject> {
        self.tracks.values()
    }

    pub fn len(&self) -> usize {
        self.tracks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tracks.is_empty()
    }

    pub fn get(&self, track_id: u64) -> Option<&TrackedVisualObject> {
        self.tracks.get(&track_id)
    }

    /// Reconstructs active tracks from `SingleWorld` `vis_track:<id>` entities on snapshot/WAL
    /// restore so object IDs survive cold restarts with zero snapshot-format change!
    pub fn rebuild_from_world(snap: &crate::world::WorldSnapshot) -> Self {
        let mut next_track_id = 0u64;
        let mut tracks = BTreeMap::new();
        for (eid, ent) in snap.entities.iter() {
            let Some(rest) = eid.as_str().strip_prefix("vis_track:") else {
                continue;
            };
            let Ok(tid) = rest.parse::<u64>() else {
                continue;
            };
            if tid > next_track_id {
                next_track_id = tid;
            }
            if matches!(
                ent.status,
                ultron_contracts::EpistemicStatus::Stale | ultron_contracts::EpistemicStatus::Superseded
            ) || ent.features.get("vis_active").and_then(FeatureValue::as_bool) == Some(false)
            {
                continue;
            }
            let get_num = |k: &str| ent.features.get(k).and_then(FeatureValue::as_num);
            let Some(x1) = get_num("vis_bbox_x1") else { continue; };
            let Some(y1) = get_num("vis_bbox_y1") else { continue; };
            let Some(x2) = get_num("vis_bbox_x2") else { continue; };
            let Some(y2) = get_num("vis_bbox_y2") else { continue; };
            let bbox = [x1, y1, x2, y2];
            if !valid_bbox(bbox) {
                continue;
            }
            let label = ent
                .features
                .get("vis_label")
                .and_then(FeatureValue::as_cat)
                .unwrap_or(&ent.label)
                .to_string();
            let vx = get_num("vis_vx").unwrap_or(0.0);
            let vy = get_num("vis_vy").unwrap_or(0.0);
            let hits = get_num("vis_hits").map(|h| h.max(1.0) as u64).unwrap_or(1);
            let missed_ticks = get_num("vis_missed_ticks").map(|m| m.max(0.0) as u64).unwrap_or(0);
            let last_seen_tick = get_num("vis_last_seen_tick")
                .map(|t| MonotonicTick(t.max(0.0) as u64))
                .unwrap_or(ent.last_observed_tick);
            let is_occ = ent
                .features
                .get("vis_occluded")
                .and_then(FeatureValue::as_bool)
                .unwrap_or(false);
            let occ_by = ent
                .features
                .get("vis_occluded_by")
                .and_then(FeatureValue::as_cat)
                .map(str::to_string);
            let conf = get_num("vis_confidence").filter(|c| c.is_finite() && (0.0..=1.0).contains(c));
            let depth = get_num("vis_depth_rel_norm").filter(|d| d.is_finite() && (0.0..=1.0).contains(d));
            if tracks.len() < MAX_VISUAL_TRACKS {
                tracks.insert(
                    tid,
                    TrackedVisualObject {
                        track_id: tid,
                        label,
                        bbox_norm: bbox,
                        velocity_norm: [vx, vy],
                        confidence: conf,
                        depth_rel_norm: depth,
                        occluded_by: occ_by,
                        last_seen_tick,
                        hits,
                        missed_ticks,
                        is_occluded: is_occ,
                    },
                );
            }
        }
        Self { next_track_id, tracks }
    }

    /// Updates tracker with normalized detections observed at `tick`.
    /// Returns active tracks sorted by `track_id` (including occluded tracks retained for object permanence).
    pub fn update(
        &mut self,
        tick: MonotonicTick,
        detections: &[VisualDetection],
    ) -> Vec<TrackedVisualObject> {
        self.update_with_expired(tick, detections).0
    }

    /// Updates tracker and returns `(active_tracks, expired_tracks)` so callers can mark
    /// retired `vis_track:<id>` entities `Stale`/`Superseded` in `SingleWorld` without losing `next_track_id`.
    pub fn update_with_expired(
        &mut self,
        tick: MonotonicTick,
        detections: &[VisualDetection],
    ) -> (Vec<TrackedVisualObject>, Vec<TrackedVisualObject>) {
        let mut matched_tracks: BTreeMap<u64, bool> = BTreeMap::new();
        let mut assigned_dets = alloc::vec![false; detections.len()];

        // Score every valid (track, det) pair sharing label + compatible geometry.
        let mut candidates: Vec<(f64, u64, usize)> = Vec::new();
        for (&tid, tr) in &self.tracks {
            let dt = tick.0.saturating_sub(tr.last_seen_tick.0).min(8) as f64;
            let pred_bbox = [
                (tr.bbox_norm[0] + tr.velocity_norm[0] * dt).clamp(0.0, 0.99),
                (tr.bbox_norm[1] + tr.velocity_norm[1] * dt).clamp(0.0, 0.99),
                (tr.bbox_norm[2] + tr.velocity_norm[0] * dt).clamp(0.01, 1.0),
                (tr.bbox_norm[3] + tr.velocity_norm[1] * dt).clamp(0.01, 1.0),
            ];
            for (di, det) in detections.iter().enumerate() {
                if det.label.is_empty() || !valid_bbox(det.bbox_norm) || det.label != tr.label {
                    continue;
                }
                let iou = bbox_iou(pred_bbox, det.bbox_norm);
                let dist_sq = center_dist_sq(pred_bbox, det.bbox_norm);
                if iou >= 0.15 || dist_sq <= 0.04 {
                    let score = iou + (0.25 - dist_sq.min(0.25));
                    candidates.push((score, tid, di));
                }
            }
        }
        candidates.sort_by(|a, b| {
            b.0.total_cmp(&a.0)
                .then_with(|| a.1.cmp(&b.1))
                .then_with(|| a.2.cmp(&b.2))
        });

        for (_score, tid, di) in candidates {
            if matched_tracks.contains_key(&tid) || assigned_dets[di] {
                continue;
            }
            matched_tracks.insert(tid, true);
            assigned_dets[di] = true;
            let det = &detections[di];
            if let Some(tr) = self.tracks.get_mut(&tid) {
                let dt = tick.0.saturating_sub(tr.last_seen_tick.0).max(1) as f64;
                let prev_c = tr.center();
                let next_c = [
                    0.5 * (det.bbox_norm[0] + det.bbox_norm[2]),
                    0.5 * (det.bbox_norm[1] + det.bbox_norm[3]),
                ];
                let raw_vx = (next_c[0] - prev_c[0]) / dt;
                let raw_vy = (next_c[1] - prev_c[1]) / dt;
                tr.velocity_norm = [
                    safe_clamp(0.5 * tr.velocity_norm[0] + 0.5 * raw_vx, -0.5, 0.5, 0.0),
                    safe_clamp(0.5 * tr.velocity_norm[1] + 0.5 * raw_vy, -0.5, 0.5, 0.0),
                ];
                tr.bbox_norm = det.bbox_norm;
                tr.confidence = match (tr.confidence, det.confidence.filter(|c| c.is_finite() && (0.0..=1.0).contains(c))) {
                    (Some(old), Some(new_c)) => Some(0.6 * old + 0.4 * new_c),
                    (None, Some(new_c)) => Some(new_c),
                    (old, None) => old,
                };
                if let Some(d) = det.depth_rel_norm.filter(|d| d.is_finite() && (0.0..=1.0).contains(d)) {
                    tr.depth_rel_norm = Some(d);
                }
                tr.occluded_by = det.occluded_by.clone().filter(|s| !s.is_empty());
                tr.is_occluded = tr.occluded_by.is_some();
                tr.last_seen_tick = tick;
                tr.hits = tr.hits.saturating_add(1);
                tr.missed_ticks = 0;
            }
        }

        // Age unmatched tracks honestly; occluded tracks persist longer (object permanence!).
        let mut drop_ids = Vec::new();
        for (&tid, tr) in &mut self.tracks {
            if !matched_tracks.contains_key(&tid) {
                tr.missed_ticks = tr.missed_ticks.saturating_add(1);
                let limit = if tr.is_occluded {
                    MAX_ABSENT_TICKS_OCCLUDED
                } else {
                    MAX_ABSENT_TICKS_VISIBLE
                };
                if tr.missed_ticks > limit {
                    drop_ids.push(tid);
                }
            }
        }
        let mut expired = Vec::new();
        for tid in drop_ids {
            if let Some(tr) = self.tracks.remove(&tid) {
                expired.push(tr);
            }
        }

        // Spawn new tracks for unmatched valid detections (bounded to MAX_VISUAL_TRACKS).
        for (di, det) in detections.iter().enumerate() {
            if assigned_dets[di] || det.label.is_empty() || !valid_bbox(det.bbox_norm) {
                continue;
            }
            if self.tracks.len() >= MAX_VISUAL_TRACKS {
                if let Some(evict_id) = self
                    .tracks
                    .iter()
                    .max_by(|a, b| {
                        a.1.missed_ticks
                            .cmp(&b.1.missed_ticks)
                            .then_with(|| b.1.hits.cmp(&a.1.hits))
                    })
                    .map(|(&id, _)| id)
                {
                    if let Some(tr) = self.tracks.remove(&evict_id) {
                        expired.push(tr);
                    }
                }
            }
            self.next_track_id = self.next_track_id.saturating_add(1);
            let tid = self.next_track_id;
            let occ = det.occluded_by.clone().filter(|s| !s.is_empty());
            let is_occ = occ.is_some();
            self.tracks.insert(
                tid,
                TrackedVisualObject {
                    track_id: tid,
                    label: det.label.clone(),
                    bbox_norm: det.bbox_norm,
                    velocity_norm: [0.0, 0.0],
                    confidence: det.confidence.filter(|c| c.is_finite() && (0.0..=1.0).contains(c)),
                    depth_rel_norm: det.depth_rel_norm.filter(|d| d.is_finite() && (0.0..=1.0).contains(d)),
                    occluded_by: occ,
                    last_seen_tick: tick,
                    hits: 1,
                    missed_ticks: 0,
                    is_occluded: is_occ,
                },
            );
        }

        (self.tracks.values().cloned().collect(), expired)
    }

    pub fn hash_into(&self, h: &mut Sha256) {
        h.update_u64(self.next_track_id);
        h.update_u64(self.tracks.len() as u64);
        for (&tid, tr) in &self.tracks {
            h.update_u64(tid);
            h.update_str(&tr.label);
            for b in tr.bbox_norm {
                h.update_f64(b);
            }
            for v in tr.velocity_norm {
                h.update_f64(v);
            }
            h.update_u64(tr.confidence.is_some() as u64);
            if let Some(c) = tr.confidence {
                h.update_f64(c);
            }
            h.update_u64(tr.depth_rel_norm.is_some() as u64);
            if let Some(d) = tr.depth_rel_norm {
                h.update_f64(d);
            }
            h.update_u64(tr.occluded_by.is_some() as u64);
            if let Some(ref o) = tr.occluded_by {
                h.update_str(o);
            }
            h.update_u64(tr.last_seen_tick.0);
            h.update_u64(tr.hits);
            h.update_u64(tr.missed_ticks);
            h.update_u64(tr.is_occluded as u64);
        }
    }
}
