# BENE

CLI para **parties musicais**: código de convite, fila coletiva e **um stream** no `bene-server` (yt-dlp + ffmpeg no PC do host). O `bene` nos outros PCs só manda HTTP e, se quiser, escuta o áudio.

**Hoje:** festa na **LAN/VPN** (`BENE_LAN`), sem cloud no caminho quente. **Futuro:** Oracle + Supabase — [arquitetura](docs/arquitetura.md). Detalhes de rede, pause/resume e instalador: [desenvolvimento-local.md](docs/desenvolvimento-local.md). Uso seguro em PC alheio: [seguranca.md](docs/seguranca.md).

---

## Papéis: host vs convidado

| | **Host** | **Convidado** |
|---|----------|---------------|
| Onde roda o **servidor** (`bened` / `bene-server`) | **Sim** — no PC que centraliza a party | Não (só CLI apontando `--api` para o host) |
| **Criar** party | `create` | — |
| **Entrar** | Pode | `join CÓDIGO` |
| **Pedir música agora** (`play …`) | Sim | Não |
| **Pausar / retomar / pular** | Sim | Não |
| **Enfileirar** (`add …`) | Sim | Sim |
| **Ver** fila, status, membros | Sim | Sim |
| **Ouvir** neste PC | Padrão: `listen-daemon` (ffplay) | Idem, ou `--no-listen` (só controle, ideal em PC de outra pessoa) |

Se o host sair da party, outro membro vira host automaticamente.

---

## Teste local (copiar e colar)

### Pré-requisito (uma vez)

