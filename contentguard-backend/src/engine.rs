use std::sync::Arc;
use crate::analysis::StrikeDetector;

pub struct AnalysisEngine {
    detector: Arc<StrikeDetector>,
}

impl AnalysisEngine {
    pub fn new(detector: Arc<StrikeDetector>) -> Self {
        Self { detector }
    }

    pub async fn run(&self) -> anyhow::Result<()> {
        // Engine logic loop here
        Ok(())
    }
}
