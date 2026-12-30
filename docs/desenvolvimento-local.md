# Desenvolvimento local e Oracle (v2)

## Modelo

| Onde | Papel |
|------|--------|
| **Servidor** (`bene-server`, ex. Oracle) | Party, yt-dlp, **stream HTTP** — sem player na VM |
| **CLI** (outro PC) | Comandos + **ffplay** no stream (padrão) |

## Ferramentas

**VM / servidor:** só **yt-dlp** (`.tools/` ou PATH). O `bene-server` não exige ffplay.

**PC do CLI:** **ffplay** (ffmpeg) para ouvir. Sem isso, use `--local-playback` (yt-dlp local).

```powershell
# Servidor (Oracle) — pode instalar só yt-dlp
# Cliente Windows — precisa de ffplay; setup completo:
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\setup-tools.ps1
# ou
.\scripts\setup-tools.cmd
```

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

API remota: em `%APPDATA%\bene\config.json`, `"apiBaseUrl": "http://IP:8787"`.

## Flags CLI

| Flag | Efeito |
|------|--------|
| (padrão) | Stream do servidor + ffplay aqui |
| `--no-listen` | Só API |
| `--local-playback` | Player local, sem stream |

Reiniciar o servidor apaga parties em memória → `bene create` de novo.