# Builds Lambda zip artifacts for AWS (provided.al2023).
param(
    [ValidateSet("x86_64", "aarch64")]
    [string]$Arch = "x86_64"
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$dist = Join-Path $root "dist"
New-Item -ItemType Directory -Force -Path $dist | Out-Null

$target = if ($Arch -eq "aarch64") { "aarch64-unknown-linux-gnu" } else { "x86_64-unknown-linux-gnu" }
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"

$zigCmd = Get-Command zig -ErrorAction SilentlyContinue
$zigExe = @(
    $(if ($zigCmd) { $zigCmd.Source }),
    (Get-ChildItem "$env:LOCALAPPDATA\Microsoft\WinGet\Packages\zig.zig*" -Filter zig.exe -Recurse -ErrorAction SilentlyContinue | Select-Object -First 1).FullName,
    (Join-Path $root ".tools\zig\zig.exe")
) | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
if ($zigExe -and (Test-Path (Join-Path (Split-Path $zigExe) "lib\std\std.zig"))) {
    $zigDir = Split-Path -Parent $zigExe
    $env:PATH = "$zigDir;$env:PATH"
    $env:CARGO_ZIGBUILD_ZIG_PATH = $zigExe
}

rustup target add $target | Out-Null

$buildCmd = if (Get-Command cargo-zigbuild -ErrorAction SilentlyContinue) { "cargo zigbuild" } else { "cargo build" }

function Build-Zip($pkg, $name) {
    $targetDir = Join-Path $root "target\$name-build"
    $env:CARGO_TARGET_DIR = $targetDir
    Write-Host "Building $pkg for $target ($buildCmd) ..."
    Invoke-Expression "$buildCmd --release --target $target -p $pkg"
    $bootstrap = Join-Path $targetDir "$target\release\bootstrap"
    if (-not (Test-Path $bootstrap)) {
        throw "Missing $bootstrap — install a Linux cross-linker (zigbuild, cargo-lambda, or WSL)."
    }
    $zip = Join-Path $dist "$name.zip"
    if (Test-Path $zip) { Remove-Item $zip }
    Compress-Archive -Path $bootstrap -DestinationPath $zip
    Write-Host "Wrote $zip"
}

Push-Location $root
try {
    Build-Zip "lambda-http" "bene-http"
} finally {
    Remove-Item Env:\CARGO_TARGET_DIR -ErrorAction SilentlyContinue
    Pop-Location
}