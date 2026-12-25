//! Operational essentials: config file loading/reload, Prometheus & JSON metrics,
//! atomic SHA-256 verified backup export bundles (`ultron-runtime`).
//!
//! Zero external crates (`std` only), `#![forbid(unsafe_code)]`.

use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use ultron_contracts::{PortError, Sha256};
use ultron_store::{
    DEFAULT_MAX_ARCHIVE_BYTES, DEFAULT_MAX_ARCHIVED_SEGMENTS, PersistentBrainStore,
};

use crate::json::json_escape;

/// Safe runtime tunables loadable from `--config PATH` and hot-reloadable via `POST /config/reload`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuntimeConfigFile {
    pub bind: Option<String>,
    pub data_dir: Option<PathBuf>,
    pub workers: Option<usize>,
    pub max_pending: Option<usize>,
    pub tick_wake_timeout_ms: Option<u64>,
    pub idle_consolidation_ms: u64,
    pub checkpoint_every_events: u64,
    pub max_archived_segments: usize,
    pub max_archive_bytes: u64,
    pub require_body_auth: bool,
}

impl Default for RuntimeConfigFile {
    fn default() -> Self {
        Self {
            bind: None,
            data_dir: None,
            workers: None,
            max_pending: None,
            tick_wake_timeout_ms: None,
            idle_consolidation_ms: 0,
            checkpoint_every_events: 0,
            max_archived_segments: DEFAULT_MAX_ARCHIVED_SEGMENTS,
            max_archive_bytes: DEFAULT_MAX_ARCHIVE_BYTES,
            require_body_auth: false,
        }
    }
}

impl RuntimeConfigFile {
    /// Parses a minimal `key = value` config file (`#` comments, blank lines ignored).
    pub fn load(path: &Path) -> Result<Self, String> {
        let content = fs::read_to_string(path)
            .map_err(|e| format!("failed to read config '{}': {}", path.display(), e))?;
        Self::parse_str(&content)
    }

    pub fn parse_str(content: &str) -> Result<Self, String> {
        let mut cfg = Self::default();
        for (idx, raw) in content.lines().enumerate() {
            let line = strip_comment_outside_quotes(raw).trim();
            if line.is_empty() {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                return Err(format!("config line {}: expected key = value", idx + 1));
            };
            let key = k.trim();
            let val = v.trim().trim_matches('"');
            match key {
                "bind" => cfg.bind = Some(val.to_string()),
                "data_dir" => cfg.data_dir = Some(PathBuf::from(val)),
                "workers" => {
                    let w = val.parse::<usize>()
                        .map_err(|_| format!("line {}: invalid workers '{}'", idx + 1, val))?;
                    if w == 0 {
                        return Err(format!("line {}: workers must be >= 1", idx + 1));
                    }
                    cfg.workers = Some(w);
                }
                "max_pending" => {
                    let mp = val.parse::<usize>()
                        .map_err(|_| format!("line {}: invalid max_pending '{}'", idx + 1, val))?;
                    if mp == 0 {
                        return Err(format!("line {}: max_pending must be >= 1", idx + 1));
                    }
                    cfg.max_pending = Some(mp);
                }
                "tick_wake_timeout_ms" => {
                    cfg.tick_wake_timeout_ms = Some(val.parse::<u64>().map_err(|_| {
                        format!("line {}: invalid tick_wake_timeout_ms '{}'", idx + 1, val)
                    })?);
                }
                "idle_consolidation_ms" => {
                    cfg.idle_consolidation_ms = val.parse::<u64>().map_err(|_| {
                        format!("line {}: invalid idle_consolidation_ms '{}'", idx + 1, val)
                    })?;
                }
                "checkpoint_every_events" => {
                    cfg.checkpoint_every_events = val.parse::<u64>().map_err(|_| {
                        format!("line {}: invalid checkpoint_every_events '{}'", idx + 1, val)
                    })?;
                }
                "max_archived_segments" => {
                    let mas = val.parse::<usize>().map_err(|_| {
                        format!("line {}: invalid max_archived_segments '{}'", idx + 1, val)
                    })?;
                    if mas == 0 {
                        return Err(format!("line {}: max_archived_segments must be >= 1", idx + 1));
                    }
                    cfg.max_archived_segments = mas;
                }
                "max_archive_bytes" => {
                    let mab = val.parse::<u64>().map_err(|_| {
                        format!("line {}: invalid max_archive_bytes '{}'", idx + 1, val)
                    })?;
                    if mab == 0 {
                        return Err(format!("line {}: max_archive_bytes must be >= 1", idx + 1));
                    }
                    cfg.max_archive_bytes = mab;
                }
                "require_body_auth" => {
                    cfg.require_body_auth = match val {
                        "true" | "1" | "yes" => true,
                        "false" | "0" | "no" => false,
                        _ => {
                            return Err(format!(
                                "line {}: invalid bool require_body_auth '{}'",
                                idx + 1,
                                val
                            ));
                        }
                    };
                }
                other => {
                    return Err(format!("line {}: unknown config key '{}'", idx + 1, other));
                }
            }
        }
        Ok(cfg)
    }

