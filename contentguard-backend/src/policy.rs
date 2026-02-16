use std::sync::Arc;
use crate::config::AppConfig;

pub struct PolicyManager;

impl PolicyManager {
    pub async fn new(_config: Arc<AppConfig>) -> anyhow::Result<Self> {
        Ok(Self)
    }
    pub fn get_all_policies(&self) -> Vec<String> {
        vec![]
    }
    pub async fn update_policies(&self, _force: bool) -> anyhow::Result<bool> {
        Ok(true)
    }
}
