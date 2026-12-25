//! Isolated out-of-process offline **YOLOv8 VisionTeacher** sidecar adapter (`EyeOrgan`).
//!
//! - Zero external crates (`std` + `ultron-connector::json`, `#![forbid(unsafe_code)]`).
//! - Communicates over private stdin/stdout JSONL (no TCP port, `YOLO_OFFLINE=1`, zero internet!).
//! - Sidecar crash NEVER crashes `EyeOrgan` or `ultron_connectord`.

use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

const MAX_EYE_LINE_BYTES: usize = 1024 * 1024;
const EYE_HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(120);
const EYE_RPC_TIMEOUT: Duration = Duration::from_secs(30);

use ultron_connector::json::{JsonVal, json_escape, parse_json};

use crate::retina::{PixelFormat, RawImage};
use crate::teacher::{VisionDetection, VisionTeacher};

fn encode_base64(data: &[u8]) -> String {
    const TBL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((data.len() + 2) / 3 * 4);
    let mut i = 0;
    while i < data.len() {
        let b0 = data[i] as u32;
        let b1 = if i + 1 < data.len() { data[i + 1] as u32 } else { 0 };
        let b2 = if i + 2 < data.len() { data[i + 2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TBL[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TBL[((triple >> 12) & 0x3F) as usize] as char);
        out.push(if i + 1 < data.len() {
            TBL[((triple >> 6) & 0x3F) as usize] as char
        } else {
            '='
        });
        out.push(if i + 2 < data.len() {
            TBL[(triple & 0x3F) as usize] as char
        } else {
            '='
        });
        i += 3;
    }
    out
}

#[derive(Clone, Debug)]
pub struct EyeSidecarConfig {
    pub python_exe: PathBuf,
    pub script_path: PathBuf,
    pub model_path: PathBuf,
    pub depth_model: Option<PathBuf>,
    pub device: String,
    pub conf_threshold: f64,
    pub imgsz: u32,
}

impl EyeSidecarConfig {
    pub fn is_available(&self) -> bool {
        self.python_exe.is_file() && self.script_path.is_file() && self.model_path.is_file()
    }
}

pub struct EyeMlSidecar {
    child: Child,
    stdin: ChildStdin,
    line_rx: Mutex<Receiver<Result<String, String>>>,
    timed_out: bool,
    pub model_id: String,
    pub active_ep: String,
    pub depth_ready: bool,
    pub depth_ep: Option<String>,
    pub conf_threshold: f64,
    pub imgsz: u32,
}

impl EyeMlSidecar {
    pub fn spawn(cfg: &EyeSidecarConfig) -> Result<Self, String> {
        if !cfg.is_available() {
            return Err(format!(
                "Eye ML sidecar prerequisites missing (py='{}', script='{}', model='{}')",
                cfg.python_exe.display(),
                cfg.script_path.display(),
                cfg.model_path.display()
            ));
        }
        let mut cmd_args = vec![
            "--model".to_string(),
            path_str(&cfg.model_path)?.to_string(),
            "--device".to_string(),
            cfg.device.clone(),
            "--conf".to_string(),
            format!("{:.3}", cfg.conf_threshold.clamp(0.05, 0.99)),
            "--imgsz".to_string(),
            cfg.imgsz.clamp(64, 1280).to_string(),
        ];
        if let Some(ref dm) = cfg.depth_model {
            if dm.is_dir() {
                cmd_args.push("--depth-model".to_string());
                cmd_args.push(path_str(dm)?.to_string());
            }
        }
        let mut child = Command::new(&cfg.python_exe)
            .arg(&cfg.script_path)
            .args(&cmd_args)
            .env("HF_HUB_OFFLINE", "1")
            .env("TRANSFORMERS_OFFLINE", "1")
            .env("YOLO_OFFLINE", "1")
            .env("ULTRALYTICS_AUTOINSTALL", "0")
            .env("PYTHONUTF8", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("spawn eye_ml_sidecar failed: {}", e))?;

        let stdin = match child.stdin.take() {
            Some(s) => s,
            None => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("missing eye sidecar stdin".to_string());
            }
        };
        let stdout_raw = match child.stdout.take() {
            Some(s) => s,
            None => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("missing eye sidecar stdout".to_string());
            }
        };
        // Dedicated bounded reader thread so hung YOLO/Depth inference NEVER freezes `ultron_connectord` (`AUD-C09`)!
        let (line_tx, line_rx) = mpsc::sync_channel::<Result<String, String>>(4);
        thread::spawn(move || {
            let mut reader = BufReader::new(stdout_raw);
            loop {
                let mut line = String::new();
                let res = (&mut reader)
                    .take((MAX_EYE_LINE_BYTES + 1) as u64)
                    .read_line(&mut line);
                match res {
                    Ok(0) => break,
                    Ok(n) if n > MAX_EYE_LINE_BYTES => {
                        let _ = line_tx.try_send(Err("eye sidecar line exceeded MAX_EYE_LINE_BYTES".to_string()));
                        break;
                    }
                    Ok(_) => {
                        if line_tx.send(Ok(line)).is_err() {
                            break;
                        }
                    }
                    Err(e) => {
                        let _ = line_tx.try_send(Err(format!("read eye sidecar failed: {}", e)));
                        break;
                    }
                }
            }
        });

        let line = match line_rx.recv_timeout(EYE_HANDSHAKE_TIMEOUT) {
            Ok(Ok(l)) => l,
            Ok(Err(e)) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(e);
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("eye_ml_sidecar handshake timed out".to_string());
            }
        };
        let val = match parse_json(line.trim()) {
            Ok(v) => v,
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(e);
            }
        };
        let Some(obj) = val.as_obj() else {
            let _ = child.kill();
            let _ = child.wait();
            return Err("eye sidecar handshake not JSON object".to_string());
        };
        if obj.get("ok").and_then(JsonVal::as_bool) != Some(true) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("eye sidecar handshake rejected: {}", line.trim()));
        }
        let model_id = obj
            .get("model_id")
            .and_then(JsonVal::as_str)
            .unwrap_or("yolov8")
            .to_string();
        let active_ep = obj
            .get("active_ep")
            .and_then(JsonVal::as_str)
            .unwrap_or("CPU")
            .to_string();
        let depth_ready = obj
            .get("depth_ready")
            .and_then(JsonVal::as_bool)
            .unwrap_or(false);
        let depth_ep = obj
            .get("depth_ep")
            .and_then(JsonVal::as_str)
            .map(str::to_string);
        Ok(Self {
            child,
            stdin,
            line_rx: Mutex::new(line_rx),
            timed_out: false,
            model_id,
            active_ep,
            depth_ready,
            depth_ep,
            conf_threshold: cfg.conf_threshold.clamp(0.05, 0.99),
            imgsz: cfg.imgsz.clamp(64, 1280),
        })
    }

    fn roundtrip(&mut self, req_json: &str) -> Result<JsonVal, String> {
        if self.timed_out {
            return Err("eye_ml_sidecar disabled after prior timeout".to_string());
        }
        self.stdin
            .write_all(req_json.as_bytes())
            .and_then(|_| self.stdin.write_all(b"\n"))
            .and_then(|_| self.stdin.flush())
            .map_err(|e| format!("write eye sidecar failed: {}", e))?;
        let rx_res = {
            let rx = self
                .line_rx
                .lock()
                .map_err(|_| "eye sidecar rx lock poisoned".to_string())?;
            rx.recv_timeout(EYE_RPC_TIMEOUT)
        };
        let line = match rx_res {
            Ok(Ok(l)) => l,
            Ok(Err(e)) => {
                let _ = self.child.kill();
                let _ = self.child.wait();
                self.timed_out = true;
                return Err(e);
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                let _ = self.child.kill();
                let _ = self.child.wait();
                self.timed_out = true;
                return Err("eye_ml_sidecar roundtrip timed out; child killed".to_string());
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                let _ = self.child.kill();
                let _ = self.child.wait();
                self.timed_out = true;
                return Err("eye_ml_sidecar closed stdout (process exited)".to_string());
            }
        };
        let val = parse_json(line.trim())?;
        let obj = val.as_obj().ok_or("eye sidecar response not JSON object")?;
        if obj.get("ok").and_then(JsonVal::as_bool) != Some(true) {
            let err = obj
                .get("error")
                .and_then(JsonVal::as_str)
                .unwrap_or("eye_sidecar_error");
            return Err(err.to_string());
        }
        Ok(val)
    }
}

