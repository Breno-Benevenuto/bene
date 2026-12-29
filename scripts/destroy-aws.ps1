# Destrói o stack AWS legado (DynamoDB, Lambda, API Gateway).
# Requer: Terraform, AWS CLI configurado, terraform.tfstate em infra/terraform.
# Uso: .\scripts\destroy-aws.ps1

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location (Join-Path $root "infra\terraform")

if (-not (Test-Path "terraform.tfstate") -and -not (Test-Path ".terraform")) {
    Write-Warning "Nenhum terraform.tfstate local. O destroy precisa do state da maquina que fez terraform apply."
}

terraform init -input=false
terraform destroy