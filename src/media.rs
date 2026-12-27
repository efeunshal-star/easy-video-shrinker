use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaKind {
    Video,
    Photo,
    Unsupported,
}

const VIDEO_EXTS: &[&str] = &["mp4", "mov", "mkv", "avi", "m4v", "mts", "m2ts"];
const PHOTO_EXTS: &[&str] = &["jpg", "jpeg", "png", "webp"];

pub fn classify(path: &Path) -> MediaKind {
    let ext = match path.extension().and_then(|e| e.to_str()) {
        Some(e) => e.to_ascii_lowercase(),
        None => return MediaKind::Unsupported,
    };
    if VIDEO_EXTS.contains(&ext.as_str()) {
        MediaKind::Video
    } else if PHOTO_EXTS.contains(&ext.as_str()) {
        MediaKind::Photo
    } else {
        MediaKind::Unsupported
    }
}

/// Path next to the original: `name_small.ext`; if taken, `name_small_2.ext`, `_3`...
pub fn output_path(input: &Path, kind: MediaKind) -> PathBuf {
    let ext = match kind {
        MediaKind::Photo => "jpg",
        _ => "mp4",
    };
    let stem = input
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "dosya".into());
    let dir = input.parent().unwrap_or_else(|| Path::new(""));
    let mut candidate = dir.join(format!("{stem}_small.{ext}"));
    let mut n = 2;
    while candidate.exists() {
        candidate = dir.join(format!("{stem}_small_{n}.{ext}"));
        n += 1;
    }
    candidate
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_by_extension_case_insensitive() {
        assert_eq!(classify(Path::new("a.MP4")), MediaKind::Video);
        assert_eq!(classify(Path::new("x/y.mts")), MediaKind::Video);
        assert_eq!(classify(Path::new("b.jpeg")), MediaKind::Photo);
        assert_eq!(classify(Path::new("b.PNG")), MediaKind::Photo);
        assert_eq!(classify(Path::new("c.docx")), MediaKind::Unsupported);
        assert_eq!(classify(Path::new("noext")), MediaKind::Unsupported);
    }

    #[test]
    fn output_path_adds_suffix_and_extension() {
        assert_eq!(
            output_path(Path::new("/x/Çekim 1.MOV"), MediaKind::Video),
            PathBuf::from("/x/Çekim 1_small.mp4")
        );
        assert_eq!(
            output_path(Path::new("/x/f.png"), MediaKind::Photo),
            PathBuf::from("/x/f_small.jpg")
        );
    }

    #[test]
    fn output_path_avoids_existing_files() {
        let d = tempfile::tempdir().unwrap();
        let input = d.path().join("v.mp4");
        std::fs::write(d.path().join("v_small.mp4"), b"x").unwrap();
        assert_eq!(output_path(&input, MediaKind::Video), d.path().join("v_small_2.mp4"));
        std::fs::write(d.path().join("v_small_2.mp4"), b"x").unwrap();
        assert_eq!(output_path(&input, MediaKind::Video), d.path().join("v_small_3.mp4"));
    }
}
