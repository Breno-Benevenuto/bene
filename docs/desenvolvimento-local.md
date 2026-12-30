# Desenvolvimento local (v2)

O **`bene-server`** concentra **yt-dlp**, **playback** (ffplay nos alto-falantes da máquina onde o servidor roda) e o estado da party. O **`bene`** CLI envia só HTTP — controle remoto.

## Ferramentas no servidor (autocontido)

O binário Rust **não** inclui yt-dlp/ffmpeg dentro do `.exe`. Para deploy na nuvem, use a pasta **`.tools/`** na mesma raiz de onde você inicia o servidor:

```powershell
# Windows (na raiz do repo)
.\scripts\setup-tools.cmd
```

Se preferir o `.ps1` e o Windows bloquear execução de scripts:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\setup-tools.ps1
```

```bash
# Linux (Oracle, etc.)
chmod +x scripts/setup-tools.sh
./scripts/setup-tools.sh
```

Ordem de busca: `BENE_YTDLP` / `BENE_FFPLAY` → `.tools/` (ou `BENE_TOOLS_DIR`) → `PATH`.

O `bene-server` **não sobe** se yt-dlp ou ffplay não forem encontrados.

## Pré-requisitos (na máquina do servidor)

- Rust (workspace na raiz) **ou** só o `bened.exe` de release + `.tools/`

O PC que só usa o CLI para comandar **não** precisa de yt-dlp, salvo se usar `--local-playback` ou `--listen`.

## Terminais

**A — servidor (áudio sai aqui)**

```bash
cargo run -p bene-server
```

Padrão: `http://127.0.0.1:8787`, store em memória.

**Importante:** se você **reiniciar o `bene-server`**, as parties somem. Rode `bene create` ou `bene join` de novo (o código antigo no `config.json` vira 404).

**B — controle (qualquer máquina)**

```bash
cargo run -p bene-cli -- create MeuNick
cargo run -p bene-cli -- play "nome da música"
cargo run -p bene-cli -- pause
cargo run -p bene-cli -- resume
cargo run -p bene-cli -- skip
```

Convidado:

```bash
cargo run -p bene-cli -- join CODIGO Convidado
cargo run -p bene-cli -- status
```

## Ouvir em outro PC (opcional)

| Flag | Efeito |
|------|--------|
| (padrão) | Só API; som no host do servidor |
| `--listen` | Este PC também escuta o stream HTTP (`ffplay`) |
| `--local-playback` | yt-dlp + player neste PC (legado) |

## API

- `POST /v1/parties/:code/play` com `{ "query": "texto ou url" }` — servidor resolve e toca
- `POST /v1/parties/:code/queue` com `{ "query": "..." }`
- `POST /v1/resolve` com `{ "query": "..." }` — só metadados (busca)
- `GET /v1/parties/:code/stream?session=…` — stream bruto (para `--listen` ou app web futuro)