impl VisionTeacher for EyeMlSidecar {
    fn execution_provider(&self) -> &'static str {
        if self.active_ep.starts_with("CUDA") {
            "CUDA"
        } else {
            "CPU"
        }
    }

    fn detect(&mut self, img: &RawImage<'_>) -> Result<Vec<VisionDetection>, String> {
        if img.width == 0 || img.height == 0 || img.width > 4096 || img.height > 4096 {
            return Err(format!("invalid image dimensions {}x{} (max 4096)", img.width, img.height));
        }
        let fmt = match img.format {
            PixelFormat::Bgra32 => "bgra",
            PixelFormat::Rgba32 => "rgba",
            PixelFormat::Rgb24 => "rgb",
        };
        let bpp = img.format.bytes_per_pixel();
        let row_bytes = (img.width as usize)
            .checked_mul(bpp)
            .ok_or("image row byte overflow")?;
        let expected_len = row_bytes
            .checked_mul(img.height as usize)
            .ok_or("image byte length overflow")?;
        let stride = img.row_pitch.unwrap_or(row_bytes);
        if stride < row_bytes {
            return Err("row_pitch smaller than width * bpp".to_string());
        }
        let packed_buf: Vec<u8>;
        let packed: &[u8] = if stride == row_bytes && img.data.len() == expected_len {
            img.data
        } else {
            let mut tmp = Vec::with_capacity(expected_len);
            for y in 0..(img.height as usize) {
                let start = y * stride;
                let end = start + row_bytes;
                if end > img.data.len() {
                    return Err("image buffer shorter than height * stride".to_string());
                }
                tmp.extend_from_slice(&img.data[start..end]);
            }
            packed_buf = tmp;
            &packed_buf
        };
        let b64 = encode_base64(packed);
        let req = format!(
            "{{\"op\":\"detect\",\"width\":{},\"height\":{},\"format\":{},\"conf\":{:.3},\"imgsz\":{},\"pixels_b64\":{}}}",
            img.width,
            img.height,
            json_escape(fmt),
            self.conf_threshold,
            self.imgsz,
            json_escape(&b64),
        );
        let val = self.roundtrip(&req)?;
        let Some(arr) = val
            .as_obj()
            .and_then(|o| o.get("detections"))
            .and_then(JsonVal::as_arr)
        else {
            return Ok(Vec::new());
        };
        let mut out = Vec::new();
        for item in arr {
            let Some(o) = item.as_obj() else { continue; };
            let Some(label) = o.get("label").and_then(JsonVal::as_str) else { continue; };
            let confidence = o
                .get("confidence")
                .and_then(JsonVal::as_f64)
                .filter(|c| c.is_finite())
                .map(|c| c.clamp(0.0, 1.0));
            let bbox_norm = match o.get("bbox_norm").and_then(JsonVal::as_arr) {
                Some(b) if b.len() == 4 => {
                    let (Some(x1), Some(y1), Some(x2), Some(y2)) = (
                        b[0].as_f64(),
                        b[1].as_f64(),
                        b[2].as_f64(),
                        b[3].as_f64(),
                    ) else {
                        continue;
                    };
                    if ![x1, y1, x2, y2].iter().all(|v| v.is_finite()) || x2 <= x1 || y2 <= y1 {
                        continue;
                    }
                    [
                        x1.clamp(0.0, 1.0),
                        y1.clamp(0.0, 1.0),
                        x2.clamp(0.0, 1.0),
                        y2.clamp(0.0, 1.0),
                    ]
                }
                _ => continue,
            };
            let depth_rel_norm = o
                .get("depth_rel_norm")
                .and_then(JsonVal::as_f64)
                .filter(|d| d.is_finite())
                .map(|d| d.clamp(0.0, 1.0));
            // Monocular relative depth from Depth-Anything is NEVER metric (`AUD-M41`).
            let depth_is_metric = false;
            let occluded_by = o
                .get("occluded_by")
                .and_then(JsonVal::as_str)
                .map(str::to_string);
            out.push(VisionDetection {
                label: label.to_string(),
                confidence,
                bbox_norm,
                depth_rel_norm,
                depth_is_metric,
                occluded_by,
            });
        }
        Ok(out)
    }
}

impl Drop for EyeMlSidecar {
    fn drop(&mut self) {
        if !self.timed_out {
            let _ = self.stdin.write_all(b"{\"op\":\"shutdown\"}\n");
            let _ = self.stdin.flush();
            for _ in 0..10 {
                if self.child.try_wait().ok().flatten().is_some() {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn path_str(p: &Path) -> Result<&str, String> {
    p.to_str()
        .ok_or_else(|| format!("non-UTF8 path '{}'", p.display()))
}
