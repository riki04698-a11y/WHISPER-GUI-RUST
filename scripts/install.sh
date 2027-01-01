#!/usr/bin/env bash
#
# install.sh - Install Whisper GUI on Linux/macOS
#
# Builds in release mode and ensures ffmpeg is available.
#

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
cd "$REPO_ROOT"

SKIP_BUILD=false
INSTALL_FFMPEG=false

while [[ $# -gt 0 ]]; do
    case "$1" in
        --skip-build) SKIP_BUILD=true; shift ;;
        --install-ffmpeg) INSTALL_FFMPEG=true; shift ;;
        *) echo "Unknown option: $1" >&2; exit 1 ;;
    esac
done

echo "== Whisper GUI Installer =="

if ! command -v cargo >/dev/null 2>&1; then
    echo "ERROR: Rust (cargo) is not installed. Install from https://rustup.rs/" >&2
    exit 1
fi

if [[ "$INSTALL_FFMPEG" == true ]]; then
    echo "Installing ffmpeg..."
    if command -v apt-get >/dev/null 2>&1; then
        sudo apt-get update && sudo apt-get install -y ffmpeg
    elif command -v brew >/dev/null 2>&1; then
        brew install ffmpeg
    else
        echo "WARNING: Could not auto-install ffmpeg. Install it manually." >&2
    fi
fi

if ! command -v ffmpeg >/dev/null 2>&1; then
    echo "WARNING: ffmpeg not found in PATH. Video transcription will not work." >&2
fi

if [[ "$SKIP_BUILD" == false ]]; then
    echo "Building Whisper GUI (release)..."
    cargo build --release
    echo "Build complete: target/release/whisper-gui"
fi

mkdir -p "$REPO_ROOT/models"

echo ""
echo "Installation complete."
echo "Run: ./target/release/whisper-gui"
echo "Download models: ./scripts/download_models.sh --all"
