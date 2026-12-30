#!/usr/bin/env bash
# Compila bene + bened (release), baixa .tools e empacota tarball de instalação (macOS).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
INSTALLER_DIR="${ROOT}/installer/macos"
STAGING="${INSTALLER_DIR}/staging"
OUT="${INSTALLER_DIR}/out"
VERSION="$(grep -E '^version\s*=' "${ROOT}/Cargo.toml" | head -1 | sed -E 's/.*"([0-9.]+)".*/\1/' || echo 0.1.0)"
ARCH="$(uname -m)"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "Este script deve rodar em macOS (atual: $(uname -s))." >&2
  exit 1
fi

echo "==> cargo build --release (bene-cli, bene-server)"
(
  cd "$ROOT"
  cargo build --release -p bene-cli -p bene-server
)

RELEASE="${ROOT}/target/release"
for bin in bene bened; do
  [[ -f "${RELEASE}/${bin}" ]] || {
    echo "Binário ausente: ${RELEASE}/${bin}" >&2
    exit 1
  }
done

echo "==> staging em ${STAGING}"
rm -rf "$STAGING"
mkdir -p "$STAGING" "${STAGING}/docs"

cp "${RELEASE}/bene" "${RELEASE}/bened" "$STAGING/"
export BENE_TOOLS_DIR="${STAGING}/.tools"
echo "==> yt-dlp + ffmpeg -> ${BENE_TOOLS_DIR}"
bash "${ROOT}/scripts/setup-tools.sh"

cp "${ROOT}/installer/common/install.sh" "${ROOT}/installer/common/uninstall.sh" "${ROOT}/installer/common/lib.sh" "$STAGING/"
cp "${ROOT}/docs/profile-snippet-unix.sh" "${STAGING}/docs/"
chmod +x "${STAGING}/install.sh" "${STAGING}/uninstall.sh"

mkdir -p "$OUT"
ARCHIVE="${OUT}/bene-macos-${ARCH}-${VERSION}.tar.gz"
echo "==> ${ARCHIVE}"
tar -C "$STAGING" -czf "$ARCHIVE" .

echo ""
echo "Pronto: ${ARCHIVE}"
echo "Instalar: tar -xzf $(basename "$ARCHIVE") && ./install.sh"
echo "Desinstalar: ./uninstall.sh na pasta instalada ou ${INSTALL_DIR}/uninstall.sh"