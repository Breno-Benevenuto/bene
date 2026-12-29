# Decisões de arquitetura — fases 1–2 (Rust)

## Crates

| Crate | Função |
| --- | --- |
| `bene-core` | Códigos, limites, modelos, sessão |
| `bene-party` | Regras de party (host, rate limit, gate) |
| `bene-store` | `MemoryStore` (dev) e `DynamoStore` (AWS) |
| `bene-api` | Rotas Axum **HTTP** |
| `bene-provider` | Status Spotify/YouTube (reprodução desabilitada) |
| `bene-cli` | Binário `bene` |
| `bene-server` | Binário `bened` (dev) |
| `lambda-http` | Lambda REST (`bootstrap`) |

## Backend

- **Produção:** API Gateway **HTTP** → Lambda → DynamoDB (sem WebSocket).
- **Desenvolvimento:** `bene-server` com `MemoryStore` no mesmo processo.

Validação (código, rate limit, host, payload) no servidor. O CLI não é fonte de verdade.

## UX e sync (decisão de produto)

- **Tudo** que não for “música atual” é **somente por comando** do CLI (join, fila, skip, etc.); a resposta HTTP traz o estado fresco.
- **Música atual (fase 3+):** único dado que pode atualizar sem comando. O CLI agenda um `GET` (ex. `now-playing`) para quando a faixa **terminar** (duração conhecida no metadado), **sem polling** periódico e **sem WebSocket**.

## Identidade

- CLI persiste `sessionId` em `%AppData%/bene/config.json` (ou equivalente).
- Header `X-Bene-Session` em todas as chamadas HTTP.

## Fontes musicais

| Provider | Pesquisa (fase 3) | Reprodução no terminal |
| --- | --- | --- |
| `youtube-ytdlp` | `ytsearch` / URLs via yt-dlp | **Ativo** no CLI (fase 3–4) |
| Spotify (futuro) | Metadados + mirror | Não implementado |
| HTTP direto | URLs em `bene play` | Via yt-dlp |

Trait/extensão prevista em `bene-provider` sem acoplar o player.

## Permissões (v1)

- Host: play, pause, resume, skip, stop (aceito na API; player na fase 4)
- Todos: ver membros; fila na fase 3
- Volume: local (fase 4)

## Fila FIFO (fase 3)

- Modelo `QueueItem` em `bene-core` (`track` + `addedBy`); estado em `playback.queue` no `GET /v1/parties/{code}`.
- `POST /v1/parties/{code}/queue` com `{ "track": … }`: qualquer membro; metadado vem do CLI via yt-dlp (`bene add`).
- Host: `POST …/control/play` com fila e sem faixa atual remove a cabeça e inicia (`bene play` sem argumentos); `skip` avança para o próximo item.
- `bene play <busca>` continua tocando imediatamente (`POST …/play`), só para o host.
- Resolução YouTube: trait/crate `bene-provider` (`ytsearch1:` / URL), estilo Jockie; sem yt-dlp na Lambda.

## Conflitos conhecidos

1. Spotify/YouTube não alimentam player de terminal; fonte licenciada necessária.
2. Itens `CONN#` no Dynamo podem existir de deploys antigos com WS; sem rotina nova gravando conexões.

<!-- commit-test -->