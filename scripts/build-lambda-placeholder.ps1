# Zips mínimos (ELF Linux) só para o primeiro `terraform apply`.
# Substitua depois com scripts/build-lambda.ps1 quando o build Rust estiver ok.
param(
    [string]$ZigExe = ""
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$dist = Join-Path $root "dist"
New-Item -ItemType Directory -Force -Path $dist | Out-Null

if (-not $ZigExe) {
    $zigCmd = Get-Command zig -ErrorAction SilentlyContinue
    $candidates = @(
        $(if ($zigCmd) { $zigCmd.Source }),
        (Get-ChildItem "$env:LOCALAPPDATA\Microsoft\WinGet\Packages\zig.zig*" -Filter zig.exe -Recurse -ErrorAction SilentlyContinue | Select-Object -First 1).FullName,
        (Join-Path $root ".tools\zig\zig.exe"),
        (Get-ChildItem "$env:TEMP\WinGet\zig.zig*" -Filter zig.exe -Recurse -ErrorAction SilentlyContinue | Select-Object -First 1).FullName
    ) | Where-Object { $_ -and (Test-Path $_) }
    $ZigExe = $candidates | Select-Object -First 1
}
if (-not $ZigExe -or -not (Test-Path $ZigExe)) {
    throw "Zig não encontrado. Instale: winget install zig.zig"
}
$zigDir = Split-Path -Parent $ZigExe
if (-not (Test-Path (Join-Path $zigDir "lib"))) {
    throw "Zig incompleto (falta pasta lib ao lado de zig.exe). Reinstale: winget install zig.zig"
}
# zig cc precisa do diretório de instalação; executar a partir da raiz evita FileNotFound no WinGet temp.
Push-Location $zigDir
try {
    $zig = Join-Path $zigDir "zig.exe"

    $work = Join-Path $env:TEMP "bene-bootstrap"
    New-Item -ItemType Directory -Force -Path $work | Out-Null
    $c = Join-Path $work "main.c"
    @'
/* Placeholder — troque pelo bootstrap Rust após build. */
int main(void) { return 0; }
'@ | Set-Content -Encoding ascii $c

    $bootstrap = Join-Path $work "bootstrap"
    & $zig cc -target x86_64-linux-gnu.2.28 -O2 -o $bootstrap $c

    foreach ($name in @("bene-http")) {
        $zip = Join-Path $dist "$name.zip"
        if (Test-Path $zip) { Remove-Item $zip }
        Compress-Archive -Path $bootstrap -DestinationPath $zip
        Write-Host "Wrote $zip"
    }
} finally {
    Pop-Location
}