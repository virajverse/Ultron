//! `ultron-runtime` binary entry point (defaults to `127.0.0.1:7979` + `./ultron_data`).

#![forbid(unsafe_code)]

use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use ultron_contracts::SelfId;
use ultron_core::InnatePriors;
use ultron_runtime::auth::decode_hex_bytes;
use ultron_runtime::ops::RuntimeConfigFile;
use ultron_runtime::{
    DEFAULT_BIND_ADDR, DEFAULT_MAX_PENDING_CONNS, DEFAULT_WORKER_THREADS, ServerConfig,
    UltronRuntime, serve_listener_with_config,
};

fn main() {
    let mut cfg_path: Option<PathBuf> = None;
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut idx = 0;
    while idx < args.len() {
        if args[idx] == "--config" && idx + 1 < args.len() {
            cfg_path = Some(PathBuf::from(&args[idx + 1]));
            idx += 2;
            continue;
        }
        idx += 1;
    }

    let mut cfg_file = if let Some(ref p) = cfg_path {
        match RuntimeConfigFile::load(p) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("failed to load config '{}': {}", p.display(), e);
                std::process::exit(2);
            }
        }
    } else {
        RuntimeConfigFile::default()
    };

    let mut bind_addr = cfg_file
        .bind
        .clone()
        .or_else(|| std::env::var("ULTRON_BIND").ok())
        .unwrap_or_else(|| DEFAULT_BIND_ADDR.to_string());
    let mut data_dir = cfg_file
        .data_dir
        .clone()
        .or_else(|| std::env::var("ULTRON_DATA_DIR").ok().map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("ultron_data"));
    let mut self_id =
        std::env::var("ULTRON_SELF_ID").unwrap_or_else(|_| "ultron-main".to_string());
    let mut worker_threads = cfg_file.workers.unwrap_or(DEFAULT_WORKER_THREADS);
    let mut max_pending_connections = cfg_file.max_pending.unwrap_or(DEFAULT_MAX_PENDING_CONNS);
    let api_token = std::env::var("ULTRON_API_TOKEN")
        .ok()
        .filter(|s| !s.is_empty());
    let creator_secret_hex = std::env::var("ULTRON_CREATOR_SECRET_HEX")
        .ok()
        .filter(|s| !s.is_empty());
    let body_secrets_json = std::env::var("ULTRON_BODY_SECRETS_JSON")
        .ok()
        .filter(|s| !s.is_empty());

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--config" if i + 1 < args.len() => {
                i += 2;
            }
            "--bind" if i + 1 < args.len() => {
                bind_addr = args[i + 1].clone();
                i += 2;
            }
            "--data-dir" if i + 1 < args.len() => {
                data_dir = PathBuf::from(&args[i + 1]);
                i += 2;
            }
            "--self-id" if i + 1 < args.len() => {
                self_id = args[i + 1].clone();
                i += 2;
            }
            "--workers" if i + 1 < args.len() => {
                worker_threads = match args[i + 1].parse::<usize>() {
                    Ok(v) if v >= 1 => v,
                    _ => {
                        eprintln!("invalid --workers '{}' (expected positive integer)", args[i + 1]);
                        std::process::exit(2);
                    }
                };
                i += 2;
            }
            "--max-pending" if i + 1 < args.len() => {
                max_pending_connections = match args[i + 1].parse::<usize>() {
                    Ok(v) if v >= 1 => v,
                    _ => {
                        eprintln!(
                            "invalid --max-pending '{}' (expected positive integer)",
                            args[i + 1]
                        );
                        std::process::exit(2);
                    }
                };
                i += 2;
            }
            "--idle-consolidation-ms" if i + 1 < args.len() => {
                cfg_file.idle_consolidation_ms = match args[i + 1].parse::<u64>() {
                    Ok(v) => v,
                    Err(_) => {
                        eprintln!(
                            "invalid --idle-consolidation-ms '{}' (expected non-negative integer)",
                            args[i + 1]
                        );
                        std::process::exit(2);
                    }
                };
                i += 2;
            }
            "--checkpoint-every-events" if i + 1 < args.len() => {
                cfg_file.checkpoint_every_events = match args[i + 1].parse::<u64>() {
                    Ok(v) => v,
                    Err(_) => {
                        eprintln!(
                            "invalid --checkpoint-every-events '{}' (expected non-negative integer)",
                            args[i + 1]
                        );
                        std::process::exit(2);
                    }
                };
                i += 2;
            }
            "--help" | "-h" => {
                println!(
                    "ultron-runtime [--config PATH] [--bind HOST:PORT] [--data-dir PATH] [--self-id ID] \
                     [--workers N] [--max-pending N] [--idle-consolidation-ms MS] [--checkpoint-every-events N]\n\
                     Env: ULTRON_BIND, ULTRON_DATA_DIR, ULTRON_SELF_ID, ULTRON_API_TOKEN, \
                     ULTRON_CREATOR_SECRET_HEX, ULTRON_BODY_SECRETS_JSON"
                );
                return;
            }
            other => {
                eprintln!("unknown argument: {}", other);
                std::process::exit(2);
            }
        }
    }

    let mut runtime = match UltronRuntime::open_or_genesis(
        &data_dir,
        SelfId::new(self_id),
        InnatePriors::genesis(),
    ) {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("failed to initialize ultron-runtime: {:?}", e);
            std::process::exit(1);
        }
    };
    runtime.apply_runtime_config(cfg_file.clone(), cfg_path);
    if let Some(hex) = creator_secret_hex {
        match decode_hex_bytes(&hex) {
            Some(bytes) if !bytes.is_empty() => runtime.configure_creator_secret_bootstrap(bytes),
            _ => {
                eprintln!("invalid ULTRON_CREATOR_SECRET_HEX (must be non-empty even hex)");
                std::process::exit(2);
            }
        }
    }
    if let Some(bs) = body_secrets_json {
        if let Err(e) = runtime.load_body_secrets_json(&bs) {
            eprintln!("invalid ULTRON_BODY_SECRETS_JSON: {}", e);
            std::process::exit(2);
        }
    }
    let startup_health = runtime.health_json(None);
    let listener = match TcpListener::bind(&bind_addr) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("failed to bind '{}': {}", bind_addr, e);
            std::process::exit(1);
        }
    };
    println!(
        "ultron-runtime listening on http://{} (data={}, workers={}, max_pending={}, idle_ms={}, ckpt_every={})",
        bind_addr,
        data_dir.display(),
        worker_threads.max(1),
        max_pending_connections.max(1),
        cfg_file.idle_consolidation_ms,
        cfg_file.checkpoint_every_events,
    );
    println!("startup={}", startup_health);
    if api_token.is_some() {
        println!("auth=bearer_enabled");
    } else {
        println!("auth=open_local_only");
    }
    if runtime.body_auth().is_enforced() {
        println!("body_auth=hmac_enforced({})", runtime.body_auth().registered_count());
    }

    let config = ServerConfig {
        worker_threads: worker_threads.max(1),
        max_pending_connections: max_pending_connections.max(1),
        tick_wake_timeout_ms: cfg_file.tick_wake_timeout_ms.unwrap_or(50),
        api_token,
    };
    if let Err(e) = serve_listener_with_config(listener, Arc::new(Mutex::new(runtime)), config) {
        eprintln!("server stopped with error: {}", e);
        std::process::exit(1);
    }
}
