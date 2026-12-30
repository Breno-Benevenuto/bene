# Instalador Linux (Bene)

Instalação **por usuário** em `~/.local/share/Bene` (sobrescreva com `--dir`, p.ex. `~/.bene`). Não exige `sudo`.

## O que o instalador faz

1. Copia `bene` (CLI) e `bened` (servidor) para o diretório de instalação.
2. Inclui `.tools/` com **yt-dlp** e **ffmpeg/ffplay** (baixados na **máquina de build** via `scripts/setup-tools.sh`).
3. Cria links simbólicos em `~/.local/bin/bene` e `~/.local/bin/bened`.
4. Define **`BENE_HOME`** e **`BENE_TOOLS_DIR`** e ajusta **PATH** em um bloco idempotente em `~/.bashrc` e/ou `~/.zshrc`.
5. Carrega [docs/profile-snippet-unix.sh](../../docs/profile-snippet-unix.sh) para atalhos **`b!`**, **`b!play`**, **`b!add`** (opcional: `--no-profile`).

Config do CLI (`~/.config/bene/config.json`) fica **fora** da pasta de instalação e **não** é apagado ao reinstalar.

## Compilar o pacote (`bene-linux-ARCH-VERSION.tar.gz`)

**Requisitos na máquina de build (Linux x86_64 ou aarch64):**

- [Rust](https://rustup.rs/) (stable)
- `curl`, `tar`, `xz` (para ffmpeg estático)

Na raiz do repositório:

```bash
chmod +x installer/linux/scripts/build-installer.sh
./installer/linux/scripts/build-installer.sh
```

Saída: `installer/linux/out/bene-linux-<arch>-<version>.tar.gz`

O tarball contém `install.sh`, `uninstall.sh` e os binários — **nenhum binário grande é versionado no git**.

## Instalar (usuário final)

```bash
tar -xzf bene-linux-x86_64-0.1.0.tar.gz -C /tmp/bene-install
cd /tmp/bene-install
./install.sh
# opcional: ./install.sh --dir "$HOME/.bene"
```

Abra um novo terminal ou `source ~/.bashrc` / `source ~/.zshrc`.

### Reinstalação / reparo

- **Atualizar:** extraia um tarball novo e rode `./install.sh` de novo — substitui `bene`, `bened` e `.tools/`.
- **Reparo:** `./install.sh --repair` — só preenche o que falta, sem substituir binários nem `.tools` existentes.
- **Sem perfil:** `./install.sh --no-profile` — só binários, links e variáveis manuais.

## Desinstalação

Do diretório extraído (ou copie `uninstall.sh` + `lib.sh`):

```bash
./uninstall.sh
```

Ou a partir do repositório:

```bash
./installer/linux/uninstall.sh
```

**Remove:**

- `~/.local/share/Bene` (ou o `--dir` que você usou)
- Links `~/.local/bin/bene` e `~/.local/bin/bened` apontando para essa instalação
- Bloco `Bene shell helpers` em `~/.bashrc` / `~/.zshrc`

**Não remove** (padrão): `~/.config/bene/`. Para apagar também:

```bash
./uninstall.sh --remove-config
```

**Não remove:** músicas, downloads ou outros arquivos do usuário fora dessas pastas.

## Instalar a partir do staging (dev)

Após o build, sem tarball:

```bash
./installer/linux/install.sh --source installer/linux/staging
```

## Layout

| Caminho | Descrição |
|---------|-----------|
| `scripts/build-installer.sh` | Build release + `.tools` + tarball |
| `install.sh` / `uninstall.sh` | Encaminham para `installer/common/` |
| `staging/` | Artefatos locais (gitignored) |
| `out/` | Tarballs gerados (gitignored) |