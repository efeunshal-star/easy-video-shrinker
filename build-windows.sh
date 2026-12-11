#!/usr/bin/env bash
# Windows için tek dosya Kucult.exe üretir (Linux'ta çapraz derleme).
# Gerekenler: rustup target x86_64-pc-windows-gnu, mingw-w64, curl, unzip, zstd
set -euo pipefail
cd "$(dirname "$0")"

URL="https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-win64-gpl.zip"
mkdir -p vendor dist
if [ ! -f vendor/ffmpeg.exe.zst ]; then
  tmp=$(mktemp -d)
  echo "ffmpeg indiriliyor..."
  curl -fsSL -o "$tmp/ff.zip" "$URL"
  unzip -j -o -q "$tmp/ff.zip" '*/bin/ffmpeg.exe' '*/LICENSE.txt' -d "$tmp"
  echo "ffmpeg sıkıştırılıyor..."
  zstd -19 -T0 -q -f "$tmp/ffmpeg.exe" -o vendor/ffmpeg.exe.zst
  cp "$tmp/LICENSE.txt" vendor/FFMPEG-LICENSE.txt
  rm -rf "$tmp"
fi

cargo build --release --target x86_64-pc-windows-gnu
cp target/x86_64-pc-windows-gnu/release/Kucult.exe dist/Kucult.exe
cp vendor/FFMPEG-LICENSE.txt dist/FFMPEG-LICENSE.txt
ls -lh dist/
