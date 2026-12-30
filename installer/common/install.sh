#!/usr/bin/env bash
# Instala Bene no diretório do usuário (~/.local/share/Bene por padrão).
set -euo pipefail

REPAIR=0
SKIP_PROFILE=0
INSTALL_DIR=""
SOURCE_DIR=""

usage() {
  cat <<'EOF'
Uso: install.sh [opções]

  --dir DIR        Pasta de instalação (padrão: ~/.local/share/Bene)
  --source DIR     Origem dos artefatos (padrão: diretório deste script)
  --repair         Não substituir binários nem .tools já presentes
  --no-profile     Não alterar ~/.bashrc / ~/.zshrc
  -h, --help       Esta ajuda

Reinstalar por cima atualiza bene, bened e .tools; não apaga ~/.config/bene/.
EOF
}

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
# No tarball, lib.sh fica ao lado; no repo, em ../common/
LIB="${SCRIPT_DIR}/lib.sh"
if [[ ! -f "$LIB" ]]; then
  LIB="${SCRIPT_DIR}/../common/lib.sh"
fi
# shellcheck source=lib.sh
source "$LIB"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --dir) INSTALL_DIR="$2"; shift 2 ;;
    --source) SOURCE_DIR="$2"; shift 2 ;;
    --repair) REPAIR=1; shift ;;
    --no-profile) SKIP_PROFILE=1; shift ;;
    -h | --help) usage; exit 0 ;;
    *) echo "Opção desconhecida: $1" >&2; usage >&2; exit 1 ;;
  esac
done

[[ -z "$SOURCE_DIR" ]] && SOURCE_DIR="$SCRIPT_DIR"
[[ -z "$INSTALL_DIR" ]] && INSTALL_DIR="$(bene_default_install_dir)"

mkdir -p "$INSTALL_DIR"

copy_replace() {
  local src="$1" dest="$2"
  if [[ "$REPAIR" -eq 1 && -e "$dest" ]]; then
    return 0
  fi
  cp -a "$src" "$dest"
}

for bin in bene bened; do
  if [[ ! -f "${SOURCE_DIR}/${bin}" ]]; then
    echo "Binário ausente em ${SOURCE_DIR}/${bin}. Rode o build-installer antes." >&2
    exit 1
  fi
  copy_replace "${SOURCE_DIR}/${bin}" "${INSTALL_DIR}/${bin}"
  chmod +x "${INSTALL_DIR}/${bin}"
done

if [[ -d "${SOURCE_DIR}/.tools" ]]; then
  mkdir -p "${INSTALL_DIR}/.tools"
  if [[ "$REPAIR" -eq 1 ]]; then
    while IFS= read -r -d '' f; do
      rel="${f#${SOURCE_DIR}/.tools/}"
      dest="${INSTALL_DIR}/.tools/${rel}"
      [[ -e "$dest" ]] && continue
      mkdir -p "$(dirname "$dest")"
      cp -a "$f" "$dest"
    done < <(find "${SOURCE_DIR}/.tools" -type f -print0)
  else
    rm -rf "${INSTALL_DIR}/.tools"
    cp -a "${SOURCE_DIR}/.tools" "${INSTALL_DIR}/"
  fi
fi

mkdir -p "${INSTALL_DIR}/docs"
snippet=""
for cand in \
  "${SOURCE_DIR}/docs/profile-snippet-unix.sh" \
  "${SCRIPT_DIR}/../../docs/profile-snippet-unix.sh"; do
  if [[ -f "$cand" ]]; then
    snippet="$cand"
    break
  fi
done
if [[ -n "$snippet" ]]; then
  copy_replace "$snippet" "${INSTALL_DIR}/docs/profile-snippet-unix.sh"
fi

bene_install_symlinks "$INSTALL_DIR"

if [[ "$SKIP_PROFILE" -eq 0 ]]; then
  bene_install_profile_block "$INSTALL_DIR"
fi

echo ""
echo "Bene instalado em: ${INSTALL_DIR}"
echo "  bene, bened -> ${HOME}/.local/bin/"
echo "  Config do CLI: ~/.config/bene/ (preservado em reinstalações)"
if [[ "$SKIP_PROFILE" -eq 0 ]]; then
  echo "  Abra um novo terminal (ou: source ~/.bashrc / ~/.zshrc) para PATH e b!play."
else
  echo "  Exporte: BENE_HOME=${INSTALL_DIR} BENE_TOOLS_DIR=${INSTALL_DIR}/.tools"
fi