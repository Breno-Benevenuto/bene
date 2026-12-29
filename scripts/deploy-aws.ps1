# Credenciais AWS + zips Lambda + terraform apply (stack free-tier oriented).
$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
$tfDir = Join-Path $root "infra\terraform"
$tf = Get-Command terraform -ErrorAction SilentlyContinue
if (-not $tf) {
    $wingetTf = Get-ChildItem "$env:LOCALAPPDATA\Microsoft\WinGet\Packages\Hashicorp.Terraform*" -Filter terraform.exe -Recurse -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($wingetTf) { $tf = @{ Source = $wingetTf.FullName } }
}
$aws = "$env:LOCALAPPDATA\Programs\Amazon\AWSCLIV2\aws.exe"
if (-not (Test-Path $aws)) { $aws = "aws" }

Write-Host "Verificando credenciais AWS..."
& $aws sts get-caller-identity | Out-Host
if ($LASTEXITCODE -ne 0) {
    Write-Host ""
    Write-Host "Configure antes: aws configure"
    Write-Host "  (Access Key, Secret, região sa-east-1 ou a que usar no terraform.tfvars)"
    exit 1
}

$httpZip = Join-Path $root "dist\bene-http.zip"
if (-not (Test-Path $httpZip)) {
    Write-Host "Zips ausentes — gerando placeholder com Zig..."
    & (Join-Path $PSScriptRoot "build-lambda-placeholder.ps1")
}

Push-Location $tfDir
try {
    if ($tf.Source) { $terraform = $tf.Source } else { $terraform = "terraform" }
    & $terraform init -input=false
    & $terraform apply -auto-approve
    & $terraform output
} finally {
    Pop-Location
}