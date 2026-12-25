//! Stride-safe, sRGB-linearized Retina processor with reusable scratch buffers,
//! native-pixel Laplacian sharpness, peak-neighborhood focus region, solid-cover occlusion
//! detection, and glare flagging (`docs/07 §5`).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PixelFormat {
    Rgb24,
    Rgba32,
    Bgra32,
}

impl PixelFormat {
    pub fn bytes_per_pixel(self) -> usize {
        match self {
            Self::Rgb24 => 3,
            Self::Rgba32 | Self::Bgra32 => 4,
        }
    }
}

#[derive(Clone, Debug)]
pub struct RawImage<'a> {
    pub width: u32,
    pub height: u32,
    /// Optional row stride in bytes (handles DXGI `RowPitch > width * 4`).
    pub row_pitch: Option<usize>,
    pub format: PixelFormat,
    pub data: &'a [u8],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FocusRegion {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub peak_delta: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RetinaSummary {
    pub mean_luma: f64,
    pub luma_variance: f64,
    pub sharpness_laplacian: f64,
    pub scene_diff_ratio: f64,
    pub is_occluded: bool,
    pub is_glare: bool,
    pub is_blurry: bool,
    /// Honest brightness bucket (`dark` / `mid` / `bright`) — never guesses semantic room type!
    pub luma_bucket: &'static str,
    pub focus_region: Option<FocusRegion>,
}

