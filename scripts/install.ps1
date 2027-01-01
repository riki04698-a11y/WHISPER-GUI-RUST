<#
.SYNOPSIS
    Install Whisper GUI on Windows.
.DESCRIPTION
    Builds Whisper GUI in release mode and installs ffmpeg if missing.
    Use this to set up the application for local offline transcription.
#>
[CmdletBinding()]
param(
    [switch]$SkipBuild,
    [switch]$InstallFFmpeg
)

$ErrorActionPreference = "Stop"
$repoRoot = Resolve-Path (Join-Path $PSScriptRoot "..")
Set-Location $repoRoot

Write-Host "== Whisper GUI Installer (Windows) ==" -ForegroundColor Cyan

# Check Rust
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Error "Rust (cargo) is not installed. Install from https://rustup.rs/"
    exit 1
}

# Install ffmpeg if requested
if ($InstallFFmpeg) {
    Write-Host "Installing ffmpeg via winget..." -ForegroundColor Cyan
    winget install --id Gyan.Ffmpeg -e --accept-package-agreements --accept-source-agreements || {
        Write-Warning "winget install failed. Install ffmpeg manually and add bin/ to PATH."
    }
}

# Build
if (-not $SkipBuild) {
    Write-Host "Building Whisper GUI (release)..." -ForegroundColor Cyan
    cargo build --release
    $exe = Join-Path $repoRoot "target\release\whisper-gui.exe"
    if (-not (Test-Path $exe)) {
        Write-Error "Build failed: $exe not found"
        exit 1
    }
    Write-Host "Build complete: $exe" -ForegroundColor Green
}

# Create models dir
$modelsDir = Join-Path $repoRoot "models"
New-Item -ItemType Directory -Path $modelsDir -Force | Out-Null

Write-Host "`nInstallation complete." -ForegroundColor Green
Write-Host "Run: .\target\release\whisper-gui.exe" -ForegroundColor Gray
Write-Host "Download models: .\scripts\download_models.ps1 -All" -ForegroundColor Gray
