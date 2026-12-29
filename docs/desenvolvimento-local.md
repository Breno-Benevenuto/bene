# Desenvolvimento local (v2)

O **`bene-server`** concentra **yt-dlp**, **playback** (ffplay nos alto-falantes da máquina onde o servidor roda) e o estado da party. O **`bene`** CLI envia só HTTP — controle remoto.

## Pré-requisitos (na máquina do servidor)

- Rust (workspace na raiz)
- `yt-dlp` e `ffmpeg` (`ffplay`) no `PATH` **onde roda `bene-server`**

O PC que só usa o CLI para comandar **não** precisa de yt-dlp, salvo se usar `--local-playback` ou `--listen`.

## Terminais

**A — servidor (áudio sai aqui)**

```bash
cargo run -p bene-server
```

Padrão: `http://127.0.0.1:8787`, store em memória.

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