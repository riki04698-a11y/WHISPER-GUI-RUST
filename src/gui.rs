use crate::config::AppConfig;
use crate::discovery::{
    detect_backends, detect_cuda_paths, detect_ffmpeg, scan_models, scan_media_files, apply_cuda_env,
    WhisperBackend,
};
use crate::engine::{WhisperCppEngine, WhisperEngine, transcribe_audio};
use crate::subtitles::{save_outputs};
use anyhow::Result;
use eframe::egui;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;

#[derive(Clone, Copy, PartialEq, Eq)]
enum SourceType {
    None,
    File,
    Folder,
}

struct Job {
    audio_path: PathBuf,
    out_dir: PathBuf,
    base_name: String,
    formats: Vec<String>,
    granularity: String,
}

enum WorkerMsg {
    Log(String),
    Progress(i32),
    FileFinished(String, String),
    Finished(String),
    Error(String),
}

struct WorkerState {
    engine_name: String,
    model_path: PathBuf,
    jobs: Vec<Job>,
    granularity: String,
    stop: bool,
}

struct Transcriber {
    rx: mpsc::Receiver<WorkerMsg>,
    thread: Option<thread::JoinHandle<()>>,
}

impl Transcriber {
    fn start(state: WorkerState) -> (Self, mpsc::Sender<WorkerMsg>) {
        let (tx, rx) = mpsc::channel();
        let thread = thread::spawn(move || {
            let _ = run_worker(state, tx);
        });
        (Self { rx, thread: Some(thread) }, tx)
    }
}

fn run_worker(state: WorkerState, tx: mpsc::Sender<WorkerMsg>) {
    let total = state.jobs.len();
    for (i, job) in state.jobs.iter().enumerate() {
        if state.stop {
            let _ = tx.send(WorkerMsg::Log("Stopped by user.".to_string()));
            return;
        }
        let name = job
            .audio_path
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        let _ = tx.send(WorkerMsg::Log(format!("[{}/{}] Processing: {}", i + 1, total, name)));
        let _ = tx.send(WorkerMsg::Log("Transcribing...".to_string()));
        let engine: Box<dyn WhisperEngine> = match state.engine_name.as_str() {
            "whisper.cpp" => match WhisperCppEngine::new(state.model_path.clone()) {
                Ok(e) => Box::new(e),
                Err(e) => {
                    let _ = tx.send(WorkerMsg::Error(format!("Model load failed: {}", e)));
                    return;
                }
            },
            _ => {
                let _ = tx.send(WorkerMsg::Error(format!(
                    "Unknown backend: {}",
                    state.engine_name
                )));
                return;
            }
        };
        match transcribe_audio(&*engine, &job.audio_path, "en") {
            Ok(segments) => {
                let formats: Vec<&str> = job.formats.iter().map(|s| s.as_str()).collect();
                let saved =
                    save_outputs(&segments, &job.base_name, &job.out_dir, &formats, &job.granularity);
                for p in saved {
                    let _ = tx.send(WorkerMsg::Log(format!("Done: {}", p.display())));
                }
            }
            Err(e) => {
                let _ = tx.send(WorkerMsg::Error(format!("Transcription failed: {}", e)));
                return;
            }
        }
        let pct = ((i + 1) * 100) / total.max(1);
        let _ = tx.send(WorkerMsg::Progress(pct));
        let _ = tx.send(WorkerMsg::FileFinished(
            job.audio_path.to_string_lossy().to_string(),
            job.out_dir.display().to_string(),
        ));
    }
    let out_dir = state
        .jobs
        .last()
        .map_or_else(|| ".".to_string(), |j| j.out_dir.display().to_string());
    let _ = tx.send(WorkerMsg::Progress(100));
    let _ = tx.send(WorkerMsg::Finished(out_dir));
}

pub struct WhisperApp {
    config: AppConfig,
    backends: Vec<WhisperBackend>,
    selected_backend_idx: Option<usize>,
    selected_model_idx: Option<usize>,
    models: Vec<crate::discovery::DiscoveredModel>,
    source_type: SourceType,
    file_path: Option<PathBuf>,
    folder_path: Option<PathBuf>,
    media_files: Vec<PathBuf>,
    ffmpeg: crate::discovery::FFmpegInfo,
    cuda: crate::discovery::CUDAInfo,
    cuda_path_input: String,
    granularity: String,
    save_txt: bool,
    save_srt: bool,
    language: String,
    log_enabled: bool,
    log_lines: Vec<String>,
    transcriber: Option<Transcriber>,
    progress: f32,
    status: String,
    is_transcribing: bool,
    show_model_downloader: bool,
}

