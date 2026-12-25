//! `ultron_pair` — Generates a real OS-CSPRNG 32-byte (`64` hex char) body secret using
//! Windows `BCryptGenRandom` and optionally registers it with `ultron-runtime` via operator Bearer.

use ultron_connector::json::json_escape;
use ultron_connector::transport::{ConnectorTransport, HttpAuthConfig, HttpJsonV1Transport};
use ultron_win32_bridge::csprng::csprng_secret_hex_32;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut body_id = String::from("laptop_main");
    let mut kid = String::from("k1");
    let mut endpoint: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--body-id" if i + 1 < args.len() => {
                body_id = args[i + 1].clone();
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
            _ => {
                i += 1;
            }
        }
    }

    let secret_hex = match csprng_secret_hex_32() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("CSPRNG failed: {}", e);
            std::process::exit(1);
        }
    };

    if let Some(ep) = endpoint {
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
    }

    // Print ONLY to stdout for immediate operator env capture — never write secrets to git!
    println!("ULTRON_BODY_ID={}", body_id);
    println!("ULTRON_KEY_ID={}", kid);
    println!("ULTRON_BODY_SECRET_HEX={}", secret_hex);
}
