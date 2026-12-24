//! `ultron-runtime` binary entry point (defaults to `127.0.0.1:7979` + `./ultron_data`).

#![forbid(unsafe_code)]

use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use ultron_contracts::SelfId;
use ultron_core::InnatePriors;
use ultron_runtime::{
    DEFAULT_BIND_ADDR, DEFAULT_MAX_PENDING_CONNS, DEFAULT_WORKER_THREADS, ServerConfig,
    UltronRuntime, serve_listener_with_config,
};

fn main() {
    let mut bind_addr =
        std::env::var("ULTRON_BIND").unwrap_or_else(|_| DEFAULT_BIND_ADDR.to_string());
    let mut data_dir = std::env::var("ULTRON_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("ultron_data"));
    let mut self_id =
        std::env::var("ULTRON_SELF_ID").unwrap_or_else(|_| "ultron-main".to_string());
    let mut worker_threads = DEFAULT_WORKER_THREADS;
    let mut max_pending_connections = DEFAULT_MAX_PENDING_CONNS;
    let api_token = std::env::var("ULTRON_API_TOKEN")
        .ok()
        .filter(|s| !s.is_empty());
    let creator_secret_hex = std::env::var("ULTRON_CREATOR_SECRET_HEX")
        .ok()
        .filter(|s| !s.is_empty());

    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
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
                worker_threads = args[i + 1].parse::<usize>().unwrap_or(DEFAULT_WORKER_THREADS);
                i += 2;
            }
            "--max-pending" if i + 1 < args.len() => {
                max_pending_connections = args[i + 1]
                    .parse::<usize>()
                    .unwrap_or(DEFAULT_MAX_PENDING_CONNS);
                i += 2;
            }
            "--help" | "-h" => {
                println!(
                    "ultron-runtime [--bind HOST:PORT] [--data-dir PATH] [--self-id ID] [--workers N] [--max-pending N]\n\
                     Env: ULTRON_BIND, ULTRON_DATA_DIR, ULTRON_SELF_ID, ULTRON_API_TOKEN, ULTRON_CREATOR_SECRET_HEX"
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
    if let Some(hex) = creator_secret_hex {
        match decode_hex_bytes(&hex) {
            Some(bytes) if !bytes.is_empty() => runtime.configure_creator_secret_bootstrap(bytes),
            _ => {
                eprintln!("invalid ULTRON_CREATOR_SECRET_HEX (must be non-empty even hex)");
                std::process::exit(2);
            }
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
        "ultron-runtime listening on http://{} (data={}, workers={}, max_pending={})",
        bind_addr,
        data_dir.display(),
        worker_threads.max(1),
        max_pending_connections.max(1)
    );
    println!("startup={}", startup_health);
    if api_token.is_some() {
        println!("auth=bearer_enabled");
    } else {
        println!("auth=open_local_only");
    }

    let config = ServerConfig {
        worker_threads: worker_threads.max(1),
        max_pending_connections: max_pending_connections.max(1),
        api_token,
        ..ServerConfig::default()
    };
    if let Err(e) = serve_listener_with_config(listener, Arc::new(Mutex::new(runtime)), config) {
        eprintln!("server stopped with error: {}", e);
        std::process::exit(1);
    }
}

fn decode_hex_bytes(hex: &str) -> Option<Vec<u8>> {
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
