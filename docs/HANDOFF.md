# HANDOFF — BENE (prompt de continuação)

Copie o bloco abaixo **integralmente** para um agente novo, sem contexto prévio.

---

## Prompt de continuação (PT-BR)

Você está trabalhando no repositório **BENE**: CLI multiplataforma para **parties musicais** no terminal. Participantes entram com código de convite, montam fila coletiva e reproduzem áudio **localmente** (via yt-dlp), com estado da party sincronizado pelo backend.

### Repositório e ambiente

- **GitHub:** `https://github.com/Breno-Benevenuto/bene` — branch **`master`**
- **Workspace Rust (Cargo):** raiz `C:\Users\User\bene` (ou clone equivalente)
- **Linguagem:** Rust 2021, workspace em `Cargo.toml` com crates em `crates/*`
- **Documentação:** `README.md`, `docs/especificacao.md`, `docs/arquitetura.md`, `docs/custos.md`, `docs/deploy-aws-console.md`, `infra/terraform/README.md`

### AWS (produção alvo)

- **Região:** `sa-east-1`
- **Conta:** `590183856533`
- **Arquitetura:** **somente HTTP** — **sem WebSocket**
- **API Gateway HTTP:** `https://9cuaa194ff.execute-api.sa-east-1.amazonaws.com/prod`
- **DynamoDB:** tabela **`bene`** (estado de parties, membros, playback/fila)
- **Lambda:** **`bene-http`** (runtime `provided.al2023`, binário Rust `lambda-http` → `bootstrap`)
- **Importante:** o zip em `dist/bene-http.zip` pode ser **placeholder** até rodar `scripts/build-lambda.ps1` com cross-compile Linux (`x86_64-unknown-linux-gnu`). Ver `infra/terraform/README.md` para Zig / `cargo-zigbuild` / WSL.

### Arquitetura (resumo)

```
CLI (bene) ──HTTP──► API Gateway HTTP ──► Lambda bene-http ──► DynamoDB bene
     │
     └── yt-dlp + player local (Windows: WMP/ffplay; não na Lambda)
```

- **Fonte de verdade:** servidor (Lambda ou `bene-server` local). CLI envia `X-Bene-Session` em todas as requisições.
- **Config local:** `%AppData%/bene/config.json` (sessionId, nickname, partyCode, apiBaseUrl).
- **Sync:** tudo exceto “faixa atual” é por **comando** HTTP; para fim de faixa, o desenho prevê `GET` agendado pela duração (sem polling periódico, sem WS).
- **Providers:** `bene-provider` resolve busca/URL via **yt-dlp no CLI**; Lambda só persiste metadados `Track`.

### Crates principais

| Crate | Função |
| --- | --- |
| `bene-core` | Códigos, limites, modelos, sessão, playback (`Track`, fila FIFO) |
| `bene-party` | Regras de party (host, rate limit, controles) |
| `bene-store` | `MemoryStore` (dev) e `DynamoStore` (AWS) |
| `bene-api` | Rotas Axum HTTP (`routes.rs`) |
| `bene-provider` | Lista providers + `resolve_query` (yt-dlp) |
| `bene-playback` | Download e reprodução local |
| `bene-cli` | Binário `bene` |
| `bene-server` | Binário `bened` — API local com memória |
| `lambda-http` | Handler Lambda |

### Infra como código

- **Terraform HCL versionado:** `infra/terraform/*.tf`
- **State:** **local** no disco do desenvolvedor (não commitar `*.tfstate`, `.terraform/`)
- **Segredos:** não commitar `terraform.tfvars` (usar `terraform.tfvars.example`), `.env`, chaves
- **Scripts:** `scripts/build-lambda.ps1`, `scripts/build-lambda-placeholder.ps1`, `scripts/deploy-aws.ps1`
- Após novas rotas na API ou mudanças de infra: `terraform plan/apply` em `infra/terraform`

### Rotas HTTP atuais (`bene-api`)

