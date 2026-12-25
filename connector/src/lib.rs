//! `ultron-connector` — ULTRON's non-cognitive physical-to-cognitive nervous system
//! (`E:\ULTRON\docs\07_CONNECTOR_AND_SENSORY_NERVOUS_SYSTEM_SPEC.md`).
//!
//! Strictly isolated outer workspace (`E:\ULTRON\Cargo.lock` remains `LOCK_PKGS=4`).
//! Zero external crates, `#![forbid(unsafe_code)]`.

#![forbid(unsafe_code)]

pub mod command_runner;
pub mod consent;
pub mod coupling;
pub mod diagnostics;
pub mod discovery;
pub mod ipc_shm;
pub mod json;
pub mod lifecycle;
pub mod negotiation;
pub mod organ_memory;
pub mod plugin_host;
pub mod registry;
pub mod sensory_bridge;
pub mod tf_tree;
pub mod time_sync;
pub mod transport;
pub mod wire;
