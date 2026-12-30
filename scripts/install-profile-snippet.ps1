# Idempotent PowerShell profile hook for Bene (b! / b!play).
# Called from Inno Setup or manually: -AppDir "C:\...\Programs\Bene"
param(
    [Parameter(Mandatory)][string]$AppDir,
    [switch]$Uninstall
)

$ErrorActionPreference = "Stop"
$MarkerBegin = '# >>> Bene PowerShell helpers (do not edit between markers) >>>'
$MarkerEnd = '# <<< Bene PowerShell helpers <<<'
$SnippetPath = Join-Path $AppDir "docs\profile-snippet-b.txt"

function Get-UserProfilePath {
    if (-not $PROFILE) {
        throw "PowerShell `$PROFILE is empty; cannot install Bene helpers."
    }
    $dir = Split-Path -Parent $PROFILE
    if (-not (Test-Path -LiteralPath $dir)) {
        New-Item -ItemType Directory -Force -Path $dir | Out-Null
    }
    if (-not (Test-Path -LiteralPath $PROFILE)) {
        Set-Content -LiteralPath $PROFILE -Value "# PowerShell profile`r`n" -Encoding UTF8
    }
    return $PROFILE
}

function Remove-BeneProfileBlock([string]$Content) {
    $escapedBegin = [regex]::Escape($MarkerBegin)
    $escapedEnd = [regex]::Escape($MarkerEnd)
    $pattern = "(?s)\r?\n$escapedBegin.*?$escapedEnd\r?\n?"
    $trimmed = [regex]::Replace($Content, $pattern, "`r`n")
    return $trimmed.TrimEnd()
}

if ($Uninstall) {
    $path = Get-UserProfilePath
    if (-not (Test-Path -LiteralPath $path)) { exit 0 }
    $raw = Get-Content -LiteralPath $path -Raw -ErrorAction SilentlyContinue
    if (-not $raw) { exit 0 }
    $new = Remove-BeneProfileBlock $raw
    if ($new -ne $raw.TrimEnd()) {
        if ($new) {
            Set-Content -LiteralPath $path -Value ($new + "`r`n") -Encoding UTF8 -NoNewline
        } else {
            Set-Content -LiteralPath $path -Value "" -Encoding UTF8
        }
    }
    exit 0
}

if (-not (Test-Path -LiteralPath $SnippetPath)) {
    throw "Snippet não encontrado: $SnippetPath"
}

$profilePath = Get-UserProfilePath
$content = Get-Content -LiteralPath $profilePath -Raw -ErrorAction SilentlyContinue
if ($null -eq $content) { $content = "" }
$content = Remove-BeneProfileBlock $content

$block = @"

$MarkerBegin
. '$SnippetPath'
$MarkerEnd
"@

$merged = ($content.TrimEnd() + "`r`n" + $block + "`r`n")
Set-Content -LiteralPath $profilePath -Value $merged -Encoding UTF8 -NoNewline