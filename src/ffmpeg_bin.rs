use std::path::PathBuf;

/// Kullanılacak ffmpeg programının yolu.
/// Windows'ta exe içine gömülü ffmpeg.exe geçici klasöre çıkarılır.
#[cfg(windows)]
pub fn ffmpeg_path() -> Result<PathBuf, String> {
    static FFMPEG: &[u8] = include_bytes!("../vendor/ffmpeg.exe");
    let dir = std::env::temp_dir().join(format!("kucult-{}", FFMPEG.len()));
    let exe = dir.join("ffmpeg.exe");
    let ok = std::fs::metadata(&exe).map(|m| m.len() == FFMPEG.len() as u64).unwrap_or(false);
    if !ok {
        std::fs::create_dir_all(&dir).map_err(|_| "Geçici klasör oluşturulamadı".to_string())?;
        let tmp = dir.join(format!("ffmpeg-{}.tmp", std::process::id()));
        std::fs::write(&tmp, FFMPEG).map_err(|_| "Video aracı hazırlanamadı".to_string())?;
        if std::fs::rename(&tmp, &exe).is_err() {
            let _ = std::fs::remove_file(&tmp);
            if !exe.exists() {
                return Err("Video aracı hazırlanamadı".into());
            }
        }
    }
    Ok(exe)
}

#[cfg(not(windows))]
pub fn ffmpeg_path() -> Result<PathBuf, String> {
    Ok(PathBuf::from("ffmpeg"))
}
