//! `ultron_ctl` — Pure-`std` cross-platform Operator CLI for `ultron-runtime`
//! (`#![forbid(unsafe_code)]`, zero external crates, works on Windows & Linux/Colab).
//!
//! Covers ALL operator Bearer routes + read-only inspection routes + explicit
//! operator confirmation (`confirm-effect`) turning a grounded spoken request into
//! an authorized `POST /decision` -> `ActionIntent` delivered over `GET /intents/wait`.

#![forbid(unsafe_code)]

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::time::Duration;

use ultron_runtime::json::json_escape;

const MAX_RESP_BYTES: usize = 4 * 1024 * 1024;

fn http_call(
    endpoint: &str,
    method: &str,
    path_and_query: &str,
    bearer: Option<&str>,
    body: &str,
) -> Result<(u16, String), String> {
    let ep = endpoint
        .trim()
        .trim_start_matches("http://")
        .trim_end_matches('/');
    if ep.starts_with("https://") {
        return Err("HTTPS/TLS requires a reverse proxy in front of ultron_ctl".to_string());
    }
    let addr: SocketAddr = ep
        .to_socket_addrs()
        .map_err(|e| format!("resolve '{}' failed: {}", ep, e))?
        .next()
        .ok_or_else(|| format!("no address for '{}'", ep))?;
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(3))
        .map_err(|e| format!("connect '{}' failed: {}", ep, e))?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(8)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));

    let auth_hdr = match bearer.filter(|s| !s.is_empty()) {
        Some(tok) => {
            if tok.bytes().any(|b| b == b'\r' || b == b'\n' || b < 0x20) {
                return Err("Bearer token contains invalid control characters".to_string());
            }
            format!("Authorization: Bearer {}\r\n", tok)
        }
        None => String::new(),
    };
    if ep.bytes().any(|b| b == b'\r' || b == b'\n' || b < 0x20) {
        return Err("endpoint contains invalid control characters".to_string());
    }
    let req = format!(
        "{} {} HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n{}Connection: close\r\n\r\n{}",
        method,
        path_and_query,
        ep,
        body.len(),
        auth_hdr,
        body
    );
    stream
        .write_all(req.as_bytes())
        .map_err(|e| format!("write failed: {}", e))?;
    let mut raw = Vec::new();
    stream
        .take((MAX_RESP_BYTES + 1) as u64)
        .read_to_end(&mut raw)
        .map_err(|e| format!("read failed: {}", e))?;
    if raw.len() > MAX_RESP_BYTES {
        return Err("response exceeded MAX_RESP_BYTES".to_string());
    }
    let text = String::from_utf8(raw).map_err(|_| "invalid UTF-8 response".to_string())?;
    let (head, payload) = text
        .split_once("\r\n\r\n")
        .ok_or_else(|| "malformed HTTP response".to_string())?;
    let status = head
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse::<u16>().ok())
        .ok_or_else(|| "invalid HTTP status line".to_string())?;
    Ok((status, payload.to_string()))
}

fn pct_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push('%');
            out.push_str(&format!("{:02X}", b));
        }
    }
    out
}

fn flag_val<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    for w in args.windows(2) {
        if w[0] == name {
            return Some(w[1].as_str());
        }
    }
    None
}