impl WhisperApp {
    pub fn new(model_dir: PathBuf) -> Result<Self> {
        let _ = model_dir;
        let mut config = AppConfig::load();
        let ffmpeg = detect_ffmpeg();
        let cuda = detect_cuda_paths();
        apply_cuda_env(&cuda);
        let backends = detect_backends();
        Ok(Self {
            config,
            backends,
            selected_backend_idx: None,
            selected_model_idx: None,
            models: Vec::new(),
            source_type: SourceType::None,
            file_path: None,
            folder_path: None,
            media_files: Vec::new(),
            ffmpeg,
            cuda,
            cuda_path_input: String::new(),
            granularity: config.granularity.clone(),
            save_txt: config.save_txt,
            save_srt: config.save_srt,
            language: config.language.clone(),
            log_enabled: true,
            log_lines: Vec::new(),
            transcriber: None,
            progress: 0.0,
            status: "Ready".to_string(),
            is_transcribing: false,
            show_model_downloader: false,
        })
    }

    fn log(&mut self, msg: &str) {
        if self.log_enabled {
            self.log_lines.push(msg.to_string());
            if self.log_lines.len() > 500 {
                self.log_lines.remove(0);
            }
        }
    }

    fn refresh_models(&mut self) {
        self.models.clear();
        if let Some(idx) = self.selected_backend_idx {
            if let Some(backend) = self.backends.get(idx) {
                self.models = scan_models(backend);
                self.log(&format!(
                    "Backend {}: {} models found",
                    backend.name,
                    self.models.len()
                ));
            }
        }
        self.selected_model_idx = None;
    }

    fn add_log_line(&mut self, line: String) {
        self.log_lines.push(line);
        if self.log_lines.len() > 500 {
            self.log_lines.remove(0);
        }
    }

    fn poll_worker(&mut self) {
        if let Some(ref mut t) = self.transcriber {
            let mut msgs = Vec::new();
            while let Ok(msg) = t.rx.try_recv() {
                msgs.push(msg);
            }
            for msg in msgs {
                match msg {
                    WorkerMsg::Log(l) => self.add_log_line(l),
                    WorkerMsg::Progress(p) => self.progress = p as f32,
                    WorkerMsg::FileFinished(fp, _od) => {
                        self.add_log_line(format!(
                            "Finished: {}",
                            Path::new(&fp).file_name().unwrap_or_default().to_string_lossy()
                        ));
                    }
                    WorkerMsg::Finished(od) => {
                        self.is_transcribing = false;
                        self.status = format!("Done. Output: {}", od);
                        self.log(&self.status);
                    }
                    WorkerMsg::Error(e) => {
                        self.is_transcribing = false;
                        self.status = format!("Error: {}", e);
                        self.log(&self.status);
                    }
                }
            }
            if self.transcriber.is_some()
                && t.thread.as_ref().map_or(true, |th| th.is_finished())
            {
                self.transcriber = None;
            }
        }
    }
}

