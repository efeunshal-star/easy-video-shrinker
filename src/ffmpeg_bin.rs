use std::path::{Path, PathBuf};

/// zstd ile sıkıştırılmış programı `dir/name` olarak açar ve yolunu döndürür.
/// Dosya zaten tamsa yeniden yazmaz. Yarım dosya kalmaması için önce geçici
/// dosyaya yazar, sonra yeniden adlandırır.
pub fn unpack_binary(compressed: &[u8], dir: &Path, name: &str) -> Result<PathBuf, String> {
    const ERR: &str = "Couldn't prepare the video tool";
    let target = dir.join(name);
    if target.is_file() {
        return Ok(target);
    }
    std::fs::create_dir_all(dir).map_err(|_| ERR.to_string())?;
    let tmp = dir.join(format!("{name}.{}.tmp", std::process::id()));
    let write = || -> std::io::Result<()> {
        let mut decoder = ruzstd::decoding::StreamingDecoder::new(compressed)
            .map_err(|e| std::io::Error::other(e.to_string()))?;
        let mut out = std::io::BufWriter::new(std::fs::File::create(&tmp)?);
        std::io::copy(&mut decoder, &mut out)?;
        use std::io::Write;
        out.flush()
    };
    if write().is_err() {
        let _ = std::fs::remove_file(&tmp);
        return Err(ERR.into());
    }
    if std::fs::rename(&tmp, &target).is_err() {
        let _ = std::fs::remove_file(&tmp);
        // Başka bir pencere aynı anda açmış olabilir.
        if !target.is_file() {
            return Err(ERR.into());
        }
    }
    Ok(target)
}

/// Kullanılacak ffmpeg programının yolu.
/// Windows'ta exe içine gömülü (zstd ile sıkıştırılmış) ffmpeg.exe geçici klasöre açılır.
#[cfg(windows)]
pub fn ffmpeg_path() -> Result<PathBuf, String> {
    static FFMPEG_ZST: &[u8] = include_bytes!("../vendor/ffmpeg.exe.zst");
    let dir = std::env::temp_dir().join(format!("easy-video-shrinker-{}", FFMPEG_ZST.len()));
    unpack_binary(FFMPEG_ZST, &dir, "ffmpeg.exe")
}

#[cfg(not(windows))]
pub fn ffmpeg_path() -> Result<PathBuf, String> {
    Ok(PathBuf::from("ffmpeg"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ruzstd::encoding::{compress_to_vec, CompressionLevel};

    #[test]
    fn unpacks_compressed_binary() {
        let d = tempfile::tempdir().unwrap();
        let data: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
        let zst = compress_to_vec(&data[..], CompressionLevel::Fastest);
        let p = unpack_binary(&zst, &d.path().join("easy-video-shrinker-x"), "ffmpeg.exe").unwrap();
        assert_eq!(p, d.path().join("easy-video-shrinker-x").join("ffmpeg.exe"));
        assert_eq!(std::fs::read(&p).unwrap(), data);
    }

    #[test]
    fn existing_binary_is_reused() {
        let d = tempfile::tempdir().unwrap();
        let zst = compress_to_vec(&b"gercek program"[..], CompressionLevel::Fastest);
        let p = unpack_binary(&zst, d.path(), "ffmpeg.exe").unwrap();
        let before = std::fs::metadata(&p).unwrap().modified().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        unpack_binary(&zst, d.path(), "ffmpeg.exe").unwrap();
        assert_eq!(std::fs::metadata(&p).unwrap().modified().unwrap(), before);
    }

    #[test]
    fn corrupt_data_is_an_error_and_leaves_nothing() {
        let d = tempfile::tempdir().unwrap();
        assert!(unpack_binary(b"bozuk veri", d.path(), "ffmpeg.exe").is_err());
        assert_eq!(std::fs::read_dir(d.path()).unwrap().count(), 0);
    }
}
