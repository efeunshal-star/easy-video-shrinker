use kucult::video::{shrink_video, Preset};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::AtomicBool;

fn make_clip(dir: &Path, name: &str, w: u32, h: u32, extra: &[&str]) -> PathBuf {
    let raw = dir.join(format!("raw_{name}"));
    let st = Command::new("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-y", "-f", "lavfi", "-i"])
        .arg(format!("testsrc=size={w}x{h}:rate=25:duration=1"))
        .args(["-f", "lavfi", "-i", "sine=duration=1", "-c:v", "libx264", "-preset", "ultrafast",
               "-c:a", "aac", "-shortest"])
        .arg(&raw)
        .status()
        .unwrap();
    assert!(st.success());
    let out = dir.join(name);
    let st = Command::new("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-y"])
        .args(extra)
        .arg("-i")
        .arg(&raw)
        .args(["-c", "copy"])
        .arg(&out)
        .status()
        .unwrap();
    assert!(st.success());
    out
}

fn dims(p: &Path) -> (u32, u32) {
    let o = Command::new("ffprobe")
        .args(["-v", "error", "-select_streams", "v:0", "-show_entries", "stream=width,height",
               "-of", "csv=p=0"])
        .arg(p)
        .output()
        .unwrap();
    let s = String::from_utf8(o.stdout).unwrap();
    let mut it = s.trim().split(',').map(|x| x.parse().unwrap());
    (it.next().unwrap(), it.next().unwrap())
}

fn dir() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir(d.path().join("şenlik klasörü")).unwrap();
    d
}

fn run(preset: Preset, input: &Path) -> (PathBuf, f32) {
    let out = input.with_file_name("çıktı_kucuk.mp4");
    let mut last = 0.0f32;
    shrink_video(Path::new("ffmpeg"), preset, input, &out, &AtomicBool::new(false), &mut |f| last = f).unwrap();
    (out, last)
}

#[test]
fn instagram_4k_landscape_becomes_1080p_with_progress() {
    let d = dir();
    let i = make_clip(&d.path().join("şenlik klasörü"), "Çekim 1.mp4", 3840, 2160, &[]);
    let (o, last) = run(Preset::Instagram, &i);
    assert_eq!(dims(&o), (1920, 1080));
    assert!(last >= 0.95, "son ilerleme {last}");
}

#[test]
fn instagram_rotated_phone_video_becomes_1080x1920() {
    let d = dir();
    let i = make_clip(&d.path().join("şenlik klasörü"), "dikey.mp4", 3840, 2160, &["-display_rotation", "90"]);
    let (o, _) = run(Preset::Instagram, &i);
    assert_eq!(dims(&o), (1080, 1920));
}

#[test]
fn instagram_small_video_is_not_upscaled() {
    let d = dir();
    let i = make_clip(&d.path().join("şenlik klasörü"), "kucuk.mp4", 1280, 720, &[]);
    let (o, _) = run(Preset::Instagram, &i);
    assert_eq!(dims(&o), (1280, 720));
}

#[test]
fn youtube_keeps_4k() {
    let d = dir();
    let i = make_clip(&d.path().join("şenlik klasörü"), "yt.mp4", 3840, 2160, &[]);
    let (o, _) = run(Preset::YouTube, &i);
    assert_eq!(dims(&o), (3840, 2160));
}

#[test]
fn corrupt_video_fails_and_leaves_no_output() {
    let d = dir();
    let i = d.path().join("şenlik klasörü").join("bozuk.mp4");
    std::fs::write(&i, b"video degil").unwrap();
    let out = i.with_file_name("bozuk_kucuk.mp4");
    let r = shrink_video(Path::new("ffmpeg"), Preset::Instagram, &i, &out, &AtomicBool::new(false), &mut |_| {});
    assert!(r.is_err());
    assert!(!out.exists());
}

#[test]
fn cancelled_video_stops_and_leaves_no_output() {
    let d = dir();
    let i = make_clip(&d.path().join("şenlik klasörü"), "uzun.mp4", 3840, 2160, &[]);
    let out = i.with_file_name("uzun_kucuk.mp4");
    let r = shrink_video(Path::new("ffmpeg"), Preset::YouTube, &i, &out, &AtomicBool::new(true), &mut |_| {});
    assert_eq!(r, Err(kucult::errors::CANCELLED.to_string()));
    assert!(!out.exists());
}
