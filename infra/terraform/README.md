# Terraform BENE — **legado AWS** (deprecado)

> **Decisão v2:** produção em **Oracle Cloud + Supabase**. Este stack não é mais o alvo. Execute **`terraform destroy`** na conta que fez o deploy e arquive o state local. Ver `docs/arquitetura.md`.

Provisiona DynamoDB, IAM, Lambda HTTP (`provided.al2023`), API Gateway HTTP.

## Pré-requisitos

1. **Terraform** ≥ 1.5 (no Windows, após `winget install Hashicorp.Terraform`, use o caminho do WinGet ou reabra o terminal).
2. **AWS CLI v2** e credenciais válidas.
3. Zip Linux em `../../dist/bene-http.zip`:
   - **Provisório (só infra):** `..\..\scripts\build-lambda-placeholder.ps1` (precisa [Zig](https://ziglang.org/) — `winget install zig.zig`; opcional copiar para `.tools/zig` no repo).
   - **Real (Rust):** `..\..\scripts\build-lambda.ps1` após toolchain Linux no Windows (veja abaixo).
4. Conta AWS com permissão para DynamoDB, Lambda, API Gateway, IAM, CloudWatch Logs e (opcional) Budgets.

### Credenciais AWS (obrigatório para `plan`/`apply`)

No PowerShell (CLI típico no usuário):

```powershell
& "$env:LOCALAPPDATA\Programs\Amazon\AWSCLIV2\aws.exe" configure
# AWS Access Key ID: (IAM → Security credentials → Access keys)
# AWS Secret Access Key: ...
# Default region name: sa-east-1
# Default output format: json

& "$env:LOCALAPPDATA\Programs\Amazon\AWSCLIV2\aws.exe" sts get-caller-identity
```

Depois, deploy em um comando:

```powershell
cd C:\Users\User\bene
.\scripts\deploy-aws.ps1
```

### Binários Rust nas Lambdas (bloqueio atual no PC)

- Toolchain do repo: `stable-x86_64-pc-windows-msvc` + alvo `x86_64-unknown-linux-gnu`.
- Instalar **C++ workload** no Visual Studio e **Windows SDK** (corrige `link.exe` / `dbghelp.lib`).
- Cross-compile: `cargo-zigbuild` ou `cargo-lambda` (Zig no PATH) ou WSL.
- Após gerar zips reais: `terraform apply` de novo (atualiza código das funções).

**Custo:** DynamoDB on-demand e Lambda 128 MB minimizam gasto, mas **não garante R$ 0** — veja `docs/custos.md`. API Gateway tem franquia limitada no primeiro ano em contas novas.

## Uso

```powershell
cd infra/terraform
terraform init
terraform plan
terraform apply
```

Variáveis opcionais (`terraform.tfvars`):

```hcl
aws_region     = "sa-east-1"
budget_email   = "seu@email.com"
monthly_budget_limit_usd = "5"
```

## Outputs

- `http_invoke_url` → `bene --api <url>`
- `dynamodb_table_name`

## Destruir

```powershell
terraform destroy
```