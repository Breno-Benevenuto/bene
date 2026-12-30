# shellcheck shell=bash
# Funções compartilhadas dos instaladores Linux/macOS.
set -euo pipefail

BENE_MARKER_BEGIN='# >>> Bene shell helpers (do not edit between markers) >>>'
BENE_MARKER_END='# <<< Bene shell helpers <<<'

bene_default_install_dir() {
  printf '%s\n' "${HOME}/.local/share/Bene"
}

bene_version_from_cargo() {
  local root="$1"
  local v="0.1.0"
  if [[ -f "${root}/Cargo.toml" ]]; then
    v="$(grep -E '^\s*version\s*=' "${root}/Cargo.toml" | head -1 | sed -E 's/.*"([0-9.]+)".*/\1/')"
  fi
  printf '%s' "$v"
}

bene_profile_files() {
  local -a files=()
  [[ -f "${HOME}/.bashrc" ]] && files+=("${HOME}/.bashrc")
  [[ -f "${HOME}/.zshrc" ]] && files+=("${HOME}/.zshrc")
  if [[ ${#files[@]} -eq 0 ]]; then
    case "${SHELL##*/}" in
      zsh) files+=("${HOME}/.zshrc") ;;
      *) files+=("${HOME}/.bashrc") ;;
    esac
  fi
  printf '%s\n' "${files[@]}"
}

bene_remove_profile_block() {
  local file="$1"
  [[ -f "$file" ]] || return 0
  local tmp
  tmp="$(mktemp)"
  awk -v b="$BENE_MARKER_BEGIN" -v e="$BENE_MARKER_END" '
    $0 == b { skip=1; next }
    $0 == e { skip=0; next }
    !skip { print }
  ' "$file" >"$tmp"
  mv "$tmp" "$file"
}

bene_install_profile_block() {
  local install_dir="$1"
  local block
  block="$(cat <<EOF

${BENE_MARKER_BEGIN}
export BENE_HOME="${install_dir}"
export BENE_TOOLS_DIR="\${BENE_HOME}/.tools"
case ":\${PATH}:" in
  *":\${HOME}/.local/bin:"*) ;;
  *) export PATH="\${HOME}/.local/bin:\${PATH}" ;;
esac
case ":\${PATH}:" in
  *":\${BENE_TOOLS_DIR}/ffmpeg/bin:"*) ;;
  *) [[ -d "\${BENE_TOOLS_DIR}/ffmpeg/bin" ]] && export PATH="\${BENE_TOOLS_DIR}/ffmpeg/bin:\${PATH}" ;;
esac
# shellcheck source=/dev/null
[[ -f "\${BENE_HOME}/docs/profile-snippet-unix.sh" ]] && source "\${BENE_HOME}/docs/profile-snippet-unix.sh"
${BENE_MARKER_END}
EOF
)"
  local f
  while IFS= read -r f; do
    [[ -n "$f" ]] || continue
    mkdir -p "$(dirname "$f")"
    touch "$f"
    bene_remove_profile_block "$f"
    printf '%s\n' "$block" >>"$f"
  done < <(bene_profile_files)
}

bene_uninstall_profile_block() {
  local f
  while IFS= read -r f; do
    [[ -n "$f" ]] || continue
    bene_remove_profile_block "$f"
  done < <(bene_profile_files)
}

bene_path_has_dir() {
  local dir="$1"
  case ":${PATH}:" in
    *":${dir}:"*) return 0 ;;
    *) return 1 ;;
  esac
}

bene_install_symlinks() {
  local install_dir="$1"
  mkdir -p "${HOME}/.local/bin"
  ln -sf "${install_dir}/bene" "${HOME}/.local/bin/bene"
  ln -sf "${install_dir}/bened" "${HOME}/.local/bin/bened"
}

bene_uninstall_symlinks() {
  local install_dir="$1"
  for name in bene bened; do
    local link="${HOME}/.local/bin/${name}"
    if [[ -L "$link" ]] && [[ "$(readlink "$link")" == "${install_dir}/${name}" ]]; then
      rm -f "$link"
    fi
  done
}