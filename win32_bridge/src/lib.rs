//! `ultron-win32-bridge` — Isolated FFI layer providing REAL native Windows hardware
//! capture, actuation, kernel DACL shared memory, CSPRNG, and OS power/hotplug events.
//! Keeps `crates/`, `connector/`, and `organs/` strictly `#![forbid(unsafe_code)]`!

pub mod audio_wasapi;
pub mod csprng;
pub mod daemon_proto;
pub mod desktop;
pub mod power_hotplug;
pub mod screen_dxgi;
pub mod shm_win32;
