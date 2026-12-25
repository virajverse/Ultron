//! Castagnoli CRC-32C + `ULTF` versioned binary framing header + `TensorDescriptor` +
//! pre-decode JPEG/frame/rate DoS guards (`docs/07 §3.1–3.2`).

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::json::{JsonVal, json_escape, parse_json, reject_unknown_fields};

pub const ULTF_MAGIC: [u8; 4] = *b"ULTF";
pub const ULTF_PROTO_VER: u16 = 1;
pub const ULTF_HEADER_BYTES: usize = 38;

pub const MAX_IMAGE_PAYLOAD_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_AUDIO_PAYLOAD_BYTES: usize = 256 * 1024;
pub const MAX_JSON_PAYLOAD_BYTES: usize = 1024 * 1024;
pub const MAX_TENSOR_PAYLOAD_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_JPEG_DIMENSION: u32 = 8192;
pub const MAX_JPEG_PIXELS: u64 = 16_777_216; // 16 MP decompression-bomb ceiling

/// Fast 256-entry Castagnoli CRC-32C lookup table (polynomial `0x82F63B78`, matching `ultron-store`).
const fn build_crc32c_table() -> [u32; 256] {
    let mut tbl = [0u32; 256];
    let mut i = 0usize;
    while i < 256 {
        let mut crc = i as u32;
        let mut b = 0;
        while b < 8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ 0x82F6_3B78;
            } else {
                crc >>= 1;
            }
            b += 1;
        }
        tbl[i] = crc;
        i += 1;
    }
    tbl
}

const CRC32C_TABLE: [u32; 256] = build_crc32c_table();

pub fn crc32c(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &b in data {
        crc = CRC32C_TABLE[((crc ^ b as u32) & 0xFF) as usize] ^ (crc >> 8);
    }
    !crc
}

pub fn now_unix_ns() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos().min(u64::MAX as u128) as u64)
        .unwrap_or(0)
}

pub fn now_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis().min(u64::MAX as u128) as u64)
        .unwrap_or(0)
}

pub fn encode_hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = ultron_contracts::Sha256::new();
    h.update(bytes);
    encode_hex_lower(&h.finalize())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum MsgType {
    ScreenJpeg = 0x0001,
    PcmAudio = 0x0002,
    CameraJpeg = 0x0003,
    DepthMap = 0x0004,
    JsonControl = 0x0005,
    TensorBlob = 0x0006,
    EventBatch = 0x0007,
}

impl MsgType {
    pub fn from_u16(raw: u16) -> Option<Self> {
        match raw {
            0x0001 => Some(Self::ScreenJpeg),
            0x0002 => Some(Self::PcmAudio),
            0x0003 => Some(Self::CameraJpeg),
            0x0004 => Some(Self::DepthMap),
            0x0005 => Some(Self::JsonControl),
            0x0006 => Some(Self::TensorBlob),
            0x0007 => Some(Self::EventBatch),
            _ => None,
        }
    }

