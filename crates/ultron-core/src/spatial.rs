//! 3D Spatial Geometry, Voxel Index, AABB Occlusion & Kinematic Physics (`Laws 2, 3, 8, 12`).
//!
//! Pure `#![no_std]`, zero external crates:
//! - Deterministic 3D `Vec3` & `Aabb3` math, Euclidean distance, segment-AABB intersection.
//! - Sparse voxel grid spatial index (`BTreeMap<(i64, i64, i64), BTreeSet<EntityId>>`) for
//!   fast local neighborhood queries without full-World scans.
//! - Volumetric 3D AABB occlusion ratio (`[0.0, 1.0]`) & line-of-sight occlusion detection.
//! - Kinematic velocity estimation & **teleportation anomaly detection** (`||dp||/dt > max_speed`).
//! - Damped linear forward motion rollout with horizon confidence decay.
//! - Losslessly event-sourced via `SpatialPoseUpdated` with SHA-256 `hash_into`.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

use ultron_contracts::{
    EntityId, KernelEvent, MonotonicTick, Reliability, Sha256, SpatialPoseEvent, safe_clamp,
    sqrt_no_std,
};

pub const MAX_SPATIAL_ENTITIES: usize = 256;
const DEFAULT_VELOCITY_DAMPING: f64 = 0.95;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };

    pub fn from_array(a: [f64; 3]) -> Self {
        Self {
            x: a[0],
            y: a[1],
            z: a[2],
        }
    }

    pub fn to_array(self) -> [f64; 3] {
        [self.x, self.y, self.z]
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }

    pub fn sub(self, other: Self) -> Self {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
            z: self.z - other.z,
        }
    }

    pub fn add(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
            z: self.z + other.z,
        }
    }

    pub fn scale(self, s: f64) -> Self {
        Self {
            x: self.x * s,
            y: self.y * s,
            z: self.z * s,
        }
    }

    pub fn norm(self) -> f64 {
        if !self.is_finite() {
            return f64::INFINITY;
        }
        let m = self.x.abs().max(self.y.abs()).max(self.z.abs());
        if m == 0.0 {
            return 0.0;
        }
        let sx = self.x / m;
        let sy = self.y / m;
        let sz = self.z / m;
        m * sqrt_no_std(sx * sx + sy * sy + sz * sz)
    }

    pub fn distance(self, other: Self) -> f64 {
        self.sub(other).norm()
    }
}

/// Axis-aligned 3D bounding box centered at `center` with non-negative `half_extents`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb3 {
    pub center: Vec3,
    pub half_extents: Vec3,
}

impl Aabb3 {
    pub fn min(self) -> Vec3 {
        self.center.sub(self.half_extents)
    }

    pub fn max(self) -> Vec3 {
        self.center.add(self.half_extents)
    }

    pub fn volume(self) -> f64 {
        let hx = self.half_extents.x.max(0.0);
        let hy = self.half_extents.y.max(0.0);
        let hz = self.half_extents.z.max(0.0);
        8.0 * hx * hy * hz
    }

    /// Fraction of `self`'s volume overlapped by `occluder` (`[0.0, 1.0]`).
    pub fn overlap_ratio_with(self, occluder: Aabb3) -> f64 {
        let vol = self.volume();
        if vol <= 1e-12 {
            return 0.0;
        }
        let a_min = self.min();
        let a_max = self.max();
        let b_min = occluder.min();
        let b_max = occluder.max();
        let ox = (a_max.x.min(b_max.x) - a_min.x.max(b_min.x)).max(0.0);
        let oy = (a_max.y.min(b_max.y) - a_min.y.max(b_min.y)).max(0.0);
        let oz = (a_max.z.min(b_max.z) - a_min.z.max(b_min.z)).max(0.0);
        safe_clamp((ox * oy * oz) / vol, 0.0, 1.0, 0.0)
    }

