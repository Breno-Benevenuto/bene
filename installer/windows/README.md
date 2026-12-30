# Instalador Windows (Bene)

Instalador **per-user** (`%LocalAppData%\Programs\Bene`) com Inno Setup 6. Não exige administrador.

## Reinstalação idempotente (atualizar / reparar)

Rodar `bene-setup.exe` **de novo** (com o mesmo `AppId`) faz **atualização in-place**:

- **Não** desinstala a versão anterior antes.
- **Não** apaga `%AppData%\bene\` (`config.json`, nickname, party, etc.) — essa pasta fica **fora** de `{app}` e **não** entra em `[InstallDelete]` na reinstalação.
- Substitui `bene.exe`, `bened.exe` e o conteúdo de `.tools\` pelos arquivos do instalador (modo padrão).
- Snippet `profile-snippet-b.txt`: pergunta antes de sobrescrever se o arquivo local for mais novo (`promptifolder`).

**Modo reparo** (caixa opcional no assistente): instala **só arquivos ausentes** (`onlyifdoesntexist`), sem substituir binários nem `.tools` já presentes.

PATH e `BENE_TOOLS_DIR` são apenas **adicionados/ajustados** se faltarem; não removem config.

A remoção de `%AppData%\bene\` acontece **somente** na **desinstalação** via Adicionar ou remover programas / `unins000.exe`.

## O que o instalador faz

1. Copia `bene.exe` (CLI) e `bened.exe` (servidor).
2. Inclui `.tools\` com **yt-dlp** e **ffmpeg/ffplay** (baixados na **máquina de build** pelo mesmo fluxo de `scripts/setup-tools.ps1`).
3. Registra o app em **Adicionar ou remover programas** e cria `unins000.exe` na pasta de instalação.
4. Ajusta o **PATH do usuário** (`HKCU\Environment`): pasta de instalação + `.tools\ffmpeg\bin`.
5. Define **`BENE_HOME`** e **`BENE_TOOLS_DIR`** (`HKCU\Environment`).
6. Atalhos opcionais no Menu Iniciar (e ícone na área de trabalho para o servidor, se marcado).
7. Tarefa opcional (**marcada por padrão na primeira instalação**): adiciona um bloco idempotente ao `$PROFILE` que importa `docs\profile-snippet-b.txt` (`b!`, `b!play` → `bene.exe` instalado). Reinstalar atualiza o bloco sem duplicar funções.

## Como compilar o `bene-setup.exe`

**Requisitos na máquina de build (Windows 10/11):**

- [Rust](https://rustup.rs/) (stable, target MSVC)
- [Inno Setup 6](https://jrsoftware.org/isdl.php) (ISCC no PATH ou instalação padrão)

Na raiz do repositório:

```powershell
.\scripts\build-installer.ps1
```

Saída: `installer\windows\out\bene-setup.exe`

Se o Inno não estiver instalado, o script ainda monta `installer\windows\staging\` e sai com código `2`.

## Publicar release no GitHub (mantenedores)

1. Atualize a versão em `Cargo.toml` (`[workspace.package].version`) se necessário e faça merge na `master`.
2. Crie e envie uma tag semver com prefixo `v`:

   ```bash
   git tag v0.1.0
   git push origin v0.1.0
   ```

3. O workflow [`.github/workflows/release.yml`](../../.github/workflows/release.yml) compila `bene-setup.exe` no Windows, cria/atualiza o **GitHub Release** para a tag e anexa o instalador.
4. Artefatos locais (`installer/windows/staging/`, `installer/windows/out/`) **não** entram no git — só no release.

## Baixar para uso (usuários finais)

Abra **[Releases](https://github.com/Breno-Benevenuto/party-queue/releases)** no GitHub, escolha a versão desejada e baixe **`bene-setup.exe`**. Execute o instalador e reinicie o terminal (PATH + `BENE_HOME`).

### Assinatura de código

Este repositório **não** assina o executável. Windows SmartScreen pode avisar em downloads não assinados. Para distribuição pública, use um certificado Authenticode e assine `bene-setup.exe` (e opcionalmente os binários Rust) após o build.

## Desinstalação

Use **Adicionar ou remover programas → Bene** ou execute `unins000.exe` na pasta de instalação.

**Remove:**

- Pasta de instalação (`bene.exe`, `bened.exe`, `.tools\`, atalhos criados pelo instalador).
- Entradas de PATH adicionadas pelo instalador.
- Variáveis de usuário `BENE_HOME` e `BENE_TOOLS_DIR` (se definidas pelo instalador).
- Bloco `Bene PowerShell helpers` no `$PROFILE` (se a tarefa foi marcada).
- `%AppData%\bene\` (inclui `config.json` do CLI).

**Não remove:** músicas, downloads ou outros arquivos do usuário fora dessas pastas.

## Snippet `b!` / `b!play`

- Automático: marque a tarefa no assistente ou rode `powershell -File "{app}\scripts\install-profile-snippet.ps1" -AppDir "{app}"`.
- Manual: `. "$env:LOCALAPPDATA\Programs\Bene\docs\profile-snippet-b.txt"` no `$PROFILE`.
- Funções chamam `{app}\bene.exe` diretamente (`BENE_HOME`).

## Limitações / futuro

- **macOS / Linux:** [installer/macos/README.md](../macos/README.md) e [installer/linux/README.md](../linux/README.md) (tarball + `install.sh`).
- **Atualização:** rode um novo `bene-setup.exe` por cima (config preservado). Desinstalar só se quiser limpar `%AppData%\bene\`.
- **yt-dlp/ffmpeg:** versões fixadas no momento do build do instalador; para versões mais novas, recompile o instalador.

## Layout

| Caminho | Descrição |
|---------|-----------|
| `bene-setup.iss` | Script Inno Setup (fonte versionada) |
| `staging/` | Artefatos locais do build (gitignored) |
| `out/` | `bene-setup.exe` gerado (gitignored) |