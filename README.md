<img src="assets/icon.png" width="96" alt="Kucult icon">

# Kucult

### Big videos in. Small files out. Ready to share.

Your camera shoots 4K. Instagram doesn't need it. Drop in your videos and photos, pick where you will share them, and get smaller copies.

### [⬇ Download for Windows](https://github.com/efeunshal-star/kucult/releases/latest/download/Kucult.exe)

Free. One file, no installation. [Older versions](https://github.com/efeunshal-star/kucult/releases)

- **No settings to learn.** Choose Instagram / TikTok or YouTube and click **Shrink**.
- **Need a certain size?** Type a target such as 500 MB and Kucult aims for it.
- **Many files at once.** Drop them all in. Stop and continue whenever you like.
- **Private.** Everything happens on your computer. Nothing is uploaded.
- **Your originals stay untouched.** The smaller copy is saved next to them.

The first time you run it, Windows may show a "Windows protected your PC"
warning: click **More info → Run anyway**. The app is not code-signed yet.

## How to use

1. Open `Kucult.exe`.
2. Drag videos or photos into the window, or use **Choose a file** /
   **Choose several files**. (You can also drop files onto the `Kucult.exe` icon.)
3. Pick where you will share them:
   - **Instagram / TikTok** — 1080p, smallest size
   - **YouTube** — keeps 4K, just compresses more efficiently
   - **Custom** — choose the resolution yourself (Original / 1080p / 720p / 480p).
     Optionally set a **target size** (e.g. 500 MB): each video is shrunk to
     about that size. If the target is too small, the resolution is lowered
     automatically and a warning is shown; files already below the target are
     left alone.
4. Click **Shrink**. Changed your mind? Click **Stop** — the half-finished file
   is deleted, and **Continue** picks up where it left off.

The smaller file is saved next to the original as `name_small.mp4` /
`name_small.jpg`. **The original file is never changed.**

If something goes wrong, a plain explanation appears next to the file
(for example "The disk is full" or "Can't save to this folder").

Supported files: mp4, mov, mkv, avi, m4v, mts, m2ts, jpg, jpeg, png, webp.

## What it does under the hood

| Setting | Video | Audio |
|---|---|---|
| Instagram / TikTok | short side ≤ 1080 px, H.264 CRF 20 | AAC 128 kbps |
| YouTube | original resolution, H.264 CRF 20 | AAC 192 kbps |
| Custom | chosen resolution, CRF 20 — or average bitrate computed from the target size (aims at 95% of it) | AAC 128 kbps (64 if the target is tiny) |
| Photos | long side ≤ 2048 px, JPEG quality 85, EXIF orientation applied | — |

Videos are never upscaled. MB/GB use the same units as Windows Explorer
(1 MB = 1024 × 1024 bytes).

## For developers

- Written in Rust with [egui/eframe](https://github.com/emilk/egui); video work is
  done by [FFmpeg](https://ffmpeg.org/), which is embedded in the exe
  (zstd-compressed) and unpacked to `%TEMP%\kucult-…\ffmpeg.exe` on first run.
- Tests on Linux: `cargo test` (needs `ffmpeg` and `ffprobe` installed).
- Self-test: `Kucult.exe --self-test [report.txt]` shrinks a generated video and
  photo without opening a window and exits with 0 on success.
- Automatic builds: every push to `main` makes GitHub Actions run the tests,
  cross-compile the exe, run `--self-test` on a real Windows machine and publish
  a new release (`.github/workflows/build.yml`).
- Build the Windows exe by hand: `./build-windows.sh` → `dist/Kucult.exe`
  (needs mingw-w64, `rustup target add x86_64-pc-windows-gnu`, curl, unzip, zstd).
- Icon: `assets/icon.png` / `assets/icon.ico` (regenerate with
  `python3 assets/make_icon.py assets`).
- FFmpeg is GPL-licensed (BtbN build); its license ships as `FFMPEG-LICENSE.txt`.

Made by Efekan Ünsal.
