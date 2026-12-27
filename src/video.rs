use std::ffi::OsString;
use std::path::Path;

use crate::target::Resolution;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    Instagram,
    YouTube,
    /// "Özel ayar": seçilen çözünürlük ve isteğe bağlı hedef boyut (bayt, her video için).
    Custom { resolution: Resolution, target_bytes: Option<u64> },
}

/// Video kalitesi: sabit kalite (CRF) ya da hedef boyut için ortalama bit hızı (kbps).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rate {
    Crf(u8),
    Bitrate(u32),
}

/// Bir videonun kodlama ayarları.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncodeSettings {
    pub short_max: Option<u32>,
    pub rate: Rate,
    pub audio_kbps: u32,
}

impl Preset {
    /// Hedef boyut hesabı gerektirmeyen temel ayarlar.
    pub fn base_settings(self) -> EncodeSettings {
        match self {
            Preset::Instagram => EncodeSettings { short_max: Some(1080), rate: Rate::Crf(20), audio_kbps: 128 },
            Preset::YouTube => EncodeSettings { short_max: None, rate: Rate::Crf(20), audio_kbps: 192 },
            Preset::Custom { resolution, .. } => {
                EncodeSettings { short_max: resolution.short_max(), rate: Rate::Crf(20), audio_kbps: 128 }
            }
        }
    }
}

/// Kısa kenar en fazla 1080, büyütme yok, boyutlar çift.
pub const SCALE_1080: &str =
    "scale='if(gt(iw,ih),-2,min(1080,iw))':'if(gt(iw,ih),min(1080,ih),-2)'";

/// Kısa kenarı en fazla `short` piksel yapan ffmpeg filtresi (büyütme yok, boyutlar çift).
pub fn scale_filter(short: u32) -> String {
    format!("scale='if(gt(iw,ih),-2,min({short},iw))':'if(gt(iw,ih),min({short},ih),-2)'")
}

pub fn ffmpeg_args(preset: Preset, input: &Path, output: &Path) -> Vec<OsString> {
    encode_args(&preset.base_settings(), input, output)
}