    pub fn max_payload_bytes(self) -> usize {
        match self {
            Self::ScreenJpeg | Self::CameraJpeg | Self::DepthMap => MAX_IMAGE_PAYLOAD_BYTES,
            Self::PcmAudio => MAX_AUDIO_PAYLOAD_BYTES,
            Self::JsonControl => MAX_JSON_PAYLOAD_BYTES,
            Self::TensorBlob | Self::EventBatch => MAX_TENSOR_PAYLOAD_BYTES,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UltfHeader {
    pub proto_ver: u16,
    pub msg_type: MsgType,
    pub flags: u16,
    pub stream_id: u32,
    pub body_seq: u64,
    pub capture_unix_ns: u64,
    pub payload_len: u32,
}

pub fn encode_ultf_frame(
    msg_type: MsgType,
    flags: u16,
    stream_id: u32,
    body_seq: u64,
    capture_unix_ns: u64,
    payload: &[u8],
) -> Result<Vec<u8>, String> {
    if payload.len() > msg_type.max_payload_bytes() {
        return Err(format!(
            "payload len {} exceeds {:?} cap {}",
            payload.len(),
            msg_type,
            msg_type.max_payload_bytes()
        ));
    }
    let mut out = Vec::with_capacity(ULTF_HEADER_BYTES + payload.len());
    out.extend_from_slice(&ULTF_MAGIC);
    out.extend_from_slice(&ULTF_PROTO_VER.to_le_bytes());
    out.extend_from_slice(&(msg_type as u16).to_le_bytes());
    out.extend_from_slice(&flags.to_le_bytes());
    out.extend_from_slice(&stream_id.to_le_bytes());
    out.extend_from_slice(&body_seq.to_le_bytes());
    out.extend_from_slice(&capture_unix_ns.to_le_bytes());
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    let crc = crc32c(&out[..34]);
    out.extend_from_slice(&crc.to_le_bytes());
    out.extend_from_slice(payload);
    Ok(out)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecodedUltfFrame {
    pub header: UltfHeader,
    pub payload: Vec<u8>,
}

/// Decodes a `ULTF` binary frame strictly validating magic, version, `msg_type`, `header_crc32c`,
/// and pre-decode payload bounds (plus optional JPEG SOF header dimension guard!).
pub fn decode_ultf_frame(frame: &[u8]) -> Result<DecodedUltfFrame, String> {
    if frame.len() < ULTF_HEADER_BYTES {
        return Err(format!(
            "truncated ULTF frame ({} < {})",
            frame.len(),
            ULTF_HEADER_BYTES
        ));
    }
    if frame[0..4] != ULTF_MAGIC {
        return Err("invalid ULTF magic".to_string());
    }
    let expected_crc = u32::from_le_bytes(frame[34..38].try_into().unwrap());
    let actual_crc = crc32c(&frame[0..34]);
    if actual_crc != expected_crc {
        return Err(format!(
            "ULTF header CRC mismatch (got 0x{:08x}, expected 0x{:08x})",
            actual_crc, expected_crc
        ));
    }
    let proto_ver = u16::from_le_bytes(frame[4..6].try_into().unwrap());
    if proto_ver != ULTF_PROTO_VER {
        return Err(format!("unsupported ULTF proto_ver {}", proto_ver));
    }
    let raw_type = u16::from_le_bytes(frame[6..8].try_into().unwrap());
    let msg_type = MsgType::from_u16(raw_type)
        .ok_or_else(|| format!("unknown/reserved ULTF msg_type 0x{:04x}", raw_type))?;
    let flags = u16::from_le_bytes(frame[8..10].try_into().unwrap());
    let stream_id = u32::from_le_bytes(frame[10..14].try_into().unwrap());
    let body_seq = u64::from_le_bytes(frame[14..22].try_into().unwrap());
    let capture_unix_ns = u64::from_le_bytes(frame[22..30].try_into().unwrap());
    let payload_len = u32::from_le_bytes(frame[30..34].try_into().unwrap());
    if (payload_len as usize) > msg_type.max_payload_bytes() {
        return Err(format!(
            "ULTF payload_len {} exceeds {:?} cap {}",
            payload_len,
            msg_type,
            msg_type.max_payload_bytes()
        ));
    }
    let total = ULTF_HEADER_BYTES
        .checked_add(payload_len as usize)
        .ok_or_else(|| "ULTF frame length overflow".to_string())?;
    if frame.len() != total {
        return Err(format!(
            "ULTF frame length mismatch ({} != expected {})",
            frame.len(),
            total
        ));
    }
    let payload = frame[ULTF_HEADER_BYTES..total].to_vec();
    match msg_type {
        MsgType::ScreenJpeg | MsgType::CameraJpeg => {
            validate_jpeg_pre_decode(&payload)?;
        }
        MsgType::PcmAudio if payload.len() % 2 != 0 => {
            return Err("PCM i16 payload must have even byte count".to_string());
        }
        MsgType::JsonControl => {
            let txt = std::str::from_utf8(&payload)
                .map_err(|_| "JsonControl payload is not valid UTF-8".to_string())?;
            let _ = parse_json(txt)?;
        }
        _ => {}
    }
    Ok(DecodedUltfFrame {
        header: UltfHeader {
            proto_ver,
            msg_type,
            flags,
            stream_id,
            body_seq,
            capture_unix_ns,
            payload_len,
        },
        payload,
    })
}

/// Inspects JPEG SOF marker dimensions *before* invoking any image decoder to block
/// decompression bombs (e.g., 20 KB JPEG expanding to 300 MB bitmap!).
pub fn validate_jpeg_pre_decode(bytes: &[u8]) -> Result<(u32, u32), String> {
    if bytes.len() < 4 || bytes[0] != 0xFF || bytes[1] != 0xD8 {
        return Err("missing JPEG SOI marker".to_string());
    }
    if bytes.len() > MAX_IMAGE_PAYLOAD_BYTES {
        return Err(format!("JPEG size {} exceeds cap", bytes.len()));
    }
    let mut i = 2usize;
    while i + 3 < bytes.len() {
        if bytes[i] != 0xFF {
            return Err(format!("invalid JPEG marker prefix at {}", i));
        }
        while i < bytes.len() && bytes[i] == 0xFF {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let marker = bytes[i];
        i += 1;
        if marker == 0xD9 || marker == 0xDA {
            break; // EOI or SOS reached without SOF
        }
        if marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
            continue; // standalone markers
        }
        if i + 1 >= bytes.len() {
            return Err("truncated JPEG segment length".to_string());
        }
        let seg_len = u16::from_be_bytes([bytes[i], bytes[i + 1]]) as usize;
        if seg_len < 2 || i + seg_len > bytes.len() {
            return Err("invalid JPEG segment length".to_string());
        }
        // SOF0..SOF3, SOF5..SOF7, SOF9..SOF11, SOF13..SOF15
        let is_sof = matches!(
            marker,
            0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF
        );
        if is_sof {
            if seg_len < 7 {
                return Err("truncated JPEG SOF header".to_string());
            }
            let h = u16::from_be_bytes([bytes[i + 3], bytes[i + 4]]) as u32;
            let w = u16::from_be_bytes([bytes[i + 5], bytes[i + 6]]) as u32;
            if w == 0 || h == 0 || w > MAX_JPEG_DIMENSION || h > MAX_JPEG_DIMENSION {
                return Err(format!("JPEG dimensions {}x{} rejected", w, h));
            }
            if (w as u64) * (h as u64) > MAX_JPEG_PIXELS {
                return Err(format!(
                    "JPEG pixel count {}x{} exceeds {} MP decompression bomb guard",
                    w,
                    h,
                    MAX_JPEG_PIXELS / 1_000_000
                ));
            }
            return Ok((w, h));
        }
        i += seg_len;
    }
    Err("JPEG SOF dimension header not found".to_string())
}

/// Validates RFC 6455 client-to-server WebSocket frame header (MUST be masked, valid opcode,
/// RSV=0, non-fragmented control frames <= 125 bytes, minimal length encoding).
pub fn validate_ws_client_frame_header(header: &[u8]) -> Result<(u8, u64, bool), String> {
    if header.len() < 2 {
        return Err("truncated WS frame header".to_string());
    }
    let fin = (header[0] & 0x80) != 0;
    let rsv = header[0] & 0x70;
    if rsv != 0 {
        return Err("RFC 6455 violation: non-zero RSV bits without extension".to_string());
    }
    let opcode = header[0] & 0x0F;
    if !matches!(opcode, 0x0 | 0x1 | 0x2 | 0x8 | 0x9 | 0xA) {
        return Err(format!("RFC 6455 violation: reserved opcode 0x{:x}", opcode));
    }
    let masked = (header[1] & 0x80) != 0;
    if !masked {
        return Err("RFC 6455 violation: unmasked client WebSocket frame rejected".to_string());
    }
    let len7 = header[1] & 0x7F;
    let is_control = opcode >= 0x8;
    if is_control && (!fin || len7 > 125) {
        return Err("RFC 6455 violation: fragmented or oversize control frame".to_string());
    }
    let payload_len = if len7 <= 125 {
        len7 as u64
    } else if len7 == 126 {
        if header.len() < 4 {
            return Err("truncated WS 16-bit length".to_string());
        }
        let v = u16::from_be_bytes([header[2], header[3]]) as u64;
        if v < 126 {
            return Err("RFC 6455 violation: non-minimal 16-bit length".to_string());
        }
        v
    } else {
        if header.len() < 10 {
            return Err("truncated WS 64-bit length".to_string());
        }
        let v = u64::from_be_bytes(header[2..10].try_into().unwrap());
        if v < 65536 {
            return Err("RFC 6455 violation: non-minimal 64-bit length".to_string());
        }
        v
    };
    if payload_len > (MAX_TENSOR_PAYLOAD_BYTES as u64) {
        return Err(format!("WS frame length {} exceeds DoS cap", payload_len));
    }
    Ok((opcode, payload_len, masked))
}

/// Self-describing tensor metadata for future unknown senses (DVS, LiDAR, tactile, EEG/BCI).
#[derive(Clone, Debug, PartialEq)]
pub struct TensorDescriptor {
    pub schema_ver: u16,
    pub sense_kind: String,
    pub dtype: String,
    pub shape: Vec<u32>,
    pub unit: String,
    pub frame_id: String,
    pub encoding: String,
    pub stats_summary: BTreeMap<String, f64>,
    pub blob_ref: Option<String>,
}

impl TensorDescriptor {
    pub fn validate(&self) -> Result<(), String> {
        if self.sense_kind.trim().is_empty() {
            return Err("sense_kind must be non-empty".to_string());
        }
        if !matches!(self.dtype.as_str(), "f16" | "f32" | "i16" | "u8" | "bool") {
            return Err(format!("unsupported tensor dtype '{}'", self.dtype));
        }
        if self.shape.is_empty() || self.shape.iter().any(|&d| d == 0) {
            return Err("tensor shape must be non-empty with positive dimensions".to_string());
        }
        if self.frame_id.trim().is_empty() {
            return Err("frame_id must be non-empty".to_string());
        }
        Ok(())
    }

    pub fn to_json(&self) -> String {
        let shape_s: Vec<String> = self.shape.iter().map(|d| d.to_string()).collect();
        let stats_s: Vec<String> = self
            .stats_summary
            .iter()
            .filter(|(_, v)| v.is_finite())
            .map(|(k, v)| format!("{}:{}", json_escape(k), v))
            .collect();
        format!(
            "{{\"schema_ver\":{},\"sense_kind\":{},\"dtype\":{},\"shape\":[{}],\"unit\":{},\"frame_id\":{},\"encoding\":{},\"stats_summary\":{{{}}},\"blob_ref\":{}}}",
            self.schema_ver,
            json_escape(&self.sense_kind),
            json_escape(&self.dtype),
            shape_s.join(","),
            json_escape(&self.unit),
            json_escape(&self.frame_id),
            json_escape(&self.encoding),
            stats_s.join(","),
            self.blob_ref
                .as_deref()
                .map(json_escape)
                .unwrap_or_else(|| "null".to_string()),
        )
    }

    pub fn from_json(text: &str) -> Result<Self, String> {
        let v = parse_json(text)?;
        let o = v.as_obj().ok_or("TensorDescriptor must be object")?;
        reject_unknown_fields(
            o,
            &[
                "schema_ver",
                "sense_kind",
                "dtype",
                "shape",
                "unit",
                "frame_id",
                "encoding",
                "stats_summary",
                "blob_ref",
            ],
            "TensorDescriptor",
        )?;
        let shape_arr = o
            .get("shape")
            .and_then(JsonVal::as_arr)
            .ok_or("missing shape")?;
        let mut shape = Vec::with_capacity(shape_arr.len());
        for d in shape_arr {
            shape.push(d.as_u64().ok_or("shape dim must be u32")? as u32);
        }
        let mut stats_summary = BTreeMap::new();
        if let Some(so) = o.get("stats_summary").and_then(JsonVal::as_obj) {
            for (k, val) in so {
                stats_summary.insert(k.clone(), val.as_f64().ok_or("stat must be finite number")?);
            }
        }
        let td = Self {
            schema_ver: o.get("schema_ver").and_then(JsonVal::as_u64).unwrap_or(1) as u16,
            sense_kind: o
                .get("sense_kind")
                .and_then(JsonVal::as_str)
                .ok_or("missing sense_kind")?
                .to_string(),
            dtype: o
                .get("dtype")
                .and_then(JsonVal::as_str)
                .ok_or("missing dtype")?
                .to_string(),
            shape,
            unit: o
                .get("unit")
                .and_then(JsonVal::as_str)
                .unwrap_or("unitless")
                .to_string(),
            frame_id: o
                .get("frame_id")
                .and_then(JsonVal::as_str)
                .ok_or("missing frame_id")?
                .to_string(),
            encoding: o
                .get("encoding")
                .and_then(JsonVal::as_str)
                .unwrap_or("raw_le")
                .to_string(),
            stats_summary,
            blob_ref: o
                .get("blob_ref")
                .and_then(JsonVal::as_str)
                .map(|s| s.to_string()),
        };
        td.validate()?;
        Ok(td)
    }
}
