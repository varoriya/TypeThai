//! User configuration, loaded from `%APPDATA%\TypeThai\config.toml`.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Master on/off switch for auto-correction.
    pub enabled: bool,
    /// Minimum word length before auto-correction is considered.
    pub min_word_len: usize,
    /// Correct mid-word once this many characters look like the wrong layout,
    /// without waiting for a space (Thai rarely uses spaces between words).
    pub eager_correct: bool,
    /// Character count that triggers eager correction.
    pub eager_len: usize,
    /// Also switch the OS keyboard layout after a correction.
    pub switch_layout: bool,
    /// Write each analysed word + decision to `%APPDATA%\TypeThai\log.txt`.
    pub debug_log: bool,
    /// Process names (lower-case, without `.exe`) where TypeThai stays passive.
    pub app_blacklist: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: true,
            min_word_len: 2,
            eager_correct: true,
            eager_len: 5,
            switch_layout: true,
            debug_log: false,
            app_blacklist: vec![
                "cmd".into(),
                "powershell".into(),
                "windowsterminal".into(),
            ],
        }
    }
}

impl Config {
    /// Path to the config file under `%APPDATA%\TypeThai\`.
    pub fn path() -> PathBuf {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        base.join("TypeThai").join("config.toml")
    }

    /// Load the config, creating a default file if none exists.
    pub fn load_or_default() -> Self {
        let path = Self::path();
        if let Ok(text) = std::fs::read_to_string(&path) {
            if let Ok(cfg) = toml::from_str::<Config>(&text) {
                return cfg;
            }
        }
        let cfg = Config::default();
        let _ = cfg.save();
        cfg
    }

    /// Persist the config to disk, creating parent directories as needed.
    pub fn save(&self) -> std::io::Result<()> {
        let path = Self::path();
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let text = toml::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        std::fs::write(path, text)
    }
}
