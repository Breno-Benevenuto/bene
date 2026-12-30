# Bene — atalhos bash/zsh (b!, b!play, …)
# Instalação: marcado pelo instalador Unix ou: source "$HOME/.local/share/Bene/docs/profile-snippet-unix.sh"
# Dev: source "./docs/profile-snippet-unix.sh"

_bene_resolve_exe() {
  if [[ -n "${BENE_HOME:-}" && -x "${BENE_HOME}/bene" ]]; then
    printf '%s\n' "${BENE_HOME}/bene"
    return 0
  fi
  local cand="${HOME}/.local/share/Bene/bene"
  if [[ -x "$cand" ]]; then
    printf '%s\n' "$cand"
    return 0
  fi
  if command -v bene >/dev/null 2>&1; then
    command -v bene
    return 0
  fi
  return 1
}

if ! _BENE_EXE="$(_bene_resolve_exe)"; then
  echo "bene não encontrado. Instale o Bene ou compile com cargo build -p bene-cli." >&2
  return 1 2>/dev/null || exit 1
fi

# Desliga history expansion ao definir funções com ! (bash interativo).
[[ -o histexpand ]] 2>/dev/null && set +H

b!() {
  "$_BENE_EXE" "$@"
}

b!play() {
  "$_BENE_EXE" play "$@"
}

b!add() {
  "$_BENE_EXE" add "$@"
}

# Exemplos:
#   b!play nome da musica
#   b! create Breno
#   b! status