    pub fn to_json(&self) -> String {
        format!(
            "{{\"idle_consolidation_ms\":{},\"checkpoint_every_events\":{},\"max_archived_segments\":{},\"max_archive_bytes\":{},\"require_body_auth\":{}}}",
            self.idle_consolidation_ms,
            self.checkpoint_every_events,
            self.max_archived_segments,
            self.max_archive_bytes,
            self.require_body_auth
        )
    }
}

/// Lock-free atomic operational counters exposed via `GET /metrics`.
#[derive(Debug, Default)]
pub struct RuntimeMetrics {
    pub requests_total: AtomicU64,
    pub requests_error: AtomicU64,
    pub observations_ingested: AtomicU64,
    pub steps_executed: AtomicU64,
    pub idle_consolidations: AtomicU64,
    pub idle_preemptions: AtomicU64,
    pub checkpoints_total: AtomicU64,
    pub backups_total: AtomicU64,
    pub auth_rejections: AtomicU64,
    pub intents_cancelled: AtomicU64,
    pub intents_preempted: AtomicU64,
    pub lexicon_teaches: AtomicU64,
    pub memory_searches: AtomicU64,
}

impl RuntimeMetrics {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn to_prometheus(&self, entities: usize, open_contradictions: usize, tick: u64, archived_segments: usize, indexed_docs: usize) -> String {
        format!(
            "# TYPE ultron_requests_total counter\n\
             ultron_requests_total {}\n\
             # TYPE ultron_requests_error_total counter\n\
             ultron_requests_error_total {}\n\
             # TYPE ultron_observations_ingested_total counter\n\
             ultron_observations_ingested_total {}\n\
             # TYPE ultron_steps_executed_total counter\n\
             ultron_steps_executed_total {}\n\
             # TYPE ultron_idle_consolidations_total counter\n\
             ultron_idle_consolidations_total {}\n\
             # TYPE ultron_idle_preemptions_total counter\n\
             ultron_idle_preemptions_total {}\n\
             # TYPE ultron_checkpoints_total counter\n\
             ultron_checkpoints_total {}\n\
             # TYPE ultron_backups_total counter\n\
             ultron_backups_total {}\n\
             # TYPE ultron_auth_rejections_total counter\n\
             ultron_auth_rejections_total {}\n\
             # TYPE ultron_intents_cancelled_total counter\n\
             ultron_intents_cancelled_total {}\n\
             # TYPE ultron_intents_preempted_total counter\n\
             ultron_intents_preempted_total {}\n\
             # TYPE ultron_lexicon_teaches_total counter\n\
             ultron_lexicon_teaches_total {}\n\
             # TYPE ultron_memory_searches_total counter\n\
             ultron_memory_searches_total {}\n\
             # TYPE ultron_world_entities gauge\n\
             ultron_world_entities {}\n\
             # TYPE ultron_open_contradictions gauge\n\
             ultron_open_contradictions {}\n\
             # TYPE ultron_server_tick gauge\n\
             ultron_server_tick {}\n\
             # TYPE ultron_archived_wal_segments gauge\n\
             ultron_archived_wal_segments {}\n\
             # TYPE ultron_indexed_memory_docs gauge\n\
             ultron_indexed_memory_docs {}\n",
            self.requests_total.load(Ordering::Relaxed),
            self.requests_error.load(Ordering::Relaxed),
            self.observations_ingested.load(Ordering::Relaxed),
            self.steps_executed.load(Ordering::Relaxed),
            self.idle_consolidations.load(Ordering::Relaxed),
            self.idle_preemptions.load(Ordering::Relaxed),
            self.checkpoints_total.load(Ordering::Relaxed),
            self.backups_total.load(Ordering::Relaxed),
            self.auth_rejections.load(Ordering::Relaxed),
            self.intents_cancelled.load(Ordering::Relaxed),
            self.intents_preempted.load(Ordering::Relaxed),
            self.lexicon_teaches.load(Ordering::Relaxed),
            self.memory_searches.load(Ordering::Relaxed),
            entities,
            open_contradictions,
            tick,
            archived_segments,
            indexed_docs,
        )
    }

