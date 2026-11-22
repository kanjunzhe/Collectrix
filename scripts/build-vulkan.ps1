$ErrorActionPreference = "Stop"

$root = Split-Path $PSScriptRoot -Parent
$vulkan = "D:\Program\VulkanSDK\1.4.363.0"
$glslc = Join-Path $vulkan "Bin\glslc.exe"

if (-not (Test-Path $glslc)) {
  throw "找不到 Vulkan SDK：$vulkan。请安装 Vulkan SDK 或修改本脚本中的路径。"
}

$env:VULKAN_SDK = $vulkan
$env:PATH = "$(Join-Path $vulkan 'Bin');$env:PATH"

Write-Host "使用 Vulkan SDK: $vulkan" -ForegroundColor Cyan
Write-Host "构建本地 Whisper Vulkan 版本..." -ForegroundColor Cyan
Push-Location $root
try {
  npm run tauri build -- --features vulkan
} finally {
  Pop-Location
}
