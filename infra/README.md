# Infraestrutura AWS (fase 1 — não publicada)

Stack alvo: **API Gateway HTTP** (REST administrativo) + **API Gateway WebSocket** → **Lambda** → **DynamoDB**.

Nenhum recurso foi implantado automaticamente nesta fase. O crate `bene-server` (`bened`) replica o comportamento localmente em Rust.

## Tabela DynamoDB `bene` (design)

Chave simples para itens de party e GSI para consultas por código.

| PK | SK | Tipo | Descrição |
| --- | --- | --- | --- |
| `PARTY#<code>` | `META` | Party | metadados, host, TTL |
| `PARTY#<code>` | `MEMBER#<sessionId>` | Member | participante |
| `PARTY#<code>` | `CONN#<connId>` | Connection | socket ativo |
| `SESSION#<id>` | `RATE#<minute>` | counter | rate limit |
| `QUOTA#<yyyy-mm>` | `OPS` | counter | ops mensais |

GSI1: `GSI1PK = CODE#<code>`, `GSI1SK = META` — lookup por código sem Scan.

TTL: atributo `expiresAt` em parties, connections e janelas de rate.

## Lambdas (previstas)

- `bene-http` — rotas `/v1/parties/*`, `/v1/providers`, validação e autorização
- `bene-ws-connect` / `bene-ws-default` / `bene-ws-disconnect` — API Gateway WebSocket routes

## Próximo passo

Adicionar Terraform ou SAM em `infra/terraform/` após revisão de região e alertas de billing. Deploy manual explícito pelo operador.