#![cfg_attr(windows, windows_subsystem = "windows")]

fn options(renderer: eframe::Renderer) -> eframe::NativeOptions {
    eframe::NativeOptions {
        renderer,
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Küçült — Video ve Fotoğraf Küçültücü")
            .with_inner_size([780.0, 800.0])
            .with_min_inner_size([680.0, 620.0])
            .with_drag_and_drop(true)
            .with_icon(window_icon()),
        ..Default::default()
    }
}

fn window_icon() -> eframe::egui::IconData {
    eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")).unwrap_or_default()
}

fn run(renderer: eframe::Renderer) -> eframe::Result {
    eframe::run_native(
        "Küçült",
        options(renderer),
        Box::new(|cc| Ok(Box::new(kucult::ui::App::new(cc)))),
    )
}

/// `Kucult.exe --self-test [sonuç-dosyası]`: pencere açmadan uçtan uca deneme yapar,
/// sonucu dosyaya yazar; başarılıysa 0, değilse 1 ile çıkar.
fn self_test(report: std::path::PathBuf) -> ! {
    let work = std::env::temp_dir().join(format!("kucult-selftest-{}", std::process::id()));
    let result = kucult::ffmpeg_bin::ffmpeg_path()
        .and_then(|ffmpeg| kucult::selftest::run_self_test(&work, &ffmpeg));
    let _ = std::fs::remove_dir_all(&work);
    let (text, code) = match result {
        Ok(summary) => (format!("BAŞARILI\n{summary}"), 0),
        Err(e) => (format!("BAŞARISIZ\n{e}\n"), 1),
    };
    let _ = std::fs::write(&report, &text);
    print!("{text}");
    std::process::exit(code);
}

fn main() -> eframe::Result {
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    if args.first().is_some_and(|a| a == "--self-test") {
        let report = args.get(1).map(Into::into).unwrap_or_else(|| "kucult-selftest.txt".into());
        self_test(report);
    }
    // Önce modern çizici (DirectX/Vulkan); açılamazsa eski bilgisayarlar için OpenGL.
    match run(eframe::Renderer::Wgpu) {
        Ok(()) => Ok(()),
        Err(_) => run(eframe::Renderer::Glow),
    }
}
