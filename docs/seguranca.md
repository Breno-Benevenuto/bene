# Segurança (CLI fino + servidor)

## Modelo

| Componente | O que roda localmente | Dados sensíveis |
|------------|------------------------|-----------------|
| **`bene` (CLI)** | HTTP (`reqwest`), config em `%AppData%\bene\` | `sessionId`, nickname, `apiBaseUrl` — **não** credenciais de cloud |
| **`bened` (servidor)** | yt-dlp, ffmpeg, estado da party (memória hoje) | Nenhum secret AWS no caminho quente v2 |

Quem usa o PC de outra pessoa deve instalar **só o CLI** (ou o instalador completo, mas comandar com `--no-listen`). O áudio e o download de stream ficam no **servidor** que você controla (Oracle, PC host na VPN), não no disco do convidado.

## O que o CLI **não** faz (padrão)

- Não chama AWS / Lambda / Terraform em runtime.
- Não baixa faixas inteiras para disco (`play` / `add` → API; o servidor resolve).
- Não precisa de yt-dlp no cliente, exceto `--local-playback`.
- Não abre stream sem `session` de membro (`GET /stream?session=…`).

## O que o CLI **pode** fazer (opt-in)

| Flag | Risco local |
|------|-------------|
| `--local-playback` | yt-dlp + player no PC (arquivos em `%TEMP%\bene\`) |
| `--foreground` / `--wait` | Mesmo que o listen em primeiro plano |
| (padrão) | `listen-daemon` + ffplay — só stream, sem pasta de músicas permanente |

## Rede

- Festa VPN/LAN: `BENE_LAN=1` no host; convidados usam `--api http://IP:8787`. **Não** exponha `8787` na internet pública sem túnel autenticado.
- Use código de party como convite; qualquer membro vê fila e metadados.

## Repositório

- `.tools/` e binários grandes ficam no `.gitignore` — use `scripts/setup-tools.*` ou o instalador.
- Sem `.env`, chaves `.pem` ou tfstate no commit.

Mais detalhes de dev: [desenvolvimento-local.md](desenvolvimento-local.md).