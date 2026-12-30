#!/usr/bin/env bash
# Remove instalação user-local do Bene (Linux/macOS).
set -euo pipefail

INSTALL_DIR=""
REMOVE_CONFIG=0

usage() {
  cat <<'EOF'
Uso: uninstall.sh [opções]

  --dir DIR           Pasta de instalação (padrão: ~/.local/share/Bene)
  --remove-config     Apaga também ~/.config/bene/ (config.json, party, etc.)
  -h, --help          Esta ajuda
EOF
}

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
LIB="${SCRIPT_DIR}/lib.sh"
if [[ ! -f "$LIB" ]]; then
  LIB="${SCRIPT_DIR}/../common/lib.sh"
fi
# shellcheck source=lib.sh
source "$LIB"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --dir) INSTALL_DIR="$2"; shift 2 ;;
    --remove-config) REMOVE_CONFIG=1; shift ;;
    -h | --help) usage; exit 0 ;;
    *) echo "Opção desconhecida: $1" >&2; usage >&2; exit 1 ;;
  esac
done

[[ -z "$INSTALL_DIR" ]] && INSTALL_DIR="$(bene_default_install_dir)"

bene_uninstall_profile_block
bene_uninstall_symlinks "$INSTALL_DIR"

if [[ -d "$INSTALL_DIR" ]]; then
  rm -rf "$INSTALL_DIR"
  echo "Removido: ${INSTALL_DIR}"
else
  echo "Pasta de instalação não encontrada: ${INSTALL_DIR}"
fi

if [[ "$REMOVE_CONFIG" -eq 1 ]]; then
  local_config="${XDG_CONFIG_HOME:-${HOME}/.config}/bene"
  if [[ -d "$local_config" ]]; then
    rm -rf "$local_config"
    echo "Removido: ${local_config}"
  fi
  # macOS dirs::config_dir
  mac_config="${HOME}/Library/Application Support/bene"
  if [[ -d "$mac_config" ]]; then
    rm -rf "$mac_config"
    echo "Removido: ${mac_config}"
  fi
fi

echo "Desinstalação concluída."