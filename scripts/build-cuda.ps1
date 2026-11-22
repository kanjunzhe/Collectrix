$ErrorActionPreference = "Stop"

$root = Split-Path $PSScriptRoot -Parent
$cuda = "D:\Program\NVIDIA Cuda ToolKit"
$nvcc = Join-Path $cuda "bin\nvcc.exe"

if (-not (Test-Path $nvcc)) {
  throw "找不到 CUDA Toolkit：$cuda。请安装 CUDA Toolkit 或修改本脚本中的路径。"
}

$env:CUDA_PATH = $cuda
$env:CUDA_HOME = $cuda
$env:CMAKE_CUDA_COMPILER = $nvcc
$env:PATH = "$(Join-Path $cuda 'bin');$env:PATH"

Write-Host "使用 CUDA Toolkit: $cuda" -ForegroundColor Cyan
Write-Host "构建本地 Whisper CUDA 版本..." -ForegroundColor Cyan
Push-Location $root
try {
  npm run tauri build -- --features cuda
} finally {
  Pop-Location
}