pub fn encode_args(settings: &EncodeSettings, input: &Path, output: &Path) -> Vec<OsString> {
    let mut a: Vec<OsString> = ["-hide_banner", "-nostdin", "-y", "-i"]
        .iter()
        .map(OsString::from)
        .collect();
    a.push(input.as_os_str().to_owned());
    if let Some(short) = settings.short_max {
        a.push("-vf".into());
        a.push(scale_filter(short).into());
    }
    let mut push = |items: &[String]| a.extend(items.iter().map(OsString::from));
    push(&["-c:v".into(), "libx264".into(), "-preset".into(), "medium".into()]);
    match settings.rate {
        Rate::Crf(crf) => push(&["-crf".into(), crf.to_string()]),
        Rate::Bitrate(k) => push(&[
            "-b:v".into(), format!("{k}k"),
            "-maxrate".into(), format!("{}k", k * 3 / 2),
            "-bufsize".into(), format!("{}k", k * 2),
        ]),
    }
    push(&[
        "-pix_fmt".into(), "yuv420p".into(),
        "-c:a".into(), "aac".into(), "-b:a".into(), format!("{}k", settings.audio_kbps),
        "-movflags".into(), "+faststart".into(),
        "-progress".into(), "pipe:1".into(), "-nostats".into(),
    ]);
    a.push(output.as_os_str().to_owned());
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strs(v: &[OsString]) -> Vec<String> {
        v.iter().map(|s| s.to_string_lossy().into_owned()).collect()
    }

    #[test]
    fn scale_filter_matches_1080_constant_and_varies_by_size() {
        assert_eq!(scale_filter(1080), SCALE_1080);
        assert_eq!(scale_filter(720), SCALE_1080.replace("1080", "720"));
    }

    #[test]
    fn custom_720_uses_720_filter_and_crf() {
        let p = Preset::Custom { resolution: Resolution::P720, target_bytes: None };
        let a = strs(&ffmpeg_args(p, Path::new("in.mp4"), Path::new("out.mp4")));
        let i = a.iter().position(|s| s == "-vf").expect("-vf yok");
        assert_eq!(a[i + 1], scale_filter(720));
        assert!(a.contains(&"-crf".to_string()));
        assert!(a.contains(&"128k".to_string()));
    }

    #[test]
    fn custom_original_has_no_scale_filter() {
        let p = Preset::Custom { resolution: Resolution::Original, target_bytes: None };
        let a = strs(&ffmpeg_args(p, Path::new("in.mp4"), Path::new("out.mp4")));
        assert!(!a.contains(&"-vf".to_string()));
    }

    #[test]
    fn bitrate_settings_use_average_bitrate_instead_of_crf() {
        let st = EncodeSettings { short_max: Some(1440), rate: Rate::Bitrate(3000), audio_kbps: 64 };
        let a = strs(&encode_args(&st, Path::new("in.mp4"), Path::new("out.mp4")));
        assert!(!a.contains(&"-crf".to_string()));
        for (flag, val) in [("-b:v", "3000k"), ("-maxrate", "4500k"), ("-bufsize", "6000k"), ("-b:a", "64k")] {
            let i = a.iter().position(|s| s == flag).unwrap_or_else(|| panic!("{flag} yok"));
            assert_eq!(a[i + 1], val);
        }
        let i = a.iter().position(|s| s == "-vf").unwrap();
        assert_eq!(a[i + 1], scale_filter(1440));
    }

    #[test]
    fn instagram_scales_to_1080_with_128k_audio() {
        let a = strs(&ffmpeg_args(Preset::Instagram, Path::new("in.mp4"), Path::new("out.mp4")));
        let i = a.iter().position(|s| s == "-vf").expect("-vf yok");
        assert_eq!(a[i + 1], SCALE_1080);
        assert!(a.contains(&"128k".to_string()));
    }

    #[test]
    fn youtube_keeps_resolution_with_192k_audio() {
        let a = strs(&ffmpeg_args(Preset::YouTube, Path::new("in.mp4"), Path::new("out.mp4")));
        assert!(!a.contains(&"-vf".to_string()));
        assert!(a.contains(&"192k".to_string()));
    }

    #[test]
    fn common_quality_and_progress_flags() {
        for p in [Preset::Instagram, Preset::YouTube] {
            let a = strs(&ffmpeg_args(p, Path::new("in.mp4"), Path::new("out.mp4")));
            for w in ["libx264", "-crf", "20", "yuv420p", "+faststart", "-progress", "pipe:1"] {
                assert!(a.contains(&w.to_string()), "{w} eksik");
            }
            assert_eq!(a.last().unwrap(), "out.mp4");
        }
    }

    #[test]
    fn turkish_paths_pass_through_unchanged() {
        let a = ffmpeg_args(Preset::YouTube, Path::new("Çekim/şenlik 1.MP4"), Path::new("Çekim/şenlik 1_kucuk.mp4"));
        assert!(a.contains(&OsString::from("Çekim/şenlik 1.MP4")));
        assert_eq!(a.last().unwrap(), &OsString::from("Çekim/şenlik 1_kucuk.mp4"));
    }
}


/// `  Duration: 00:01:02.50, start: ...` → 62.5
pub fn parse_duration(stderr_line: &str) -> Option<f64> {
    let rest = stderr_line.trim_start().strip_prefix("Duration: ")?;
    let t = rest.split(',').next()?.trim();
    let mut parts = t.split(':');
    let h: f64 = parts.next()?.parse().ok()?;
    let m: f64 = parts.next()?.parse().ok()?;
    let sec: f64 = parts.next()?.parse().ok()?;
    Some(h * 3600.0 + m * 60.0 + sec)
}

/// `out_time_us=1500000` → 1500000
pub fn parse_progress_us(stdout_line: &str) -> Option<u64> {
    stdout_line.trim().strip_prefix("out_time_us=")?.parse().ok()
}

