# HANDOFF — BENE (prompt de continuação)

Copie o bloco abaixo **integralmente** para um agente novo, sem contexto prévio.

---

## Prompt de continuação (PT-BR)

Você está trabalhando no repositório **BENE**: CLI para **parties musicais**. Participantes entram com código, fila coletiva e **escutam o stream do `bene-server`** (yt-dlp + ffmpeg no host). Estado em **memória** hoje; **Supabase/Oracle** é alvo futuro.

### Repositório

- **GitHub:** `https://github.com/Breno-Benevenuto/party-queue` — branch **`master`**
- **Workspace Rust:** crates em `crates/*`
- **Docs:** `README.md`, `docs/desenvolvimento-local.md`, `docs/arquitetura.md`, `docs/seguranca.md`, `docs/especificacao.md`

### Modelo atual (v2 local)

```
PC host (bened, BENE_LAN=1) ──stream HTTP──► PCs com bene CLI (--listen / listen-daemon)
```

- **Servidor:** `bene-server` / `bened` — API, resolve, pump de áudio, resume com `ffmpeg -ss`
- **CLI:** HTTP fino; ffplay em `listen-daemon` (Windows sem console visível)
- **LAN/VPN:** `BENE_LAN=1`, convidados `--api http://IP:8787`
- **Windows:** `b.cmd`, instalador `installer/windows/`, snippet `b!` / `b!play`

### Crates

| Crate | Função |
| --- | --- |
| `bene-core` | Códigos, limites, playback, `net` (bind LAN), `process` (spawn sem console) |
| `bene-party` | Host, fila, pause/resume |
| `bene-store` | `MemoryStore` |
| `bene-api` | Axum + stream |
| `bene-provider` | yt-dlp resolve + cache |
| `bene-playback` | Pump, ffplay pipe |
| `bene-cli` | `bene`, `listen-daemon` |
| `bene-server` | `bened` |

### AWS

**Removido do repo.** Não há Terraform/Lambda no tree. Não reintroduzir no caminho quente.

### Testes

```powershell
cargo test --workspace
.\b.cmd host   # terminal A
.\b.cmd play nome da musica   # terminal B
```

### Regras

- Não commitar segredos, `.tools/`, tfstate
- Diff mínimo; `cargo test --workspace` antes de PR

### Próximos passos produto

1. Postgres/Supabase store
2. Deploy Oracle (opcional)
3. TUI, remoção de item da fila, etc. (`docs/especificacao.md`)

---

*Handoff entre sessões de agente.*