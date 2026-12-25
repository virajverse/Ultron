//! Minimal `#![no_std]` little-endian binary encoder/decoder for state snapshots
//! and lossless framing across `ultron-core` and `ultron-store` (zero external crates).

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::epistemics::{EpistemicStatus, Reliability, ReliabilityOrUnknown};
use crate::ports::PortError;
use crate::features::{FeatureEffect, FeatureMap, FeaturePredicate, FeatureValue};

pub const MAX_WIRE_LEN: usize = 64 * 1024 * 1024;
pub const MAX_WIRE_SEQ_ITEMS: usize = 250_000;

fn werr(detail: impl Into<String>) -> PortError {
    PortError {
        adapter: "ultron-wire".to_string(),
        detail: detail.into(),
    }
}

#[derive(Default)]
pub struct BinEncoder {
    buf: Vec<u8>,
}

impl BinEncoder {
    pub fn new() -> Self {
        Self { buf: Vec::new() }
    }

    pub fn with_capacity(cap: usize) -> Self {
        Self {
            buf: Vec::with_capacity(cap),
        }
    }

    pub fn finish(self) -> Vec<u8> {
        self.buf
    }

    pub fn write_u8(&mut self, v: u8) {
        self.buf.push(v);
    }

    pub fn write_bool(&mut self, v: bool) {
        self.buf.push(if v { 1 } else { 0 });
    }

