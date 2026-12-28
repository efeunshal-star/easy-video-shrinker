#!/usr/bin/env bash
# Builds a single-file EasyVideoShrinker.exe for Windows (cross-compiled on Linux).
# Needs: rustup target x86_64-pc-windows-gnu, mingw-w64, curl, unzip, zstd
set -euo pipefail
cd "$(dirname "$0")"

URL="https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-win64-gpl.zip"
mkdir -p vendor dist
if [ ! -f vendor/ffmpeg.exe.zst ]; then
  tmp=$(mktemp -d)
  echo "Downloading ffmpeg..."
  curl -fsSL -o "$tmp/ff.zip" "$URL"
  unzip -j -o -q "$tmp/ff.zip" '*/bin/ffmpeg.exe' '*/LICENSE.txt' -d "$tmp"
  echo "Compressing ffmpeg..."
  zstd -19 -T0 -q -f "$tmp/ffmpeg.exe" -o vendor/ffmpeg.exe.zst
  cp "$tmp/LICENSE.txt" vendor/FFMPEG-LICENSE.txt
  rm -rf "$tmp"
fi

cargo build --release --target x86_64-pc-windows-gnu
cp target/x86_64-pc-windows-gnu/release/EasyVideoShrinker.exe dist/EasyVideoShrinker.exe
cp vendor/FFMPEG-LICENSE.txt dist/FFMPEG-LICENSE.txt
ls -lh dist/
