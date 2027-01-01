# Whisper GUI

Local, offline, GPU-accelerated speech-to-text transcription GUI built in Rust. Powered by **whisper.cpp** with support for multiple backends, batch folder processing, and SRT/TXT subtitle export.

[![CI](https://github.com/whisper-gui/whisper-gui/actions/workflows/ci.yml/badge.svg)](https://github.com/whisper-gui/whisper-gui/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.75+-orange.svg)](https://rust-lang.org)

## ✨ Features

- **Fully local & offline** — no API keys, no data leaves your machine
- **Multiple backends** — whisper.cpp (ggml), extensible to faster-whisper / OpenAI Whisper
- **GPU acceleration** — CUDA support via whisper.cpp
- **Batch processing** — transcribe a single file or an entire folder
- **Subtitle export** — SRT (segment / word / sentence / phrase granularity) and plain TXT
- **Model downloader** — built-in PowerShell / Bash scripts to fetch whisper.cpp and OpenAI Whisper models
- **Lightweight GUI** — immediate-mode interface with egui
- **Portable** — single executable, no Python runtime required

## 🚀 Quick Start

### 1. Install Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

On Windows, download [rustup-init.exe](https://rustup.rs/).

### 2. Build

```bash
git clone https://github.com/whisper-gui/whisper-gui.git
cd whisper-gui
cargo build --release
```

### 3. Download a model

```bash
# PowerShell (Windows)
.\scripts\download_models.ps1 -Model base -Backend whispercpp

# Bash (Linux/macOS/Git Bash)
./scripts/download_models.sh --model base --backend whispercpp
```

Or download everything:

```bash
.\scripts\download_models.ps1 -All
```

### 4. Run

```bash
# Windows
.\target\release\whisper-gui.exe

# Linux / macOS
./target/release/whisper-gui
```

Then select your audio/video file, choose a model, and click **Start transcription**.

## 📦 Installation Scripts

| Script | Platform | Purpose |
|--------|----------|---------|
| `scripts/install.ps1` | Windows | Build release + optional ffmpeg install |
| `scripts/install.sh` | Linux/macOS | Build release + optional ffmpeg install |
| `scripts/download_models.ps1` | Windows | Download Whisper models |
| `scripts/download_models.sh` | Linux/macOS | Download Whisper models |

### Windows (PowerShell)

```powershell
.\scripts\install.ps1 -InstallFFmpeg
.\scripts\download_models.ps1 -All
.\target\release\whisper-gui.exe
```

### Linux / macOS (Bash)

```bash
chmod +x scripts/install.sh scripts/download_models.sh
./scripts/install.sh --install-ffmpeg
./scripts/download_models.sh --all
./target/release/whisper-gui
```

## 🧠 Supported Models

### whisper.cpp (ggml, recommended)

| Model | Size | Languages | Use case |
|-------|------|-----------|----------|
| `tiny` | 75 MB | Multilingual | Fast, low accuracy |
| `base` | 142 MB | Multilingual | Good balance |
| `small` | 466 MB | Multilingual | Better accuracy |
| `medium` | 1.5 GB | Multilingual | High accuracy |
| `large-v3` | 2.9 GB | Multilingual | Best accuracy |
| `large-v3-turbo` | 1.5 GB | Multilingual | Fast, high accuracy |

### OpenAI Whisper (.pt)

`tiny`, `base`, `small`, `medium`, `large-v1`, `large-v2`, `large-v3`.

Models are downloaded into `./models` (or `%APPDATA%/whisper-gui/models`).

## 🛠 Requirements

- **Rust** 1.75+ (stable)
- **ffmpeg** — required for audio extraction from video files (mp4, mkv, mov, etc.)
  - Windows: `winget install Gyan.Ffmpeg` or add `ffmpeg/bin` to PATH
  - Linux: `sudo apt install ffmpeg`
  - macOS: `brew install ffmpeg`
- **CUDA** (optional) — NVIDIA GPU acceleration via whisper.cpp. Add your CUDA `bin` folder (containing `cublas64_12.dll`) to PATH or set it in the GUI.

## 🎛 Usage

1. **Select source** — single file or folder (batch mode)
2. **Choose backend & model** — whisper.cpp is the default native backend
3. **Set CUDA path** (optional) — folder containing `cublas64_12.dll`
4. **Options** — timestamp granularity (segment/word/sentence/phrase), output formats (TXT/SRT), language
5. **Start** — transcription runs on a background thread with live progress and log
6. **Output** — `.srt` and/or `.txt` files saved next to the source

## 🤝 Contributing

We welcome contributions! See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines on reporting issues, suggesting features, and submitting pull requests.

## 📄 License

MIT License. See [LICENSE](LICENSE).

## 🔗 Related

- [whisper.cpp](https://github.com/ggerganov/whisper.cpp) — C++ Whisper inference engine
- [OpenAI Whisper](https://github.com/openai/whisper) — original Whisper models
- [egui](https://github.com/emilk/egui) — immediate mode GUI library

---

Built with ❤️ for the open source community. Local transcription, no cloud, no tracking.
