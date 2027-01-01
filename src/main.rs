mod config;
mod discovery;
mod engine;
mod gui;
mod subtitles;

use anyhow::Result;
use clap::Parser;
use eframe::egui;
use log::{error, info};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(author, version, about = "Local Whisper Transcription GUI", long_about = None)]
struct Args {
    /// Directory to store downloaded models
    #[arg(long, default_value = "models")]
    model_dir: PathBuf,

    /// Run in headless CLI mode (transcribe a single file)
    #[arg(long)]
    transcribe: Option<PathBuf>,

    /// Model path to use for transcription
    #[arg(long)]
    model: Option<PathBuf>,

    /// Output format: txt or srt
    #[arg(long, default_value = "srt")]
    format: String,

    /// Output directory
    #[arg(long, default_value = ".")]
    output: PathBuf,
}

fn main() -> Result<()> {
    env_logger::init();
    let args = Args::parse();

    if let Some(audio_path) = args.transcribe {
        return cli_transcribe(&args, audio_path);
    }

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 800.0])
            .with_min_inner_size([900.0, 650.0])
            .with_title("Whisper GUI — Local Transcription"),
        ..Default::default()
    };

    let app = gui::WhisperApp::new(args.model_dir)?;
    eframe::run_native(
        "Whisper GUI",
        native_options,
        Box::new(|_cc| Ok(Box::new(app))),
    )
    .map_err(|e| anyhow::anyhow!("egui error: {}", e))
}

fn cli_transcribe(args: &Args, audio_path: PathBuf) -> Result<()> {
    let model_path = args
        .model
        .clone()
        .unwrap_or_else(|| args.model_dir.join("ggml-base.bin"));
    info!("CLI mode: transcribing {:?} with {:?}", audio_path, model_path);
    let engine = engine::WhisperCppEngine::new(model_path)?;
    let segments = engine.transcribe(&audio_path, "en")?;
    let out_dir = &args.output;
    std::fs::create_dir_all(out_dir)?;
    let base = audio_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output");
    match args.format.as_str() {
        "srt" => {
            let content = subtitles::format_srt(&segments, "segment");
            let path = out_dir.join(format!("{}.srt", base));
            std::fs::write(&path, content)?;
            info!("Wrote {}", path.display());
        }
        "txt" => {
            let content = subtitles::format_txt(&segments);
            let path = out_dir.join(format!("{}.txt", base));
            std::fs::write(&path, content)?;
            info!("Wrote {}", path.display());
        }
        _ => return Err(anyhow::anyhow!("unsupported format: {}", args.format)),
    }
    Ok(())
}
