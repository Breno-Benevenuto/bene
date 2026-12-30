#!/usr/bin/env bash
# Baixa yt-dlp e ffmpeg estático para .tools/ (deploy autocontido).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TOOLS="${BENE_TOOLS_DIR:-$ROOT/.tools}"
mkdir -p "$TOOLS"

os="$(uname -s)"
arch="$(uname -m)"

if [[ "$os" == "Darwin" ]]; then
  echo "==> yt-dlp em $TOOLS"
  curl -fsSL "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp_macos" -o "$TOOLS/yt-dlp"
  chmod +x "$TOOLS/yt-dlp"

  echo "==> ffmpeg / ffplay (evermeet.cx static)"
  mkdir -p "$TOOLS/ffmpeg/bin"
  tmpdir="$(mktemp -d)"
  for bin in ffmpeg ffplay; do
    curl -fsSL "https://evermeet.cx/ffmpeg/getrelease/${bin}/zip" -o "$tmpdir/${bin}.zip"
    unzip -q -o "$tmpdir/${bin}.zip" -d "$tmpdir"
    install -m 755 "$tmpdir/${bin}" "$TOOLS/ffmpeg/bin/${bin}"
  done
  rm -rf "$tmpdir"
  echo "Pronto. Rode o servidor a partir de $ROOT (usa .tools/ automaticamente)."
  exit 0
fi

case "$arch" in
  x86_64) YTDLP_NAME="yt-dlp_linux" ;;
  aarch64|arm64) YTDLP_NAME="yt-dlp_linux_aarch64" ;;
  *)
    echo "Arquitetura não suportada pelo script: $arch em $os (instale yt-dlp/ffmpeg manualmente no PATH)"
    exit 1
    ;;
esac

echo "==> yt-dlp em $TOOLS"
curl -fsSL "https://github.com/yt-dlp/yt-dlp/releases/latest/download/$YTDLP_NAME" -o "$TOOLS/yt-dlp"
chmod +x "$TOOLS/yt-dlp"

echo "==> ffmpeg + ffplay (BtbN/FFmpeg-Builds gpl static)"
case "$arch" in
  x86_64) ff_arch=linux64 ;;
  aarch64|arm64) ff_arch=linuxarm64 ;;
  *)
    echo "Arquitetura não suportada para ffmpeg estático: $arch"
    exit 1
    ;;
esac
FF_URL="https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-${ff_arch}-gpl.tar.xz"
tmpdir="$(mktemp -d)"
curl -fsSL "$FF_URL" -o "$tmpdir/ffmpeg.tar.xz"
tar -xJf "$tmpdir/ffmpeg.tar.xz" -C "$tmpdir"
ffdir="$(find "$tmpdir" -maxdepth 1 -type d -name 'ffmpeg-*-gpl' | head -1)"
mkdir -p "$TOOLS/ffmpeg/bin"
cp "$ffdir/bin/ffmpeg" "$ffdir/bin/ffplay" "$TOOLS/ffmpeg/bin/"
chmod +x "$TOOLS/ffmpeg/bin/"*
rm -rf "$tmpdir"

echo "Pronto. Rode o servidor a partir de $ROOT (usa .tools/ automaticamente)."