<div align="center">

<img src="assets/icon.png" width="96" alt="Easy Video Shrinker icon">

# Easy Video Shrinker

**Free video and photo compressor for Windows, written in Rust.**
Shrink 4K videos for Instagram, TikTok and YouTube without uploading them anywhere.

[![Latest release](https://img.shields.io/github/v/release/efeunshal-star/easy-video-shrinker)](https://github.com/efeunshal-star/easy-video-shrinker/releases/latest)
[![Build](https://img.shields.io/github/actions/workflow/status/efeunshal-star/easy-video-shrinker/build.yml?branch=main)](https://github.com/efeunshal-star/easy-video-shrinker/actions)
[![Written in Rust](https://img.shields.io/badge/written_in-Rust-b7410e?logo=rust)](https://www.rust-lang.org)

### [⬇ Download for Windows](https://github.com/efeunshal-star/easy-video-shrinker/releases/latest/download/EasyVideoShrinker.exe)

One file. No installation, no account, no watermark.

<img src="docs/images/screenshot.png" width="620" alt="Easy Video Shrinker window with videos and a photo waiting to be compressed">

</div>

## Why use it

- **No settings to learn.** Choose Instagram / TikTok or YouTube and click **Shrink**.
- **Compress a video to a target size.** Type 500 MB, for example, and it aims for that.
- **Batch compress.** Drop in many videos and photos at once. Stop and continue whenever you like.
- **Private and offline.** Everything happens on your computer.
- **Your originals stay untouched.** The smaller copy is saved next to them.

## How to shrink a video

1. Open `EasyVideoShrinker.exe`.
2. Drag videos or photos into the window, or drop them onto the `.exe` icon.
3. Pick where you will share them:
   - **Instagram / TikTok:** 1080p, smallest size
   - **YouTube:** keeps 4K and compresses more efficiently
   - **Custom:** choose 1080p, 720p or 480p, and a target size if you need one
4. Click **Shrink**. The copy is saved as `name_small.mp4` or `name_small.jpg`.

The first time you run it, Windows may say "Windows protected your PC" because
the app is not code-signed yet. Click **More info → Run anyway**.

If a target size is too small for the video, the resolution is lowered
automatically and you see a warning. Files already below the target are left alone.

## Compression settings

| Setting | Video | Audio |
|---|---|---|
| Instagram / TikTok | short side ≤ 1080 px, H.264 CRF 20 | AAC 128 kbps |
| YouTube | original resolution, H.264 CRF 20 | AAC 192 kbps |
| Custom | chosen resolution, CRF 20 — or average bitrate computed from the target size (aims at 95% of it) | AAC 128 kbps (64 if the target is tiny) |
| Photos | long side ≤ 2048 px, JPEG quality 85, EXIF orientation applied | — |

Videos are never upscaled. MB/GB use the same units as Windows Explorer
(1 MB = 1024 × 1024 bytes).

## Questions

**Does it upload my videos?** No. It has no network code.

**Will I lose quality?** Some data is always lost when a video is compressed. The
presets use H.264 CRF 20, which keeps the difference hard to notice.

**Which files can I compress?** MP4, MOV, MKV, AVI, M4V, MTS and M2TS videos, and
JPG, PNG and WebP photos.

**Does it run on Mac or Linux?** Only Windows builds are published.

## Built with Rust

The window, the job queue and the size calculations are Rust. FFmpeg does the
encoding. It all ships as one `.exe` with nothing else to install.

- Written in Rust with [egui/eframe](https://github.com/emilk/egui); video work is
  done by [FFmpeg](https://ffmpeg.org/), which is embedded in the exe
  (zstd-compressed) and unpacked to `%TEMP%\easy-video-shrinker-…\ffmpeg.exe` on first run.
- Tests on Linux: `cargo test` (needs `ffmpeg` and `ffprobe` installed).
- Self-test: `EasyVideoShrinker.exe --self-test [report.txt]` shrinks a generated video and
  photo without opening a window and exits with 0 on success.
- Automatic builds: every push to `main` makes GitHub Actions run the tests,
  cross-compile the exe, run `--self-test` on a real Windows machine and publish
  a new release (`.github/workflows/build.yml`).
- Build the Windows exe by hand: `./build-windows.sh` → `dist/EasyVideoShrinker.exe`
  (needs mingw-w64, `rustup target add x86_64-pc-windows-gnu`, curl, unzip, zstd).
- Icon: `assets/icon.png` / `assets/icon.ico` (regenerate with
  `python3 assets/make_icon.py assets`).
- FFmpeg is GPL-licensed (BtbN build); its license ships as `FFMPEG-LICENSE.txt`.

Made by Efekan Ünsal.

---

If it saved you some space, a ⭐ helps other people find it.
Found a problem? [Open an issue](https://github.com/efeunshal-star/easy-video-shrinker/issues).

See also: [PC Check-up](https://github.com/efeunshal-star/pc-checkup), a Rust tool that shows why your Windows PC lags.
