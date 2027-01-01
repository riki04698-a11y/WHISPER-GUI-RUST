# OpenAI for Open Source — Whisper GUI

## Project Summary

Whisper GUI is a free, open-source, local-first speech-to-text transcription application built in Rust. It enables completely offline audio and video transcription using the Whisper family of models, running entirely on the user's hardware with no cloud dependency, no API keys, and no telemetry.

## Why This Project Matters

- **Privacy by design** — sensitive audio never leaves the user's machine
- **Accessibility** — makes speech-to-text available without paid API tiers
- **Educational value** — a clean Rust codebase demonstrating audio pipeline, threading, and native GUI development
- **Offline-first** — critical for air-gapped, regulated, or low-connectivity environments

## Technical Details

- **Language:** Rust (edition 2021)
- **GUI:** egui / eframe (immediate mode)
- **Inference:** whisper.cpp bindings (whisper-rs)
- **Audio decoding:** ffmpeg (external) + hound (WAV parsing)
- **Backends:** whisper.cpp (ggml), extensible to faster-whisper and OpenAI Whisper
- **Outputs:** SRT subtitles (word/sentence/phrase/segment granularity), plain TXT
- **Platforms:** Windows, Linux, macOS

## Open Source Alignment

- MIT licensed
- Public GitHub repository with CI, issue templates, contributing guide, and code of conduct
- No external dependencies on proprietary SaaS
- Model downloader scripts use official public model mirrors (Hugging Face, OpenAI)

## Requested Support

We are applying to OpenAI for Open Source to support:
1. CI/build infrastructure for multi-platform releases
2. Model hosting bandwidth for the built-in downloader
3. Community maintenance and documentation

## Links

- Repository: https://github.com/whisper-gui/whisper-gui
- License: MIT
- Contact: maintainers@whisper-gui.example (placeholder)
