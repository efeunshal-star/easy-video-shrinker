# Küçült — Video ve Fotoğraf Küçültücü

Kameranın çektiği 4K video ve fotoğrafları sosyal medyaya yüklemeden önce
küçülten basit bir Windows programı. Kurulum gerekmez: `Kucult.exe` dosyasına
çift tıklamak yeterli.

## İndirme

**[Kucult.exe'yi indir](https://github.com/efeunshal-star/kucult/releases/latest/download/Kucult.exe)**
(her zaman en son sürüm). Önceki sürümler: [Releases](https://github.com/efeunshal-star/kucult/releases).

İlk açılışta Windows "bilgisayarınızı korudu" uyarısı verebilir:
**Ek bilgi → Yine de çalıştır** deyin.

## Kullanım

1. `Kucult.exe`'yi açın.
2. Video veya fotoğrafları pencereye sürükleyin ya da
   **Bir dosya seç** / **Birden çok dosya seç** düğmelerini kullanın.
   (Dosyaları doğrudan `Kucult.exe` simgesinin üzerine de bırakabilirsiniz.)
3. Nerede paylaşacağınızı seçin:
   - **Instagram / TikTok** — 1080p, en küçük boyut
   - **YouTube** — 4K korunur, sadece daha verimli sıkıştırılır
   - **Özel ayar** — çözünürlüğü siz seçersiniz (Orijinal / 1080p / 720p / 480p).
     İsterseniz **hedef boyut** da yazın (ör. 500 MB): video o boyuta yakın
     küçültülür. Hedef çok küçükse çözünürlük kendiliğinden düşürülür ve
     uyarı gösterilir; dosya zaten hedeften küçükse dokunulmaz.
4. **Küçült** düğmesine basın. Vazgeçerseniz **Durdur**'a basın; yarım kalan
   dosya silinir, **Devam et** ile kaldığı yerden sürer.

Küçültülen dosya orijinalin yanına `ad_kucuk.mp4` / `ad_kucuk.jpg` adıyla
kaydedilir. **Orijinal dosyaya dokunulmaz.**

Bir sorun olursa dosyanın yanında Türkçe bir açıklama çıkar (örneğin
"Diskte yer kalmadı" veya "Bu klasöre kaydedilemiyor").

Desteklenen dosyalar: mp4, mov, mkv, avi, m4v, mts, m2ts, jpg, jpeg, png, webp.

## Geliştirici notları

- Linux'ta test: `cargo test` (sistemde `ffmpeg` ve `ffprobe` gerekir).
- Otomatik derleme: `main` dalına her gönderimde GitHub Actions exe'yi derler,
  bir Windows makinesinde `Kucult.exe --self-test` ile dener ve yeni bir sürüm
  yayınlar (`.github/workflows/build.yml`).
- Windows exe (elle): `./build-windows.sh` → `dist/Kucult.exe`
  (mingw-w64, `rustup target add x86_64-pc-windows-gnu`, curl, unzip, zstd gerekir).
- Simge: `assets/icon.png` / `assets/icon.ico` (`python3 assets/make_icon.py assets` ile yeniden üretilir).
- ffmpeg (GPL, BtbN derlemesi) zstd ile sıkıştırılıp exe'ye gömülür, ilk
  açılışta `%TEMP%\kucult-…\ffmpeg.exe` olarak çıkarılır. Lisansı
  `dist/FFMPEG-LICENSE.txt` dosyasındadır.

Efekan Ünsal tarafından yapılmıştır.
