<# 
.SYNOPSIS
    Download Whisper models for use with Whisper GUI.
.DESCRIPTION
    Downloads whisper.cpp (ggml) and/or OpenAI Whisper (.pt) models into the
    local models directory so the GUI can transcribe fully offline.
.PARAMETER Model
    Specific model name to download (tiny, base, small, medium, large-v3, etc.).
.PARAMETER Backend
    Backend family: whispercpp, openai, or all.
.PARAMETER OutputDir
    Directory to save models into (default: ./models).
.PARAMETER All
    Download every available model.
.NOTES
    Requires PowerShell 5.1+ and internet access.
#>
[CmdletBinding()]
param(
    [string]$Model,
    [ValidateSet("whispercpp", "openai", "all")]
    [string]$Backend = "all",
    [string]$OutputDir = "./models",
    [switch]$All
)

$ErrorActionPreference = "Stop"

$manifest = Join-Path $PSScriptRoot "..\models\models.json"
if (-not (Test-Path $manifest)) {
    $manifest = Join-Path $PSScriptRoot "models.json"
}

if (-not (Test-Path $manifest)) {
    Write-Error "models.json manifest not found. Run this script from the scripts/ folder."
    exit 1
}

$data = Get-Content $manifest -Raw | ConvertFrom-Json

$out = Resolve-Path $OutputDir -ErrorAction SilentlyContinue
if (-not $out) {
    New-Item -ItemType Directory -Path $OutputDir -Force | Out-Null
    $out = Resolve-Path $OutputDir
}
$modelsDir = $out.Path

function Download-File($url, $dest) {
    Write-Host "Downloading: $url" -ForegroundColor Cyan
    Write-Host "To: $dest" -ForegroundColor Gray
    $wc = New-Object System.Net.WebClient
    $wc.AddHeader("User-Agent", "WhisperGUI-ModelDownloader/1.0")
    try {
        $wc.DownloadFile($url, $dest)
    } finally {
        $wc.Dispose()
    }
    if (-not (Test-Path $dest)) {
        Write-Error "Download failed: $dest"
    } else {
        $size = [math]::Round((Get-Item $dest).Length / 1MB, 2)
        Write-Host "OK: $dest ($size MB)" -ForegroundColor Green
    }
}

function Download-WhisperCpp($modelName) {
    $entry = $data.whisper_cpp.models | Where-Object { $_.name -eq $modelName }
    if (-not $entry) {
        Write-Warning "whisper.cpp model '$modelName' not found in manifest."
        return
    }
    $url = "$($data.whisper_cpp.base_url)/$($entry.file)"
    $dest = Join-Path $modelsDir $entry.file
    Download-File $url $dest
}

function Download-OpenAI($modelName) {
    $entry = $data.openai_whisper.models | Where-Object { $_.name -eq $modelName }
    if (-not $entry) {
        Write-Warning "OpenAI model '$modelName' not found in manifest."
        return
    }
    $url = "$($data.openai_whisper.base_url)/$($entry.file)"
    $dest = Join-Path $modelsDir $entry.file
    Download-File $url $dest
}

$whisperCppModels = @("tiny", "base", "small", "medium", "large-v3", "large-v3-turbo")
$openaiModels = @("tiny", "base", "small", "medium", "large-v1", "large-v2", "large-v3")

$selectedModels = @()
if ($All) {
    if ($Backend -in @("whispercpp", "all")) { $selectedModels += $whisperCppModels | ForEach-Object { @{ backend="whispercpp"; name=$_ } } }
    if ($Backend -in @("openai", "all")) { $selectedModels += $openaiModels | ForEach-Object { @{ backend="openai"; name=$_ } } }
} elseif ($Model) {
    if ($Backend -in @("whispercpp", "all") -and $whisperCppModels -contains $Model) {
        $selectedModels += @{ backend="whispercpp"; name=$Model }
    }
    if ($Backend -in @("openai", "all") -and $openaiModels -contains $Model) {
        $selectedModels += @{ backend="openai"; name=$Model }
    }
    if ($selectedModels.Count -eq 0) {
        Write-Error "Model '$Model' not available for backend '$Backend'."
        exit 1
    }
} else {
    Write-Host "No model specified. Use -Model <name> or -All." -ForegroundColor Yellow
    Write-Host "Examples:`n  .\download_models.ps1 -Model base -Backend whispercpp`n  .\download_models.ps1 -All" -ForegroundColor Gray
    exit 0
}

Write-Host "Output directory: $modelsDir" -ForegroundColor Cyan
Write-Host "Models to download: $($selectedModels.Count)" -ForegroundColor Cyan
Write-Host ""

foreach ($m in $selectedModels) {
    if ($m.backend -eq "whispercpp") { Download-WhisperCpp $m.name }
    else { Download-OpenAI $m.name }
}

Write-Host "`nDownload complete." -ForegroundColor Green