    pub fn to_json(&self, entities: usize, open_contradictions: usize, tick: u64, archived_segments: usize, indexed_docs: usize) -> String {
        format!(
            "{{\"requests_total\":{},\"requests_error\":{},\"observations_ingested\":{},\"steps_executed\":{},\"idle_consolidations\":{},\"idle_preemptions\":{},\"checkpoints_total\":{},\"backups_total\":{},\"auth_rejections\":{},\"intents_cancelled\":{},\"intents_preempted\":{},\"lexicon_teaches\":{},\"memory_searches\":{},\"world_entities\":{},\"open_contradictions\":{},\"server_tick\":{},\"archived_wal_segments\":{},\"indexed_memory_docs\":{}}}",
            self.requests_total.load(Ordering::Relaxed),
            self.requests_error.load(Ordering::Relaxed),
            self.observations_ingested.load(Ordering::Relaxed),
            self.steps_executed.load(Ordering::Relaxed),
            self.idle_consolidations.load(Ordering::Relaxed),
            self.idle_preemptions.load(Ordering::Relaxed),
            self.checkpoints_total.load(Ordering::Relaxed),
            self.backups_total.load(Ordering::Relaxed),
            self.auth_rejections.load(Ordering::Relaxed),
            self.intents_cancelled.load(Ordering::Relaxed),
            self.intents_preempted.load(Ordering::Relaxed),
            self.lexicon_teaches.load(Ordering::Relaxed),
            self.memory_searches.load(Ordering::Relaxed),
            entities,
            open_contradictions,
            tick,
            archived_segments,
            indexed_docs,
        )
    }
}

