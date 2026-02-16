use std::sync::Arc;
use crate::config::AppConfig;
use crate::analysis::AnalysisReport;
use crate::types::Issue;

pub struct FixEngine;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum FixType {
    Blur,
    Mute,
}

impl FixEngine {
    pub fn new(_config: &Arc<AppConfig>) -> anyhow::Result<Self> {
        Ok(Self)
    }
    
    pub async fn apply_fixes(&self, _in: &str, _rep: &AnalysisReport, _out: &str, _intensity: f64) -> anyhow::Result<()> {
        Ok(())
    }

    pub async fn preview_fix(&self, _path: &str, _issue: &Issue, _type: FixType, _preview: &str) -> anyhow::Result<()> {
        Ok(())
    }
}
