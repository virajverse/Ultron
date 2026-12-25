//! Per-Body RFC 2104 HMAC-SHA256 authentication & anti-replay nonce registry (`ultron-runtime`).
//!
//! - Pure `std` + `ultron_contracts::{hmac_sha256, ct_eq_bytes}` — zero external crates!
//! - Backward-compatible: disabled unless at least one body secret is registered or
//!   `require_body_auth` is explicitly enabled.
//! - Rejects missing/bad signatures, spoofed JSON `body_id != X-Ultron-Body-Id`, and
//!   stale/replayed per-body nonces strictly with HTTP `403`.

use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

use ultron_contracts::{ct_eq_bytes, hmac_sha256};

use crate::json::{JsonVal, json_escape, parse_json};

#[derive(Clone, Debug, Default)]
pub struct BodyAuthRegistry {
    secrets: BTreeMap<String, Vec<u8>>,
    last_nonces: BTreeMap<String, u64>,
    require_when_empty: bool,
    nonce_file: Option<PathBuf>,
}

impl BodyAuthRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Attaches a durable nonce ledger file under `data_dir` and loads prior high-water marks
    /// so cold restarts never reset monotonic nonces back to `0` (H1).
    pub fn attach_nonce_store(&mut self, path: PathBuf) -> Result<(), String> {
        if path.exists() {
            let text = fs::read_to_string(&path)
                .map_err(|e| format!("failed to read nonce store '{}': {}", path.display(), e))?;
            if let Ok(JsonVal::Obj(map)) = parse_json(&text) {
                for (bid, v) in map {
                    if let Some(n) = v.as_f64().filter(|x| x.is_finite() && *x >= 0.0) {
                        let cur = self.last_nonces.get(&bid).copied().unwrap_or(0);
                        self.last_nonces.insert(bid, cur.max(n as u64));
                    }
                }
            } else {
                return Err(format!("corrupt nonce store '{}'", path.display()));
            }
        }
        self.nonce_file = Some(path);
        Ok(())
    }

    pub fn persist_nonces(&self) -> Result<(), String> {
        let Some(ref path) = self.nonce_file else {
            return Ok(());
        };
        let entries: Vec<String> = self
            .last_nonces
            .iter()
            .map(|(k, v)| format!("{}:{}", json_escape(k), v))
            .collect();
        let content = format!("{{{}}}", entries.join(","));
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        let mut f = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(&tmp)
            .map_err(|e| format!("create temp nonce file failed: {}", e))?;
        if let Err(e) = f
            .write_all(content.as_bytes())
            .and_then(|_| f.flush())
            .and_then(|_| f.sync_all())
        {
            drop(f);
            let _ = fs::remove_file(&tmp);
            return Err(format!("write temp nonce file failed: {}", e));
        }
        drop(f);
        fs::rename(&tmp, path).map_err(|e| {
            let _ = fs::remove_file(&tmp);
            format!("rename nonce file failed: {}", e)
        })
    }

    pub fn set_require_auth(&mut self, require: bool) {
        self.require_when_empty = require;
    }

    pub fn is_enforced(&self) -> bool {
        self.require_when_empty || !self.secrets.is_empty()
    }

    pub fn registered_count(&self) -> usize {
        self.secrets.len()
    }

    /// Registers or rotates a body's shared secret while preserving its monotonic `last_nonce`.
    pub fn register_secret(&mut self, body_id: &str, secret: Vec<u8>) -> Result<(), String> {
        let trimmed = body_id.trim();
        if trimmed.is_empty() {
            return Err("body_id must be non-empty".to_string());
        }
        if secret.len() < 16 {
            return Err("body secret must be at least 16 bytes".to_string());
        }
        self.secrets.insert(trimmed.to_string(), secret);
        self.last_nonces.entry(trimmed.to_string()).or_insert(0);
        Ok(())
    }

    /// Loads `{"body_id":"<even-hex-secret>", ...}` from `ULTRON_BODY_SECRETS_JSON`.
    pub fn load_from_json_env(&mut self, json_text: &str) -> Result<usize, String> {
        let val = parse_json(json_text)?;
        let Some(obj) = val.as_obj() else {
            return Err("ULTRON_BODY_SECRETS_JSON must be a JSON object".to_string());
        };
        let mut loaded = 0usize;
        for (bid, v) in obj {
            let Some(hex) = v.as_str() else {
                return Err(format!("secret for body '{}' must be a hex string", bid));
            };
            let bytes = decode_hex_bytes(hex)
                .ok_or_else(|| format!("secret for body '{}' is invalid hex", bid))?;
            self.register_secret(bid, bytes)?;
            loaded += 1;
        }
        Ok(loaded)
    }

    /// Verifies `X-Ultron-Body-Id`, `X-Ultron-Nonce`, and `X-Ultron-Signature` against
    /// `HMAC-SHA256(secret, nonce_le || method || "\n" || path || "\n" || body)`.
    /// Also checks that if the JSON request body specifies `body_id`, it matches the header!
    pub fn verify_request(
        &mut self,
        headers: &BTreeMap<String, String>,
        method: &str,
        path: &str,
        body: &str,
    ) -> Result<Option<String>, (u16, String)> {
        if !self.is_enforced() {
            return Ok(None);
        }
        let body_id = headers
            .get("x-ultron-body-id")
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .ok_or_else(|| (403, "missing X-Ultron-Body-Id header".to_string()))?;
        let nonce_str = headers
            .get("x-ultron-nonce")
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .ok_or_else(|| (403, "missing X-Ultron-Nonce header".to_string()))?;
        let sig_hex = headers
            .get("x-ultron-signature")
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .ok_or_else(|| (403, "missing X-Ultron-Signature header".to_string()))?;

        let nonce = nonce_str
            .parse::<u64>()
            .map_err(|_| (403, "invalid X-Ultron-Nonce integer".to_string()))?;
        let sig_bytes = decode_hex_bytes(sig_hex)
            .filter(|b| b.len() == 32)
            .ok_or_else(|| (403, "invalid X-Ultron-Signature hex (expected 32 bytes)".to_string()))?;
        let secret = self
            .secrets
            .get(body_id)
            .ok_or_else(|| (403, format!("unknown authenticated body '{}'", body_id)))?;

        // Block spoofed `body_id` at top level OR nested inside `observations[]` (C3)!
        if !body.trim().is_empty() {
            if let Ok(JsonVal::Obj(map)) = parse_json(body) {
                if let Some(payload_bid) = map.get("body_id").and_then(JsonVal::as_str) {
                    if payload_bid.trim() != body_id {
                        return Err((
                            403,
                            format!(
                                "spoofed body_id '{}' does not match signed header '{}'",
                                payload_bid, body_id
                            ),
                        ));
                    }
                }
                if let Some(obs_arr) = map.get("observations").and_then(JsonVal::as_arr) {
                    for item in obs_arr {
                        if let Some(ob_bid) = item
                            .as_obj()
                            .and_then(|o| o.get("body_id"))
                            .and_then(JsonVal::as_str)
                        {
                            if ob_bid.trim() != body_id {
                                return Err((
                                    403,
                                    format!(
                                        "spoofed nested observations[].body_id '{}' does not match signed header '{}'",
                                        ob_bid, body_id
                                    ),
                                ));
                            }
                        }
                    }
                }
            }
        }

        let last_nonce = self.last_nonces.get(body_id).copied().unwrap_or(0);
        if nonce <= last_nonce {
            return Err((
                403,
                format!("replayed or stale nonce {} <= {}", nonce, last_nonce),
            ));
        }

        let msg = canonical_body_signing_message(nonce, method, path, body.as_bytes());
        let expected = hmac_sha256(secret, &msg);
        if !ct_eq_bytes(&expected, &sig_bytes) {
            return Err((403, "invalid X-Ultron-Signature".to_string()));
        }
        self.last_nonces.insert(body_id.to_string(), nonce);
        if let Err(e) = self.persist_nonces() {
            self.last_nonces.insert(body_id.to_string(), last_nonce);
            return Err((500, format!("failed to persist anti-replay nonce: {}", e)));
        }
        Ok(Some(body_id.to_string()))
    }

    pub fn summary_json(&self) -> String {
        let keys: Vec<String> = self
            .secrets
            .keys()
            .map(|k| {
                let n = self.last_nonces.get(k).copied().unwrap_or(0);
                format!("{{\"body_id\":{},\"last_nonce\":{}}}", json_escape(k), n)
            })
            .collect();
        format!(
            "{{\"enforced\":{},\"registered_bodies\":[{}]}}",
            self.is_enforced(),
            keys.join(",")
        )
    }
}

pub fn canonical_body_signing_message(
    nonce: u64,
    method: &str,
    path: &str,
    body: &[u8],
) -> Vec<u8> {
    let mut msg = Vec::with_capacity(8 + method.len() + path.len() + body.len() + 2);
    msg.extend_from_slice(&nonce.to_le_bytes());
    msg.extend_from_slice(method.as_bytes());
    msg.push(b'\n');
    msg.extend_from_slice(path.as_bytes());
    msg.push(b'\n');
    msg.extend_from_slice(body);
    msg
}

pub fn decode_hex_bytes(hex: &str) -> Option<Vec<u8>> {
    let b = hex.as_bytes();
    if b.len() % 2 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(b.len() / 2);
    for i in (0..b.len()).step_by(2) {
        let s = std::str::from_utf8(&b[i..i + 2]).ok()?;
        out.push(u8::from_str_radix(s, 16).ok()?);
    }
    Some(out)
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
