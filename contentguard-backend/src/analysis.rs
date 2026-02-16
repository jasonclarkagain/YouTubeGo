use serde::{Serialize, Deserialize};
use std::sync::Arc;
use crate::config::AppConfig;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum AnalysisDepth {
    Fast,
    Standard,
    Deep,
    Full,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AnalysisReport {
    pub status: String,
    pub findings: Vec<String>,
    pub violations: Vec<String>, // main.rs needs this field
    pub confidence: f32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AnalysisProgress {
    pub percent_complete: f32,
    pub current_stage: String,
}

pub struct StrikeDetector;
impl StrikeDetector {
    pub fn new() -> Self { Self }
    pub fn analyze_frame(&self, _data: &[u8], _w: u32, _h: u32) -> Result<bool, String> {
        Ok(false)
    }
}

pub struct ContentAnalyzer;
impl ContentAnalyzer {
    // Note: Using anyhow::Result or Box<dyn Error> to satisfy the '?' in main.rs
    pub async fn new(_config: Arc<AppConfig>, _gpu: bool) -> anyhow::Result<Self> {
        Ok(Self)
    }
    
    pub async fn analyze_video(&self, _path: &str, _depth: AnalysisDepth) -> anyhow::Result<AnalysisReport> {
        Ok(AnalysisReport {
            status: "Success".to_string(),
            findings: vec![],
            violations: vec![],
            confidence: 1.0,
        })
    }
}