    /// Slab-method segment intersection test (`p0 -> p1` passes strictly through this AABB interior,
    /// excluding exact endpoint touches and grazing-only face contacts).
    pub fn blocks_segment(self, p0: Vec3, p1: Vec3) -> bool {
        if !p0.is_finite() || !p1.is_finite() {
            return false;
        }
        const EPS: f64 = 1e-9;
        let d = p1.sub(p0);
        if (d.x * d.x + d.y * d.y + d.z * d.z) <= EPS * EPS {
            return false;
        }
        let mn = self.min();
        let mx = self.max();
        let mut t_min = 0.0f64;
        let mut t_max = 1.0f64;
        let is_thin = (mx.x - mn.x) <= EPS || (mx.y - mn.y) <= EPS || (mx.z - mn.z) <= EPS;

        for (o, dir, lo, hi) in [
            (p0.x, d.x, mn.x, mx.x),
            (p0.y, d.y, mn.y, mx.y),
            (p0.z, d.z, mn.z, mx.z),
        ] {
            if dir.abs() <= 1e-12 {
                if (hi - lo).abs() <= EPS || o <= lo + EPS || o >= hi - EPS {
                    return false;
                }
            } else {
                let mut t1 = (lo - o) / dir;
                let mut t2 = (hi - o) / dir;
                if t1 > t2 {
                    core::mem::swap(&mut t1, &mut t2);
                }
                t_min = t_min.max(t1);
                t_max = t_max.min(t2);
                if t_min > t_max {
                    return false;
                }
            }
        }
        t_max > EPS && t_min < 1.0 - EPS && (is_thin || (t_max - t_min) > EPS)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SpatialPose {
    pub entity_id: EntityId,
    pub position: Vec3,
    pub velocity: Vec3,
    pub half_extents: Vec3,
    pub observed_tick: MonotonicTick,
    pub teleport_detected: bool,
}

impl SpatialPose {
    pub fn aabb(&self) -> Aabb3 {
        Aabb3 {
            center: self.position,
            half_extents: self.half_extents,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TrajectoryPoint {
    pub tick: MonotonicTick,
    pub position: Vec3,
    pub velocity: Vec3,
    pub confidence: Reliability,
}

#[derive(Clone, Debug)]
pub struct SpatialWorldIndex {
    voxel_size: f64,
    max_speed_per_tick: f64,
    poses: BTreeMap<EntityId, SpatialPose>,
    voxels: BTreeMap<(i64, i64, i64), BTreeSet<EntityId>>,
    entity_voxel: BTreeMap<EntityId, (i64, i64, i64)>,
}

impl Default for SpatialWorldIndex {
    fn default() -> Self {
        Self::new(1.0, 2.0)
    }
}

impl SpatialWorldIndex {
    pub fn new(voxel_size: f64, max_speed_per_tick: f64) -> Self {
        let vs = if voxel_size.is_finite() && voxel_size >= 0.1 {
            voxel_size
        } else {
            1.0
        };
        let ms = if max_speed_per_tick.is_finite() && max_speed_per_tick >= 0.05 {
            max_speed_per_tick
        } else {
            2.0
        };
        Self {
            voxel_size: vs,
            max_speed_per_tick: ms,
            poses: BTreeMap::new(),
            voxels: BTreeMap::new(),
            entity_voxel: BTreeMap::new(),
        }
    }

    pub fn get(&self, id: &EntityId) -> Option<&SpatialPose> {
        self.poses.get(id)
    }

    pub fn len(&self) -> usize {
        self.poses.len()
    }

    pub fn is_empty(&self) -> bool {
        self.poses.is_empty()
    }

    fn voxel_key(&self, p: Vec3) -> (i64, i64, i64) {
        let floor_i = |v: f64| -> i64 {
            let scaled = safe_clamp(v / self.voxel_size, -1e15, 1e15, 0.0);
            let t = scaled as i64;
            if scaled < 0.0 && (t as f64) != scaled {
                t - 1
            } else {
                t
            }
        };
        (floor_i(p.x), floor_i(p.y), floor_i(p.z))
    }

    fn insert_voxel(&mut self, id: &EntityId, p: Vec3) {
        let vk = self.voxel_key(p);
        if let Some(old_vk) = self.entity_voxel.insert(id.clone(), vk) {
            if old_vk != vk {
                if let Some(set) = self.voxels.get_mut(&old_vk) {
                    set.remove(id);
                    if set.is_empty() {
                        self.voxels.remove(&old_vk);
                    }
                }
            }
        }
        self.voxels.entry(vk).or_default().insert(id.clone());
    }

    /// Updates entity 3D pose, derives velocity from prior pose, flags physical teleportation
    /// anomalies explicitly (`speed > max_speed_per_tick`), and updates sparse voxel index.
    pub fn update_pose(
        &mut self,
        entity_id: EntityId,
        position: Vec3,
        half_extents: Vec3,
        tick: MonotonicTick,
    ) -> Option<(SpatialPose, KernelEvent)> {
        if !position.is_finite() || !half_extents.is_finite() {
            return None;
        }
        if !self.poses.contains_key(&entity_id) && self.poses.len() >= MAX_SPATIAL_ENTITIES {
            return None;
        }
        let clamped_ext = Vec3 {
            x: half_extents.x.max(0.0),
            y: half_extents.y.max(0.0),
            z: half_extents.z.max(0.0),
        };
        let (velocity, teleport_detected) = if let Some(prev) = self.poses.get(&entity_id) {
            if tick < prev.observed_tick {
                // Reject out-of-order pose packets so observed_tick never regresses.
                return None;
            }
            let dt = tick.elapsed_since(prev.observed_tick);
            if dt > 0 {
                let raw_v = position.sub(prev.position).scale(1.0 / (dt as f64));
                let speed = raw_v.norm();
                let is_teleport = !speed.is_finite() || speed > self.max_speed_per_tick;
                // Do not let a single teleport glitch corrupt forward kinematic velocity.
                let vel = if is_teleport { prev.velocity } else { raw_v };
                (vel, is_teleport)
            } else {
                let dist = position.distance(prev.position);
                let is_teleport = !dist.is_finite() || dist > self.max_speed_per_tick;
                (prev.velocity, is_teleport)
            }
        } else {
            (Vec3::ZERO, false)
        };

        let pose = SpatialPose {
            entity_id: entity_id.clone(),
            position,
            velocity,
            half_extents: clamped_ext,
            observed_tick: tick,
            teleport_detected,
        };
        self.insert_voxel(&entity_id, position);
        self.poses.insert(entity_id.clone(), pose.clone());
        let ev = KernelEvent::SpatialPoseUpdated(SpatialPoseEvent {
            entity_id,
            position: pose.position.to_array(),
            velocity: pose.velocity.to_array(),
            half_extents: pose.half_extents.to_array(),
            observed_tick: tick,
            teleport_detected,
        });
        Some((pose, ev))
    }

    /// Queries all entities within Euclidean `radius` using neighboring voxel cells when dense
    /// or scanning occupied voxels directly for large radii (prevents overflow / lookup DoS).
    pub fn query_radius(&self, center: Vec3, radius: f64) -> Vec<(EntityId, f64)> {
        if !center.is_finite() || !radius.is_finite() || radius < 0.0 {
            return Vec::new();
        }
        let ratio = radius / self.voxel_size;
        let use_occupied_scan = if !ratio.is_finite() || ratio > 64.0 {
            true
        } else {
            let span = (ratio as i64).saturating_add(1);
            let side = (span as u128).saturating_mul(2).saturating_add(1);
            let cells = side.saturating_mul(side).saturating_mul(side);
            cells > (self.voxels.len() as u128)
        };
        let mut out = Vec::new();
        if use_occupied_scan {
            for bucket in self.voxels.values() {
                for eid in bucket {
                    if let Some(p) = self.poses.get(eid) {
                        let d = center.distance(p.position);
                        if d.is_finite() && d <= radius {
                            out.push((eid.clone(), d));
                        }
                    }
                }
            }
        } else {
            let span = (ratio as i64).saturating_add(1);
            let (cx, cy, cz) = self.voxel_key(center);
            for dx in -span..=span {
                let Some(vx) = cx.checked_add(dx) else { continue };
                for dy in -span..=span {
                    let Some(vy) = cy.checked_add(dy) else { continue };
                    for dz in -span..=span {
                        let Some(vz) = cz.checked_add(dz) else { continue };
                        if let Some(bucket) = self.voxels.get(&(vx, vy, vz)) {
                            for eid in bucket {
                                if let Some(p) = self.poses.get(eid) {
                                    let d = center.distance(p.position);
                                    if d.is_finite() && d <= radius {
                                        out.push((eid.clone(), d));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        out.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
        out
    }

    /// Checks whether other tracked entities block line of sight `observer -> target`
    /// or volumetrically occlude `target` (aggregating volume overlaps across multiple occluders).
    pub fn is_occluded_from(&self, observer_pos: Vec3, target_id: &EntityId) -> (bool, Option<EntityId>, f64) {
        let Some(target) = self.poses.get(target_id) else {
            return (false, None, 0.0);
        };
        let target_box = target.aabb();
        let mut agg_vol_ratio = 0.0f64;
        let mut los_score = 0.0f64;
        let mut worst_single = 0.0f64;
        let mut blocker: Option<EntityId> = None;

        for (eid, other) in &self.poses {
            if eid == target_id {
                continue;
            }
            let ob = other.aabb();
            let vol_ratio = target_box.overlap_ratio_with(ob);
            agg_vol_ratio += vol_ratio;
            let blocks_los = ob.blocks_segment(observer_pos, target.position);
            let single = if blocks_los {
                los_score = 0.5;
                vol_ratio.max(0.5)
            } else {
                vol_ratio
            };
            if single > worst_single {
                worst_single = single;
                blocker = Some(eid.clone());
            }
        }
        let total_score = safe_clamp(agg_vol_ratio.max(los_score), 0.0, 1.0, 0.0);
        (total_score > 0.25, blocker, total_score)
    }

    /// Predicts damped kinematic future trajectory (`p += v`, `v *= damping`) with horizon decay.
    pub fn predict_motion_trajectory(
        &self,
        entity_id: &EntityId,
        steps: u64,
        base_confidence: Reliability,
        decay_per_step: f64,
    ) -> Vec<TrajectoryPoint> {
        let Some(pose) = self.poses.get(entity_id) else {
            return Vec::new();
        };
        let mut p = pose.position;
        let mut v = pose.velocity;
        let mut out = Vec::with_capacity(steps as usize);
        for s in 1..=steps {
            p = p.add(v);
            v = v.scale(DEFAULT_VELOCITY_DAMPING);
            let conf = base_confidence
                .decay(decay_per_step, s)
                .unwrap_or(Reliability::ZERO);
            out.push(TrajectoryPoint {
                tick: MonotonicTick(pose.observed_tick.0.saturating_add(s)),
                position: p,
                velocity: v,
                confidence: conf,
            });
        }
        out
    }

    pub fn replay_event(&mut self, event: &KernelEvent) {
        if let KernelEvent::SpatialPoseUpdated(ev) = event {
            if !self.poses.contains_key(&ev.entity_id) && self.poses.len() >= MAX_SPATIAL_ENTITIES {
                return;
            }
            let p = Vec3::from_array(ev.position);
            let v = Vec3::from_array(ev.velocity);
            let he = Vec3::from_array(ev.half_extents);
            if !p.is_finite()
                || !v.is_finite()
                || !he.is_finite()
                || he.x < 0.0
                || he.y < 0.0
                || he.z < 0.0
            {
                return;
            }
            if let Some(prev) = self.poses.get(&ev.entity_id) {
                if ev.observed_tick < prev.observed_tick {
                    return;
                }
            }
            let pose = SpatialPose {
                entity_id: ev.entity_id.clone(),
                position: p,
                velocity: v,
                half_extents: he,
                observed_tick: ev.observed_tick,
                teleport_detected: ev.teleport_detected,
            };
            self.insert_voxel(&ev.entity_id, p);
            self.poses.insert(ev.entity_id.clone(), pose);
        }
    }

    pub fn hash_into(&self, h: &mut Sha256) {
        h.update_f64(self.voxel_size);
        h.update_f64(self.max_speed_per_tick);
        h.update_u64(self.poses.len() as u64);
        for (id, p) in &self.poses {
            h.update_str(id.as_str());
            h.update_f64(p.position.x);
            h.update_f64(p.position.y);
            h.update_f64(p.position.z);
            h.update_f64(p.velocity.x);
            h.update_f64(p.velocity.y);
            h.update_f64(p.velocity.z);
            h.update_f64(p.half_extents.x);
            h.update_f64(p.half_extents.y);
            h.update_f64(p.half_extents.z);
            h.update_u64(p.observed_tick.0);
            h.update_bool(p.teleport_detected);
        }
    }

    pub(crate) fn write_state(
        &self,
        e: &mut ultron_contracts::BinEncoder,
    ) -> Result<(), ultron_contracts::PortError> {
        e.write_f64(self.voxel_size);
        e.write_f64(self.max_speed_per_tick);
        e.write_map(
            &self.poses,
            |en, id| en.write_str(id.as_str()),
            |en, p| {
                en.write_str(p.entity_id.as_str())?;
                for v in [
                    p.position.x,
                    p.position.y,
                    p.position.z,
                    p.velocity.x,
                    p.velocity.y,
                    p.velocity.z,
                    p.half_extents.x,
                    p.half_extents.y,
                    p.half_extents.z,
                ] {
                    en.write_f64(v);
                }
                en.write_u64(p.observed_tick.0);
                en.write_bool(p.teleport_detected);
                Ok(())
            },
        )
    }

    pub(crate) fn read_state(
        d: &mut ultron_contracts::BinDecoder<'_>,
    ) -> Result<Self, ultron_contracts::PortError> {
        let voxel_size = d.read_finite_f64()?;
        let max_speed_per_tick = d.read_finite_f64()?;
        if voxel_size <= 0.0 || max_speed_per_tick <= 0.0 {
            return Err(ultron_contracts::PortError {
                adapter: "ultron-core".into(),
                detail: "spatial index parameters must be positive and finite".into(),
            });
        }
        let mut idx = Self::new(voxel_size, max_speed_per_tick);
        let poses = d.read_map(
            |de| Ok(EntityId::new(de.read_str()?)),
            |de| {
                Ok(SpatialPose {
                    entity_id: EntityId::new(de.read_str()?),
                    position: Vec3::from_array([
                        de.read_finite_f64()?,
                        de.read_finite_f64()?,
                        de.read_finite_f64()?,
                    ]),
                    velocity: Vec3::from_array([
                        de.read_finite_f64()?,
                        de.read_finite_f64()?,
                        de.read_finite_f64()?,
                    ]),
                    half_extents: Vec3::from_array([
                        de.read_finite_f64()?,
                        de.read_finite_f64()?,
                        de.read_finite_f64()?,
                    ]),
                    observed_tick: MonotonicTick(de.read_u64()?),
                    teleport_detected: de.read_bool()?,
                })
            },
        )?;
        if poses.len() > MAX_SPATIAL_ENTITIES {
            return Err(ultron_contracts::PortError {
                adapter: "ultron-core".into(),
                detail: "spatial poses exceed MAX_SPATIAL_ENTITIES".into(),
            });
        }
        for (eid, pose) in poses {
            if pose.half_extents.x < 0.0 || pose.half_extents.y < 0.0 || pose.half_extents.z < 0.0 {
                return Err(ultron_contracts::PortError {
                    adapter: "ultron-core".into(),
                    detail: "negative spatial half_extents".into(),
                });
            }
            idx.insert_voxel(&eid, pose.position);
            idx.poses.insert(eid, pose);
        }
        Ok(idx)
    }
}
