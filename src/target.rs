//! "Özel ayar": çözünürlük seçimi ve hedef boyuta göre bit hızı hesabı.

/// Kısa kenar üst sınırı olarak çözünürlük seçimi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resolution {
    Original,
    P1080,
    P720,
    P480,
}

impl Resolution {
    /// Kısa kenar üst sınırı (piksel); `Original` için sınır yok.
    pub fn short_max(self) -> Option<u32> {
        match self {
            Resolution::Original => None,
            Resolution::P1080 => Some(1080),
            Resolution::P720 => Some(720),
            Resolution::P480 => Some(480),
        }
    }
}

/// Otomatik düşürme basamakları (kısa kenar) ve her biri için asgari video bit hızı (kbps).
pub const STEPS: [(u32, u32); 6] = [(2160, 8000), (1440, 5000), (1080, 2500), (720, 1200), (480, 600), (360, 350)];

/// Hedef boyut için kodlama planı.
#[derive(Debug, Clone, PartialEq)]
pub struct TargetPlan {
    pub video_kbps: u32,
    pub audio_kbps: u32,
    /// Uygulanacak kısa kenar sınırı (None = orijinal).
    pub short_max: Option<u32>,
    /// Çözünürlük kendiliğinden düşürüldüyse yeni kısa kenar.
    pub lowered_to: Option<u32>,
    /// En düşük basamakta bile bit hızı yetersiz.
    pub low_quality: bool,
}

/// `target_bytes` boyuta sığacak planı hesaplar.
/// `source_short`: kaynağın kısa kenarı; `requested`: kullanıcının seçtiği sınır.
pub fn plan_target(target_bytes: u64, duration_s: f64, source_short: u32, requested: Option<u32>) -> TargetPlan {
    // Hedefin %95'i: sonuç genelde hedefin altında kalsın.
    let total_kbps = target_bytes as f64 * 8.0 * 0.95 / duration_s.max(0.1) / 1000.0;
    let audio_kbps = if total_kbps < 400.0 { 64 } else { 128 };
    let video_kbps = (total_kbps - audio_kbps as f64).max(50.0) as u32;

    let effective = requested.map_or(source_short, |r| r.min(source_short));
    let start = STEPS.iter().position(|&(short, _)| short <= effective);
    let (short_max, lowered_to, low_quality) = match start {
        Some(start) => {
            let mut i = start;
            while video_kbps < STEPS[i].1 && i + 1 < STEPS.len() {
                i += 1;
            }
            let lowered = (i > start).then_some(STEPS[i].0);
            (lowered.or(requested), lowered, video_kbps < STEPS[i].1)
        }
        // Kaynak en küçük basamaktan da küçük: düşürecek yer yok.
        None => (requested, None, video_kbps < STEPS[STEPS.len() - 1].1),
    };
    TargetPlan { video_kbps, audio_kbps, short_max, lowered_to, low_quality }
}

/// `ffmpeg -i` çıktısındaki video satırından boyut: `..., 3840x2160 [SAR ...` → (3840, 2160).
pub fn parse_video_size(stderr_line: &str) -> Option<(u32, u32)> {
    let rest = &stderr_line[stderr_line.find("Video:")?..];
    rest.split(|c: char| c.is_whitespace() || c == ',').find_map(|tok| {
        let (w, h) = tok.split_once('x')?;
        let all_digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        if !all_digits(w) || !all_digits(h) {
            return None;
        }
        let (w, h): (u32, u32) = (w.parse().ok()?, h.parse().ok()?);
        (w >= 16 && h >= 16).then_some((w, h))
    })
}

