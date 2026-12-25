//! Pluggable `ConnectorTransport` trait + `HttpJsonV1Transport` (pure `std` HTTP/1.1 client
//! with `endpoint_urls[]` failover, `Bearer` token, and RFC 2104 HMAC-SHA256 + `kid` signing
//! matching `ultron-runtime`'s exact `auth.rs` contract!).

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use ultron_contracts::hmac_sha256;

use crate::wire::encode_hex_lower;

const MAX_HTTP_RESPONSE_BYTES: usize = 4 * 1024 * 1024;

#[derive(Clone, Debug)]
pub struct TransportResponse {
    pub status: u16,
    pub body: String,
    pub endpoint_used: String,
}

pub trait ConnectorTransport: Send + Sync {
    fn post_json(&self, path: &str, body: &str) -> Result<TransportResponse, String>;
    fn get(&self, path_and_query: &str, read_timeout: Duration) -> Result<TransportResponse, String>;
}

#[derive(Clone, Debug)]
pub struct HttpAuthConfig {
    pub bearer_token: Option<String>,
    pub body_id: String,
    pub key_id: Option<String>,
    pub hmac_secret: Option<Vec<u8>>,
}

/// Pure-`std` HTTP/1.1 transport with ordered shard/failover URLs (`1 -> 100k+` scale path!).
pub struct HttpJsonV1Transport {
    /// Host:port endpoints (e.g. `["127.0.0.1:7979"]` or `["http://shard1:7979", ...]`).
    endpoints: Vec<String>,
    auth: Option<HttpAuthConfig>,
    nonce: AtomicU64,
    /// Serializes signed nonce allocation + TCP send so concurrent callers never arrive out of order.
    nonce_send_lock: Mutex<()>,
    connect_timeout: Duration,
    read_timeout: Duration,
}

impl HttpJsonV1Transport {
    pub fn new(
        endpoints: Vec<String>,
        auth: Option<HttpAuthConfig>,
        initial_nonce: u64,
    ) -> Result<Self, String> {
        if endpoints.is_empty() {
            return Err("HttpJsonV1Transport requires at least one endpoint".to_string());
        }
        let mut normalized = Vec::with_capacity(endpoints.len());
        for e in endpoints {
            let t = e.trim();
            let t_lc = t.to_ascii_lowercase();
            if t_lc.starts_with("https://") {
                return Err(
                    "HTTPS/TLS is not supported in zero-dep HttpJsonV1Transport; use a TLS gateway"
                        .to_string(),
                );
            }
            let stripped = if let Some(rest) = t.strip_prefix("http://").or_else(|| {
                if t_lc.starts_with("http://") { Some(&t[7..]) } else { None }
            }) {
                rest
            } else if t_lc.contains("://") {
                return Err(format!("unsupported URL scheme in endpoint '{}'", t));
            } else {
                t
            };
            let clean = stripped.trim_end_matches('/').to_string();
            if clean.bytes().any(|b| b == b'\r' || b == b'\n' || b < 0x20) {
                return Err(format!("endpoint contains control characters: '{}'", clean));
            }
            if !clean.is_empty() {
                normalized.push(clean);
            }
        }
        if normalized.is_empty() {
            return Err("all endpoints were empty".to_string());
        }
        Ok(Self {
            endpoints: normalized,
            auth,
            nonce: AtomicU64::new(initial_nonce),
            nonce_send_lock: Mutex::new(()),
            connect_timeout: Duration::from_secs(3),
            read_timeout: Duration::from_secs(6),
        })
    }

    pub fn current_nonce(&self) -> u64 {
        self.nonce.load(Ordering::Acquire)
    }

    pub fn set_hmac_key(&mut self, kid: Option<String>, secret: Vec<u8>) {
        if let Some(ref mut a) = self.auth {
            a.key_id = kid;
            a.hmac_secret = Some(secret);
        }
    }

