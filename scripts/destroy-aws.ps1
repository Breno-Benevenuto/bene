# Destrói o stack AWS legado (DynamoDB, Lambda, API Gateway).
# Requer: Terraform, AWS CLI configurado, terraform.tfstate em infra/terraform.
# Uso: .\scripts\destroy-aws.ps1

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location (Join-Path $root "infra\terraform")

if (-not (Test-Path "terraform.tfstate") -and -not (Test-Path ".terraform")) {
    Write-Warning "Nenhum terraform.tfstate local. O destroy precisa do state da maquina que fez terraform apply."
}

if (Test-Path "terraform.tfstate") {
    terraform init -input=false
    terraform destroy
} else {
    Write-Host "Sem terraform.tfstate — removendo recursos por nome (AWS CLI)..."
    $bash = Get-Command bash -ErrorAction SilentlyContinue
    if ($bash) {
        bash (Join-Path $root "scripts\destroy-aws-by-name.sh")
    } else {
        Write-Host "Instale Git Bash/WSL ou rode: scripts\destroy-aws-by-name.sh em Linux/macOS"
        exit 1
    }
}