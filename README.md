# BENE

CLI multiplataforma para parties musicais. Participantes entram com um código de convite, montam uma fila coletiva e **escutam o mesmo stream** (playback centralizado), com estado da party no **Supabase**.

**Stack:** Rust (workspace Cargo). Produção alvo: **Oracle Cloud** (API + áudio) + **Supabase** (Postgres). **Cloudflare Tunnel** opcional (HTTPS sem domínio próprio).

Especificação: [docs/especificacao.md](docs/especificacao.md) · Arquitetura: [docs/arquitetura.md](docs/arquitetura.md) · Custos: [docs/custos.md](docs/custos.md)

## Estado do código

Fases **1–4 (parcial)** em Rust: CLI, `bene-server`, API HTTP, fila, auto-advance (host, player local legado). **Migração v2:** Postgres/Supabase store, encoder na Oracle, CLI só stream — ver arquitetura.

Infra **AWS** (`infra/terraform`) é **legado**; após `terraform destroy` na conta do projeto, só Oracle + Supabase.

## Pré-requisitos (dev)

- [Rust](https://rustup.rs/) (stable)
- Windows: MSVC ou MinGW para build local
- [yt-dlp](https://github.com/yt-dlp/yt-dlp) + ffmpeg (dev local e futura VM Oracle)

## Rodar localmente

```powershell
cargo run -p bene-server
cargo run -p bene-cli -- config nickname SeuNome
cargo run -p bene-cli -- create
cargo run -p bene-cli -- join ABCDE
```

Servidor: `BENE_ADDR=127.0.0.1:8787` (padrão) ou `BENE_LAN=1` para festa na VPN/LAN (`0.0.0.0:8787`). Ver [docs/desenvolvimento-local.md](docs/desenvolvimento-local.md).

## Produção (alvo v2)

1. VM **Oracle Always Free** com `bened` (API + stream).
2. Projeto **Supabase** com schema parties/playback (a documentar na migração).
3. (Opcional) **cloudflared** na VM — URL pública sem comprar domínio.

## Testes

```powershell
cargo test --workspace
```

## Fases

1. Fundação — Rust, CLI, HTTP.
2. Parties — salas, host, permissões.
3. Fila — busca, providers.
4. Player — local (legado) → **stream Oracle**.
5. Supabase + Realtime + deploy Oracle.
6. TUI e estabilização.