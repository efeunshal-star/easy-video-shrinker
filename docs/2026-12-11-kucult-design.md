# Küçült: Tasarım (kısa)

## Amaç
Kameranın çektiği 4K video ve fotoğrafları sosyal medyaya yüklemeden önce küçültmek.
Kullananlar bilgisayardan anlamayan hocalar: kurulum, ayar ve teknik terim olmayacak.

## Hedefler
- Windows'ta tek bir `Kucult.exe`. Çift tıklayınca açılır, kurulum yok.
- Tek dosya ya da birden çok dosya küçültme.
- Platform seçimi: **Instagram / TikTok** veya **YouTube**.
- Göze görünür kalite kaybı olmadan büyük boyut düşüşü.

## Hedef dışı
- Kesme, düzenleme, filtre, yazı ekleme.
- Mac / Linux sürümü.
- İnce ayar ekranı (bit hızı, codec vb.).

## Kesinlikle olmaması gerekenler
- Orijinal dosyanın silinmesi ya da üzerine yazılması.
- Siyah komut penceresinin açılıp kapanması, anlaşılmaz hata mesajları.
- Hocanın ayrıca program indirmesinin gerekmesi.

## Yollar (değerlendirilenler)
1. **Saf Rust arayüz (egui) + exe içine gömülü ffmpeg** — SEÇİLDİ. Tek exe, hızlı, sade.
2. Tauri (Rust + web arayüzü) — kullanıcı web arayüzü istemedi; gereksiz karmaşık.
3. ffmpeg'siz saf Rust — video kodlama pratik değil; elendi.

## Nasıl çalışacak
- **Ekran:** Üstte büyük sürükle-bırak alanı. Altında iki büyük düğme:
  "Bir dosya seç" ve "Birden çok dosya seç" (ya da klasör). Sonra platform
  seçimi (Instagram / YouTube), büyük "Küçült" düğmesi, dosya başına ilerleme
  çubuğu, en sonda "Bitti: 2.1 GB → 240 MB" ve "Klasörü aç" düğmesi.
  Tüm yazılar Türkçe. Pencerenin en altında küçük, sade bir satır:
  "Efekan Ünsal tarafından yapılmıştır".
- **Çıktı:** Orijinalin yanına `ad_kucuk.mp4` / `ad_kucuk.jpg`. Aynı ad varsa
  `ad_kucuk_2.mp4`.
- **Video – Instagram/TikTok:** kısa kenar en fazla 1080 px (4K yatay → 1920×1080,
  dikey → 1080×1920), H.264, CRF 20, AAC 128 kbps, yuv420p, faststart.
- **Video – YouTube:** çözünürlük korunur, H.264 CRF 20, AAC 192 kbps.
- **Fotoğraf:** uzun kenar en fazla 2048 px, JPEG kalite 85, doğru yön (EXIF).
- **ffmpeg:** Windows ffmpeg.exe, programın içine gömülür; ilk açılışta geçici
  klasöre çıkarılır. Pencere açmadan çalıştırılır. Tahmini exe boyutu ~100 MB.

## Kararlar (benim önerim, değiştirilebilir)
- egui/eframe arayüz kütüphanesi; Linux'ta Windows için çapraz derleme.
- Dosyalar sırayla işlenir (aynı anda biri), bilgisayar donmasın diye.
- Ekranın kesin görünümü uygulayıcıya bırakıldı; sade, büyük düğmeli, okunaklı.

## Kısıtlar
- Bu ortamda Windows yok: son deneme kullanıcının Windows bilgisayarında yapılacak.
