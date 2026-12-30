# Baixa yt-dlp e ffmpeg para .tools\ (Windows, servidor autocontido).
$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
$Tools = if ($env:BENE_TOOLS_DIR) { $env:BENE_TOOLS_DIR } else { Join-Path $Root ".tools" }
New-Item -ItemType Directory -Force -Path $Tools | Out-Null

$Ytdlp = Join-Path $Tools "yt-dlp.exe"
Write-Host "==> yt-dlp -> $Ytdlp"
Invoke-WebRequest -Uri "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe" -OutFile $Ytdlp

$Zip = Join-Path $env:TEMP "ffmpeg-bene.zip"
$Extract = Join-Path $env:TEMP "ffmpeg-bene"
Write-Host "==> ffmpeg (gyan.dev essentials)"
Invoke-WebRequest -Uri "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip" -OutFile $Zip
if (Test-Path $Extract) { Remove-Item -Recurse -Force $Extract }
Expand-Archive -Path $Zip -DestinationPath $Extract
$Bin = Get-ChildItem -Path $Extract -Recurse -Directory -Filter "bin" | Select-Object -First 1
$Dest = Join-Path $Tools "ffmpeg\bin"
New-Item -ItemType Directory -Force -Path $Dest | Out-Null
Copy-Item (Join-Path $Bin.FullName "ffmpeg.exe") $Dest
Copy-Item (Join-Path $Bin.FullName "ffplay.exe") $Dest
Write-Host "Pronto. Inicie bene-server a partir de $Root"