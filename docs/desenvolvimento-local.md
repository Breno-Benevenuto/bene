# Desenvolvimento local (v2 — LAN / servidor central)

## Modelo

| Onde | Papel |
|------|--------|
| **Servidor** (`bene-server`, ex. Oracle ou PC do host) | Party, yt-dlp, **stream HTTP**, encoder com **ffmpeg** no `resume` |
| **CLI** (outro PC) | Comandos + **ffplay** no stream (padrão) |

## Instalação Windows (usuário final)

Para quem **não** desenvolve com Rust: use o instalador gerado a partir de `installer/windows/` (veja [installer/windows/README.md](../installer/windows/README.md)).

- Baixe ou compile `bene-setup.exe` (`.\scripts\build-installer.ps1` no Windows).
- Instala em `%LocalAppData%\Programs\Bene` (sem pedir administrador).
- Inclui `bene`, `bened` e `.tools\` (yt-dlp + ffmpeg) no PATH do usuário.
- Rodar o instalador de novo **atualiza** binários/ferramentas e **preserva** `%AppData%\bene\` (modo reparo opcional). Só a **desinstalação** apaga o config.

Depois de instalar: `bened` em um terminal, `bene create` em outro. Snippet opcional `b!` em `docs/profile-snippet-b.txt` (copiado para a pasta de instalação).

## Ferramentas

**VM / servidor:** **yt-dlp** + **ffmpeg** (`.tools/` ou PATH). O `ffmpeg` reinicia o áudio na posição correta após `pause` do host. Na máquina que roda o servidor no modo dev, **ffplay** toca nos alto-falantes locais do host.

**PC do CLI:** **ffplay** (ffmpeg) para ouvir. Sem isso, use `--local-playback` (yt-dlp local).

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\setup-tools.ps1
# ou
.\scripts\setup-tools.cmd
```

```bash
chmod +x scripts/setup-tools.sh && ./scripts/setup-tools.sh
```

Ordem de busca: `BENE_YTDLP` / `BENE_FFMPEG` / `BENE_FFPLAY` → `.tools/` → `PATH`.

## Endereço do servidor

| Variável | Efeito |
|----------|--------|
| (padrão) | `127.0.0.1:8787` — só esta máquina |
| `BENE_LAN=1` | `0.0.0.0:8787` — festa VPN/LAN |
| `BENE_ADDR=host:porta` | sobrescreve ambos |

Reiniciar o servidor apaga parties em memória → `bene create` de novo.

## Teste (dois terminais no mesmo PC)

**A — servidor**

```powershell
cargo run -p bene-server
```

**B — cliente**

```powershell
cargo run -p bene-cli -- create Breno
cargo run -p bene-cli -- play "musica"
```

O B abre o stream e toca **neste PC** (comportamento igual a CLI remoto apontando para Oracle).

API remota: `"apiBaseUrl": "http://IP:8787"` em `%APPDATA%\bene\config.json` (Windows) ou equivalente.

## Festa em dois PCs (VPN / LAN, sem cloud)

PC **X** hospeda servidor; PC **T** usa só o CLI na mesma rede privada (Wi‑Fi ou VPN — **Tailscale** com IPs `100.x` é sugerido no `bene create`).

**Segurança:** não abra porta na internet. O limite é VPN/LAN + código da party. O stream exige `sessionId` de membro (`GET …/stream?session=…`).

### PC X (host)

```bash
BENE_LAN=1 cargo run -p bene-server
cargo run -p bene-cli -- create Host
# Saída inclui: bene join CODIGO --api http://100.x.x.x:8787
cargo run -p bene-cli -- host   # guia completo
```

### PC T (convidado)

```bash
cargo run -p bene-cli -- join CODIGO Amigo --api http://<IP-do-host>:8787
```

