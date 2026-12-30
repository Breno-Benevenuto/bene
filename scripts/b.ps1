# Encaminha para b.cmd na raiz do repo (release se existir, senao debug).
$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
$Launcher = Join-Path $Root "b.cmd"
if (-not (Test-Path -LiteralPath $Launcher)) {
    throw "b.cmd nao encontrado em $Root"
}
& $Launcher @args
exit $LASTEXITCODE