    fn sign_headers(&self, method: &str, raw_path: &str, body: &str) -> Vec<(String, String)> {
        let mut hdrs = Vec::new();
        let Some(ref auth) = self.auth else {
            return hdrs;
        };
        if let Some(ref tok) = auth.bearer_token {
            hdrs.push(("Authorization".to_string(), format!("Bearer {}", tok)));
        }
        if let Some(ref secret) = auth.hmac_secret {
            let n = self.nonce.fetch_add(1, Ordering::AcqRel) + 1;
            let mut msg = Vec::with_capacity(8 + method.len() + raw_path.len() + body.len() + 2);
            msg.extend_from_slice(&n.to_le_bytes());
            msg.extend_from_slice(method.as_bytes());
            msg.push(b'\n');
            msg.extend_from_slice(raw_path.as_bytes());
            msg.push(b'\n');
            msg.extend_from_slice(body.as_bytes());
            let sig = hmac_sha256(secret, &msg);
            hdrs.push(("X-Ultron-Body-Id".to_string(), auth.body_id.clone()));
            hdrs.push(("X-Ultron-Nonce".to_string(), n.to_string()));
            hdrs.push(("X-Ultron-Signature".to_string(), encode_hex_lower(&sig)));
            if let Some(ref kid) = auth.key_id {
                hdrs.push(("X-Ultron-Key-Id".to_string(), kid.clone()));
            }
        }
        hdrs
    }

    fn send_once(
        &self,
        endpoint: &str,
        method: &str,
        raw_path: &str,
        body: &str,
        read_timeout: Duration,
    ) -> Result<TransportResponse, (bool, String)> {
        if raw_path.contains('\r') || raw_path.contains('\n') || !raw_path.starts_with('/') {
            return Err((false, format!("invalid HTTP raw_path '{}'", raw_path)));
        }
        let addr: SocketAddr = endpoint
            .to_socket_addrs()
            .map_err(|e| (false, format!("resolve '{}' failed: {}", endpoint, e)))?
            .next()
            .ok_or_else(|| (false, format!("no address resolved for '{}'", endpoint)))?;
        let mut stream = TcpStream::connect_timeout(&addr, self.connect_timeout)
            .map_err(|e| (false, format!("connect '{}' failed: {}", endpoint, e)))?;
        let _ = stream.set_read_timeout(Some(read_timeout));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));

        let _nonce_guard = if self
            .auth
            .as_ref()
            .is_some_and(|a| a.hmac_secret.is_some())
        {
            Some(
                self.nonce_send_lock
                    .lock()
                    .map_err(|_| (false, "nonce_send_lock poisoned".to_string()))?,
            )
        } else {
            None
        };
        let mut extra = String::new();
        for (k, v) in self.sign_headers(method, raw_path, body) {
            if k.bytes().any(|b| b == b'\r' || b == b'\n' || b < 0x20)
                || v.bytes().any(|b| b == b'\r' || b == b'\n' || b < 0x20)
            {
                return Err((false, format!("header '{}' contains control characters", k)));
            }
            extra.push_str(&format!("{}: {}\r\n", k, v));
        }
        let req = format!(
            "{} {} HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n{}Connection: close\r\n\r\n{}",
            method,
            raw_path,
            endpoint,
            body.len(),
            extra,
            body
        );
        stream
            .write_all(req.as_bytes())
            .map_err(|e| (true, format!("write '{}' failed: {}", endpoint, e)))?;
        drop(_nonce_guard);

        let mut raw = Vec::new();
        stream
            .take((MAX_HTTP_RESPONSE_BYTES + 1) as u64)
            .read_to_end(&mut raw)
            .map_err(|e| (true, format!("read '{}' failed: {}", endpoint, e)))?;
        if raw.len() > MAX_HTTP_RESPONSE_BYTES {
            return Err((true, "HTTP response exceeded MAX_HTTP_RESPONSE_BYTES".to_string()));
        }
        let text =
            String::from_utf8(raw).map_err(|_| (true, "invalid UTF-8 HTTP response".to_string()))?;
        let (head, payload) = text
            .split_once("\r\n\r\n")
            .ok_or_else(|| (true, "malformed HTTP response".to_string()))?;
        let lower_head = head.to_ascii_lowercase();
        if lower_head.contains("transfer-encoding: chunked") {
            return Err((true, "chunked HTTP response unsupported".to_string()));
        }
        let status = head
            .lines()
            .next()
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|s| s.parse::<u16>().ok())
            .ok_or_else(|| (true, "invalid HTTP status line".to_string()))?;
        Ok(TransportResponse {
            status,
            body: payload.to_string(),
            endpoint_used: endpoint.to_string(),
        })
    }

    fn send_with_failover(
        &self,
        method: &str,
        raw_path: &str,
        body: &str,
        read_timeout: Duration,
    ) -> Result<TransportResponse, String> {
        let mut last_err = String::from("no endpoint attempted");
        for ep in &self.endpoints {
            match self.send_once(ep, method, raw_path, body, read_timeout) {
                Ok(resp) => return Ok(resp),
                Err((sent_or_ambiguous, e)) => {
                    last_err = e;
                    // Never blindly retry a non-idempotent POST once bytes hit the socket!
                    if sent_or_ambiguous && method == "POST" {
                        return Err(format!(
                            "non-idempotent POST aborted after send ambiguity: {}",
                            last_err
                        ));
                    }
                }
            }
        }
        Err(format!("all endpoints failed; last error: {}", last_err))
    }
}

