# Compila bene.exe + bened.exe (release), baixa .tools e gera bene-setup.exe (Inno Setup 6).
# Requer: Rust, Inno Setup 6 - https://jrsoftware.org/isdl.php
$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
$InstallerDir = Join-Path $Root "installer\windows"
$Staging = Join-Path $InstallerDir "staging"
$OutDir = Join-Path $InstallerDir "out"
$Version = "0.1.0"
if (Test-Path (Join-Path $Root "Cargo.toml")) {
    $cargo = Get-Content (Join-Path $Root "Cargo.toml") -Raw
    if ($cargo -match 'version\s*=\s*"([0-9.]+)"') {
        $Version = $Matches[1]
    }
}

Write-Host "==> cargo build --release (bene-cli, bene-server)"
Push-Location $Root
try {
    cargo build --release -p bene-cli -p bene-server
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build falhou com código $LASTEXITCODE"
    }
} finally {
    Pop-Location
}

$Release = Join-Path $Root "target\release"
foreach ($bin in @("bene.exe", "bened.exe")) {
    $p = Join-Path $Release $bin
    if (-not (Test-Path $p)) {
        throw "Binario ausente: $p"
    }
}

Write-Host "==> staging em $Staging"
if (Test-Path $Staging) { Remove-Item -Recurse -Force $Staging }
New-Item -ItemType Directory -Force -Path $Staging | Out-Null
Copy-Item (Join-Path $Release "bene.exe") $Staging
Copy-Item (Join-Path $Release "bened.exe") $Staging

$env:BENE_TOOLS_DIR = Join-Path $Staging ".tools"
Write-Host "==> yt-dlp + ffmpeg -> $($env:BENE_TOOLS_DIR)"
& (Join-Path $Root "scripts\setup-tools.ps1")

$Iscc = @(
    "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
    "$env:ProgramFiles\Inno Setup 6\ISCC.exe",
    "iscc"
) | Where-Object { $_ -eq "iscc" -or (Test-Path $_) } | Select-Object -First 1

if (-not $Iscc) {
    Write-Host ""
    Write-Host "Inno Setup 6 nao encontrado. Instale em:" -ForegroundColor Yellow
    Write-Host "  https://jrsoftware.org/isdl.php" -ForegroundColor Yellow
    Write-Host "Staging pronto em: $Staging" -ForegroundColor Yellow
    exit 2
}

New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$Iss = Join-Path $InstallerDir "bene-setup.iss"
Write-Host "==> ISCC $Iss"
if ($Iscc -eq "iscc") {
    & iscc "/DStagingDir=$Staging" "/DMyAppVersion=$Version" "/O$OutDir" $Iss
} else {
    & $Iscc "/DStagingDir=$Staging" "/DMyAppVersion=$Version" "/O$OutDir" $Iss
}
if ($LASTEXITCODE -ne 0) {
    throw "ISCC falhou com código $LASTEXITCODE"
}

$Setup = Join-Path $OutDir "bene-setup.exe"
Write-Host ""
Write-Host "Pronto: $Setup" -ForegroundColor Green
Write-Host "O desinstalador e gerado automaticamente (unins000.exe na pasta de instalacao)."
Write-Host "Assinatura de codigo: nao incluida - veja installer/windows/README.md"