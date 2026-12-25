//! Dual-domain `TimeSync` (`docs/07 §4.4`): keeps real wall/RTT ms strictly separate from
//! server causal `MonotonicTick`, and detects server restarts via `server_epoch`.

use std::collections::VecDeque;

const MAX_RTT_SAMPLES: usize = 16;
const OUTLIER_MAX_RTT_MS: f64 = 500.0;
const EMA_ALPHA: f64 = 0.1;

#[derive(Clone, Debug)]
pub struct TimeSync {
    rtt_samples_ms: VecDeque<f64>,
    clock_offset_ms: f64,
    initialized: bool,
    pub last_rtt_ms: f64,
    pub jitter_ms: f64,
    pub last_server_tick: u64,
    pub server_epoch: Option<u64>,
    pub server_restarted_flag: bool,
}

impl Default for TimeSync {
    fn default() -> Self {
        Self::new()
    }
}

impl TimeSync {
    pub fn new() -> Self {
        Self {
            rtt_samples_ms: VecDeque::new(),
            clock_offset_ms: 0.0,
            initialized: false,
            last_rtt_ms: 0.0,
            jitter_ms: 0.0,
            last_server_tick: 0,
            server_epoch: None,
            server_restarted_flag: false,
        }
    }

    pub fn median_rtt_ms(&self) -> f64 {
        if self.rtt_samples_ms.is_empty() {
            return 0.0;
        }
        let mut sorted: Vec<f64> = self.rtt_samples_ms.iter().copied().collect();
        sorted.sort_by(|a, b| a.total_cmp(b));
        let mid = sorted.len() / 2;
        if sorted.len() % 2 == 1 {
            sorted[mid]
        } else {
            0.5 * (sorted[mid - 1] + sorted[mid])
        }
    }

    /// Updates dual-domain sync from a completed `/heartbeat` or `/capability` round trip.
    /// Rejects `NaN`/`Inf` samples and ignores outlier RTT spikes before updating `last_rtt_ms`
    /// or `jitter_ms`. Resets stale RTT history when `server_epoch` changes.
    pub fn record_roundtrip(
        &mut self,
        t_send_unix_ms: f64,
        t_recv_unix_ms: f64,
        server_time_ms: f64,
        server_tick: u64,
        server_epoch: u64,
    ) {
        if !t_send_unix_ms.is_finite()
            || !t_recv_unix_ms.is_finite()
            || !server_time_ms.is_finite()
        {
            return;
        }
        let same_epoch = self.server_epoch == Some(server_epoch);
        if let Some(prev_epoch) = self.server_epoch {
            if prev_epoch != server_epoch {
                self.server_restarted_flag = true;
                self.rtt_samples_ms.clear();
                self.initialized = false;
                self.jitter_ms = 0.0;
                self.last_server_tick = server_tick;
            }
        }
        self.server_epoch = Some(server_epoch);
        if !same_epoch || server_tick >= self.last_server_tick {
            self.last_server_tick = server_tick;
        }

        let rtt = (t_recv_unix_ms - t_send_unix_ms).max(0.0);
        let med = self.median_rtt_ms();
        let outlier = rtt > OUTLIER_MAX_RTT_MS
            || (self.rtt_samples_ms.len() >= 3 && med > 0.0 && rtt > 2.0 * med);
        if outlier {
            return;
        }

        let prev_rtt = self.last_rtt_ms;
        self.last_rtt_ms = rtt;
        if self.rtt_samples_ms.len() >= MAX_RTT_SAMPLES {
            self.rtt_samples_ms.pop_front();
        }
        self.rtt_samples_ms.push_back(rtt);

        let local_mid = t_send_unix_ms + 0.5 * rtt;
        let offset_sample = server_time_ms - local_mid;
        if !self.initialized {
            self.clock_offset_ms = offset_sample;
            self.initialized = true;
        } else if self.rtt_samples_ms.len() <= 3 {
            let n = self.rtt_samples_ms.len() as f64;
            self.clock_offset_ms = ((n - 1.0) * self.clock_offset_ms + offset_sample) / n;
        } else {
            self.clock_offset_ms =
                (1.0 - EMA_ALPHA) * self.clock_offset_ms + EMA_ALPHA * offset_sample;
        }
        if prev_rtt > 0.0 {
            let delta = (rtt - prev_rtt).abs();
            self.jitter_ms = (1.0 - EMA_ALPHA) * self.jitter_ms + EMA_ALPHA * delta;
        }
    }

    pub fn take_restart_flag(&mut self) -> bool {
        let f = self.server_restarted_flag;
        self.server_restarted_flag = false;
        f
    }

    pub fn clock_offset_ms(&self) -> f64 {
        self.clock_offset_ms
    }

    pub fn delivery_latency_ms(&self, capture_unix_ns: u64, now_unix_ns: u64) -> f64 {
        if now_unix_ns >= capture_unix_ns {
            (now_unix_ns - capture_unix_ns) as f64 / 1_000_000.0
        } else {
            0.0
        }
    }

    pub fn estimated_server_time_ms(&self, local_unix_ms: f64) -> f64 {
        local_unix_ms + self.clock_offset_ms
    }
}
