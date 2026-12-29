# Deploy manual na AWS (Rust → Lambda + API Gateway)

> **Atualização:** a stack é **só HTTP** (sem WebSocket). Prefira `infra/terraform` ou `scripts/deploy-aws.ps1`. Passos abaixo sobre `bene-ws` estão **obsoletos**.

Este guia usa os zips gerados por `scripts/build-lambda.ps1`. Você sobe os artefatos no console; o repositório não faz deploy automático.

## 1. Recursos que você vai criar

| Recurso | Nome sugerido | Para quê |
| --- | --- | --- |
| **DynamoDB** | `bene` | Parties, membros, conexões WS, rate limit |
| **Lambda** | `bene-http` | REST `/v1/*` |
| **Lambda** | `bene-ws` | WebSocket `$connect` / `$disconnect` |
| **IAM role** | `bene-lambda` | Logs + DynamoDB + `execute-api:ManageConnections` |
| **API Gateway HTTP API** | `bene-http` | Rotas REST com proxy Lambda |
| **API Gateway WebSocket API** | `bene-ws` | Tempo real |
| **CloudWatch Logs** | (automático) | Logs estruturados das Lambdas |
| **Budgets** (opcional) | alerta US$ 5 | Evitar surpresa de custo |

Não precisa de EC2, VPC nem servidor fixo.

## 2. Compilar os zips no Windows

```powershell
cd C:\Users\User\bene
rustup target add x86_64-unknown-linux-gnu
# Requer linker Linux (WSL, cargo-zigbuild, ou cargo-lambda)
.\scripts\build-lambda.ps1 -Arch x86_64
```

Saída:

- `dist/bene-http.zip` — handler `bootstrap`
- `dist/bene-ws.zip` — handler `bootstrap`

Runtime em ambas: **Amazon Linux 2023**, arquitetura **x86_64** (ou arm64 se compilou `arm64`).

## 3. DynamoDB

1. Console → DynamoDB → **Create table**
2. Table name: `bene`
3. Partition key: `pk` (String)
4. Sort key: `sk` (String)
5. Capacity: **On-demand** (pay per request; free tier cobre uso baixo)
6. Ative **TTL** no atributo `expiresAt`

Não é necessário GSI para o código atual: conexões usam `CONN#<connectionId>` como item de índice.

## 4. IAM (role da Lambda)

Crie uma role com:

- **AWSLambdaBasicExecutionRole** (CloudWatch Logs)
- Política inline exemplo (ajuste `REGION`, `ACCOUNT`, `TABLE`, `WS-API-ID`):

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Effect": "Allow",
      "Action": [
        "dynamodb:GetItem",
        "dynamodb:PutItem",
        "dynamodb:UpdateItem",
        "dynamodb:DeleteItem",
        "dynamodb:Query"
      ],
      "Resource": "arn:aws:dynamodb:sa-east-1:ACCOUNT_ID:table/bene"
    },
    {
      "Effect": "Allow",
      "Action": "execute-api:ManageConnections",
      "Resource": "arn:aws:execute-api:sa-east-1:ACCOUNT_ID:WS_API_ID/*"
    }
  ]
}
```

`ManageConnections` é obrigatório para a Lambda HTTP enviar eventos aos clientes WebSocket.

## 5. Lambda `bene-http`

1. Upload `dist/bene-http.zip`
2. Handler: `bootstrap`
3. Memory: **128 MB** (ou 256 MB se cold start incomodar)
4. Timeout: **10 s**
5. Variáveis de ambiente:

| Nome | Valor |
| --- | --- |
| `BENE_TABLE_NAME` | `bene` |
| `BENE_WS_MANAGEMENT_ENDPOINT` | `https://{api-id}.execute-api.{region}.amazonaws.com/{stage}` |

O endpoint de management é o da **WebSocket API** (ver passo 7), não o HTTP.

## 6. API Gateway HTTP API

1. Create API → **HTTP API**
2. Integrations → Lambda `bene-http`
3. Rotas (proxy ou explícitas):

| Método | Rota |
| --- | --- |
| GET | `/health` |
| GET | `/v1/providers` |
| POST | `/v1/parties` |
| POST | `/v1/parties/{code}/join` |
| POST | `/v1/parties/{code}/leave` |
| GET | `/v1/parties/{code}` |
| POST | `/v1/parties/{code}/control/{action}` |

4. Stage `prod` → copie a **Invoke URL** (ex.: `https://abc123.execute-api.sa-east-1.amazonaws.com`)

CORS: permita header `X-Bene-Session` se for testar pelo browser.

## 7. Lambda `bene-ws` + WebSocket API

1. Upload `dist/bene-ws.zip`, mesma role, `BENE_TABLE_NAME=bene`
2. Create API → **WebSocket**
3. Routes:
   - `$connect` → Lambda `bene-ws`
   - `$disconnect` → Lambda `bene-ws`
   - (opcional) `$default` → mesma Lambda
4. Anote **API ID** e **stage** → monte:
   `https://{api-id}.execute-api.{region}.amazonaws.com/{stage}`
5. Coloque esse valor em `BENE_WS_MANAGEMENT_ENDPOINT` na Lambda **bene-http** e redeploy/atualize env.

### URL de conexão do CLI (futuro)

```
wss://{api-id}.execute-api.{region}.amazonaws.com/{stage}?code=ABCDE&session={sessionId}
```

O API Gateway passa `code` e `session` na query do `$connect`.

## 8. Configurar o CLI

```powershell
cargo run -p bene-cli -- --api https://SUA-HTTP-INVOKE-URL/prod config nickname SeuNome
cargo run -p bene-cli -- --api https://SUA-HTTP-INVOKE-URL/prod create
```

A URL deve ser a do **HTTP API** (sem path extra se o stage já estiver na URL).

## 9. O que ainda falta no código (próximas entregas)

- CLI conectar ao `wss://` automático após `join`
- Broadcast de `party.updated` já está na Lambda HTTP via Management API
- Fila, player e TUI nas fases seguintes

## 10. Checklist rápido

- [ ] Tabela `bene` com TTL `expiresAt`
- [ ] Role com DynamoDB + ManageConnections
- [ ] `bene-http` com `BENE_TABLE_NAME` e `BENE_WS_MANAGEMENT_ENDPOINT`
- [ ] `bene-ws` com `BENE_TABLE_NAME`
- [ ] HTTP API apontando para `bene-http`
- [ ] WebSocket API apontando para `bene-ws`
- [ ] Budget/alarms na conta