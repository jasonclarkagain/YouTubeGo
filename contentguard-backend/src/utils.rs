use anyhow::{Context, Result};
use std::path::Path;
use tokio::fs;
use chrono::{DateTime, Utc};

pub async fn copy_file(src: &str, dst: &str) -> Result<u64> {
    fs::copy(src, dst)
        .await
        .with_context(|| format!("Failed to copy {} to {}", src, dst))
}

pub fn file_hash(_path: &str) -> Result<String> {
    Ok("mock_hash".to_string())
}

pub fn init_logging(_level: &str) -> Result<()> {
    Ok(())
}

pub fn parse_iso(s: &str) -> Result<DateTime<Utc>> {
    s.parse::<DateTime<Utc>>().context("Failed to parse ISO date")
}

pub async fn ensure_dir(path: &str) -> Result<()> {
    let p = Path::new(path);
    if !p.exists() {
        fs::create_dir_all(p)
            .await
            .with_context(|| format!("Failed to create directory {}", path))?;
    }
    Ok(())
}