fn srgb_to_linear(u: u8) -> f64 {
    let c = u as f64 / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

#[inline]
fn pixel_luma(img: &RawImage<'_>, stride: usize, x: usize, y: usize) -> f64 {
    let off = y * stride + x * img.format.bytes_per_pixel();
    let (r, g, b) = match img.format {
        PixelFormat::Rgb24 | PixelFormat::Rgba32 => (img.data[off], img.data[off + 1], img.data[off + 2]),
        PixelFormat::Bgra32 => (img.data[off + 2], img.data[off + 1], img.data[off]),
    };
    0.2126 * srgb_to_linear(r) + 0.7152 * srgb_to_linear(g) + 0.0722 * srgb_to_linear(b)
}

pub struct RetinaProcessor {
    grid_w: usize,
    grid_h: usize,
    grid: Vec<f64>,
    counts: Vec<u64>,
    prev_grid: Option<Vec<f64>>,
}

impl RetinaProcessor {
    pub fn new(grid_w: usize, grid_h: usize) -> Self {
        let gw = grid_w.max(4);
        let gh = grid_h.max(4);
        Self {
            grid_w: gw,
            grid_h: gh,
            grid: vec![0.0; gw * gh],
            counts: vec![0u64; gw * gh],
            prev_grid: None,
        }
    }

    pub fn process(
        &mut self,
        img: &RawImage<'_>,
        blur_threshold: f64,
        motion_cell_threshold: f64,
    ) -> Result<RetinaSummary, String> {
        if !blur_threshold.is_finite()
            || blur_threshold < 0.0
            || !motion_cell_threshold.is_finite()
            || motion_cell_threshold < 0.0
        {
            return Err("invalid retina thresholds (must be finite and non-negative)".to_string());
        }
        let bpp = img.format.bytes_per_pixel();
        let min_row = (img.width as usize)
            .checked_mul(bpp)
            .ok_or_else(|| "image row width overflow".to_string())?;
        let stride = img.row_pitch.unwrap_or(min_row);
        if stride < min_row {
            return Err(format!("row_pitch {} < min row bytes {}", stride, min_row));
        }
        let expected = stride
            .checked_mul(img.height as usize)
            .ok_or_else(|| "image buffer size overflow".to_string())?;
        if img.width == 0 || img.height == 0 || img.data.len() < expected {
            return Err(format!(
                "invalid raw image buffer ({} < expected {})",
                img.data.len(),
                expected
            ));
        }

        let gw = self.grid_w;
        let gh = self.grid_h;
        self.grid.fill(0.0);
        self.counts.fill(0);

        let w = img.width as usize;
        let h = img.height as usize;
        for y in 0..h {
            let gy = (y * gh) / h;
            for x in 0..w {
                let gx = (x * gw) / w;
                let idx = gy * gw + gx;
                self.grid[idx] += pixel_luma(img, stride, x, y);
                self.counts[idx] += 1;
            }
        }
        for i in 0..self.grid.len() {
            if self.counts[i] > 0 {
                self.grid[i] /= self.counts[i] as f64;
            }
        }

        let n = self.grid.len() as f64;
        let mean_luma = self.grid.iter().sum::<f64>() / n;
        let luma_variance = self
            .grid
            .iter()
            .map(|v| {
                let d = *v - mean_luma;
                d * d
            })
            .sum::<f64>()
            / n;

        // Native-resolution sampled Laplacian variance (not averaged 16x12 grid!).
        let sharpness_laplacian = if w >= 3 && h >= 3 {
            let step_x = (w / 64).max(1);
            let step_y = (h / 48).max(1);
            let mut sum = 0.0f64;
            let mut sum_sq = 0.0f64;
            let mut cnt = 0u64;
            let mut y = 1usize;
            while y + 1 < h {
                let mut x = 1usize;
                while x + 1 < w {
                    let lap = pixel_luma(img, stride, x - 1, y)
                        + pixel_luma(img, stride, x + 1, y)
                        + pixel_luma(img, stride, x, y - 1)
                        + pixel_luma(img, stride, x, y + 1)
                        - 4.0 * pixel_luma(img, stride, x, y);
                    sum += lap;
                    sum_sq += lap * lap;
                    cnt += 1;
                    x += step_x;
                }
                y += step_y;
            }
            if cnt > 0 {
                let mean = sum / cnt as f64;
                (sum_sq / cnt as f64 - mean * mean).max(0.0)
            } else {
                0.0
            }
        } else {
            0.0
        };

        // Frame-0 has no previous reference -> report 0.0 diff honestly instead of fake 1.0!
        let mut scene_diff_ratio = 0.0;
        let mut focus_region = None;
        if let Some(ref prev) = self.prev_grid {
            let mut sum_delta = 0.0;
            let mut peak_delta = 0.0f64;
            let mut peak_pos = (0usize, 0usize);
            for gy in 0..gh {
                for gx in 0..gw {
                    let idx = gy * gw + gx;
                    let d = (self.grid[idx] - prev[idx]).abs();
                    sum_delta += d;
                    if d > peak_delta {
                        peak_delta = d;
                        peak_pos = (gx, gy);
                    }
                }
            }
            scene_diff_ratio = sum_delta / n;
            if peak_delta >= motion_cell_threshold {
                // Local neighborhood around the peak delta cell (never stretched across opposite corners!).
                let (px, py) = peak_pos;
                let mut min_x = px;
                let mut max_x = px;
                let mut min_y = py;
                let mut max_y = py;
                let x0 = px.saturating_sub(2);
                let x1 = (px + 2).min(gw - 1);
                let y0 = py.saturating_sub(2);
                let y1 = (py + 2).min(gh - 1);
                for gy in y0..=y1 {
                    for gx in x0..=x1 {
                        let d = (self.grid[gy * gw + gx] - prev[gy * gw + gx]).abs();
                        if d >= motion_cell_threshold {
                            min_x = min_x.min(gx);
                            max_x = max_x.max(gx);
                            min_y = min_y.min(gy);
                            max_y = max_y.max(gy);
                        }
                    }
                }
                focus_region = Some(FocusRegion {
                    x: min_x as f64 / gw as f64,
                    y: min_y as f64 / gh as f64,
                    w: (max_x - min_x + 1) as f64 / gw as f64,
                    h: (max_y - min_y + 1) as f64 / gh as f64,
                    peak_delta,
                });
            }
        }
        match self.prev_grid {
            Some(ref mut prev) => prev.copy_from_slice(&self.grid),
            None => self.prev_grid = Some(self.grid.clone()),
        }

        // Solid black, gray, OR white lens covers all collapse variance below 1e-4!
        let is_occluded = luma_variance < 1e-4 && sharpness_laplacian < 1e-6;
        let is_glare = !is_occluded && mean_luma > 0.92;
        let is_blurry = !is_occluded && sharpness_laplacian < blur_threshold;
        let luma_bucket = if mean_luma < 0.15 {
            "dark"
        } else if mean_luma > 0.65 {
            "bright"
        } else {
            "mid"
        };

        Ok(RetinaSummary {
            mean_luma,
            luma_variance,
            sharpness_laplacian,
            scene_diff_ratio,
            is_occluded,
            is_glare,
            is_blurry,
            luma_bucket,
            focus_region,
        })
    }
}
