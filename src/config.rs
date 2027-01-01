use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub model_dir: PathBuf,
    pub last_backend: Option<String>,
    pub last_model: Option<String>,
    pub output_dir: Option<PathBuf>,
    pub granularity: String,
    pub save_txt: bool,
    pub save_srt: bool,
    pub cuda_path: Option<PathBuf>,
    pub language: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            model_dir: dirs::config_dir()
                .unwrap_or_else(|| std::env::temp_dir())
                .join("whisper-gui")
                .join("models"),
            last_backend: None,
            last_model: None,
            output_dir: None,
            granularity: "segment".to_string(),
            save_txt: true,
            save_srt: true,
            cuda_path: None,
            language: "en".to_string(),
        }
    }
}

impl AppConfig {
    pub fn config_path() -> Option<PathBuf> {
        dirs::config_dir().map(|d| d.join("whisper-gui").join("config.json"))
    }

    pub fn load() -> Self {
        if let Some(path) = Self::config_path() {
            if let Ok(data) = fs::read_to_string(&path) {
                if let Ok(cfg) = serde_json::from_str::<AppConfig>(&data) {
                    return cfg;
                }
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        if let Some(path) = Self::config_path() {
            if let Some(parent) = path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if let Ok(data) = serde_json::to_string_pretty(self) {
                let _ = fs::write(&path, data);
            }
        }
    }

    pub fn model_dir(&self) -> &Path {
        &self.model_dir
    }
}