/// Pencere kapanınca (program bitince) ffmpeg'in de kapanması için süreci
/// "kapanınca öldür" ayarlı bir Windows iş nesnesine bağlar.
#[cfg(windows)]
fn attach_to_kill_on_exit_job(child: &std::process::Child) {
    use std::os::windows::io::AsRawHandle;
    use std::sync::OnceLock;
    use windows_sys::Win32::System::JobObjects::*;
    static JOB: OnceLock<usize> = OnceLock::new();
    let job = *JOB.get_or_init(|| unsafe {
        let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if job.is_null() {
            return 0;
        }
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            &info as *const _ as *const core::ffi::c_void,
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        );
        job as usize
    });
    if job != 0 {
        unsafe {
            AssignProcessToJobObject(job as _, child.as_raw_handle() as _);
        }
    }
}

/// ffmpeg'in stderr çıktısını sonuna kadar okur, ilk geçerli süreyi `duration`a yazar
/// ve hata mesajı için son satırları döndürür.
pub fn scan_stderr(stderr: impl std::io::Read, duration: &std::sync::Mutex<Option<f64>>) -> String {
    let mut tail: std::collections::VecDeque<String> = std::collections::VecDeque::new();
    use std::io::{BufRead, BufReader};
    // Türkçe olmayan (UTF-8 dışı) baytlarda durmamak için kayıplı çeviri:
    // okumayı bırakırsak ffmpeg dolu boruda takılıp kalır.
    let mut reader = BufReader::new(stderr);
    let mut buf = Vec::new();
    while matches!(reader.read_until(b'\n', &mut buf), Ok(n) if n > 0) {
        let line = String::from_utf8_lossy(&buf).into_owned();
        if tail.len() == 30 {
            tail.pop_front();
        }
        tail.push_back(line.clone());
        if let Some(d) = parse_duration(&line) {
            let mut g = duration.lock().unwrap();
            if g.is_none() && d > 0.0 {
                *g = Some(d);
            }
        }
        buf.clear();
    }
    tail.into_iter().collect()
}

/// Video işleminin sonucu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VideoOutcome {
    /// Küçültüldü; `note` varsa kullanıcıya gösterilecek ek bilgi (ör. çözünürlük düşürüldü).
    Done { note: Option<String> },
    /// Dosya zaten hedef boyuttan küçük; işlenmedi.
    AlreadySmall,
}

pub const ALREADY_SMALL_MSG: &str = "Already smaller than the target";

/// ffmpeg komutu; Windows'ta siyah konsol penceresi açmadan çalışır.
pub fn ffmpeg_command(ffmpeg: &Path) -> std::process::Command {
    #[allow(unused_mut)]
    let mut cmd = std::process::Command::new(ffmpeg);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    cmd
}

/// Videoyu ffmpeg ile küçültür. `on_progress` 0.0–1.0 arası değer alır.
/// Başarısız olursa yarım kalan çıktı dosyası silinir.
pub fn shrink_video(
    ffmpeg: &Path,
    preset: Preset,
    input: &Path,
    output: &Path,
    cancel: &std::sync::atomic::AtomicBool,
    on_progress: &mut dyn FnMut(f32),
) -> Result<VideoOutcome, String> {
    let (settings, note) = match preset {
        Preset::Custom { resolution, target_bytes: Some(target) } => {
            let size = std::fs::metadata(input).map(|m| m.len()).unwrap_or(0);
            if size <= target {
                return Ok(VideoOutcome::AlreadySmall);
            }
            let (duration, (w, h)) = probe_video(ffmpeg, input)?;
            let plan = crate::target::plan_target(target, duration, w.min(h), resolution.short_max());
            let note = if plan.low_quality {
                Some("Target size is very small for this video; quality may be low".to_string())
            } else {
                plan.lowered_to.map(|p| format!("Lowered to {p}p to fit the target"))
            };
            let settings = EncodeSettings {
                short_max: plan.short_max,
                rate: Rate::Bitrate(plan.video_kbps),
                audio_kbps: plan.audio_kbps,
            };
            (settings, note)
        }
        _ => (preset.base_settings(), None),
    };
    run_encode(ffmpeg, &settings, input, output, cancel, on_progress)?;
    Ok(VideoOutcome::Done { note })
}

