//! `ultron_pair` — Generates a real OS-CSPRNG 32-byte (`64` hex char) body secret using
//! Windows `BCryptGenRandom` and optionally registers it with `ultron-runtime` via operator Bearer.

use ultron_connector::json::json_escape;
use ultron_connector::transport::{ConnectorTransport, HttpAuthConfig, HttpJsonV1Transport};
use ultron_win32_bridge::csprng::csprng_secret_hex_32;
use ultron_win32_bridge::screen_dxgi::enumerate_win32_webcams;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut body_id = String::from("laptop_main");
    let mut explicit_body_id = false;
    let mut from_webcam = false;
    let mut camera_filter: Option<String> = None;
    let mut kid = String::from("k1");
    let mut endpoint: Option<String> = None;
    let mut allow_non_loopback = false;
    let mut print_secret = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--body-id" if i + 1 < args.len() => {
                body_id = args[i + 1].clone();
                explicit_body_id = true;
                i += 2;
            }
            "--from-webcam" => {
                from_webcam = true;
                i += 1;
            }
            "--camera" if i + 1 < args.len() => {
                from_webcam = true;
                camera_filter = Some(args[i + 1].clone());
                i += 2;
            }
            "--kid" if i + 1 < args.len() => {
                kid = args[i + 1].clone();
                i += 2;
            }
            "--register" if i + 1 < args.len() => {
                endpoint = Some(args[i + 1].clone());
                i += 2;
            }
            "--allow-non-loopback" => {
                allow_non_loopback = true;
                i += 1;
            }
            "--print-secret" => {
                print_secret = true;
                i += 1;
            }
            other => {
                eprintln!("unknown argument: {}", other);
                std::process::exit(2);
            }
        }
    }
    if from_webcam && !explicit_body_id {
        match enumerate_win32_webcams() {
            Ok(cams) => {
                let picked = cams.iter().find(|c| {
                    let ok_id = c.derived_body_id.is_some();
                    let ok_flt = match camera_filter.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                        Some(flt) => flt
                            .parse::<usize>()
                            .map(|idx| idx == c.index)
                            .unwrap_or_else(|_| {
                                c.friendly_name
                                    .to_ascii_lowercase()
                                    .contains(&flt.to_ascii_lowercase())
                            }),
                        None => !c.is_ir_sensor,
                    };
                    ok_id && ok_flt
                }).or_else(|| cams.iter().find(|c| c.derived_body_id.is_some()));
                match picked.and_then(|c| c.derived_body_id.clone().map(|id| (id, c.friendly_name.clone()))) {
                    Some((hw_id, cname)) => {
                        eprintln!("derived body_id={} from webcam '{}'", hw_id, cname);
                        body_id = hw_id;
                    }
                    None => {
                        eprintln!("no physical webcam with hardware fingerprint found for --from-webcam");
                        std::process::exit(1);
                    }
                }
            }
            Err(e) => {
                eprintln!("webcam enumeration failed: {}", e);
                std::process::exit(1);
            }
        }
    }
    if body_id.is_empty()
        || body_id.len() > 64
        || !body_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    {
        eprintln!("invalid --body-id '{}' (allowed: 1..64 of [A-Za-z0-9_-])", body_id);
        std::process::exit(2);
    }

    let secret_hex = match csprng_secret_hex_32() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("CSPRNG failed: {}", e);
            std::process::exit(1);
        }
    };

    if let Some(ep) = endpoint {
        let ep_clean = ep
            .trim()
            .trim_start_matches("http://")
            .trim_start_matches("HTTP://")
            .trim_end_matches('/');
        let host = if let Some(rest) = ep_clean.strip_prefix('[') {
            rest.split(']').next().unwrap_or("")
        } else {
            ep_clean.split(':').next().unwrap_or("")
        };
        let is_loopback = matches!(
            host.to_ascii_lowercase().as_str(),
            "127.0.0.1" | "localhost" | "::1"
        );
        if !allow_non_loopback && !is_loopback {
            eprintln!(
                "refusing plaintext HTTP pairing to non-loopback '{}' (use TLS tunnel or --allow-non-loopback)",
                ep
            );
            std::process::exit(2);
        }
        let token = std::env::var("ULTRON_API_TOKEN").ok().filter(|s| !s.is_empty());
        let client = match HttpJsonV1Transport::new(
            vec![ep],
            Some(HttpAuthConfig {
                bearer_token: token,
                body_id: "operator".to_string(),
                key_id: None,
                hmac_secret: None,
            }),
            0,
        ) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("transport init failed: {}", e);
                std::process::exit(1);
            }
        };
        let payload = format!(
            "{{\"body_id\":{},\"kid\":{},\"secret_hex\":{}}}",
            json_escape(&body_id),
            json_escape(&kid),
            json_escape(&secret_hex)
        );
        match client.post_json("/body/auth/register", &payload) {
            Ok(resp) if resp.status == 200 => {
                println!("registered body_id={} kid={} status=200", body_id, kid);
            }
            Ok(resp) => {
                eprintln!("register rejected status={} body={}", resp.status, resp.body);
                std::process::exit(1);
            }
            Err(e) => {
                eprintln!("register error: {}", e);
                std::process::exit(1);
            }
        }
    } else if !print_secret {
        // When generating offline without `--register`, print secret so operator can capture it.
        print_secret = true;
    }

    println!("ULTRON_BODY_ID={}", body_id);
    println!("ULTRON_KEY_ID={}", kid);
    if print_secret {
        println!("ULTRON_BODY_SECRET_HEX={}", secret_hex);
    } else {
        println!("ULTRON_BODY_SECRET_HEX=<suppressed; pass --print-secret if needed>");
    }
}
