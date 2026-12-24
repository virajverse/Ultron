//! `ultron-runtime` binary entry point (defaults to `127.0.0.1:7979` + `./ultron_data`).

#![forbid(unsafe_code)]

use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use ultron_contracts::SelfId;
use ultron_core::InnatePriors;
use ultron_runtime::{DEFAULT_BIND_ADDR, UltronRuntime, serve_listener};

fn main() {
    let mut bind_addr = std::env::var("ULTRON_BIND").unwrap_or_else(|_| DEFAULT_BIND_ADDR.to_string());
    let mut data_dir = std::env::var("ULTRON_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("ultron_data"));
    let mut self_id = std::env::var("ULTRON_SELF_ID").unwrap_or_else(|_| "ultron-main".to_string());
    let api_token = std::env::var("ULTRON_API_TOKEN")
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
            "--help" | "-h" => {
                println!(
                    "ultron-runtime [--bind HOST:PORT] [--data-dir PATH] [--self-id ID]\n\
                     Env: ULTRON_BIND, ULTRON_DATA_DIR, ULTRON_SELF_ID, ULTRON_API_TOKEN"
                );
                return;
            }
            other => {
                eprintln!("unknown argument: {}", other);
                std::process::exit(2);
            }
        }
    }

    let runtime = match UltronRuntime::open_or_genesis(&data_dir, SelfId::new(self_id), InnatePriors::genesis()) {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("failed to initialize ultron-runtime: {:?}", e);
            std::process::exit(1);
        }
    };
    let startup_health = runtime.health_json();
    let listener = match TcpListener::bind(&bind_addr) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("failed to bind '{}': {}", bind_addr, e);
            std::process::exit(1);
        }
    };
    println!("ultron-runtime listening on http://{} (data={})", bind_addr, data_dir.display());
    println!("startup={}", startup_health);
    if api_token.is_some() {
        println!("auth=bearer_enabled");
    } else {
        println!("auth=open_local_only");
    }

    if let Err(e) = serve_listener(listener, Arc::new(Mutex::new(runtime)), api_token) {
        eprintln!("server stopped with error: {}", e);
        std::process::exit(1);
    }
}
