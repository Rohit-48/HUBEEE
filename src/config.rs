use std::env;
use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};

use crate::models::DevHubConfig;

pub fn default_root_path() -> PathBuf {
    home_dir().join("Dev")
}

pub fn config_dir() -> PathBuf {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".config"))
        .join("devhub")
}

pub fn config_path() -> PathBuf {
    config_dir().join("settings.json")
}

pub fn legacy_config_path() -> PathBuf {
    config_dir().join("config.json")
}

pub fn projects_path() -> PathBuf {
    config_dir().join("projects.json")
}

pub fn sessions_path() -> PathBuf {
    config_dir().join("sessions.json")
}

pub fn ideas_path() -> PathBuf {
    config_dir().join("ideas.json")
}

#[allow(dead_code)]
pub fn cache_path() -> PathBuf {
    data_dir().join("cache.json")
}

pub fn data_dir() -> PathBuf {
    env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".local").join("share"))
        .join("devhub")
}

pub fn ensure_config_dir() -> Result<()> {
    fs::create_dir_all(config_dir()).context("failed to create DevHub config directory")
}

pub fn ensure_data_dir() -> Result<()> {
    fs::create_dir_all(data_dir()).context("failed to create DevHub data directory")
}

pub fn load_config() -> Result<DevHubConfig> {
    let path = if config_path().exists() {
        config_path()
    } else {
        legacy_config_path()
    };
    if !path.exists() {
        return Ok(DevHubConfig::new(default_root_path()));
    }

    let data = fs::read_to_string(&path).with_context(|| format!("failed to read {}", path.display()))?;
    let config = serde_json::from_str(&data).with_context(|| format!("failed to parse {}", path.display()))?;
    Ok(config)
}

pub fn save_config(config: &DevHubConfig) -> Result<()> {
    ensure_config_dir()?;
    let data = serde_json::to_string_pretty(config).context("failed to serialize config")?;
    fs::write(config_path(), data).context("failed to write config")
}

fn home_dir() -> PathBuf {
    env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}