    pub fn write_u32(&mut self, v: u32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    pub fn write_u64(&mut self, v: u64) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    pub fn write_usize(&mut self, v: usize) {
        self.write_u64(v as u64);
    }

    pub fn write_f64(&mut self, v: f64) {
        self.buf.extend_from_slice(&v.to_bits().to_le_bytes());
    }

    pub fn write_raw_bytes(&mut self, bytes: &[u8]) {
        self.buf.extend_from_slice(bytes);
    }

    pub fn write_bytes(&mut self, bytes: &[u8]) -> Result<(), PortError> {
        if bytes.len() > MAX_WIRE_LEN || self.buf.len().saturating_add(bytes.len()).saturating_add(4) > MAX_WIRE_LEN {
            return Err(werr("byte slice exceeds MAX_WIRE_LEN"));
        }
        self.write_u32(bytes.len() as u32);
        self.buf.extend_from_slice(bytes);
        Ok(())
    }

    pub fn write_str(&mut self, s: &str) -> Result<(), PortError> {
        self.write_bytes(s.as_bytes())
    }

    pub fn write_opt<T, F>(&mut self, opt: &Option<T>, mut f: F) -> Result<(), PortError>
    where
        F: FnMut(&mut Self, &T) -> Result<(), PortError>,
    {
        match opt {
            None => {
                self.write_u8(0);
                Ok(())
            }
            Some(v) => {
                self.write_u8(1);
                f(self, v)
            }
        }
    }

    pub fn write_vec<T, F>(&mut self, items: &[T], mut f: F) -> Result<(), PortError>
    where
        F: FnMut(&mut Self, &T) -> Result<(), PortError>,
    {
        if items.len() > MAX_WIRE_SEQ_ITEMS {
            return Err(werr("vec exceeds MAX_WIRE_SEQ_ITEMS"));
        }
        self.write_u32(items.len() as u32);
        for item in items {
            f(self, item)?;
        }
        Ok(())
    }

    pub fn write_map<K, V, FK, FV>(
        &mut self,
        map: &BTreeMap<K, V>,
        mut fk: FK,
        mut fv: FV,
    ) -> Result<(), PortError>
    where
        FK: FnMut(&mut Self, &K) -> Result<(), PortError>,
        FV: FnMut(&mut Self, &V) -> Result<(), PortError>,
    {
        if map.len() > MAX_WIRE_SEQ_ITEMS {
            return Err(werr("map exceeds MAX_WIRE_SEQ_ITEMS"));
        }
        self.write_u32(map.len() as u32);
        for (k, v) in map {
            fk(self, k)?;
            fv(self, v)?;
        }
        Ok(())
    }

    pub fn write_set<T, F>(&mut self, set: &BTreeSet<T>, mut f: F) -> Result<(), PortError>
    where
        F: FnMut(&mut Self, &T) -> Result<(), PortError>,
    {
        if set.len() > MAX_WIRE_SEQ_ITEMS {
            return Err(werr("set exceeds MAX_WIRE_SEQ_ITEMS"));
        }
        self.write_u32(set.len() as u32);
        for item in set {
            f(self, item)?;
        }
        Ok(())
    }

    pub fn write_status(&mut self, s: EpistemicStatus) {
        self.write_u8(match s {
            EpistemicStatus::Verified => 0,
            EpistemicStatus::Observed => 1,
            EpistemicStatus::Inferred => 2,
            EpistemicStatus::Hypothesis => 3,
            EpistemicStatus::Contradicted => 4,
            EpistemicStatus::Stale => 5,
            EpistemicStatus::Superseded => 6,
            EpistemicStatus::Unknown => 7,
        });
    }

    pub fn write_rel(&mut self, r: Reliability) {
        self.write_f64(r.get());
    }

    pub fn write_rel_or_unknown(&mut self, r: &ReliabilityOrUnknown) {
        match r {
            ReliabilityOrUnknown::Unknown => self.write_u8(0),
            ReliabilityOrUnknown::Calibrated(v) => {
                self.write_u8(1);
                self.write_f64(v.get());
            }
        }
    }

    pub fn write_feature_value(&mut self, v: &FeatureValue) -> Result<(), PortError> {
        match v {
            FeatureValue::Bool(b) => {
                self.write_u8(0);
                self.write_bool(*b);
            }
            FeatureValue::Num(n) => {
                self.write_u8(1);
                self.write_f64(*n);
            }
            FeatureValue::Cat(s) => {
                self.write_u8(2);
                self.write_str(s)?;
            }
        }
        Ok(())
    }

    pub fn write_feature_map(&mut self, m: &FeatureMap) -> Result<(), PortError> {
        self.write_map(m, |e, k| e.write_str(k), |e, v| e.write_feature_value(v))
    }

    pub fn write_feature_predicate(&mut self, p: &FeaturePredicate) -> Result<(), PortError> {
        match p {
            FeaturePredicate::EqBool { key, expected } => {
                self.write_u8(0);
                self.write_str(key)?;
                self.write_bool(*expected);
            }
            FeaturePredicate::EqCat { key, expected } => {
                self.write_u8(1);
                self.write_str(key)?;
                self.write_str(expected)?;
            }
            FeaturePredicate::NeCat { key, forbidden } => {
                self.write_u8(2);
                self.write_str(key)?;
                self.write_str(forbidden)?;
            }
            FeaturePredicate::GtNum { key, threshold } => {
                self.write_u8(3);
                self.write_str(key)?;
                self.write_f64(*threshold);
            }
            FeaturePredicate::LeNum { key, threshold } => {
                self.write_u8(4);
                self.write_str(key)?;
                self.write_f64(*threshold);
            }
        }
        Ok(())
    }

    pub fn write_feature_effect(&mut self, ef: &FeatureEffect) -> Result<(), PortError> {
        match ef {
            FeatureEffect::SetBool { key, value } => {
                self.write_u8(0);
                self.write_str(key)?;
                self.write_bool(*value);
            }
            FeatureEffect::SetCat { key, value } => {
                self.write_u8(1);
                self.write_str(key)?;
                self.write_str(value)?;
            }
            FeatureEffect::SetNum { key, value } => {
                self.write_u8(2);
                self.write_str(key)?;
                self.write_f64(*value);
            }
            FeatureEffect::DeltaNum { key, delta } => {
                self.write_u8(3);
                self.write_str(key)?;
                self.write_f64(*delta);
            }
            FeatureEffect::Clear { key } => {
                self.write_u8(4);
                self.write_str(key)?;
            }
        }
        Ok(())
    }
}

pub struct BinDecoder<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> BinDecoder<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    pub fn ensure_eof(&self) -> Result<(), PortError> {
        if self.pos != self.data.len() {
            return Err(werr(format!(
                "trailing bytes in wire buffer ({} unread)",
                self.data.len() - self.pos
            )));
        }
        Ok(())
    }

