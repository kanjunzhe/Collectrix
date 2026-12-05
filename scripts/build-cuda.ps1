$ErrorActionPreference = "Stop"

$root = Split-Path $PSScriptRoot -Parent
$cuda = "D:\Program\NVIDIA Cuda ToolKit"
$nvcc = Join-Path $cuda "bin\nvcc.exe"

if (-not (Test-Path $nvcc)) {
  throw "CUDA Toolkit not found: $cuda. Install it or edit this script."
}

$env:CUDA_PATH = $cuda
$env:CUDA_HOME = $cuda
$env:CMAKE_CUDA_COMPILER = $nvcc
$env:PATH = "$(Join-Path $cuda 'bin');$env:PATH"

Write-Host "Using CUDA Toolkit: $cuda" -ForegroundColor Cyan
Write-Host "Building local Whisper with CUDA..." -ForegroundColor Cyan
Push-Location $root
try {
  npm run tauri build -- --features cuda
} finally {
  Pop-Location
}
