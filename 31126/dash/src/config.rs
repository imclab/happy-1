use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub port: u16,
    pub process_interval_secs: u64,
    pub system_interval_secs: u64,
    pub daemon_interval_secs: u64,
    pub network_interval_secs: u64,
    pub login_item_interval_secs: u64,
    pub enable_nettop: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            port: 3141,
            process_interval_secs: 5,
            system_interval_secs: 2,
            daemon_interval_secs: 30,
            network_interval_secs: 10,
            login_item_interval_secs: 60,
            enable_nettop: false,
        }
    }
}

impl Config {
    pub fn path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("~/.config"))
            .join("dash")
            .join("config.json")
    }

    pub fn load() -> Self {
        let path = Self::path();
        match std::fs::read_to_string(&path) {
            Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) -> anyhow::Result<()> {
        let path = Self::path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(&path, content)?;
        Ok(())
    }

    pub fn set(&mut self, key: &str, value: &str) -> anyhow::Result<()> {
        match key {
            "port" => self.port = value.parse()?,
            "process_interval" => self.process_interval_secs = value.parse()?,
            "system_interval" => self.system_interval_secs = value.parse()?,
            "daemon_interval" => self.daemon_interval_secs = value.parse()?,
            "network_interval" => self.network_interval_secs = value.parse()?,
            "login_item_interval" => self.login_item_interval_secs = value.parse()?,
            "enable_nettop" => self.enable_nettop = value.parse()?,
            _ => anyhow::bail!("Unknown config key: {key}"),
        }
        Ok(())
    }

    pub fn get(&self, key: &str) -> anyhow::Result<String> {
        Ok(match key {
            "port" => self.port.to_string(),
            "process_interval" => self.process_interval_secs.to_string(),
            "system_interval" => self.system_interval_secs.to_string(),
            "daemon_interval" => self.daemon_interval_secs.to_string(),
            "network_interval" => self.network_interval_secs.to_string(),
            "login_item_interval" => self.login_item_interval_secs.to_string(),
            "enable_nettop" => self.enable_nettop.to_string(),
            _ => anyhow::bail!("Unknown config key: {key}"),
        })
    }
}
