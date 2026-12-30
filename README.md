# BENE

CLI multiplataforma para parties musicais: convite por código, fila coletiva e **um stream** sincronizado (servidor resolve e envia áudio; cliente fino).

**Stack:** Rust (workspace Cargo). **Hoje:** `bene-server` na LAN/VPN (sem cloud no caminho quente). **Futuro:** Oracle + Supabase — ver [arquitetura](docs/arquitetura.md). Stack AWS foi removido do repositório.

Documentação: [especificacao](docs/especificacao.md) · [arquitetura](docs/arquitetura.md) · [desenvolvimento local](docs/desenvolvimento-local.md) · [segurança](docs/seguranca.md)

## Quick start (Windows)

**Dev (Rust na máquina):**

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\setup-tools.ps1
cargo build --release -p bene-cli -p bene-server
$env:BENE_LAN = "1"   # opcional: festa na VPN/LAN
.\b.cmd host          # terminal A — servidor
.\b.cmd create Breno  # terminal B
.\b.cmd play nome da musica   # sem aspas; prompt volta (listen em segundo plano)
```

**Usuário final:** instalador em [installer/windows/](installer/windows/) (`bene-setup.exe` via `scripts\build-installer.ps1`). O assistente pode marcar **atalhos b! / b!play no perfil do PowerShell** (idempotente) e define `BENE_HOME` / `BENE_TOOLS_DIR`. Depois: `bened` + `bene create` como acima.

**Menos digitação (PowerShell):** após instalar, abra um terminal novo e use `b!play nome da musica`; ou copie [docs/profile-snippet-b.txt](docs/profile-snippet-b.txt), ou:

```powershell
.\scripts\b.ps1 play nome da musica
.\scripts\b!play.cmd nome da musica
```

Com o snippet: `b!play nome da musica` (sem espaço após `b!`).

## Dois terminais (teste rápido)

| Terminal A | Terminal B |
|------------|------------|
| `.\b.cmd host` ou `cargo run -p bene-server` | `.\b.cmd create Nick` |
| | `.\b.cmd play artista musica` |
| | `.\b.cmd pause` / `resume` / `skip` |

`play` e `resume` sobem um **`listen-daemon`** (ffplay sem bloquear o CMD). `pause` / `skip` encerram o daemon anterior. Debug: `--foreground` mantém o loop no terminal.

## Rede (VPN / LAN)

| Variável | Efeito |
|----------|--------|
| (padrão) | Servidor em `127.0.0.1:8787` |
| `BENE_LAN=1` | `0.0.0.0:8787` — amigos usam `bene join CODIGO --api http://SEU_IP:8787` |
| `BENE_ADDR=host:porta` | Sobrescreve o bind |

Reiniciar o servidor apaga parties em memória → `create` de novo. Ver [desenvolvimento-local.md](docs/desenvolvimento-local.md#festa-em-dois-pcs-vpn--lan-sem-cloud).

## Segurança (resumo)

- CLI padrão: **só API**; servidor faz resolve/stream (`play` / `add` não exigem yt-dlp no cliente).
- Stream autenticado por `session` de membro.
- Não commitar `.tools/`; ferramentas via setup-tools ou instalador.
- Detalhes: [docs/seguranca.md](docs/seguranca.md).

## Desenvolvimento

Pré-requisitos: Rust stable, yt-dlp + ffmpeg no servidor (`setup-tools`).

```powershell
cargo test --workspace
cargo run -p bene-server
cargo run -p bene-cli -- create
```

Flags úteis: `--no-listen` (só controle remoto), `--local-playback` (legado no PC).

## Fases do produto

1. Fundação — CLI, HTTP  
2. Parties — salas, host  
3. Fila — busca, providers  
4. Player — stream centralizado  
5. Supabase + deploy Oracle  
6. TUI e estabilização  