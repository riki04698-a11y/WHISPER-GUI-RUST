# Contributing to Whisper GUI

Thank you for your interest in contributing! Whisper GUI is an open-source project dedicated to local, private speech-to-text transcription.

## How to Contribute

### Reporting Issues
- Use the [GitHub Issues](https://github.com/whisper-gui/whisper-gui/issues) tracker
- Include your OS, Rust version, backend, and model used
- Attach logs if a transcription fails

### Suggesting Features
- Open a feature request issue describing the use case
- Keep discussions focused and respectful

### Pull Requests
1. Fork the repository
2. Create a feature branch: `git checkout -b feature/your-feature`
3. Make your changes
4. Run `cargo fmt` and `cargo clippy`
5. Run `cargo test` if tests exist
6. Commit with a clear message
7. Open a pull request

### Code Style
- Follow standard Rust formatting (`rustfmt`)
- Write clear, documented public APIs
- Keep all user-facing strings in English
- Avoid committing secrets, keys, or model binaries

## Development

```bash
cargo build --release
cargo run
cargo fmt
cargo clippy -- -D warnings
```

## Community

Please be kind and inclusive. We follow the [Contributor Covenant Code of Conduct](CODE_OF_CONDUCT.md).
