//! Pluggable async teacher trait for heavy GPU models (`ort` YOLO11n / MediaPipe / PP-OCR
//! targeting `TensorRT -> CUDA 12.8+ -> DirectML -> CPU`).

use crate::retina::RawImage;

#[derive(Clone, Debug, PartialEq)]
pub struct VisionDetection {
    pub label: String,
    pub confidence: Option<f64>,
    pub bbox_norm: [f64; 4],
}

pub trait VisionTeacher: Send + Sync {
    fn execution_provider(&self) -> &'static str;
    fn detect(&mut self, img: &RawImage<'_>) -> Result<Vec<VisionDetection>, String>;
}
