# Özel ayar: çözünürlük ve hedef boyut (kısa tasarım)

Onay: kullanıcı 2026-12-27'de bu tasarımı onayladı.

## Amaç
Instagram/TikTok ve YouTube düğmelerinin yanına üçüncü bir **"Özel ayar"** seçeneği:
- **Çözünürlük:** Orijinal / 1080p / 720p / 480p (kısa kenar üst sınırı; büyütme yok).
- **Hedef boyut (isteğe bağlı):** "500 MB" gibi; her video için ayrı uygulanır.

## Kurallar
- Hedef boyutta tek geçişli ortalama bit hızı (iki geçiş yok — eski PC'lerde çok yavaş).
  Hedefin %95'i hedeflenir ki sonuç genelde hedefin altında kalsın.
- Bit hızı çözünürlük için çok düşükse çözünürlük kendiliğinden bir basamak düşürülür
  (2160 → 1440 → 1080 → 720 → 480 → 360). En altta bile yetmiyorsa "kalite düşük olabilir" uyarısı.
- Dosya zaten hedeften küçükse işlenmez: "Dosya zaten bu boyuttan küçük" (gri, hata değil).
- Fotoğraflar etkilenmez.
- Instagram/TikTok ve YouTube ayarları değişmez.

## Benim kararlarım
- Asgari video bit hızları (kbps, kısa kenara göre): 2160: 8000, 1440: 5000, 1080: 2500,
  720: 1200, 480: 600, 360: 350.
- Ses: 128 kbps; toplam bit hızı 400 kbps'den azsa 64 kbps.
- `-b:v`, `-maxrate` = 1.5×, `-bufsize` = 2× (x264, preset medium).
- MB/GB, Windows Gezgini ve ekrandaki boyutlarla aynı: 1 MB = 1024×1024 bayt.
- Video süresi ve boyutu işlemeden önce `ffmpeg -i` çıktısından okunur.
