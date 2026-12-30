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

1. Baixe **`bene-setup.exe`** em [GitHub Releases](https://github.com/Breno-Benevenuto/party-queue/releases) (ou compile localmente — [installer/windows/](installer/windows/)). O instalador copia `bene`, `bened`, `.tools\`, PATH, `BENE_HOME` / `BENE_TOOLS_DIR`.
2. **Feche e abra o terminal** para carregar o PATH.
3. (Opcional) Na instalação, marque o snippet do profile para **`b!`** / **`b!play`** no PowerShell — ou use [docs/profile-snippet-b.txt](docs/profile-snippet-b.txt).

**Instaladores (por plataforma):** **Windows** — [installer/windows/](installer/windows/) (`bene-setup.exe`). **Linux** — [installer/linux/](installer/linux/) (tarball `bene-linux-*`, `./install.sh` → `~/.local/share/Bene`, links em `~/.local/bin`). **macOS** — [installer/macos/](installer/macos/) (tarball `bene-macos-*`, mesma semântica). Em todos: `.tools/` com yt-dlp/ffmpeg vem do build (`scripts/setup-tools.*`), não do git; feche e abra o terminal após instalar (PATH + `BENE_HOME` / `BENE_TOOLS_DIR`; Unix também oferece `b!play` no bash/zsh). Desinstalação: ver README de cada pasta.

Desenvolvimento a partir do clone: ver [Desenvolvimento no repo](#desenvolvimento-no-repo).

### A) Mesmo PC — dois terminais

**Terminal 1 — servidor (deixe aberto):**

```powershell
bened
```

**Terminal 2 — host da party:**

```powershell
bene config nickname Breno
bene create Breno
bene play nome da musica
# ou, com snippet do instalador no $PROFILE:
b!play nome da musica
bene pause
bene resume
bene skip
bene add outra musica na fila
bene queue
bene status
```

O áudio toca neste PC em segundo plano; o prompt volta após `play` / `resume`. Reiniciar o servidor **apaga** a party → rode `create` de novo.

**Windows:** deixe o terminal do **`bened`** aberto (é o servidor). O escuta em segundo plano (`listen-daemon`, ffplay, yt-dlp) roda **sem janela de console** — não deve piscar CMD ao tocar música.

### B) Dois PCs na LAN ou VPN (ex.: Tailscale)

**PC do host (quem toca / quem sobe o servidor):**

```powershell
$env:BENE_LAN = "1"
bened
# outro terminal no mesmo PC:
bene create Host
bene host
# (`bene host` imprime: bene join CODIGO --api http://SEU_IP:8787)
```

Após `create` (e `join` com escuta ativa), o CLI sobe o `listen-daemon` em segundo plano — já fica aguardando música; `pause` encerra o daemon e `resume`/`play` religam sem reiniciar se o processo ainda existir.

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

Após o **instalador** (PATH + `BENE_HOME`):

| Forma | Uso |
|-------|-----|
| `bene …` | CLI (party, fila, controle) |
| `bened` | Servidor (API + stream na porta **8787**) |
| `b!play nome da musica` | `bene play …` sem aspas — com snippet do instalador ou [profile-snippet-b.txt](docs/profile-snippet-b.txt) |
| `b! …` | Encaminha o resto da linha para `bene` (mesmo snippet) |

Variáveis de ambiente úteis: **`BENE_HOME`** (pasta de instalação), **`BENE_TOOLS_DIR`** (yt-dlp/ffmpeg).

**Só no clone do repositório** (sem depender do PATH): `.\b.cmd …` e `.\scripts\b!play.cmd` — ver [Desenvolvimento no repo](#desenvolvimento-no-repo).

---

## Comandos (`bene`)

Exemplos assumem `bene` / `bened` no **PATH** (instalador ou `cargo build --release`). Argumentos com espaço **não precisam de aspas** se o resto da linha for um único comando (`play`, `add`, `search`), ou use `b!play …` no PowerShell.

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

## Desenvolvimento no repo

Na raiz do clone, sem instalar:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\setup-tools.ps1
cargo build --release -p bene-cli -p bene-server
```

**Terminal 1 — servidor (antes de `bene create`):**

```powershell
.\target\release\bened.exe
# ou: .\scripts\host.cmd  /  .\b.cmd host  /  cargo run -p bene-server
```

**Terminal 2 — CLI** com `.\b.cmd …` ou `.\target\release\bene.exe …`.

| Forma | Uso |
|-------|-----|
| `.\b.cmd …` | Aponta para `target\release\` (ou `debug\`); `.\b.cmd host` ou `.\scripts\host.cmd` sobe o `bened` |
| `.\scripts\b.ps1 …` | Igual a `b.cmd` |
| `.\scripts\b!play.cmd nome da musica` | `play` sem aspas via build local |
| `cargo run -p bene-server` / `cargo run -p bene-cli -- …` | Build de desenvolvimento |

Para o fluxo do dia a dia, prefira o **instalador** e os comandos `bene` / `bened` acima.

---

## Desenvolvimento

```powershell
cargo test --workspace
```

Crates: `bene-cli` (`bene`), `bene-server` (`bened`), `bene-api`, `bene-party`, etc.

---

## Releases (CI)

| Gatilho | O que acontece |
|--------|----------------|
| **Push em `master`** | Workflow [Release on master](.github/workflows/release-on-master.yml): incrementa **patch** em `[workspace.package].version` no `Cargo.toml`, commit `chore(release): …` (bot), tag `v*`, testes, `bene-setup.exe` e [GitHub Release](https://github.com/Breno-Benevenuto/party-queue/releases). |
| **Push de tag `v*`** | Workflow [Release](.github/workflows/release.yml): mesmos testes + instalador (útil para re-disparar sem novo bump). |
| **`workflow_dispatch`** | Em *Release on master*: escolha **patch** / **minor** / **major** antes de rodar. |

**Não publicar** neste merge: inclua `[skip release]` na mensagem do commit (ex.: squash merge). O commit do bot (`github-actions[bot]`, mensagem `chore(release):`) não dispara outro bump — evita release em duplicata.

**Major ou minor** em merge normal: edite a versão no `Cargo.toml` antes de mergear; o pipeline só soma patch em cima do valor atual. Ou use *workflow_dispatch* com minor/major.

**Rust nos workflows:** canal **stable** do repositório ([`rust-toolchain.toml`](rust-toolchain.toml)), via `dtolnay/rust-toolchain@stable`.

**Repetir um release que falhou** (ex. tag `v0.1.0` sem artefato):

1. Apague a tag remota e local: `git push origin :refs/tags/v0.1.0` (e `git tag -d v0.1.0` localmente se existir).
2. Recrie a tag no commit certo: `git tag v0.1.0 <sha>` e `git push origin v0.1.0`, **ou**
3. Actions → **Release on master** → *Run workflow* (bump desejado; se a tag já existir, o job pula o bump e não reenvia o instalador — apague a tag antes se precisar rebuild).

---

## Documentação

| Arquivo | Conteúdo |
|---------|----------|
| [desenvolvimento-local.md](docs/desenvolvimento-local.md) | Dois terminais, LAN, flags, performance, instalador |
| [seguranca.md](docs/seguranca.md) | CLI fino, `--no-listen`, stream com `session` |
| [especificacao.md](docs/especificacao.md) | Produto completo |
| [arquitetura.md](docs/arquitetura.md) | Evolução Oracle/Supabase |