    pub fn read_raw_bytes(&mut self, n: usize) -> Result<&'a [u8], PortError> {
        if n > MAX_WIRE_LEN {
            return Err(werr("requested slice exceeds MAX_WIRE_LEN"));
        }
        let end = self
            .pos
            .checked_add(n)
            .ok_or_else(|| werr("wire buffer offset overflow"))?;
        if end > self.data.len() {
            return Err(werr("unexpected EOF in wire buffer"));
        }
        let s = &self.data[self.pos..end];
        self.pos = end;
        Ok(s)
    }

    pub fn read_u8(&mut self) -> Result<u8, PortError> {
        Ok(self.read_raw_bytes(1)?[0])
    }

    pub fn read_bool(&mut self) -> Result<bool, PortError> {
        match self.read_u8()? {
            0 => Ok(false),
            1 => Ok(true),
            other => Err(werr(format!("invalid bool byte {}", other))),
        }
    }

    pub fn read_u32(&mut self) -> Result<u32, PortError> {
        let b = self.read_raw_bytes(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub fn read_u64(&mut self) -> Result<u64, PortError> {
        let b = self.read_raw_bytes(8)?;
        Ok(u64::from_le_bytes([
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
        ]))
    }

    pub fn read_usize(&mut self) -> Result<usize, PortError> {
        usize::try_from(self.read_u64()?).map_err(|_| werr("usize overflow"))
    }

    pub fn read_f64(&mut self) -> Result<f64, PortError> {
        let b = self.read_raw_bytes(8)?;
        Ok(f64::from_bits(u64::from_le_bytes([
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
        ])))
    }

    pub fn read_finite_f64(&mut self) -> Result<f64, PortError> {
        let v = self.read_f64()?;
        if !v.is_finite() {
            return Err(werr("non-finite f64 in wire buffer"));
        }
        Ok(v)
    }

    pub fn read_bytes(&mut self) -> Result<Vec<u8>, PortError> {
        let len = self.read_u32()? as usize;
        Ok(self.read_raw_bytes(len)?.to_vec())
    }

    pub fn read_str(&mut self) -> Result<String, PortError> {
        let bytes = self.read_bytes()?;
        String::from_utf8(bytes).map_err(|_| werr("invalid UTF-8 string in wire buffer"))
    }

    pub fn read_opt<T, F>(&mut self, mut f: F) -> Result<Option<T>, PortError>
    where
        F: FnMut(&mut Self) -> Result<T, PortError>,
    {
        match self.read_u8()? {
            0 => Ok(None),
            1 => Ok(Some(f(self)?)),
            other => Err(werr(format!("invalid Option tag {}", other))),
        }
    }

    pub fn read_vec<T, F>(&mut self, mut f: F) -> Result<Vec<T>, PortError>
    where
        F: FnMut(&mut Self) -> Result<T, PortError>,
    {
        let len = self.read_u32()? as usize;
        if len > MAX_WIRE_SEQ_ITEMS {
            return Err(werr("vec length exceeds MAX_WIRE_SEQ_ITEMS"));
        }
        let mut out = Vec::with_capacity(len.min(1024));
        for _ in 0..len {
            out.push(f(self)?);
        }
        Ok(out)
    }

    pub fn read_map<K: Ord, V, FK, FV>(
        &mut self,
        mut fk: FK,
        mut fv: FV,
    ) -> Result<BTreeMap<K, V>, PortError>
    where
        FK: FnMut(&mut Self) -> Result<K, PortError>,
        FV: FnMut(&mut Self) -> Result<V, PortError>,
    {
        let len = self.read_u32()? as usize;
        if len > MAX_WIRE_SEQ_ITEMS {
            return Err(werr("map length exceeds MAX_WIRE_SEQ_ITEMS"));
        }
        let mut out = BTreeMap::new();
        for _ in 0..len {
            let k = fk(self)?;
            let v = fv(self)?;
            if out.insert(k, v).is_some() {
                return Err(werr("duplicate key in wire map"));
            }
        }
        Ok(out)
    }

    pub fn read_set<T: Ord, F>(&mut self, mut f: F) -> Result<BTreeSet<T>, PortError>
    where
        F: FnMut(&mut Self) -> Result<T, PortError>,
    {
        let len = self.read_u32()? as usize;
        if len > MAX_WIRE_SEQ_ITEMS {
            return Err(werr("set length exceeds MAX_WIRE_SEQ_ITEMS"));
        }
        let mut out = BTreeSet::new();
        for _ in 0..len {
            if !out.insert(f(self)?) {
                return Err(werr("duplicate item in wire set"));
            }
        }
        Ok(out)
    }

    pub fn read_status(&mut self) -> Result<EpistemicStatus, PortError> {
        match self.read_u8()? {
            0 => Ok(EpistemicStatus::Verified),
            1 => Ok(EpistemicStatus::Observed),
            2 => Ok(EpistemicStatus::Inferred),
            3 => Ok(EpistemicStatus::Hypothesis),
            4 => Ok(EpistemicStatus::Contradicted),
            5 => Ok(EpistemicStatus::Stale),
            6 => Ok(EpistemicStatus::Superseded),
            7 => Ok(EpistemicStatus::Unknown),
            other => Err(werr(format!("invalid EpistemicStatus tag {}", other))),
        }
    }

    pub fn read_rel(&mut self) -> Result<Reliability, PortError> {
        let v = self.read_f64()?;
        Reliability::new(v).map_err(|_| werr(format!("invalid Reliability {}", v)))
    }

    pub fn read_rel_or_unknown(&mut self) -> Result<ReliabilityOrUnknown, PortError> {
        match self.read_u8()? {
            0 => Ok(ReliabilityOrUnknown::Unknown),
            1 => Ok(ReliabilityOrUnknown::Calibrated(self.read_rel()?)),
            other => Err(werr(format!("invalid ReliabilityOrUnknown tag {}", other))),
        }
    }

    pub fn read_feature_value(&mut self) -> Result<FeatureValue, PortError> {
        match self.read_u8()? {
            0 => Ok(FeatureValue::Bool(self.read_bool()?)),
            1 => Ok(FeatureValue::Num(self.read_finite_f64()?)),
            2 => Ok(FeatureValue::Cat(self.read_str()?)),
            other => Err(werr(format!("invalid FeatureValue tag {}", other))),
        }
    }

    pub fn read_feature_map(&mut self) -> Result<FeatureMap, PortError> {
        self.read_map(|d| d.read_str(), |d| d.read_feature_value())
    }

    pub fn read_feature_predicate(&mut self) -> Result<FeaturePredicate, PortError> {
        match self.read_u8()? {
            0 => Ok(FeaturePredicate::EqBool {
                key: self.read_str()?,
                expected: self.read_bool()?,
            }),
            1 => Ok(FeaturePredicate::EqCat {
                key: self.read_str()?,
                expected: self.read_str()?,
            }),
            2 => Ok(FeaturePredicate::NeCat {
                key: self.read_str()?,
                forbidden: self.read_str()?,
            }),
            3 => Ok(FeaturePredicate::GtNum {
                key: self.read_str()?,
                threshold: self.read_finite_f64()?,
            }),
            4 => Ok(FeaturePredicate::LeNum {
                key: self.read_str()?,
                threshold: self.read_finite_f64()?,
            }),
            other => Err(werr(format!("invalid FeaturePredicate tag {}", other))),
        }
    }

    pub fn read_feature_effect(&mut self) -> Result<FeatureEffect, PortError> {
        match self.read_u8()? {
            0 => Ok(FeatureEffect::SetBool {
                key: self.read_str()?,
                value: self.read_bool()?,
            }),
            1 => Ok(FeatureEffect::SetCat {
                key: self.read_str()?,
                value: self.read_str()?,
            }),
            2 => Ok(FeatureEffect::SetNum {
                key: self.read_str()?,
                value: self.read_finite_f64()?,
            }),
            3 => Ok(FeatureEffect::DeltaNum {
                key: self.read_str()?,
                delta: self.read_finite_f64()?,
            }),
            4 => Ok(FeatureEffect::Clear {
                key: self.read_str()?,
            }),
            other => Err(werr(format!("invalid FeatureEffect tag {}", other))),
        }
    }

    /// Reads an exact-sized `[u8; N]` array without panicking.
    pub fn read_array<const N: usize>(&mut self) -> Result<[u8; N], PortError> {
        let slice = self.read_raw_bytes(N)?;
        let mut out = [0u8; N];
        out.copy_from_slice(slice);
        Ok(out)
    }
}
