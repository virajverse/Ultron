//! Pluggable async teacher trait for heavy GPU models (`ort` YOLO11n / MediaPipe / PP-OCR
//! targeting `TensorRT -> CUDA 12.8+ -> DirectML -> CPU`).

use crate::retina::RawImage;

#[derive(Clone, Debug, PartialEq)]
pub struct VisionDetection {
    pub label: String,
    pub confidence: Option<f64>,
    pub bbox_norm: [f64; 4],
    /// Monocular relative closeness in `[0.0, 1.0]` (`1.0` = closest, `0.0` = farthest), if depth model attached.
    pub depth_rel_norm: Option<f64>,
    /// Strictly `false` for monocular depth estimators; only `true` for calibrated metric stereo/LiDAR.
    pub depth_is_metric: bool,
    /// Optional foreground label estimated to overlap in front of this object (`2D IoU > 0.10` and closer).
    pub occluded_by: Option<String>,
}

pub trait VisionTeacher: Send + Sync {
    fn execution_provider(&self) -> &'static str;
    fn detect(&mut self, img: &RawImage<'_>) -> Result<Vec<VisionDetection>, String>;
}