/// Videonun süresini (sn) ve görüntü boyutunu `ffmpeg -i` çıktısından okur.
pub fn probe_video(ffmpeg: &Path, input: &Path) -> Result<(f64, (u32, u32)), String> {
    let out = ffmpeg_command(ffmpeg)
        .arg("-hide_banner")
        .arg("-i")
        .arg(input)
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|_| "Couldn't start the video tool".to_string())?;
    let text = String::from_utf8_lossy(&out.stderr);
    let duration = text.lines().find_map(parse_duration);
    let size = text.lines().find_map(crate::target::parse_video_size);
    match (duration, size) {
        (Some(d), Some(s)) if d > 0.0 => Ok((d, s)),
        _ => Err(crate::errors::VIDEO_CORRUPT.into()),
    }
}

fn run_encode(
    ffmpeg: &Path,
    settings: &EncodeSettings,
    input: &Path,
    output: &Path,
    cancel: &std::sync::atomic::AtomicBool,
    on_progress: &mut dyn FnMut(f32),
) -> Result<(), String> {
    use std::io::{BufRead, BufReader};
    use std::process::Stdio;
    use std::sync::{Arc, Mutex};

    let mut cmd = ffmpeg_command(ffmpeg);
    cmd.args(encode_args(settings, input, output))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd
        .spawn()
        .map_err(|_| "Couldn't start the video tool".to_string())?;

    #[cfg(windows)]
    attach_to_kill_on_exit_job(&child);

    let duration = Arc::new(Mutex::new(None::<f64>));
    let stderr = child.stderr.take().expect("stderr");
    let dur2 = Arc::clone(&duration);
    let err_thread = std::thread::spawn(move || scan_stderr(stderr, &dur2));

    let stdout = child.stdout.take().expect("stdout");
    let mut cancelled = false;
    for line in BufReader::new(stdout).lines().map_while(Result::ok) {
        if cancel.load(std::sync::atomic::Ordering::Relaxed) {
            cancelled = true;
            let _ = child.kill();
            break;
        }
        if let Some(us) = parse_progress_us(&line) {
            if let Some(d) = *duration.lock().unwrap() {
                on_progress((us as f64 / (d * 1e6)).clamp(0.0, 1.0) as f32);
            }
        } else if line.trim() == "progress=end" {
            on_progress(1.0);
        }
    }
    let status = child.wait().map_err(|_| "The video tool stopped responding".to_string())?;
    let stderr_tail = err_thread.join().unwrap_or_default();

    if cancelled {
        let _ = std::fs::remove_file(output);
        return Err(crate::errors::CANCELLED.into());
    }

    if status.success() && output.exists() {
        Ok(())
    } else {
        let _ = std::fs::remove_file(output);
        Err(crate::errors::ffmpeg_error_message(&stderr_tail))
    }
}

#[cfg(test)]
mod parse_tests {
    use super::*;

    #[test]
    fn duration_is_parsed_from_stderr() {
        assert_eq!(parse_duration("  Duration: 00:01:02.50, start: 0.000000, bitrate: 1 kb/s"), Some(62.5));
        assert_eq!(parse_duration("  Duration: 01:00:00.00, start: 0"), Some(3600.0));
        assert_eq!(parse_duration("  Duration: N/A, bitrate: N/A"), None);
        assert_eq!(parse_duration("Stream #0:0: Video"), None);
    }

    #[test]
    fn stderr_scan_survives_non_utf8_metadata() {
        let data: &[u8] = b"    title           : G\xfcn\xfc\n  Duration: 00:00:10.00, start: 0.000000\n";
        let dur = std::sync::Mutex::new(None);
        scan_stderr(data, &dur);
        assert_eq!(*dur.lock().unwrap(), Some(10.0));
    }

    #[test]
    fn progress_is_parsed_from_stdout() {
        assert_eq!(parse_progress_us("out_time_us=1500000"), Some(1_500_000));
        assert_eq!(parse_progress_us("out_time_us=N/A"), None);
        assert_eq!(parse_progress_us("frame=10"), None);
    }
}
