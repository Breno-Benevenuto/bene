# BENE

CLI multiplataforma para parties musicais. Participantes entram com um código de convite, montam uma fila coletiva e reproduzem conteúdo autorizado no próprio computador, com sincronização entre os clientes.

A infraestrutura prevista é Amazon API Gateway (HTTP e WebSocket), AWS Lambda e Amazon DynamoDB. Usuários do CLI não mantêm servidor.

**Stack:** Rust (workspace Cargo). O código Go foi removido.

## Estado

Fases **1–2** em Rust: CLI (`bene-cli`), servidor local (`bene-server`), API HTTP (`bene-api`), parties com permissões de host, store em memória e DynamoDB, Lambda `lambda-http`, providers desabilitados. Sem WebSocket — sync por comandos HTTP.

Especificação: [docs/especificacao.md](docs/especificacao.md) · Arquitetura: [docs/arquitetura.md](docs/arquitetura.md) · Custos AWS: [docs/custos.md](docs/custos.md)

### Pré-requisitos

- [Rust](https://rustup.rs/) (stable)
- Windows: **Build Tools for Visual Studio** (linker MSVC) **ou** toolchain GNU + MinGW (`dlltool` / `x86_64-w64-mingw32-gcc`)
- Cross-compile Lambda: alvo `x86_64-unknown-linux-gnu` (WSL, `cargo-zigbuild`, ou `cargo-lambda`)

### Deploy na AWS (console)

[docs/deploy-aws-console.md](docs/deploy-aws-console.md)

```powershell
.\scripts\build-lambda.ps1
```

### Rodar localmente

```powershell
cargo run -p bene-server
cargo run -p bene-cli -- config nickname SeuNome
cargo run -p bene-cli -- create
cargo run -p bene-cli -- join ABCDE
cargo run -p bene-cli -- members
```

Variável opcional: `BENE_ADDR=127.0.0.1:8787`

### Testes

```powershell
cargo test --workspace
```

## Fases

1. Fundação — Rust, CLI, infra como código, HTTP/WebSocket (local + Lambda).
2. Parties — salas, códigos, entrada, saída, permissões, DynamoDB.
3. Fila — busca, providers, sincronização.
4. Player — reprodução local autorizada.
5. TUI — interface interativa.
6. Estabilização — testes multiplataforma, carga, binários.

A meta de custo é permanecer dentro das franquias gratuitas aplicáveis da AWS quando possível; isso não é garantia (ver [docs/custos.md](docs/custos.md)).