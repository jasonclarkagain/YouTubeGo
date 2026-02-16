use serde::{Deserialize, Serialize};
use crate::analysis::{AnalysisReport, AnalysisProgress};
use crate::fix::FixType;

#[derive(Debug, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
    pub gpu_enabled: bool,
    pub gpu_available: bool,
    pub models_loaded: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct AnalyzeRequest {
    pub video_path: String,
    pub depth: Option<crate::analysis::AnalysisDepth>,
}

#[derive(Debug, Serialize)]
pub struct AnalyzeResponse {
    pub job_id: String,
    pub status: String,
    pub expected_duration: u64,
    pub estimated_seconds: u64,
}

#[derive(Debug, Serialize)]
pub struct ReportResponse {
    pub status: String,
    pub report: Option<AnalysisReport>,
    pub progress: Option<AnalysisProgress>,
    pub job_id: String,
}

#[derive(Debug, Deserialize)]
pub struct FixRequest {
    pub video_path: String,
    pub output_path: String,
    pub issue_id: Option<String>,
    pub report_id: String,
    pub fix_type: Option<FixType>,
    pub intensity: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Issue {
    pub id: String,
    pub kind: String,
    pub timestamp: f64,
}
