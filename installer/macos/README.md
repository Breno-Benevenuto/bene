# Instalador macOS (Bene)

Mesma semântica do Linux/Windows: instalação **por usuário** em `~/.local/share/Bene` (ou `--dir ~/.bene`), sem `sudo`.

## O que o instalador faz

1. Copia `bene` (CLI) e `bened` (servidor).
2. Inclui `.tools/` com **yt-dlp** e **ffmpeg/ffplay** (baixados no build via `scripts/setup-tools.sh`, incluindo suporte **Darwin**).
3. Links em `~/.local/bin/bene` e `~/.local/bin/bened` (adicione `~/.local/bin` ao PATH no Terminal se a Apple não o fizer).
4. **`BENE_HOME`**, **`BENE_TOOLS_DIR`**, PATH e snippet **`b!` / `b!play`** em `~/.bashrc` e/ou `~/.zshrc` (idempotente; use `--no-profile` para desligar).

Config do CLI fica em `~/Library/Application Support/bene/` (crate `dirs`) — **preservado** ao reinstalar.

## Compilar o pacote (`bene-macos-ARCH-VERSION.tar.gz`)

**Requisitos na máquina de build (macOS, Apple Silicon ou Intel):**

- [Rust](https://rustup.rs/) (stable)
- `curl`, `unzip` (ffmpeg/ffplay de evermeet.cx)

```bash
chmod +x installer/macos/scripts/build-installer.sh
./installer/macos/scripts/build-installer.sh
```

Saída: `installer/macos/out/bene-macos-<arch>-<version>.tar.gz`

## Instalar (usuário final)

```bash
tar -xzf bene-macos-arm64-0.1.0.tar.gz -C /tmp/bene-install
cd /tmp/bene-install
./install.sh
```

Novo terminal ou `source ~/.zshrc` (padrão no macOS).

### Reinstalação / reparo

- `./install.sh` — atualização in-place (config preservado).
- `./install.sh --repair` — só arquivos ausentes.
- `./install.sh --no-profile` — sem alterar rc files.

## Desinstalação

```bash
./uninstall.sh
# ou do repo:
./installer/macos/uninstall.sh
```

**Remove:** pasta de instalação, symlinks em `~/.local/bin`, bloco de perfil.

**Config (opcional):** `./uninstall.sh --remove-config` apaga `~/Library/Application Support/bene/` e `~/.config/bene/` se existirem.

## Instalar a partir do staging (dev)

```bash
./installer/macos/install.sh --source installer/macos/staging
```

## Layout

| Caminho | Descrição |
|---------|-----------|
| `install.sh` | Encaminha para `installer/common/install.sh` |
| `scripts/build-installer.sh` | Build + tarball |
| `staging/`, `out/` | Gitignored |