# Decisões de arquitetura — produção alvo (v2)

## Visão geral

O BENE em produção deixa de depender de **API Gateway + Lambda + DynamoDB (AWS)**. O alvo é:

| Camada | Serviço | Função |
| --- | --- | --- |
| **Compute** | **Oracle Cloud** (Always Free, VM ARM) | API HTTP (`bene-server` / `bened`) + **playback central** (yt-dlp/ffmpeg, stream HTTP) |
| **Estado** | **Supabase** (Postgres) | Parties, membros, fila, `playback` (faixa, pause, posição) |
| **Sync (opcional)** | **Supabase Realtime** | Propagar pause/resume/skip para todos os CLIs sem WebSocket próprio |
| **Borda HTTPS (opcional)** | **Cloudflare Tunnel** | URL pública **sem domínio próprio** (hostname `*.trycloudflare.com` ou similar) |

Não é obrigatório ter domínio registrado. Cloudflare é **opcional** (dá para expor IP público da Oracle com TLS no Caddy, com mais atrito em certificados).

```
CLI (bene) ──HTTPS──► [ Cloudflare Tunnel? ] ──► Oracle VM
                           │                      ├─ REST /v1/parties/...
                           │                      ├─ GET /v1/parties/{code}/stream (áudio)
                           │                      └─ encoder (yt-dlp │ ffmpeg)
                           │
CLI ◄── Realtime? ─────────┴──► Supabase Postgres (+ subscriptions)
```

Desenvolvimento local continua: `bene-server` + `MemoryStore` (sem Supabase obrigatório).

Validação (código, rate limit, host, payload) no **servidor Oracle**. O CLI não é fonte de verdade.

## Crates (evolução)

| Crate | Função atual | Direção v2 |
| --- | --- | --- |
| `bene-core` | Modelos, limites, sessão, playback | + posição pausada, campos de stream |
| `bene-party` | Regras de party | Inalterado em conceito |
| `bene-store` | `MemoryStore`, `DynamoStore` | **`SupabaseStore` / Postgres** (novo); Dynamo legado |
| `bene-api` | Rotas Axum HTTP | + rota de stream; sem Lambda |
| `bene-provider` | Resolve metadados (yt-dlp) | Metadados no **add** (CLI ou servidor); **playback no servidor** |
| `bene-playback` | Player local (WMP/ffplay) | **Encoder + fan-out** na VM; CLI só **consome URL** |
| `bene-cli` | Comandos + player local | Comandos + **`ffplay` / player no stream URL** |
| `bene-server` | Dev / **binário de produção na Oracle** | API + motor de áudio no mesmo deploy |
| ~~`lambda-http`~~ | ~~Lambda AWS~~ | **Removido** do workspace (v2 local) |

## Playback centralizado (decisão de produto)

- **Uma** instância de encoder por party (ou global) na **Oracle VM**.
- Host: play / pause / resume / skip alteram o Postgres (via API) **e** o processo de áudio.
- Convidados: `bene play` anexa ao **mesmo stream** → mesmo instante (dentro da latência de rede).
- **yt-dlp + ffmpeg** rodam **no servidor**, não na Lambda e não no PC do convidado.
- Responsabilidade sobre termos das fontes (YouTube etc.) fica com quem opera o servidor (festa pessoal).

## UX e sync

- **Fila, membros, permissões:** HTTP (comandos), como hoje.
- **Transporte play/pause/posição:** Postgres como fonte de verdade; **Realtime Supabase** recomendado para convidados reagirem ao pause do host (ex.: congelar em 1:30).
- Sem API Gateway; sem WebSocket custom na Oracle (Realtime opcional via Supabase).

## Identidade

- CLI persiste `sessionId` em `%AppData%/bene/config.json` (ou equivalente).
- Header `X-Bene-Session` em todas as chamadas HTTP.
- Supabase Auth **não** é requisito no MVP (sessão opaca continua).

## Fontes musicais

| Provider | Metadados (busca/add) | Reprodução |
| --- | --- | --- |
| YouTube via yt-dlp | CLI ou servidor | **Stream na Oracle** |
| Spotify (futuro) | Metadados + mirror | Via fonte reproduzível no encoder |
| HTTP direto | URL | yt-dlp no servidor |

## Permissões (v1)

- Host: play, pause, resume, skip, stop
- Todos: add à fila, ver fila e membros
- Volume: local no CLI (fora da API)

## Fila FIFO

Modelo `QueueItem` e rotas HTTP atuais permanecem conceitualmente; persistência migra para **Postgres (Supabase)**.

## Infra AWS (legado)

O diretório `infra/terraform/` descreve o stack **anterior** (DynamoDB, Lambda, API Gateway). A decisão v2 é **destruir** esses recursos após backup do que for necessário.

Procedimento (na máquina com credenciais `terraform-user` e state local):

```powershell
cd infra\terraform
terraform init
terraform destroy
```

**Não commitar** `terraform.tfstate`, `.terraform/`, `terraform.tfvars`.

## Custos

- **Oracle Always Free + Supabase Free:** meta para festas pequenas — ver nota em `docs/custos.md`.
- Egress de **áudio** na Oracle é o principal limitador do “grátis” quando há muitos ouvintes ou muitas horas.

## Conflitos / migração em código

1. Implementar `bene-store` Postgres e deploy Oracle (fase de engenharia após docs).
2. Código atual ainda usa Dynamo/local; produção AWS pode estar ativa até `terraform destroy` na conta do dono.
3. Player local Windows (WMP) será substituído por cliente de stream no CLI.