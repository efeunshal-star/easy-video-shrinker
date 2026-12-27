//! `Kucult.exe --self-test`: Windows'ta gerçek ffmpeg ile uçtan uca deneme.
//! Otomatik derlemede (GitHub Actions) exe'nin Windows'ta çalıştığını doğrular.

use std::path::Path;

/// `work_dir` içinde Türkçe adlı bir klasörde örnek video ve fotoğraf üretip küçültür.
/// Başarılıysa kısa bir özet döndürür.
pub fn run_self_test(work_dir: &Path, ffmpeg: &Path) -> Result<String, String> {
    use crate::media::{output_path, MediaKind};
    use crate::video::{ffmpeg_command, shrink_video, Preset};
    use std::process::Stdio;
    use std::sync::atomic::AtomicBool;

    let dir = work_dir.join("Küçült testi şenlik");
    std::fs::create_dir_all(&dir).map_err(|e| format!("klasör oluşturulamadı: {e}"))?;

    // 1) 4K örnek video üret ve Instagram ayarıyla küçült.
    let video = dir.join("Çekim Günü 1.mp4");
    let status = ffmpeg_command(ffmpeg)
        .args(["-hide_banner", "-loglevel", "error", "-y", "-f", "lavfi", "-i",
               "testsrc=size=3840x2160:rate=25:duration=2", "-f", "lavfi", "-i", "sine=duration=2",
               "-c:v", "libx264", "-preset", "ultrafast", "-b:v", "40M", "-c:a", "aac", "-shortest"])
        .arg(&video)
        .stdin(Stdio::null())
        .status()
        .map_err(|e| format!("ffmpeg başlatılamadı: {e}"))?;
    if !status.success() {
        return Err("örnek video üretilemedi".into());
    }
    let video_out = output_path(&video, MediaKind::Video);
    let mut last = 0.0f32;
    shrink_video(ffmpeg, Preset::Instagram, &video, &video_out, &AtomicBool::new(false), &mut |f| last = f)?;
    let (vin, vout) = (size(&video), size(&video_out));
    if vout == 0 || vout >= vin {
        return Err(format!("video küçülmedi: {vin} → {vout} bayt"));
    }
    let probe = ffmpeg_command(ffmpeg)
        .arg("-hide_banner")
        .arg("-i")
        .arg(&video_out)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("ffmpeg başlatılamadı: {e}"))?;
    if !String::from_utf8_lossy(&probe.stderr).contains("1920x1080") {
        return Err("video 1920x1080 olmadı".into());
    }

    // 2) Özel ayar: hedef boyut (videonun yarısı) ve 720p.
    let target = vin / 2;
    let target_out = dir.join("Çekim Günü 1_hedef.mp4");
    let preset = Preset::Custom { resolution: crate::target::Resolution::P720, target_bytes: Some(target) };
    shrink_video(ffmpeg, preset, &video, &target_out, &AtomicBool::new(false), &mut |_| {})?;
    let tout = size(&target_out);
    if tout == 0 || tout > target {
        return Err(format!("hedef boyut tutmadı: hedef {target}, sonuç {tout} bayt"));
    }

    // 3) Büyük fotoğraf üret ve küçült.
    let photo = dir.join("şenlik fotoğrafı.png");
    image::RgbImage::from_fn(4000, 3000, |x, y| image::Rgb([(x % 256) as u8, (y % 256) as u8, 90]))
        .save(&photo)
        .map_err(|e| format!("örnek fotoğraf yazılamadı: {e}"))?;
    let photo_out = output_path(&photo, MediaKind::Photo);
    crate::photo::shrink_photo(&photo, &photo_out)?;
    let img = image::open(&photo_out).map_err(|e| format!("küçük fotoğraf okunamadı: {e}"))?;
    if (img.width(), img.height()) != (2048, 1536) {
        return Err(format!("fotoğraf boyutu yanlış: {}x{}", img.width(), img.height()));
    }

    Ok(format!(
        "video: {vin} → {vout} bayt (1920x1080, ilerleme {:.0}%)\nhedef boyut: {target} bayt hedef → {tout} bayt (720p)\nfotoğraf: 4000x3000 → 2048x1536\n",
        last * 100.0
    ))
}

fn size(p: &Path) -> u64 {
    std::fs::metadata(p).map(|m| m.len()).unwrap_or(0)
}