impl eframe::App for WhisperApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_worker();

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Whisper GUI — Local Transcription");
            ui.separator();

            ui.horizontal(|ui| {
                ui.label(&self.status);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if self.is_transcribing {
                        ui.spinner();
                    }
                    ui.label(format!("Progress: {:.0}%", self.progress));
                });
            });
            ui.add_space(8.0);

            egui::Group::new("source").title("Source").show(ui, |ui| {
                ui.horizontal(|ui| {
                    if ui.button("Select file").clicked() {
                        if let Some(path) = pick_file() {
                            self.file_path = Some(path.clone());
                            self.folder_path = None;
                            self.source_type = SourceType::File;
                            self.media_files = vec![path];
                            self.log(&format!(
                                "Selected file: {}",
                                self.file_path.as_ref().unwrap().display()
                            ));
                        }
                    }
                    if ui.button("Select folder").clicked() {
                        if let Some(path) = pick_folder() {
                            let files = scan_media_files(&path);
                            self.folder_path = Some(path.clone());
                            self.file_path = None;
                            self.source_type = SourceType::Folder;
                            self.media_files = files;
                            self.log(&format!(
                                "Selected folder: {} ({} files)",
                                path.display(),
                                self.media_files.len()
                            ));
                        }
                    }
                });
                ui.add_space(4.0);
                match self.source_type {
                    SourceType::File => {
                        if let Some(p) = &self.file_path {
                            ui.label(format!("File: {}", p.display()));
                        }
                    }
                    SourceType::Folder => {
                        if let Some(p) = &self.folder_path {
                            ui.label(format!(
                                "Folder: {} ({} files)",
                                p.display(),
                                self.media_files.len()
                            ));
                        }
                    }
                    SourceType::None => {
                        ui.label("No source selected");
                    }
                }
            });

            ui.add_space(8.0);

            egui::Group::new("backend").title("Backend & Model").show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Backend:");
                    egui::ComboBox::from_id_source("backend_combo")
                        .selected_text(
                            self.selected_backend_idx
                                .and_then(|i| self.backends.get(i).map(|b| b.name.to_string()))
                                .unwrap_or_else(|| "—".to_string()),
                        )
                        .show_ui(ui, |ui| {
                            for (i, b) in self.backends.iter().enumerate() {
                                ui.selectable_value(&mut self.selected_backend_idx, Some(i), b.name);
                            }
                        });
                    if self.backends.is_empty() {
                        ui.label("(no backends detected)");
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Model:");
                    egui::ComboBox::from_id_source("model_combo")
                        .selected_text(
                            self.selected_model_idx
                                .and_then(|i| self.models.get(i).map(|m| m.label.clone()))
                                .unwrap_or_else(|| "—".to_string()),
                        )
                        .show_ui(ui, |ui| {
                            for (i, m) in self.models.iter().enumerate() {
                                ui.selectable_value(&mut self.selected_model_idx, Some(i), m.label.clone());
                            }
                        });
                    if ui.button("Refresh models").clicked() {
                        self.refresh_models();
                    }
                    if ui.button("Download models…").clicked() {
                        self.show_model_downloader = true;
                    }
                });
                if let Some(idx) = self.selected_backend_idx {
                    if let Some(b) = self.backends.get(idx) {
                        if b.name == "whisper.cpp" {
                            if let Some(exe) = &b.executable {
                                ui.label(format!("Executable: {}", exe.display()));
                            }
                        }
                    }
                }
                if self.models.is_empty() && self.selected_backend_idx.is_some() {
                    ui.label("(no models found for this backend)");
                }
            });

            ui.add_space(8.0);

            egui::Group::new("cuda").title("CUDA (GPU acceleration)").show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label("CUDA bin folder:");
                    ui.text_edit_singleline(&mut self.cuda_path_input);
                    if ui.button("Browse…").clicked() {
                        if let Some(path) = pick_folder() {
                            self.cuda_path_input = path.display().to_string();
                        }
                    }
                });
                if !self.cuda.paths.is_empty() {
                    ui.label(format!("Auto-detected: {}", self.cuda.paths.join(", ")));
                }
                if !self.ffmpeg.available {
                    ui.colored_label(
                        egui::Color32::from_rgb(255, 160, 120),
                        "ffmpeg not found in PATH — install ffmpeg for audio extraction from video.",
                    );
                } else {
                    ui.label(format!("ffmpeg: {}", self.ffmpeg.path.as_ref().unwrap().display()));
                }
            });

            ui.add_space(8.0);

            egui::Group::new("options").title("Options").show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Timestamps:");
                    egui::ComboBox::from_id_source("granularity_combo")
                        .selected_text(&self.granularity)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.granularity, "segment".to_string(), "Segment");
                            ui.selectable_value(&mut self.granularity, "word".to_string(), "Word");
                            ui.selectable_value(&mut self.granularity, "sentence".to_string(), "Sentence");
                            ui.selectable_value(&mut self.granularity, "phrase".to_string(), "Phrase");
                        });
                    ui.checkbox(&mut self.save_txt, "TXT");
                    ui.checkbox(&mut self.save_srt, "SRT");
                });
                ui.horizontal(|ui| {
                    ui.label("Language:");
                    ui.text_edit_singleline(&mut self.language);
                });
            });

            ui.add_space(8.0);

            ui.horizontal(|ui| {
                ui.checkbox(&mut self.log_enabled, "Enable log");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Open model folder").clicked() {
                        open_folder(models_dir());
                    }
                });
            });

            ui.add_space(8.0);

            ui.horizontal(|ui| {
                let can_start = !self.is_transcribing
                    && matches!(self.source_type, SourceType::File | SourceType::Folder)
                    && !self.media_files.is_empty()
                    && self.selected_model_idx.is_some()
                    && (self.save_txt || self.save_srt);
                if ui
                    .add(egui::Button::new("Start transcription").enabled(can_start))
                    .clicked()
                {
                    self.start_transcription();
                }
                if ui
                    .add(egui::Button::new("Stop").enabled(self.is_transcribing))
                    .clicked()
                {
                    self.transcriber = None;
                    self.is_transcribing = false;
                    self.status = "Stopped by user.".to_string();
                    self.log(&self.status);
                }
            });

            ui.add_space(4.0);
            ui.add(egui::ProgressBar::new(self.progress / 100.0).text(format!("{:.0}%", self.progress)));

            ui.add_space(8.0);

            egui::Group::new("log").title("Log").show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .max_height(200.0)
                    .show(ui, |ui| {
                        for line in &self.log_lines {
                            ui.label(line);
                        }
                    });
            });
        });

        if self.show_model_downloader {
            egui::Window::new("Download Models")
                .open(&mut self.show_model_downloader)
                .resizable(true)
                .default_size([600.0, 400.0])
                .show(ctx, |ui| {
                    ui.label("Download Whisper models locally:");
                    ui.add_space(4.0);
                    ui.label("• OpenAI Whisper: tiny, base, small, medium, large-v3 (.pt)");
                    ui.label("• whisper.cpp: ggml quantized models (.bin)");
                    ui.add_space(8.0);
                    if ui.button("Open model repository").clicked() {
                        let _ = open_url("https://github.com/ggerganov/whisper.cpp/tree/master/models");
                    }
                    if ui.button("Close").clicked() {
                        self.show_model_downloader = false;
                    }
                });
        }

        ctx.request_repaint_after(std::time::Duration::from_millis(100));
    }

    fn start_transcription(&mut self) {
        let model_path = match self.selected_model_idx {
            Some(i) => self.models.get(i).unwrap().path.clone(),
            None => return,
        };
        let out_dir = match &self.source_type {
            SourceType::Folder => self.folder_path.as_ref().unwrap().clone(),
            SourceType::File => self
                .file_path
                .as_ref()
                .unwrap()
                .parent()
                .unwrap()
                .to_path_buf(),
            SourceType::None => return,
        };
        let engine_name = self
            .backends
            .get(self.selected_backend_idx.unwrap())
            .map(|b| b.name.to_string())
            .unwrap_or_default();

        let mut formats: Vec<String> = Vec::new();
        if self.save_txt {
            formats.push("txt".to_string());
        }
        if self.save_srt {
            formats.push("srt".to_string());
        }
        if formats.is_empty() {
            self.status = "Select at least one output format.".to_string();
            return;
        }

        let mut jobs = Vec::new();
        for file in &self.media_files {
            let base = file
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            jobs.push(Job {
                audio_path: file.clone(),
                out_dir: out_dir.clone(),
                base_name: base,
                formats: formats.clone(),
                granularity: self.granularity.clone(),
            });
        }

        let (transcriber, _tx) = Transcriber::start(WorkerState {
            engine_name,
            model_path,
            jobs,
            granularity: self.granularity.clone(),
            stop: false,
        });
        self.transcriber = Some(transcriber);
        self.is_transcribing = true;
        self.progress = 0.0;
        self.status = "Transcribing…".to_string();
        self.log("Transcription started.");
    }
}