fn usage() {
    eprintln!(
        "Usage: ultron_ctl [--endpoint 127.0.0.1:7979] [--token <ULTRON_API_TOKEN>] <cmd> [flags]\n\
         Commands:\n\
           health | metrics | auth-status | state | events | knowledge | calibration | reload | shutdown\n\
           teach --tokens a,b --targets effect:set_online_tts=false\n\
           lookup --word <tok>\n\
           search --q <query> [--limit 20]\n\
           goals <raw-json>           (POST /goals)\n\
           decision <raw-json>        (POST /decision)\n\
           resolve <raw-json>         (POST /contradictions/resolve)\n\
           relation <raw-json>        (POST /relation)\n\
           confirm-effect --effect set_online_tts=false|true [--body-id <id>] [--harm 0.05]\n\
           body-control --body-id <id> --action pause|resume|mute\n\
           revoke --body-id <id>      (DELETE /body/auth/<id>)\n\
           backup [--dest-dir <path>]\n\
           spatial-pose --entity-id <id> --pos x,y,z [--ext hx,hy,hz]\n\
           spatial-occlusion --entity-id <id> [--obs x,y,z] [--steps 3]\n\
           spatial-radius --center x,y,z --radius <r>"
    );
}

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    if raw.is_empty() {
        usage();
        std::process::exit(2);
    }
    let env_tok = std::env::var("ULTRON_API_TOKEN").ok();
    let mut token = env_tok.filter(|s| !s.is_empty());
    let mut cmd_idx = 0usize;
    while cmd_idx < raw.len() {
        match raw[cmd_idx].as_str() {
            "--endpoint" if cmd_idx + 1 < raw.len() => cmd_idx += 2,
            "--token" if cmd_idx + 1 < raw.len() => {
                eprintln!("warning: --token exposes secret in process list; prefer ULTRON_API_TOKEN env var");
                if !raw[cmd_idx + 1].is_empty() {
                    token = Some(raw[cmd_idx + 1].clone());
                }
                cmd_idx += 2;
            }
            _ => break,
        }
    }
    let endpoint = flag_val(&raw[..cmd_idx], "--endpoint")
        .unwrap_or("127.0.0.1:7979")
        .to_string();
    if cmd_idx >= raw.len() {
        usage();
        std::process::exit(2);
    }
    let cmd = raw[cmd_idx].as_str();
    let rest = &raw[cmd_idx + 1..];

    let call = match cmd {
        "health" => http_call(&endpoint, "GET", "/health", token.as_deref(), ""),
        "metrics" => http_call(&endpoint, "GET", "/metrics", token.as_deref(), ""),
        "auth-status" => http_call(&endpoint, "GET", "/body/auth/status", token.as_deref(), ""),
        "state" => http_call(&endpoint, "GET", "/state", token.as_deref(), ""),
        "events" => {
            let from_seq = flag_val(rest, "--from-seq").unwrap_or("1");
            let limit = flag_val(rest, "--limit").unwrap_or("50");
            http_call(
                &endpoint,
                "GET",
                &format!("/events?from_seq={}&limit={}", pct_encode(from_seq), pct_encode(limit)),
                token.as_deref(),
                "",
            )
        }
        "knowledge" => http_call(&endpoint, "GET", "/knowledge", token.as_deref(), ""),
        "calibration" => http_call(&endpoint, "GET", "/body/calibration", token.as_deref(), ""),
        "reload" => http_call(&endpoint, "POST", "/config/reload", token.as_deref(), "{}"),
        "shutdown" => http_call(&endpoint, "POST", "/shutdown", token.as_deref(), "{}"),
        "teach" => {
            let Some(toks) = flag_val(rest, "--tokens") else {
                eprintln!("missing --tokens a,b");
                std::process::exit(2);
            };
            let Some(tgts) = flag_val(rest, "--targets") else {
                eprintln!("missing --targets k1,k2");
                std::process::exit(2);
            };
            let tj: Vec<String> = toks
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(json_escape)
                .collect();
            let kj: Vec<String> = tgts
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(json_escape)
                .collect();
            let body = format!(
                "{{\"tokens\":[{}],\"target_keys\":[{}],\"explicit\":true}}",
                tj.join(","),
                kj.join(",")
            );
            http_call(&endpoint, "POST", "/language/teach", token.as_deref(), &body)
        }
        "lookup" => {
            let Some(tok) = flag_val(rest, "--word").or_else(|| flag_val(rest, "--token")) else {
                eprintln!("missing --word <word>");
                std::process::exit(2);
            };
            http_call(
                &endpoint,
                "GET",
                &format!("/language/lookup?token={}", pct_encode(tok)),
                token.as_deref(),
                "",
            )
        }
        "search" => {
            let Some(q) = flag_val(rest, "--q") else {
                eprintln!("missing --q <query>");
                std::process::exit(2);
            };
            let limit = flag_val(rest, "--limit").unwrap_or("20");
            http_call(
                &endpoint,
                "GET",
                &format!("/memory/search?q={}&limit={}", pct_encode(q), pct_encode(limit)),
                token.as_deref(),
                "",
            )
        }
        "goals" => {
            let Some(json) = rest.first() else {
                eprintln!("missing raw JSON argument");
                std::process::exit(2);
            };
            http_call(&endpoint, "POST", "/goals", token.as_deref(), json)
        }
        "decision" => {
            let Some(json) = rest.first() else {
                eprintln!("missing raw JSON argument");
                std::process::exit(2);
            };
            http_call(&endpoint, "POST", "/decision", token.as_deref(), json)
        }
        "resolve" => {
            let Some(json) = rest.first() else {
                eprintln!("missing raw JSON argument");
                std::process::exit(2);
            };
            http_call(&endpoint, "POST", "/contradictions/resolve", token.as_deref(), json)
        }
        "relation" => {
            let Some(json) = rest.first() else {
                eprintln!("missing raw JSON argument");
                std::process::exit(2);
            };
            http_call(&endpoint, "POST", "/relation", token.as_deref(), json)
        }
        "confirm-effect" => {
            let Some(eff) = flag_val(rest, "--effect") else {
                eprintln!("missing --effect <primitive=arg>");
                std::process::exit(2);
            };
            let (prim, _val) = eff.split_once('=').unwrap_or((eff, ""));
            let harm_raw = flag_val(rest, "--harm").unwrap_or("0.05");
            let harm_val = harm_raw
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite() && (0.0..=1.0).contains(v))
                .unwrap_or_else(|| {
                    eprintln!("invalid --harm '{}' (must be finite number in 0.0..=1.0)", harm_raw);
                    std::process::exit(2);
                });
            let rev = flag_val(rest, "--reversibility").unwrap_or("PartiallyReversible");
            let body_hint = flag_val(rest, "--body-id")
                .map(|b| format!(",\"target_summary\":{}", json_escape(b)))
                .unwrap_or_else(|| ",\"target_summary\":\"operator_confirmed\"".to_string());
            let body = format!(
                "{{\"action\":\"decide\",\"domain_key\":\"operator_confirm\",\"candidates\":[{{\"action_name\":{},\"required_primitive\":{},\"reversibility\":{},\"estimated_effort\":0.1,\"estimated_harm_severity\":{}{}}}]}}",
                json_escape(eff),
                json_escape(prim),
                json_escape(rev),
                harm_val,
                body_hint,
            );
            http_call(&endpoint, "POST", "/decision", token.as_deref(), &body)
        }
        "body-control" => {
            let Some(bid) = flag_val(rest, "--body-id") else {
                eprintln!("missing --body-id <id>");
                std::process::exit(2);
            };
            let Some(action) = flag_val(rest, "--action") else {
                eprintln!("missing --action pause|resume|mute");
                std::process::exit(2);
            };
            let body = match action {
                "pause" => format!(
                    "{{\"body_id\":{},\"listen_enabled\":false}}",
                    json_escape(bid)
                ),
                "resume" => format!(
                    "{{\"body_id\":{},\"listen_enabled\":true,\"reset_circuit\":true}}",
                    json_escape(bid)
                ),
                "mute" => format!(
                    "{{\"body_id\":{},\"mute_channels\":[\"audio\",\"vision\"]}}",
                    json_escape(bid)
                ),
                other => {
                    eprintln!("invalid --action '{}' (expected pause|resume|mute)", other);
                    std::process::exit(2);
                }
            };
            http_call(&endpoint, "POST", "/body/control", token.as_deref(), &body)
        }
        "revoke" => {
            let Some(bid) = flag_val(rest, "--body-id") else {
                eprintln!("missing --body-id <id>");
                std::process::exit(2);
            };
            http_call(
                &endpoint,
                "DELETE",
                &format!("/body/auth/{}", pct_encode(bid)),
                token.as_deref(),
                "",
            )
        }
        "backup" => {
            let body = flag_val(rest, "--dest-dir")
                .map(|d| format!("{{\"dest_dir\":{}}}", json_escape(d)))
                .unwrap_or_else(|| "{}".to_string());
            http_call(&endpoint, "POST", "/backup", token.as_deref(), &body)
        }
        "spatial-pose" => {
            let Some(eid) = flag_val(rest, "--entity-id") else {
                eprintln!("missing --entity-id <id>");
                std::process::exit(2);
            };
            let Some(pos) = flag_val(rest, "--pos") else {
                eprintln!("missing --pos x,y,z");
                std::process::exit(2);
            };
            let ext = flag_val(rest, "--ext").unwrap_or("0.5,0.5,0.5");
            let parse_vec3 = |flag: &str, raw_v: &str| -> [f64; 3] {
                let parts: Vec<&str> = raw_v.split(',').collect();
                if parts.len() != 3 {
                    eprintln!("invalid {} '{}' (expected x,y,z)", flag, raw_v);
                    std::process::exit(2);
                }
                let mut out = [0.0f64; 3];
                for (idx, p) in parts.iter().enumerate() {
                    match p.trim().parse::<f64>() {
                        Ok(v) if v.is_finite() => out[idx] = v,
                        _ => {
                            eprintln!("invalid numeric component '{}' in {}", p.trim(), flag);
                            std::process::exit(2);
                        }
                    }
                }
                out
            };
            let pv = parse_vec3("--pos", pos);
            let ev = parse_vec3("--ext", ext);
            let body = format!(
                "{{\"entity_id\":{},\"position\":[{},{},{}],\"half_extents\":[{},{},{}]}}",
                json_escape(eid),
                pv[0], pv[1], pv[2], ev[0], ev[1], ev[2]
            );
            http_call(&endpoint, "POST", "/spatial/pose", token.as_deref(), &body)
        }
        "spatial-occlusion" => {
            let Some(eid) = flag_val(rest, "--entity-id") else {
                eprintln!("missing --entity-id <id>");
                std::process::exit(2);
            };
            let obs: Vec<&str> = flag_val(rest, "--obs")
                .unwrap_or("0,0,0")
                .split(',')
                .collect();
            let (ox, oy, oz) = (
                obs.first().copied().unwrap_or("0"),
                obs.get(1).copied().unwrap_or("0"),
                obs.get(2).copied().unwrap_or("0"),
            );
            let steps = flag_val(rest, "--steps").unwrap_or("3");
            http_call(
                &endpoint,
                "GET",
                &format!(
                    "/spatial/occlusion?entity_id={}&obs_x={}&obs_y={}&obs_z={}&predict_steps={}",
                    pct_encode(eid),
                    pct_encode(ox.trim()),
                    pct_encode(oy.trim()),
                    pct_encode(oz.trim()),
                    pct_encode(steps.trim()),
                ),
                token.as_deref(),
                "",
            )
        }
        "spatial-radius" => {
            let ctr: Vec<&str> = flag_val(rest, "--center")
                .unwrap_or("0,0,0")
                .split(',')
                .collect();
            let (cx, cy, cz) = (
                ctr.first().copied().unwrap_or("0"),
                ctr.get(1).copied().unwrap_or("0"),
                ctr.get(2).copied().unwrap_or("0"),
            );
            let r = flag_val(rest, "--radius").unwrap_or("5");
            http_call(
                &endpoint,
                "GET",
                &format!(
                    "/spatial/radius?x={}&y={}&z={}&radius={}",
                    pct_encode(cx.trim()),
                    pct_encode(cy.trim()),
                    pct_encode(cz.trim()),
                    pct_encode(r.trim()),
                ),
                token.as_deref(),
                "",
            )
        }
        other => {
            eprintln!("unknown subcommand '{}'", other);
            usage();
            std::process::exit(2);
        }
    };

    match call {
        Ok((status, body)) => {
            println!("HTTP {}", status);
            println!("{}", body);
            if !(200..300).contains(&status) {
                std::process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("error: {}", e);
            std::process::exit(1);
        }
    }
}
