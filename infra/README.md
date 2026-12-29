# Infraestrutura AWS (fase 1)

Stack: **API Gateway HTTP** → **Lambda** `bene-http` → **DynamoDB**.

Sem WebSocket — sync pelo CLI via comandos HTTP; “música atual” na fase 3 via `GET` agendado no fim da faixa.

Deploy: `infra/terraform/` ou `scripts/deploy-aws.ps1`.

## Tabela DynamoDB `bene` (design)

| PK | SK | Tipo | Descrição |
| --- | --- | --- | --- |
| `PARTY#<code>` | `META` | Party | metadados, host, TTL |
| `PARTY#<code>` | `MEMBER#<sessionId>` | Member | participante |
| `PARTY#<code>` | `CONN#<connId>` | Connection | legado WS (não usado) |
| `SESSION#<id>` | `RATE#<minute>` | counter | rate limit |
| `QUOTA#<yyyy-mm>` | `OPS` | counter | ops mensais |

GSI1: `GSI1PK = CODE#<code>`, `GSI1SK = META`.

TTL: atributo `expiresAt` em parties e janelas de rate.

## Lambda

- `bene-http` — `/health`, `/v1/parties/*`, `/v1/providers`