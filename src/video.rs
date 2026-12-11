use std::ffi::OsString;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    Instagram,
    YouTube,
}

/// Kısa kenar en fazla 1080, büyütme yok, boyutlar çift.
pub const SCALE_1080: &str =
    "scale='if(gt(iw,ih),-2,min(1080,iw))':'if(gt(iw,ih),min(1080,ih),-2)'";

pub fn ffmpeg_args(preset: Preset, input: &Path, output: &Path) -> Vec<OsString> {
    let mut a: Vec<OsString> = ["-hide_banner", "-nostdin", "-y", "-i"]
        .iter()
        .map(OsString::from)
        .collect();
    a.push(input.as_os_str().to_owned());
    if preset == Preset::Instagram {
        a.push("-vf".into());
        a.push(SCALE_1080.into());
    }
    let audio = match preset {
        Preset::Instagram => "128k",
        Preset::YouTube => "192k",
    };
    for s in [
        "-c:v", "libx264", "-preset", "medium", "-crf", "20", "-pix_fmt", "yuv420p",
        "-c:a", "aac", "-b:a", audio, "-movflags", "+faststart",
        "-progress", "pipe:1", "-nostats",
    ] {
        a.push(s.into());
    }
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