**Dev (repo):**

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\setup-tools.ps1
cargo build --release -p bene-cli -p bene-server
```

**Instalado (por plataforma):** **Windows** — [installer/windows/](installer/windows/) (`bene-setup.exe`, Inno Setup). **Linux** — [installer/linux/](installer/linux/) (tarball `bene-linux-*`, `./install.sh` → `~/.local/share/Bene`, links em `~/.local/bin`). **macOS** — [installer/macos/](installer/macos/) (tarball `bene-macos-*`, mesma semântica). Em todos: `.tools/` com yt-dlp/ffmpeg vem do build (`scripts/setup-tools.*`), não do git; feche e abra o terminal após instalar (PATH + `BENE_HOME` / `BENE_TOOLS_DIR`; Unix também oferece `b!play` no bash/zsh). Desinstalação: ver README de cada pasta.

### A) Mesmo PC — dois terminais

**Terminal 1 — servidor (deixe aberto):**

```powershell
cd C:\caminho\para\bene
.\b.cmd host
# ou: cargo run -p bene-server
```

**Terminal 2 — host da party:**

```powershell
cd C:\caminho\para\bene
.\b.cmd config nickname Breno
.\b.cmd create Breno
.\b.cmd play nome da musica
.\b.cmd pause
.\b.cmd resume
.\b.cmd skip
.\b.cmd add outra musica na fila
.\b.cmd queue
.\b.cmd status
```

O áudio toca neste PC em segundo plano; o prompt volta após `play` / `resume`. Reiniciar o servidor **apaga** a party → rode `create` de novo.

### B) Dois PCs na LAN ou VPN (ex.: Tailscale)

**PC do host (quem toca / quem sobe o servidor):**

```powershell
$env:BENE_LAN = "1"
.\b.cmd host
# outro terminal no mesmo PC:
.\b.cmd create Host
.\b.cmd host
# (comando host imprime: bene join CODIGO --api http://SEU_IP:8787)
```

**PC do convidado:**

```powershell
bene join ABCDE Amigo --api http://100.x.x.x:8787
bene add musica para a fila
bene queue
bene status
```

Em PC **de outra pessoa**, use só controle (sem baixar stream local):

```powershell
bene --no-listen add sugestao de musica
bene --no-listen status
```

Para simular host + convidado no **mesmo** Windows, use dois PCs na LAN ou outra conta de usuário (o config fica em `%AppData%\bene\` por usuário).

---

## Atalhos Windows

| Forma | Uso |
|-------|-----|
| `bene …` / `bened` | Após build ou instalador (PATH) |
| `.\b.cmd …` | Na raiz do repo; `b.cmd host` sobe o servidor |
| `.\scripts\b.ps1 …` | Encaminha para `b.cmd` |
| `.\scripts\b!play.cmd nome da musica` | `play` sem aspas |
| `b!play nome da musica` | Com snippet do instalador ou [profile-snippet-b.txt](docs/profile-snippet-b.txt) |

Instalador: tarefa opcional **b! / b!play no PowerShell** (idempotente). Variáveis: `BENE_HOME`, `BENE_TOOLS_DIR`.

---

## Comandos (`bene`)

Substitua `bene` por `.\b.cmd` no repo. Argumentos com espaço **não precisam de aspas** se o resto da linha for um único comando (`play`, `add`, `search`).

### Party e conta

| Comando | Quem | Para quê |
|---------|------|----------|
| `config nickname Nome` | Qualquer | Salva apelido no config (`%AppData%\bene\config.json`) |
| `create [Nickname]` | Host | Cria party; você vira host; mostra código |
| `join CODIGO [Nickname]` | Convidado | Entra com o código de 5 letras |
| `leave` | Membro | Sai; se era host, passa o cargo |
| `members` | Membro | Lista quem está na sala |
| `status` | Membro | API, party, faixa atual, pausado ou não |
| `host` | Qualquer | Imprime passos para `BENE_LAN` + `join --api` |

### Música

| Comando | Quem | Para quê |
|---------|------|----------|
| `play [busca ou url]` | Host | Com busca: resolve no **servidor** e toca. Sem args: mostra faixa atual / inicia fila se parado |
| `pause` | Host | Pausa para todos (posição salva no servidor) |
| `resume` | Host | Retoma do ponto pausado (encoder no servidor) |
| `skip` | Host | Próxima da fila ou para |
| `add busca ou url` | Membro | Coloca na fila (servidor resolve) |
| `queue` | Membro | Lista “agora” + fila |
| `search busca` | Membro | Só metadados (não toca) |
| `providers` | Membro | Lista providers (ex.: youtube-ytdlp) |

### Flags globais

| Flag | Para quê |
|------|----------|
| `--api http://IP:8787` | Servidor remoto (convidado na LAN) |
| `--no-listen` | **Não** abre ffplay neste PC — só HTTP (convidado em PC alheio) |
| `--foreground` / `--wait` | Áudio no terminal (debug); não usa `listen-daemon` em segundo plano |
| `--local-playback` | Baixa e toca **neste** PC (yt-dlp local; legado) |

### Servidor

| Comando | Para quê |
|---------|----------|
| `bened` / `cargo run -p bene-server` | API + stream na porta **8787** |
| `BENE_LAN=1` | Escuta em `0.0.0.0:8787` (LAN/VPN) |
| `BENE_ADDR=host:porta` | Endereço de bind explícito |

---

## Rede (resumo)

| Variável | Efeito |
|----------|--------|
| (padrão) | `127.0.0.1:8787` |
| `BENE_LAN=1` | `0.0.0.0:8787` + dicas de IP no `create` / `host` |
| `BENE_ADDR=…` | Sobrescreve |

Não exponha a porta na internet pública sem túnel; use VPN/LAN + código da party. Ver [seguranca.md](docs/seguranca.md).

---

## Desenvolvimento

```powershell
cargo test --workspace
```

Crates: `bene-cli` (`bene`), `bene-server` (`bened`), `bene-api`, `bene-party`, etc.

---

## Documentação

| Arquivo | Conteúdo |
|---------|----------|
| [desenvolvimento-local.md](docs/desenvolvimento-local.md) | Dois terminais, LAN, flags, performance, instalador |
| [seguranca.md](docs/seguranca.md) | CLI fino, `--no-listen`, stream com `session` |
| [especificacao.md](docs/especificacao.md) | Produto completo |
| [arquitetura.md](docs/arquitetura.md) | Evolução Oracle/Supabase |