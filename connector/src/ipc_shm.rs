//! Bounded, race-free in-process Local Media Ring carrying `ULTF` binary frames (`docs/07 §3.1`).
//!
//! HONEST NOTE: This pure-Rust (`#![forbid(unsafe_code)]`) ring is **in-process** and strictly
//! guarded by a single `Mutex` (zero torn reads, zero MPMC races). Cross-process OS shared memory
//! (`CreateFileMapping` / `shm_open` with kernel DACLs) plugs in via the Wave B native Win32 crate.

use std::collections::VecDeque;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::wire::{DecodedUltfFrame, MsgType, decode_ultf_frame, encode_ultf_frame};

struct RingState {
    cap: usize,
    queue: VecDeque<Vec<u8>>,
}

/// Strictly synchronized MPMC local media ring using `ULTF` framing and pre-decode guards.
pub struct MediaShmRing {
    inner: Mutex<RingState>,
    pub dropped_overwrites: AtomicU64,
    owner_tag: String,
}

impl MediaShmRing {
    pub fn new(slot_count: usize, owner_tag: impl Into<String>) -> Result<Self, String> {
        if slot_count == 0 || !slot_count.is_power_of_two() {
            return Err("MediaShmRing slot_count must be a power of two".to_string());
        }
        Ok(Self {
            inner: Mutex::new(RingState {
                cap: slot_count,
                queue: VecDeque::with_capacity(slot_count),
            }),
            dropped_overwrites: AtomicU64::new(0),
            owner_tag: owner_tag.into(),
        })
    }

    pub fn verify_owner(&self, caller_tag: &str) -> Result<(), String> {
        if caller_tag == self.owner_tag {
            Ok(())
        } else {
            Err(format!(
                "media ring access denied: caller '{}' != owner '{}'",
                caller_tag, self.owner_tag
            ))
        }
    }

    pub fn publish_frame(
        &self,
        caller_tag: &str,
        msg_type: MsgType,
        flags: u16,
        stream_id: u32,
        body_seq: u64,
        capture_unix_ns: u64,
        payload: &[u8],
    ) -> Result<u64, String> {
        self.verify_owner(caller_tag)?;
        let encoded = encode_ultf_frame(msg_type, flags, stream_id, body_seq, capture_unix_ns, payload)?;
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| "media ring mutex poisoned".to_string())?;
        if guard.queue.len() >= guard.cap {
            guard.queue.pop_front();
            self.dropped_overwrites.fetch_add(1, Ordering::Relaxed);
        }
        guard.queue.push_back(encoded);
        Ok(body_seq)
    }

    /// Reads and validates the next committed `ULTF` frame (`Ok(None)` when empty).
    pub fn consume_frame(&self, caller_tag: &str) -> Result<Option<DecodedUltfFrame>, String> {
        self.verify_owner(caller_tag)?;
        let frame_opt = {
            let mut guard = self
                .inner
                .lock()
                .map_err(|_| "media ring mutex poisoned".to_string())?;
            guard.queue.pop_front()
        };
        match frame_opt {
            Some(raw) => decode_ultf_frame(&raw).map(Some),
            None => Ok(None),
        }
    }
}
