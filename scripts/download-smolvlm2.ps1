$ErrorActionPreference = "Stop"

$root = Split-Path $PSScriptRoot -Parent
$modelDir = Join-Path $root "models\smolvlm2"
New-Item -ItemType Directory -Force -Path $modelDir | Out-Null

$base = "https://hf-mirror.com/ggml-org/SmolVLM2-500M-Video-Instruct-GGUF/resolve/main"
$mainName = "SmolVLM2-500M-Video-Instruct-Q8_0.gguf"
$mmprojName = "mmproj-SmolVLM2-500M-Video-Instruct-Q8_0.gguf"

foreach ($name in @($mainName, $mmprojName)) {
  $target = Join-Path $modelDir $name
  $minBytes = if ($name.StartsWith("mmproj")) { 100MB } else { 400MB }
  if ((Test-Path $target) -and ((Get-Item $target).Length -ge $minBytes)) {
    Write-Host "Already exists: $name" -ForegroundColor DarkGray
    continue
  }
  Write-Host "Downloading from hf-mirror.com: $name" -ForegroundColor Cyan
  if (-not (Test-Path $target)) {
    New-Item -ItemType File -Path $target | Out-Null
  }
  & curl.exe -L --fail --retry 3 --retry-delay 2 -C - -o $target "$base/$name"
  if ($LASTEXITCODE -ne 0 -and $LASTEXITCODE -ne 33) {
    throw "Download failed: $base/$name"
  }
  if ((Get-Item $target).Length -lt $minBytes) {
    throw "Download incomplete: $target"
  }
}

$modelFile = Join-Path $modelDir "Modelfile"
$mainPath = Join-Path $modelDir $mainName
$mmprojPath = Join-Path $modelDir $mmprojName
$lines = @(
  "FROM $mainPath",
  "FROM $mmprojPath",
  "PARAMETER num_ctx 4096",
  "PARAMETER temperature 0.2"
)
$utf8NoBom = New-Object System.Text.UTF8Encoding -ArgumentList $false
[System.IO.File]::WriteAllLines($modelFile, $lines, $utf8NoBom)

if (-not (Get-Command ollama -ErrorAction SilentlyContinue)) {
  Write-Host "Model files downloaded, but ollama was not found." -ForegroundColor Yellow
  Write-Host "Install Ollama, then run:"
  Write-Host "ollama create collectrix-smolvlm2 -f `"$modelFile`""
  exit 0
}

Write-Host "Creating Ollama vision model collectrix-smolvlm2..." -ForegroundColor Cyan
ollama create collectrix-smolvlm2 -f $modelFile
if ($LASTEXITCODE -ne 0) {
  throw "Ollama model creation failed"
}

Write-Host "Done. Keep this folder: $modelDir" -ForegroundColor Green
Write-Host "Enable 'AI organize cover vision' in Settings -> AI." -ForegroundColor Green