impl ConnectorTransport for HttpJsonV1Transport {
    fn post_json(&self, path: &str, body: &str) -> Result<TransportResponse, String> {
        self.send_with_failover("POST", path, body, self.read_timeout)
    }

    fn get(&self, path_and_query: &str, read_timeout: Duration) -> Result<TransportResponse, String> {
        self.send_with_failover("GET", path_and_query, "", read_timeout)
    }
}

impl HttpJsonV1Transport {
    pub fn send_capability(&self, body: &str) -> Result<TransportResponse, String> {
        self.post_json("/capability", body)
    }

    pub fn send_heartbeat(&self, body: &str) -> Result<TransportResponse, String> {
        self.post_json("/heartbeat", body)
    }

    pub fn send_observe(&self, body: &str) -> Result<TransportResponse, String> {
        self.post_json("/observe", body)
    }

    fn body_id_query_suffix(&self) -> String {
        if let Some(ref auth) = self.auth {
            let bid = auth.body_id.trim();
            if !bid.is_empty() {
                let mut enc = String::with_capacity(bid.len());
                for b in bid.bytes() {
                    if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
                        enc.push(b as char);
                    } else {
                        enc.push('%');
                        enc.push_str(&format!("{:02X}", b));
                    }
                }
                return format!("&body_id={}", enc);
            }
        }
        String::new()
    }

    pub fn poll_intents(&self, limit: usize) -> Result<TransportResponse, String> {
        let path = format!(
            "/intents/poll?limit={}{}",
            limit.clamp(1, 64),
            self.body_id_query_suffix()
        );
        self.get(&path, self.read_timeout)
    }

    /// Push/long-poll route waking immediately (`<5 ms` localhost) on intent, comm, or abort.
    pub fn wait_intents(&self, limit: usize, timeout_ms: u64) -> Result<TransportResponse, String> {
        let path = format!(
            "/intents/wait?timeout_ms={}&limit={}{}",
            timeout_ms.min(25_000),
            limit.clamp(1, 64),
            self.body_id_query_suffix()
        );
        self.get(
            &path,
            Duration::from_millis(timeout_ms.min(25_000).saturating_add(3_000)),
        )
    }

    pub fn send_outcome(&self, body: &str) -> Result<TransportResponse, String> {
        self.post_json("/outcome", body)
    }
}
