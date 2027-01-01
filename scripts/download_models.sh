#!/usr/bin/env bash
#
# download_models.sh - Download Whisper models for Whisper GUI
#
# Usage:
#   ./download_models.sh [--model NAME] [--backend whispercpp|openai|all] [--output-dir DIR] [--all]
#

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
MANIFEST="$REPO_ROOT/models/models.json"

MODEL=""
BACKEND="all"
OUTPUT_DIR="$REPO_ROOT/models"
ALL=false

usage() {
    cat <<EOF
Usage: $0 [--model NAME] [--backend whispercpp|openai|all] [--output-dir DIR] [--all]

Download Whisper models for local offline transcription.

Options:
  --model NAME        Specific model to download (tiny, base, small, medium, large-v3, ...)
  --backend           Backend family: whispercpp, openai, or all (default: all)
  --output-dir DIR    Directory to save models (default: ./models)
  --all               Download every available model
  -h, --help          Show this help
EOF
    exit 0
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        --model) MODEL="$2"; shift 2 ;;
        --backend) BACKEND="$2"; shift 2 ;;
        --output-dir) OUTPUT_DIR="$2"; shift 2 ;;
        --all) ALL=true; shift ;;
        -h|--help) usage ;;
        *) echo "Unknown option: $1" >&2; usage ;;
    esac
done

if [[ ! -f "$MANIFEST" ]]; then
    echo "ERROR: models.json manifest not found at $MANIFEST" >&2
    exit 1
fi

mkdir -p "$OUTPUT_DIR"

command -v curl >/dev/null 2>&1 || { echo "ERROR: curl is required" >&2; exit 1; }

download_file() {
    local url="$1"
    local dest="$2"
    echo "Downloading: $url"
    echo "To: $dest"
    if curl -fL --progress-bar -A "WhisperGUI-ModelDownloader/1.0" -o "$dest" "$url"; then
        local size
        size=$(du -h "$dest" | cut -f1)
        echo "OK: $dest ($size)"
    else
        echo "ERROR: download failed: $url" >&2
        return 1
    fi
}

download_whispercpp() {
    local name="$1"
    local file base_url url dest
    file=$(python3 -c "import json;d=json.load(open('$MANIFEST'));print([m['file'] for m in d['whisper_cpp']['models'] if m['name']=='$name'][0])")
    base_url=$(python3 -c "import json;d=json.load(open('$MANIFEST'));print(d['whisper_cpp']['base_url'])")
    url="${base_url}/${file}"
    dest="$OUTPUT_DIR/$file"
    download_file "$url" "$dest"
}

download_openai() {
    local name="$1"
    local file base_url url dest
    file=$(python3 -c "import json;d=json.load(open('$MANIFEST'));print([m['file'] for m in d['openai_whisper']['models'] if m['name']=='$name'][0])")
    base_url=$(python3 -c "import json;d=json.load(open('$MANIFEST'));print(d['openai_whisper']['base_url'])")
    url="${base_url}/${file}"
    dest="$OUTPUT_DIR/$file"
    download_file "$url" "$dest"
}

WHISPERCPP_MODELS=(tiny base small medium large-v3 large-v3-turbo)
OPENAI_MODELS=(tiny base small medium large-v1 large-v2 large-v3)

SELECTED=()

if [[ "$ALL" == true ]]; then
    if [[ "$BACKEND" == "whispercpp" || "$BACKEND" == "all" ]]; then
        for m in "${WHISPERCPP_MODELS[@]}"; do SELECTED+=("whispercpp:$m"); done
    fi
    if [[ "$BACKEND" == "openai" || "$BACKEND" == "all" ]]; then
        for m in "${OPENAI_MODELS[@]}"; do SELECTED+=("openai:$m"); done
    fi
elif [[ -n "$MODEL" ]]; then
    if [[ "$BACKEND" == "whispercpp" || "$BACKEND" == "all" ]]; then
        for m in "${WHISPERCPP_MODELS[@]}"; do [[ "$m" == "$MODEL" ]] && SELECTED+=("whispercpp:$m"); done
    fi
    if [[ "$BACKEND" == "openai" || "$BACKEND" == "all" ]]; then
        for m in "${OPENAI_MODELS[@]}"; do [[ "$m" == "$MODEL" ]] && SELECTED+=("openai:$m"); done
    fi
    if [[ ${#SELECTED[@]} -eq 0 ]]; then
        echo "ERROR: Model '$MODEL' not available for backend '$BACKEND'." >&2
        exit 1
    fi
else
    echo "No model specified. Use --model NAME or --all."
    echo "Example: $0 --model base --backend whispercpp"
    exit 0
fi

echo "Output directory: $OUTPUT_DIR"
echo "Models to download: ${#SELECTED[@]}"
echo ""

for entry in "${SELECTED[@]}"; do
    IFS=":" read -r backend name <<< "$entry"
    if [[ "$backend" == "whispercpp" ]]; then
        download_whispercpp "$name"
    else
        download_openai "$name"
    fi
done

echo ""
echo "Download complete."