Dois CLIs no mesmo usuário Windows compartilham `%AppData%\bene\`; para simular convidado, use outro PC na LAN ou outra conta Windows.

### Pause / resume sincronizado

O host pausa no segundo **X** → estado grava `paused_position_secs`. No `resume`, o servidor reinicia o encoder a partir de **X**; clientes com stream ativo reconectam e ouvem dali (não do início da faixa).

### Simular dois PCs em uma máquina

```bash
BENE_LAN=1 cargo run -p bene-server
cargo run -p bene-cli -- create Host
# Em outro PC (ou outro usuário Windows):
cargo run -p bene-cli -- join CODIGO Guest --api http://<IP-LAN>:8787
```

Use o IP LAN impresso no `create`, não `127.0.0.1`, no segundo perfil.

## Flags CLI

| Flag | Efeito |
|------|--------|
| (padrão) | Stream do servidor + **ffplay em segundo plano** (o prompt volta na hora) |
| `--no-listen` | Só API |
| `--foreground` / `--wait` | Mantém o terminal bloqueado no loop de áudio (debug) |
| `--local-playback` | Player local, sem stream |

Depois de `create`, `join` (sem `--no-listen`), `play` ou `resume`, o CLI garante um `listen-daemon` (PID em `listen.pid`). O daemon fica em polling quando não há faixa. `pause` e `leave` encerram o daemon; `resume`/`play` reutilizam o PID se ainda estiver vivo.

## Uso rápido (Windows)

Build único (CLI + servidor):

```powershell
cargo build --release -p bene-cli -p bene-server
```

Na raiz do repo, sem `cargo run`:

```powershell
.\b.cmd play "música"
.\b.cmd create MeuNick
.\b.cmd join CODIGO Convidado
.\b.cmd pause
```

O `b.cmd` usa `target\release\bene.exe` se existir; senão `target\debug\bene.exe`. O mesmo vale para o servidor (`.\b.cmd host` → `bened.exe`).

`play` devolve o prompt na hora; o áudio segue em segundo plano até `pause` ou término da faixa.

**Servidor (áudio na máquina):**

```powershell
.\b.cmd host
```

Para festa VPN/LAN (amigos usam `--api http://SEU_IP:8787`), na **mesma janela**:

```powershell
$env:BENE_LAN = "1"
.\b.cmd host
```

Com `BENE_LAN=1`, o launcher define `BENE_ADDR=0.0.0.0:8787` se você ainda não tiver `BENE_ADDR` (alinha à tabela **Endereço do servidor** acima).

**PowerShell (menos digitação):** no perfil ou na sessão:

```powershell
function b! { & "$PWD\b.cmd" @args }
```

Depois: `b! play foo`, `b! host`, etc. Alternativa: `.\scripts\b.ps1 play foo`.

## Performance (`play` / `resume`)

| Caminho | Comportamento |
|---------|----------------|
| `play` com mesma busca recente | Cache em memória no servidor (metadados yt-dlp `-j`, até ~128 chaves) |
| `resume` após `pause` | Servidor reinicia o encoder com **ffmpeg `-ss`** na posição salva; URLs diretas (`yt-dlp -g`) também ficam em cache por faixa |
| Trade-off | Cache acelera re-busca e resume; URLs do YouTube expiram — em falha, o servidor resolve de novo. Pausa longa ainda encerra o pump (economia de CPU/banda) |

## Janela de console (Windows)

`listen-daemon` chama `FreeConsole()` no Windows; **ffplay**, **yt-dlp** e **ffmpeg** usam `CREATE_NO_WINDOW` (sem `DETACHED_PROCESS`, que pisca CMD). O terminal onde roda **`bened`** permanece aberto — só o escuta/filhos ficam invisíveis.

## API (resumo)

- `POST /v1/parties/:code/play` — `{ "query": "..." }`
- `POST /v1/parties/:code/control/pause|resume|…`
- `GET /v1/parties/:code/stream?session=…` — áudio (membro da party)

Segurança do modelo fino: [seguranca.md](seguranca.md)