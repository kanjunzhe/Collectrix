$ErrorActionPreference = "Stop"

$root = Split-Path $PSScriptRoot -Parent
$vulkan = "D:\Program\VulkanSDK\1.4.363.0"
$glslc = Join-Path $vulkan "Bin\glslc.exe"

if (-not (Test-Path $glslc)) {
  throw "Vulkan SDK not found: $vulkan. Install it or edit this script."
}

$env:VULKAN_SDK = $vulkan
$env:PATH = "$(Join-Path $vulkan 'Bin');$env:PATH"

Write-Host "Using Vulkan SDK: $vulkan" -ForegroundColor Cyan
Write-Host "Building local Whisper with Vulkan..." -ForegroundColor Cyan
Push-Location $root
try {
  npm run tauri build -- --features vulkan
} finally {
  Pop-Location
}
