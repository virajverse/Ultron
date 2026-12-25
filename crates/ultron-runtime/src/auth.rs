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

const MAX_ACTIVE_KEYS_PER_BODY: usize = 2;

#[derive(Clone, Debug, Default)]
pub struct BodyAuthRegistry {
    /// Per-body active `(kid, secret)` pairs, newest first, capped at 2 for dual-key rotation grace.
    keys: BTreeMap<String, Vec<(String, Vec<u8>)>>,
    last_nonces: BTreeMap<String, u64>,
    /// 64-bit sliding window bitmap tracking seen nonces in `[high_water - 63, high_water]`
    /// so concurrent `heartbeat` / `intents/wait` / `observe` threads never falsely 403 on
    /// socket scheduling reorder while ANY replay is strictly rejected!
    nonce_windows: BTreeMap<String, u64>,
    require_when_empty: bool,
    nonce_file: Option<PathBuf>,
    state_file: Option<PathBuf>,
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
                    let n = match v {
                        JsonVal::Str(s) => s
                            .parse::<u64>()
                            .map_err(|_| format!("corrupt nonce value for '{}' in '{}'", bid, path.display()))?,
                        _ => {
                            return Err(format!(
                                "invalid non-string nonce value for '{}' in '{}'",
                                bid,
                                path.display()
                            ));
                        }
                    };
                    let cur = self.last_nonces.get(&bid).copied().unwrap_or(0);
                    self.last_nonces.insert(bid.clone(), cur.max(n));
                    // Cold restart fail-closed: treat all nonces <= persisted high-water mark as seen!
                    self.nonce_windows.insert(bid, u64::MAX);
                }
            } else {
                return Err(format!("corrupt nonce store '{}'", path.display()));
            }
        }
        self.nonce_file = Some(path);
        Ok(())
    }

    /// Attaches a durable auth-state ledger persisting `require_when_empty` + registered `(kid, secret)`
    /// keys across cold restarts so revoking the final body stays fail-closed after restart.
    pub fn attach_state_store(&mut self, path: PathBuf) -> Result<(), String> {
        if path.exists() {
            let text = fs::read_to_string(&path)
                .map_err(|e| format!("failed to read auth state '{}': {}", path.display(), e))?;
            let val = parse_json(&text)
                .map_err(|e| format!("corrupt auth state '{}': {}", path.display(), e))?;
            let obj = val
                .as_obj()
                .ok_or_else(|| format!("auth state '{}' must be JSON object", path.display()))?;
            if let Some(req) = obj.get("require_when_empty").and_then(JsonVal::as_bool) {
                self.require_when_empty = self.require_when_empty || req;
            }
            if let Some(kmap) = obj.get("keys").and_then(JsonVal::as_obj) {
                for (bid, arr_val) in kmap {
                    let arr = arr_val.as_arr().ok_or_else(|| {
                        format!("auth state keys for '{}' must be an array", bid)
                    })?;
                    let mut ring = Vec::new();
                    for entry in arr {
                        let eo = entry.as_obj().ok_or_else(|| {
                            format!("auth state key entry for '{}' must be an object", bid)
                        })?;
                        let kid = eo
                            .get("kid")
                            .and_then(JsonVal::as_str)
                            .map(str::trim)
                            .filter(|s| !s.is_empty())
                            .ok_or_else(|| format!("auth state missing kid for '{}'", bid))?;
                        let hex = eo
                            .get("secret_hex")
                            .and_then(JsonVal::as_str)
                            .ok_or_else(|| format!("auth state missing secret_hex for '{}'", bid))?;
                        let bytes = decode_hex_bytes(hex)
                            .filter(|b| b.len() >= 16)
                            .ok_or_else(|| format!("auth state corrupt secret_hex for '{}'", bid))?;
                        ring.push((kid.to_string(), bytes));
                    }
                    if !ring.is_empty() {
                        ring.truncate(MAX_ACTIVE_KEYS_PER_BODY);
                        self.keys.insert(bid.clone(), ring);
                    }
                }
            }
        }
        self.state_file = Some(path);
        Ok(())
    }

    pub fn persist_state(&self) -> Result<(), String> {
        let Some(ref path) = self.state_file else {
            return Ok(());
        };
        let bodies: Vec<String> = self
            .keys
            .iter()
            .map(|(bid, ring)| {
                let items: Vec<String> = ring
                    .iter()
                    .map(|(kid, sec)| {
                        format!(
                            "{{\"kid\":{},\"secret_hex\":{}}}",
                            json_escape(kid),
                            json_escape(&encode_hex_lower(sec))
                        )
                    })
                    .collect();
                format!("{}:[{}]", json_escape(bid), items.join(","))
            })
            .collect();
        let content = format!(
            "{{\"require_when_empty\":{},\"keys\":{{{}}}}}",
            self.require_when_empty,
            bodies.join(",")
        );
        let tmp = path.with_extension(format!(
            "{}.{}.tmp",
            std::process::id(),
            next_auth_tmp_seq()
        ));
        let mut f = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(&tmp)
            .map_err(|e| format!("create temp auth state failed: {}", e))?;
        if let Err(e) = f
            .write_all(content.as_bytes())
            .and_then(|_| f.flush())
            .and_then(|_| f.sync_all())
        {
            drop(f);
            let _ = fs::remove_file(&tmp);
            return Err(format!("write temp auth state failed: {}", e));
        }
        drop(f);
        fs::rename(&tmp, path).map_err(|e| {
            let _ = fs::remove_file(&tmp);
            format!("rename auth state failed: {}", e)
        })
    }

    pub fn persist_nonces(&self) -> Result<(), String> {
        let Some(ref path) = self.nonce_file else {
            return Ok(());
        };
        let entries: Vec<String> = self
            .last_nonces
            .iter()
            .map(|(k, v)| format!("{}:{}", json_escape(k), json_escape(&v.to_string())))
            .collect();
        let content = format!("{{{}}}", entries.join(","));
        let tmp = path.with_extension(format!(
            "{}.{}.tmp",
            std::process::id(),
            next_auth_tmp_seq()
        ));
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
        // Fail-closed latch: once auth enforcement is turned on, never silently unlatch it to false!
        let next = self.require_when_empty || require;
        let changed = next && !self.require_when_empty;
        self.require_when_empty = next;
        if changed && self.state_file.is_some() {
            let _ = self.persist_state();
        }
    }

    pub fn is_enforced(&self) -> bool {
        self.require_when_empty || !self.keys.is_empty()
    }

    pub fn registered_count(&self) -> usize {
        self.keys.len()
    }

    /// Registers or rotates a body's default shared secret while preserving its monotonic `last_nonce`.
    pub fn register_secret(&mut self, body_id: &str, secret: Vec<u8>) -> Result<(), String> {
        self.register_secret_with_kid(body_id, "default", secret)
    }

    /// Registers or rotates a keyed shared secret (`kid`) for a body, retaining up to 2 active keys
    /// so zero-downtime dual-key rotation works seamlessly.
    pub fn register_secret_with_kid(
        &mut self,
        body_id: &str,
        kid: &str,
        secret: Vec<u8>,
    ) -> Result<(), String> {
        let trimmed = body_id.trim();
        if trimmed.is_empty() {
            return Err("body_id must be non-empty".to_string());
        }
        let kid_trimmed = kid.trim();
        if kid_trimmed.is_empty() {
            return Err("kid must be non-empty".to_string());
        }
        if secret.len() < 16 {
            return Err("body secret must be at least 16 bytes".to_string());
        }
        let prev_ring = self.keys.get(trimmed).cloned();
        let prev_had_nonce = self.last_nonces.contains_key(trimmed);
        let ring = self.keys.entry(trimmed.to_string()).or_default();
        ring.retain(|(existing_kid, _)| existing_kid != kid_trimmed);
        ring.insert(0, (kid_trimmed.to_string(), secret));
        if ring.len() > MAX_ACTIVE_KEYS_PER_BODY {
            ring.truncate(MAX_ACTIVE_KEYS_PER_BODY);
        }
        self.last_nonces.entry(trimmed.to_string()).or_insert(0);
        if let Err(e) = self.persist_state() {
            match prev_ring {
                Some(old) => {
                    self.keys.insert(trimmed.to_string(), old);
                }
                None => {
                    self.keys.remove(trimmed);
                }
            }
            if !prev_had_nonce {
                self.last_nonces.remove(trimmed);
            }
            return Err(format!("failed to persist registered body key: {}", e));
        }
        Ok(())
    }

    /// Immediately revokes all active credentials for `body_id`.
    /// Keeps auth enforcement latched on so revoking the final body never fails open.
    pub fn revoke_body(&mut self, body_id: &str) -> Result<bool, String> {
        let trimmed = body_id.trim();
        let Some(prev_ring) = self.keys.remove(trimmed) else {
            return Ok(false);
        };
        let prev_req = self.require_when_empty;
        self.require_when_empty = true;
        if let Err(e) = self.persist_state() {
            self.keys.insert(trimmed.to_string(), prev_ring);
            self.require_when_empty = prev_req;
            return Err(format!("failed to persist revocation for '{}': {}", trimmed, e));
        }
        Ok(true)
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
        let key_ring = self
            .keys
            .get(body_id)
            .filter(|ring| !ring.is_empty())
            .ok_or_else(|| (403, format!("unknown authenticated body '{}'", body_id)))?;
        let req_kid = headers
            .get("x-ultron-key-id")
            .map(|s| s.trim())
            .filter(|s| !s.is_empty());

        // Block spoofed `body_id` (exact untrimmed match — prevents `"cam1 "` bypass!) at top level or nested.
        if !body.trim().is_empty() {
            if let Ok(JsonVal::Obj(map)) = parse_json(body) {
                if let Some(payload_bid) = map.get("body_id").and_then(JsonVal::as_str) {
                    if payload_bid != body_id {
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
                            if ob_bid != body_id {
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

        // Verify HMAC FIRST (`AUD-R10`) so unauthenticated callers never probe `last_nonce` window!
        let msg = canonical_body_signing_message(nonce, method, path, body.as_bytes());
        let valid_sig = match req_kid {
            Some(target_kid) => {
                let mut matched = false;
                for (kid, secret) in key_ring {
                    if kid == target_kid {
                        let expected = hmac_sha256(secret, &msg);
                        if ct_eq_bytes(&expected, &sig_bytes) {
                            matched = true;
                        }
                    }
                }
                matched
            }
            None => {
                let mut matched = false;
                for (_kid, secret) in key_ring {
                    let expected = hmac_sha256(secret, &msg);
                    if ct_eq_bytes(&expected, &sig_bytes) {
                        matched = true;
                    }
                }
                matched
            }
        };
        if !valid_sig {
            return Err((403, "invalid X-Ultron-Signature".to_string()));
        }

        let last_nonce = self.last_nonces.get(body_id).copied().unwrap_or(0);
        let prev_win = self.nonce_windows.get(body_id).copied().unwrap_or(0);
        if nonce == 0 || nonce == u64::MAX {
            return Err((403, "invalid nonce (0 or u64::MAX reserved)".to_string()));
        }
        let next_last;
        let next_win;
        if nonce > last_nonce {
            let shift = nonce - last_nonce;
            next_win = if shift >= 64 {
                1u64
            } else {
                (prev_win << shift) | 1u64
            };
            next_last = nonce;
        } else {
            let delta = last_nonce - nonce;
            if delta >= 64 {
                return Err((
                    403,
                    format!("stale nonce {} outside 64-window below {}", nonce, last_nonce),
                ));
            }
            let mask = 1u64 << delta;
            if (prev_win & mask) != 0 {
                return Err((403, format!("replayed nonce {}", nonce)));
            }
            next_win = prev_win | mask;
            next_last = last_nonce;
        }
        self.last_nonces.insert(body_id.to_string(), next_last);
        self.nonce_windows.insert(body_id.to_string(), next_win);
        if let Err(e) = self.persist_nonces() {
            self.last_nonces.insert(body_id.to_string(), last_nonce);
            self.nonce_windows.insert(body_id.to_string(), prev_win);
            return Err((500, format!("failed to persist anti-replay nonce: {}", e)));
        }
        Ok(Some(body_id.to_string()))
    }

    pub fn summary_json(&self) -> String {
        let keys: Vec<String> = self
            .keys
            .iter()
            .map(|(k, ring)| {
                let n = self.last_nonces.get(k).copied().unwrap_or(0);
                let kids: Vec<String> = ring.iter().map(|(kid, _)| json_escape(kid)).collect();
                format!(
                    "{{\"body_id\":{},\"last_nonce\":{},\"active_kids\":[{}]}}",
                    json_escape(k),
                    n,
                    kids.join(",")
                )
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

fn next_auth_tmp_seq() -> u64 {
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}
