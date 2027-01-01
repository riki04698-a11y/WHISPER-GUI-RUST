use anyhow::{anyhow, Result};
use log::{info, warn};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq)]
pub enum BackendKind {
    FasterWhisper,
    OpenAIWhisper,
    WhisperCpp,
}

#[derive(Debug, Clone)]
pub struct WhisperBackend {
    pub kind: BackendKind,
    pub name: &'static str,
    pub available: bool,
    pub executable: Option<PathBuf>,
    pub model_dirs: Vec<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredModel {
    pub label: String,
    pub path: PathBuf,
    pub backend: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FFmpegInfo {
    pub available: bool,
    pub path: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CUDAInfo {
    pub available: bool,
    pub paths: Vec<PathBuf>,
}

pub fn detect_ffmpeg() -> FFmpegInfo {
    let path = which::which("ffmpeg").ok();
    FFmpegInfo {
        available: path.is_some(),
        path,
    }
}

pub fn detect_cuda_paths() -> CUDAInfo {
    let known = vec![
        PathBuf::from(r"C:\Program Files\NVIDIA GPU Computing Toolkit\CUDA\v12\bin"),
        PathBuf::from(r"C:\Program Files\NVIDIA GPU Computing Toolkit\CUDA\v11\bin"),
        PathBuf::from(r"C:\Program Files\NVIDIA GPU Computing Toolkit\CUDA\v10\bin"),
        PathBuf::from(r"C:\Program Files\NVIDIA Corporation\NVIDIA Video Effects"),
    ];
    let paths: Vec<PathBuf> = known.into_iter().filter(|d| d.exists()).collect();
    CUDAInfo {
        available: !paths.is_empty(),
        paths,
    }
}

pub fn detect_backends() -> Vec<WhisperBackend> {
    let mut backends: Vec<WhisperBackend> = Vec::new();

    // whisper.cpp CLI
    for exe in &["whisper-cli", "whisper", "whisper.exe"] {
        if let Ok(p) = which::which(exe) {
            backends.push(WhisperBackend {
                kind: BackendKind::WhisperCpp,
                name: "whisper.cpp",
                available: true,
                executable: Some(p),
                model_dirs: vec![],
            });
            break;
        }
    }

    backends
}

pub fn scan_models(backend: &WhisperBackend) -> Vec<DiscoveredModel> {
    let mut models: Vec<DiscoveredModel> = Vec::new();
    for d in &backend.model_dirs {
        if !d.exists() {
            continue;
        }
        for entry in walkdir::WalkDir::new(d)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
        {
            let path = entry.path();
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            match backend.kind {
                BackendKind::WhisperCpp => {
                    if ext == "bin" || ext == "pt" {
                        models.push(DiscoveredModel {
                            label: path.file_stem().and_then(|s| s.to_str()).unwrap_or("model").to_string(),
                            path: path.to_path_buf(),
                            backend: backend.name.to_string(),
                        });
                    }
                }
                _ => {}
            }
        }
    }
    models
}

pub fn apply_cuda_env(cuda: &CUDAInfo) {
    for d in &cuda.paths {
        let current = std::env::var("PATH").unwrap_or_default();
        if !current.split(std::path::MAIN_SEPARATOR).any(|s| s == d.to_str().unwrap_or("")) {
            let new = if current.is_empty() {
                d.to_str().unwrap_or("").to_string()
            } else {
                format!("{}{}{}", current, std::path::MAIN_SEPARATOR, d.display())
            };
            let _ = std::env::set_var("PATH", &new);
            info!("Added CUDA path to PATH: {}", d.display());
        }
    }
}

pub fn ensure_dir(path: &Path) -> Result<()> {
    if !path.exists() {
        fs::create_dir_all(path).map_err(|e| anyhow!("failed to create {}: {}", path.display(), e))?;
    }
    Ok(())
}

pub fn scan_media_files(folder: &Path) -> Vec<PathBuf> {
    const EXTENSIONS: &[&str] = &[
        "mp4", "avi", "mkv", "mov", "mp3", "wav", "flac", "ogg", "m4a", "aac", "wma",
    ];
    let mut files: Vec<PathBuf> = Vec::new();
    if let Ok(entries) = walkdir::WalkDir::new(folder)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        for entry in entries {
            if entry.file_type().is_file() {
                if let Some(ext) = entry.path().extension().and_then(|e| e.to_str()) {
                    if EXTENSIONS.contains(&ext.to_lowercase().as_str()) {
                        files.push(entry.path().to_path_buf());
                    }
                }
            }
        }
    }
    files.sort();
    files
}