fn pick_file() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        let output = std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "Add-Type -AssemblyName System.Windows.Forms; $f=New-Object System.Windows.Forms.OpenFileDialog; $f.Filter='Media files (*.mp4;*.avi;*.mkv;*.mov;*.mp3;*.wav;*.flac;*.ogg;*.m4a)|*.mp4;*.avi;*.mkv;*.mov;*.mp3;*.wav;*.flac;*.ogg;*.m4a|All files (*.*)|*.*'; if ($f.ShowDialog() -eq 'OK') { $f.FileName }",
            ])
            .output()
            .ok()?;
        let s = String::from_utf8_lossy(&output.stdout);
        let s = s.trim();
        if s.is_empty() {
            None
        } else {
            Some(PathBuf::from(s))
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        None
    }
}

fn pick_folder() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        let output = std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "Add-Type -AssemblyName System.Windows.Forms; $f=New-Object System.Windows.Forms.FolderBrowserDialog; if ($f.ShowDialog() -eq 'OK') { $f.SelectedPath }",
            ])
            .output()
            .ok()?;
        let s = String::from_utf8_lossy(&output.stdout);
        let s = s.trim();
        if s.is_empty() {
            None
        } else {
            Some(PathBuf::from(s))
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        None
    }
}

fn open_folder(path: &Path) {
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("explorer").arg(path).spawn();
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = std::process::Command::new("xdg-open").arg(path).spawn();
    }
}

fn open_url(url: &str) {
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", url])
            .spawn();
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}

fn models_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| std::env::temp_dir())
        .join("whisper-gui")
        .join("models")
}
