#[derive(Debug, Clone)]
pub struct AppConfig {
    pub api_key: String,
    pub gpu: GpuConfig,
}

#[derive(Debug, Clone)]
pub struct GpuConfig {
    pub enabled: bool,
}

impl AppConfig {
    pub fn load() -> anyhow::Result<Self> {
        Ok(Self {
            api_key: "default".to_string(),
            gpu: GpuConfig { enabled: false },
        })
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self { 
            api_key: "default".to_string(),
            gpu: GpuConfig { enabled: false }
        }
    }
}
