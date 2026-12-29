#!/usr/bin/env bash
# Baixa yt-dlp e ffmpeg estático para .tools/ (deploy autocontido).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TOOLS="${BENE_TOOLS_DIR:-$ROOT/.tools}"
mkdir -p "$TOOLS"

arch="$(uname -m)"
case "$arch" in
  x86_64) YTDLP_NAME="yt-dlp_linux" ;;
  aarch64|arm64) YTDLP_NAME="yt-dlp_linux_aarch64" ;;
  *)
    echo "Arquitetura não suportada pelo script: $arch (instale yt-dlp/ffmpeg manualmente no PATH)"
    exit 1
    ;;
esac

echo "==> yt-dlp em $TOOLS"
curl -fsSL "https://github.com/yt-dlp/yt-dlp/releases/latest/download/$YTDLP_NAME" -o "$TOOLS/yt-dlp"
chmod +x "$TOOLS/yt-dlp"

echo "==> ffmpeg (johnvan-siedle/ffmpeg-static build)"
FF_URL="https://johnvansickle.com/ffmpeg/releases/ffmpeg-release-${arch}-static.tar.xz"
tmpdir="$(mktemp -d)"
curl -fsSL "$FF_URL" -o "$tmpdir/ffmpeg.tar.xz"
tar -xJf "$tmpdir/ffmpeg.tar.xz" -C "$tmpdir"
ffdir="$(find "$tmpdir" -maxdepth 1 -type d -name 'ffmpeg-*-static' | head -1)"
mkdir -p "$TOOLS/ffmpeg/bin"
cp "$ffdir/ffmpeg" "$ffdir/ffplay" "$TOOLS/ffmpeg/bin/"
chmod +x "$TOOLS/ffmpeg/bin/"*
rm -rf "$tmpdir"

echo "Pronto. Rode o servidor a partir de $ROOT (usa .tools/ automaticamente)."