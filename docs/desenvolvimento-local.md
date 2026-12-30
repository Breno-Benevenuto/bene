# Desenvolvimento local e Oracle (v2)

## Modelo

| Onde | Papel |
|------|--------|
| **Servidor** (`bene-server`, ex. Oracle ou PC do host) | Party, yt-dlp, **stream HTTP**, encoder com **ffmpeg** no `resume` |
| **CLI** (outro PC) | Comandos + **ffplay** no stream (padrão) |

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

Config separado (mesmo PC, dois perfis): `--config-dir /tmp/bene-guest`.

### Pause / resume sincronizado

O host pausa no segundo **X** → estado grava `paused_position_secs`. No `resume`, o servidor reinicia o encoder a partir de **X**; clientes com stream ativo reconectam e ouvem dali (não do início da faixa).

### Simular dois PCs em uma máquina

```bash
BENE_LAN=1 cargo run -p bene-server
cargo run -p bene-cli -- create Host
cargo run -p bene-cli --config-dir /tmp/bene-guest -- join CODIGO Guest --api http://<IP-LAN>:8787
```

Use o IP LAN impresso no `create`, não `127.0.0.1`, no segundo perfil.

## Flags CLI

| Flag | Efeito |
|------|--------|
| (padrão) | Stream do servidor + **ffplay em segundo plano** (o prompt volta na hora) |
| `--no-listen` | Só API |
| `--foreground` / `--wait` | Mantém o terminal bloqueado no loop de áudio (debug) |
| `--local-playback` | Player local, sem stream |

Depois de `play` ou `resume`, o CLI sobe um processo `listen-daemon` (PID em `listen.pid` no config do bene). `pause`, `skip` ou nova faixa encerram o daemon anterior; `resume`/`skip` com faixa ativa sobem outro.

## API (resumo)

- `POST /v1/parties/:code/play` — `{ "query": "..." }`
- `POST /v1/parties/:code/control/pause|resume|…`
- `GET /v1/parties/:code/stream?session=…` — áudio (membro da party)