- `GET /health`
- `GET /v1/providers`
- `POST /v1/parties` — criar
- `POST /v1/parties/{code}/join` | `leave`
- `GET /v1/parties/{code}` — estado + playback + fila
- `POST /v1/parties/{code}/play` — host toca já (corpo `{ track }`)
- `POST /v1/parties/{code}/queue` — qualquer membro enfileira
- `POST /v1/parties/{code}/control/{action}` — `play`, `pause`, `resume`, `skip`, `stop`

### O que já foi feito (fases 1–2 + parcial 3–4)

**Fase 1 — Fundação:** workspace Rust, CLI base, `bene-server`, `bene-api`, Lambda stub, Terraform stack HTTP + Dynamo.

**Fase 2 — Parties:** criar/entrar/sair, códigos, host, membros, DynamoDB, sem WebSocket.

**Fase 3 (parcial) — Fila e busca:**

- Fila FIFO em `playback.queue`; `bene add`, `bene queue`, `POST …/queue`
- `bene search`, `bene providers`
- Host: `bene play <busca>` (resolve + toca), `bene play` sem args (sincroniza ou `control/play` na fila)
- `pause` / `resume` / `skip` na API e CLI

**Fase 4 (parcial) — Player:**

- `bene-playback`: download yt-dlp + player local (WMP no Windows)
- CLI bloqueia até o fim da faixa; timer ao terminar **ainda não** chama skip/auto-advance automático no servidor (só mensagem ao usuário)

### Próximo trabalho (fase 4+ e operação)

Priorize conforme o produto em `docs/especificacao.md`:

1. **Auto-advance ao fim da faixa:** ao terminar localmente, host (ou política definida) deve `skip` ou `control/play` via API — hoje é manual.
2. **Volume local** independente por máquina (não na API).
3. **Remover item da fila** (rota + comando CLI) — não implementado.
4. **TUI** (fase 5): interface interativa no terminal.
5. **Deploy Lambda Rust real:** `.\scripts\build-lambda.ps1` → `dist/bene-http.zip` → `terraform apply`.
6. **Terraform apply** se adicionar rotas (ex. `DELETE …/queue/{id}`, `now-playing`, etc.).
7. **Melhorias player:** seek real com offset (hoje offset em `play_file` é sleep grosso), ffmpeg, cross-platform.
8. **Spotify:** só metadados + mirror futuro; não contornar DRM.

### Como construir e testar localmente

**Pré-requisitos:** Rust stable (`rustup`), yt-dlp no PATH, Windows: MSVC ou MinGW.

```powershell
cd C:\Users\User\bene
cargo test --workspace
cargo run -p bene-server
```

Em outro terminal:

```powershell
cargo run -p bene-cli -- config nickname SeuNome
cargo run -p bene-cli -- create
cargo run -p bene-cli -- join ABCDE
cargo run -p bene-cli -- members
cargo run -p bene-cli -- add "nome da musica"
cargo run -p bene-cli -- queue
cargo run -p bene-cli -- play "busca host"
cargo run -p bene-cli -- play
```

Variável opcional: `BENE_ADDR=127.0.0.1:8787` (servidor local).

**API remota:**

```powershell
cargo run -p bene-cli -- --api https://9cuaa194ff.execute-api.sa-east-1.amazonaws.com/prod status
```

### Regras do usuário (obrigatório)

- **Nunca** commitar segredos: `.env`, `terraform.tfvars`, `*.tfstate`, `.terraform/`, `dist/` (artefatos), chaves PEM, credentials.
- Commits só quando pedido; mensagens claras; usar **git config global** do usuário (email: **brenobenevenuto@gmail.com** — não alterar `git config` do repositório sem pedido).
- Push para `origin/master` após mudanças aprovadas.
- Diff mínimo; seguir convenções existentes nos crates.

### Tarefa sugerida para este agente

1. Ler `docs/arquitetura.md` e `crates/bene-party` + `crates/bene-cli/src/main.rs`.
2. Implementar o próximo item de maior valor (ex. auto-advance no host ao fim da faixa, ou remoção da fila).
3. `cargo test --workspace` e smoke manual com `bene-server`.
4. Se mudar contrato HTTP ou Lambda: atualizar Terraform se necessário, documentar em `docs/arquitetura.md`.
5. Commit + push seguro para `master` quando o usuário pedir.

---

*Gerado para handoff entre sessões de agente.*