# Desenvolvimento local (v2)

Fluxo padrão: o **servidor** (`bene-server`) extrai áudio com `yt-dlp` e expõe `GET /v1/parties/:code/stream`. O CLI (`bene`) reproduz com **ffplay** nessa URL — um stream por party, alinhado com pause/skip da API.

## Pré-requisitos

- Rust (workspace na raiz)
- `yt-dlp` e `ffmpeg` (inclui `ffplay`) no `PATH`

## Terminais

**A — API**

```bash
cargo run -p bene-server
```

Padrão: `http://127.0.0.1:8787`, store em memória (sem Dynamo).

**B — CLI**

```bash
cargo run -p bene-cli -- create MeuNick
cargo run -p bene-cli -- play "nome da música"
```

Convidado (outra máquina ou outro `session` em `~/.config/bene/config.json`):

```bash
cargo run -p bene-cli -- join CODIGO Convidado
cargo run -p bene-cli -- play
```

`bene play` sem argumentos só sincroniza o stream da faixa atual.

## Modo legado (player local)

Cada máquina toca com `yt-dlp` + player local:

```bash
cargo run -p bene-cli -- --local-playback play ...
# ou
export BENE_LOCAL_PLAYBACK=1
```

## Comandos úteis

| Comando | Quem |
|---------|------|
| `bene pause` / `bene resume` | host |
| `bene skip` | host |
| `bene add <busca>` | host e convidados (fila) |

Pausa no servidor encerra o pump de stream; ao retomar, o cliente reconecta em `bene resume` ou `bene play`.