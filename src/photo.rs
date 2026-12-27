use std::path::Path;

pub const MAX_PHOTO_SIDE: u32 = 2048;
pub const JPEG_QUALITY: u8 = 85;

use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ImageDecoder, ImageReader};

/// Uzun kenarı en fazla 2048 px olacak şekilde küçültür (büyütmez), EXIF yönünü
/// uygular ve JPEG (kalite 85) olarak kaydeder.
pub fn shrink_photo(input: &Path, output: &Path) -> Result<(), String> {
    const READ_ERR: &str = "Couldn't read the photo (the file may be damaged)";
    let mut decoder = ImageReader::open(input)
        .map_err(|_| "Couldn't open the photo".to_string())?
        .with_guessed_format()
        .map_err(|_| READ_ERR.to_string())?
        .into_decoder()
        .map_err(|_| READ_ERR.to_string())?;
    let orientation = decoder.orientation().ok();
    let mut img = DynamicImage::from_decoder(decoder).map_err(|_| READ_ERR.to_string())?;
    if let Some(o) = orientation {
        img.apply_orientation(o);
    }
    if img.width().max(img.height()) > MAX_PHOTO_SIDE {
        img = img.resize(MAX_PHOTO_SIDE, MAX_PHOTO_SIDE, FilterType::Lanczos3);
    }
    let rgb = img.to_rgb8();
    let write = || -> Result<(), String> {
        use crate::errors::io_error_message;
        let file = std::fs::File::create(output)
            .map_err(|e| io_error_message(&e, "Couldn't write the output file"))?;
        let mut w = std::io::BufWriter::new(file);
        JpegEncoder::new_with_quality(&mut w, JPEG_QUALITY)
            .encode_image(&rgb)
            .map_err(|e| match e {
                image::ImageError::IoError(io) => io_error_message(&io, "Couldn't save the photo"),
                _ => "Couldn't save the photo".to_string(),
            })?;
        use std::io::Write;
        w.flush().map_err(|e| io_error_message(&e, "Couldn't save the photo"))
    };
    write().inspect_err(|_| {
        let _ = std::fs::remove_file(output);
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_png(path: &Path, w: u32, h: u32) {
        image::RgbImage::from_fn(w, h, |x, y| image::Rgb([(x % 256) as u8, (y % 256) as u8, 128]))
            .save(path)
            .unwrap();
    }

    #[test]
    fn large_photo_is_resized_to_2048_long_side() {
        let d = tempfile::tempdir().unwrap();
        let (i, o) = (d.path().join("büyük foto.png"), d.path().join("out.jpg"));
        make_png(&i, 4000, 3000);
        shrink_photo(&i, &o).unwrap();
        let img = image::open(&o).unwrap();
        assert_eq!((img.width(), img.height()), (2048, 1536));
        assert_eq!(image::ImageFormat::from_path(&o).unwrap(), image::ImageFormat::Jpeg);
    }

    #[test]
    fn small_photo_is_not_upscaled() {
        let d = tempfile::tempdir().unwrap();
        let (i, o) = (d.path().join("k.png"), d.path().join("out.jpg"));
        make_png(&i, 800, 600);
        shrink_photo(&i, &o).unwrap();
        let img = image::open(&o).unwrap();
        assert_eq!((img.width(), img.height()), (800, 600));
    }

    #[test]
    fn corrupt_photo_returns_error_without_output() {
        let d = tempfile::tempdir().unwrap();
        let (i, o) = (d.path().join("bozuk.jpg"), d.path().join("out.jpg"));
        std::fs::write(&i, b"bu bir resim degil").unwrap();
        assert!(shrink_photo(&i, &o).is_err());
        assert!(!o.exists());
    }
}
