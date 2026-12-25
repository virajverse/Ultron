//! Live Digital Twin Telemetry, Rolling-20 Atomic Diagnostic Reports & Optional SHA-256
//! Startup Integrity Manifest (`docs/07 §4.8`).

use std::collections::{BTreeMap, VecDeque};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::json::{json_escape, json_num};
use crate::wire::sha256_hex;

pub const MAX_ROLLING_REPORTS: usize = 20;

#[derive(Clone, Debug, PartialEq)]
pub struct OrganTelemetrySnapshot {
    pub organ_id: String,
    pub focus_region: Option<String>,
    pub ignored_count: u64,
    pub noise_floor_db: Option<f64>,
    pub fatigue_score: f64,
    pub actual_fps: f64,
    pub target_fps: f64,
    pub calibration_drift: Option<f64>,
    pub thermal_tier: String,
    pub rtt_ms: f64,
    pub dropped_frames: u64,
    pub active_ep: String,
    pub fsm_state: String,
}

impl OrganTelemetrySnapshot {
    pub fn to_json(&self) -> String {
        let opt_str = |o: &Option<String>| {
            o.as_deref()
                .map(json_escape)
                .unwrap_or_else(|| "null".to_string())
        };
        let opt_num = |o: Option<f64>| o.map(json_num).unwrap_or_else(|| "null".to_string());
        format!(
            "{{\"organ_id\":{},\"focus_region\":{},\"ignored_count\":{},\"noise_floor_db\":{},\"fatigue_score\":{},\"actual_fps\":{},\"target_fps\":{},\"calibration_drift\":{},\"thermal_tier\":{},\"rtt_ms\":{},\"dropped_frames\":{},\"active_ep\":{},\"fsm_state\":{}}}",
            json_escape(&self.organ_id),
            opt_str(&self.focus_region),
            self.ignored_count,
            opt_num(self.noise_floor_db),
            json_num(self.fatigue_score),
            json_num(self.actual_fps),
            json_num(self.target_fps),
            opt_num(self.calibration_drift),
            json_escape(&self.thermal_tier),
            json_num(self.rtt_ms),
            self.dropped_frames,
            json_escape(&self.active_ep),
            json_escape(&self.fsm_state),
        )
    }
}

#[derive(Clone, Debug, Default)]
pub struct LatencyPercentiles {
    samples_ms: VecDeque<f64>,
}

impl LatencyPercentiles {
    pub fn record(&mut self, ms: f64) {
        if !ms.is_finite() || ms < 0.0 {
            return;
        }
        if self.samples_ms.len() >= 256 {
            self.samples_ms.pop_front();
        }
        self.samples_ms.push_back(ms);
    }

    pub fn summary(&self) -> (f64, f64, f64) {
        if self.samples_ms.is_empty() {
            return (0.0, 0.0, 0.0);
        }
        let mut s: Vec<f64> = self.samples_ms.iter().copied().collect();
        s.sort_by(|a, b| a.total_cmp(b));
        let pick = |pct: f64| -> f64 {
            let idx = ((s.len() - 1) as f64 * pct).round() as usize;
            s[idx.min(s.len() - 1)]
        };
        (pick(0.50), pick(0.95), pick(0.99))
    }
}

/// Atomic rolling-20 diagnostic report writer per category.
pub fn write_rolling_report(
    dir: impl AsRef<Path>,
    category: &str,
    seq: u64,
    json_payload: &str,
) -> Result<PathBuf, String> {
    if category.is_empty()
        || !category
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err(format!("invalid diagnostic category '{}'", category));
    }
    let cat_dir = dir.as_ref().join(category);
    fs::create_dir_all(&cat_dir).map_err(|e| format!("create report dir failed: {}", e))?;
    let target = cat_dir.join(format!("report_{:06}.json", seq));
    let tmp = target.with_extension(format!("{}.{}.tmp", std::process::id(), seq));
    let mut f = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(&tmp)
        .map_err(|e| format!("create tmp report failed: {}", e))?;
    f.write_all(json_payload.as_bytes())
        .and_then(|_| f.flush())
        .and_then(|_| f.sync_all())
        .map_err(|e| {
            let _ = fs::remove_file(&tmp);
            format!("write tmp report failed: {}", e)
        })?;
    drop(f);
    fs::rename(&tmp, &target).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("rename report failed: {}", e)
    })?;

    let parse_seq = |p: &Path| -> u64 {
        p.file_stem()
            .and_then(|s| s.to_str())
            .and_then(|s| s.strip_prefix("report_"))
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0)
    };
    let mut files: Vec<PathBuf> = fs::read_dir(&cat_dir)
        .map_err(|e| format!("read report dir failed: {}", e))?
        .filter_map(|e| e.ok().map(|de| de.path()))
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("json"))
        .collect();
    files.sort_by_key(|p| parse_seq(p));
    while files.len() > MAX_ROLLING_REPORTS {
        let oldest = files.remove(0);
        let _ = fs::remove_file(oldest);
    }
    Ok(target)
}

/// Verifies SHA-256 checksums across Connector binaries, native DLLs, plugins, and `.onnx` models.
pub fn verify_sha256_manifest(manifest: &BTreeMap<PathBuf, String>) -> Result<(), Vec<String>> {
    let mut failures = Vec::new();
    for (path, expected_hex) in manifest {
        match fs::read(path) {
            Ok(bytes) => {
                let actual = sha256_hex(&bytes);
                if !actual.eq_ignore_ascii_case(expected_hex.trim()) {
                    failures.push(format!(
                        "SHA-256 mismatch for '{}' (got {}, expected {})",
                        path.display(),
                        actual,
                        expected_hex
                    ));
                }
            }
            Err(e) => failures.push(format!("missing manifest file '{}': {}", path.display(), e)),
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures)
    }
}