/// "500", "1,5", "2.5" gibi yazılan boyutu bayta çevirir (`gb` ise GB, değilse MB).
/// Windows Gezgini ve ekrandaki boyutlarla aynı olsun diye 1 MB = 1024×1024 bayt.
pub fn parse_size_input(text: &str, gb: bool) -> Option<u64> {
    let v: f64 = text.trim().replace(',', ".").parse().ok()?;
    if !v.is_finite() || v <= 0.0 {
        return None;
    }
    let unit = if gb { 1024.0 * 1024.0 * 1024.0 } else { 1024.0 * 1024.0 };
    Some((v * unit).round() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MB: u64 = 1_000_000;

    #[test]
    fn resolution_short_sides() {
        assert_eq!(Resolution::Original.short_max(), None);
        assert_eq!(Resolution::P1080.short_max(), Some(1080));
        assert_eq!(Resolution::P720.short_max(), Some(720));
        assert_eq!(Resolution::P480.short_max(), Some(480));
    }

    #[test]
    fn roomy_target_keeps_requested_resolution() {
        // 10 dk, 720p istendi, 500 MB → ~6.2 Mbps: 720p için bol.
        let p = plan_target(500 * MB, 600.0, 2160, Some(720));
        assert_eq!(p.short_max, Some(720));
        assert_eq!(p.lowered_to, None);
        assert!(!p.low_quality);
        assert_eq!(p.audio_kbps, 128);
        // 500e6*8*0.95/600/1000 = 6333 toplam; - 128 ses
        assert!((6150..=6250).contains(&p.video_kbps), "{}", p.video_kbps);
    }

    #[test]
    fn tight_target_lowers_resolution_step_by_step() {
        // 10 dk 4K, orijinal istendi, 500 MB → ~6.2 Mbps < 8000 → 1440p.
        let p = plan_target(500 * MB, 600.0, 2160, None);
        assert_eq!(p.short_max, Some(1440));
        assert_eq!(p.lowered_to, Some(1440));
        assert!(!p.low_quality);
    }

    #[test]
    fn impossible_target_goes_to_lowest_step_and_warns() {
        // 30 dk, 50 MB → ~211 kbps toplam.
        let p = plan_target(50 * MB, 1800.0, 2160, None);
        assert_eq!(p.short_max, Some(360));
        assert_eq!(p.lowered_to, Some(360));
        assert!(p.low_quality);
        assert_eq!(p.audio_kbps, 64);
        assert!(p.video_kbps > 0);
    }

    #[test]
    fn small_source_is_judged_by_its_own_size() {
        // 720p kaynak, 1080p istendi; 2 Mbps 720p için yeterli → düşürme yok.
        let p = plan_target(150 * MB, 600.0, 720, Some(1080));
        assert_eq!(p.lowered_to, None);
        assert_eq!(p.short_max, Some(1080));
        assert!(!p.low_quality);
    }

    #[test]
    fn video_size_is_parsed_from_stream_line() {
        let l = "  Stream #0:0[0x1](und): Video: h264 (High) (avc1 / 0x31637661), yuv420p(progressive), 3840x2160 [SAR 1:1 DAR 16:9], 40000 kb/s, 25 fps";
        assert_eq!(parse_video_size(l), Some((3840, 2160)));
        assert_eq!(parse_video_size("  Stream #0:1: Audio: aac, 48000 Hz, stereo"), None);
        assert_eq!(parse_video_size("Duration: 00:00:02.00"), None);
    }

    #[test]
    fn size_input_accepts_turkish_decimal_comma() {
        // Windows Gezgini gibi: 1 MB = 1024×1024, 1 GB = 1024³ bayt.
        const MIB: u64 = 1024 * 1024;
        const GIB: u64 = 1024 * MIB;
        assert_eq!(parse_size_input("500", false), Some(500 * MIB));
        assert_eq!(parse_size_input(" 1,5 ", true), Some(GIB * 3 / 2));
        assert_eq!(parse_size_input("2.5", true), Some(GIB * 5 / 2));
        assert_eq!(parse_size_input("", false), None);
        assert_eq!(parse_size_input("abc", false), None);
        assert_eq!(parse_size_input("0", false), None);
        assert_eq!(parse_size_input("-3", false), None);
    }
}
