# Security Policy

## Supported Versions

| Version | Supported |
|---------|-----------|
| 0.1.x   | ✅        |

## Reporting a Vulnerability

Whisper GUI processes audio locally and does not collect telemetry or communicate with external services (except optional model downloads from official mirrors).

If you discover a security issue, please report it responsibly:

1. Do **not** open a public GitHub issue for security vulnerabilities
2. Email the maintainers with details of the vulnerability
3. Include steps to reproduce and any affected versions

We will acknowledge receipt within 7 business days and work with you on a resolution.

## Security Practices

- All model downloads use HTTPS
- No API keys or credentials are stored or transmitted
- Transcription runs entirely offline on your hardware
- Model binaries are never committed to the repository