/// Exports `snapshot.bin`, `wal.log`, `memory_index.bin`, and `archive/*.log` into `dest_dir`
/// alongside a SHA-256 verified `manifest.json`.
///
/// Rejects self-overlapping targets (`dest_dir` equal to or containing `store.dir()`, or inside
/// `store.dir()` outside `store.dir()/backups/<name>`) so backup can NEVER truncate live files (C1).
pub fn export_backup_bundle(
    store: &PersistentBrainStore,
    dest_dir: &Path,
) -> Result<String, PortError> {
    let err = |detail: String| PortError {
        adapter: "ultron-runtime:backup".to_string(),
        detail,
    };
    if dest_dir
        .components()
        .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err(err("backup dest_dir must not contain '..' segments".to_string()));
    }
    let canon_store = fs::canonicalize(store.dir())
        .map_err(|e| err(format!("canonicalize store dir failed: {}", e)))?;
    let backups_root = store.dir().join("backups");
    let allowed_backups_root = canon_store.join("backups");
    let intended_under_backups = dest_dir.starts_with(&backups_root) && dest_dir != backups_root;
    if !intended_under_backups {
        return Err(err(
            "backup dest_dir must be strictly inside store 'backups/' directory".to_string(),
        ));
    }
    let dest_archive = dest_dir.join("archive");
    // Pre-check deepest existing ancestor BEFORE `create_dir_all` so symlinked parents
    // or a symlinked `backups/` folder cannot escape `store.dir()/backups/` (`AUD-H14`)!
    let mut probe = dest_dir;
    while !probe.exists() {
        match probe.parent() {
            Some(p) if !p.as_os_str().is_empty() => probe = p,
            _ => break,
        }
    }
    if backups_root.exists() {
        let canon_backups = fs::canonicalize(&backups_root)
            .map_err(|e| err(format!("canonicalize backups dir failed: {}", e)))?;
        if !canon_backups.starts_with(&canon_store) || canon_backups == canon_store {
            return Err(err(
                "backup 'backups/' directory escapes live store root; refusing symlink".to_string(),
            ));
        }
        if probe.exists() {
            let canon_probe = fs::canonicalize(probe)
                .map_err(|e| err(format!("canonicalize dest_dir ancestor failed: {}", e)))?;
            if !canon_probe.starts_with(&canon_backups) {
                return Err(err(
                    "backup dest_dir ancestor escapes store 'backups/' directory".to_string(),
                ));
            }
        }
    } else if probe.exists() {
        let canon_probe = fs::canonicalize(probe)
            .map_err(|e| err(format!("canonicalize dest_dir ancestor failed: {}", e)))?;
        if canon_probe != canon_store {
            return Err(err(
                "backup dest_dir must be strictly inside store 'backups/' directory".to_string(),
            ));
        }
    }
    if dest_dir.exists() {
        let canon_existing = fs::canonicalize(dest_dir)
            .map_err(|e| err(format!("canonicalize dest_dir failed: {}", e)))?;
        if !canon_existing.starts_with(&allowed_backups_root)
            || canon_existing == allowed_backups_root
        {
            return Err(err(
                "backup dest_dir must be strictly inside store 'backups/' directory".to_string(),
            ));
        }
    }
    fs::create_dir_all(&dest_archive)
        .map_err(|e| err(format!("create backup dir failed: {}", e)))?;
    let canon_dest = fs::canonicalize(dest_dir)
        .map_err(|e| err(format!("canonicalize dest_dir failed: {}", e)))?;
    if !canon_dest.starts_with(&allowed_backups_root) || canon_dest == allowed_backups_root {
        return Err(err(
            "backup dest_dir must be strictly inside store 'backups/' directory".to_string(),
        ));
    }

    let mut entries: Vec<(String, u64, String)> = Vec::new();
    // Include auth state, anti-replay nonces, and calibrations so restore NEVER wipes keys/nonces!
    for fname in [
        "snapshot.bin",
        "wal.log",
        "memory_index.bin",
        "body_auth_state.json",
        "body_auth_nonces.json",
        "calibrations.json",
    ] {
        let src = store.dir().join(fname);
        if src.exists() {
            let dst = dest_dir.join(fname);
            let (sz, sha) = copy_and_hash(&src, &dst).map_err(err)?;
            entries.push((fname.to_string(), sz, sha));
        }
    }
    if store.archive_dir().exists() {
        let rd = fs::read_dir(store.archive_dir())
            .map_err(|e| err(format!("read archive dir failed: {}", e)))?;
        let mut names: Vec<PathBuf> = Vec::new();
        for item in rd {
            names.push(item.map_err(|e| err(format!("archive dir entry failed: {}", e)))?.path());
        }
        names.sort();
        for src in names {
            if src.extension().and_then(|s| s.to_str()) != Some("log") {
                continue;
            }
            if let Some(name) = src.file_name().and_then(|s| s.to_str()) {
                let dst = dest_archive.join(name);
                let (sz, sha) = copy_and_hash(&src, &dst).map_err(err)?;
                entries.push((format!("archive/{}", name), sz, sha));
            }
        }
    }

    let total_bytes: u64 = entries.iter().map(|e| e.1).sum();
    let files_json: Vec<String> = entries
        .iter()
        .map(|(p, sz, sha)| {
            format!(
                "{{\"path\":{},\"bytes\":{},\"sha256\":{}}}",
                json_escape(p),
                sz,
                json_escape(sha)
            )
        })
        .collect();
    let manifest = format!(
        "{{\"ok\":true,\"dest\":{},\"file_count\":{},\"total_bytes\":{},\"files\":[{}]}}",
        json_escape(&dest_dir.display().to_string()),
        entries.len(),
        total_bytes,
        files_json.join(",")
    );

    static TMP_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let seq = TMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = dest_dir.join(format!("manifest.{}.{}.tmp", std::process::id(), seq));
    let manifest_path = dest_dir.join("manifest.json");
    let mut f = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(&tmp)
        .map_err(|e| err(format!("create temp manifest failed: {}", e)))?;
    f.write_all(manifest.as_bytes())
        .map_err(|e| err(format!("write temp manifest failed: {}", e)))?;
    f.flush()
        .map_err(|e| err(format!("flush temp manifest failed: {}", e)))?;
    f.sync_all()
        .map_err(|e| err(format!("sync temp manifest failed: {}", e)))?;
    drop(f);
    fs::rename(&tmp, &manifest_path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        err(format!("rename manifest failed: {}", e))
    })?;
    Ok(manifest)
}

fn strip_comment_outside_quotes(raw: &str) -> &str {
    let mut in_quotes = false;
    let mut escaped = false;
    for (idx, ch) in raw.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' if in_quotes => escaped = true,
            '"' => in_quotes = !in_quotes,
            '#' if !in_quotes => return &raw[..idx],
            _ => {}
        }
    }
    raw
}

fn copy_and_hash(src: &Path, dst: &Path) -> Result<(u64, String), String> {
    let mut inp = File::open(src).map_err(|e| format!("open '{}' failed: {}", src.display(), e))?;
    let mut out = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(dst)
        .map_err(|e| format!("create '{}' failed: {}", dst.display(), e))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 8192];
    let mut total = 0u64;
    loop {
        let n = inp
            .read(&mut buf)
            .map_err(|e| format!("read '{}' failed: {}", src.display(), e))?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n])
            .map_err(|e| format!("write '{}' failed: {}", dst.display(), e))?;
        hasher.update(&buf[..n]);
        total += n as u64;
    }
    out.flush()
        .map_err(|e| format!("flush '{}' failed: {}", dst.display(), e))?;
    out.sync_all()
        .map_err(|e| format!("sync '{}' failed: {}", dst.display(), e))?;
    Ok((total, hasher.finalize_hex()))
}
