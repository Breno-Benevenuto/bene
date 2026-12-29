# Decisões de arquitetura — fases 1–2 (Rust)

## Crates

| Crate | Função |
| --- | --- |
| `bene-core` | Códigos, limites, modelos, sessão |
| `bene-party` | Regras de party (host, rate limit, gate) |
| `bene-store` | `MemoryStore` (dev) e `DynamoStore` (AWS) |
| `bene-api` | Rotas Axum HTTP + WS local |
| `bene-realtime` | Hub local e broadcast API Gateway |
| `bene-provider` | Status Spotify/YouTube (reprodução desabilitada) |
| `bene-cli` | Binário `bene` |
| `bene-server` | Binário `bened` (dev) |
| `lambda-http` | Lambda REST (`bootstrap`) |
| `lambda-ws` | Lambda WebSocket (`bootstrap`) |

## Backend

- **Produção:** API Gateway (HTTP + WebSocket) → Lambda → DynamoDB.
- **Desenvolvimento:** `bene-server` com `MemoryStore` e WebSocket no mesmo processo.

Validação (código, rate limit, host, payload) no servidor. O CLI não é fonte de verdade.

## Identidade

- CLI persiste `sessionId` em `%AppData%/bene/config.json` (ou equivalente).
- Header `X-Bene-Session` em todas as chamadas HTTP.
- WebSocket local: `GET /v1/ws?code=...&session=...`
- WebSocket AWS: `$connect?code=...&session=...` (connection id = `connId`).

## Fontes musicais

| Provider | Pesquisa (fase 3) | Reprodução no terminal |
| --- | --- | --- |
| Spotify | API oficial, escopos limitados | **Desabilitada** |
| YouTube | Metadados se configurado | **Desabilitada** |
| Catálogos autorizados | A implementar | Via viável na fase 4 |

Trait/extensão prevista em `bene-provider` sem acoplar o player.

## Permissões (v1)

- Host: play, pause, resume, skip, stop (aceito na API; player na fase 4)
- Todos: ver membros; fila na fase 3
- Volume: local (fase 4)

## Conflitos conhecidos

1. CLI ainda não abre `wss://` automaticamente após `join` (próxima entrega).
2. WebSocket na AWS cobra connection-minutes — limites em `bene_core::limit`.
3. Spotify/YouTube não alimentam player de terminal; fonte licenciada necessária.