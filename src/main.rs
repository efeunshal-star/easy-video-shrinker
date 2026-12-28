#![cfg_attr(windows, windows_subsystem = "windows")]

fn options(renderer: eframe::Renderer) -> eframe::NativeOptions {
    eframe::NativeOptions {
        renderer,
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Easy Video Shrinker")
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
        "Easy Video Shrinker",
        options(renderer),
        Box::new(|cc| Ok(Box::new(easy_video_shrinker::ui::App::new(cc)))),
    )
}

/// `EasyVideoShrinker.exe --self-test [sonuç-dosyası]`: pencere açmadan uçtan uca deneme yapar,
/// sonucu dosyaya yazar; başarılıysa 0, değilse 1 ile çıkar.
fn self_test(report: std::path::PathBuf) -> ! {
    let work = std::env::temp_dir().join(format!("easy-video-shrinker-selftest-{}", std::process::id()));
    let result = easy_video_shrinker::ffmpeg_bin::ffmpeg_path()
        .and_then(|ffmpeg| easy_video_shrinker::selftest::run_self_test(&work, &ffmpeg));
    let _ = std::fs::remove_dir_all(&work);
    let (text, code) = match result {
        Ok(summary) => (format!("PASSED\n{summary}"), 0),
        Err(e) => (format!("FAILED\n{e}\n"), 1),
    };
    let _ = std::fs::write(&report, &text);
    print!("{text}");
    std::process::exit(code);
}

fn main() -> eframe::Result {
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    if args.first().is_some_and(|a| a == "--self-test") {
        let report = args.get(1).map(Into::into).unwrap_or_else(|| "easy-video-shrinker-selftest.txt".into());
        self_test(report);
    }
    // Önce modern çizici (DirectX/Vulkan); açılamazsa eski bilgisayarlar için OpenGL.
    match run(eframe::Renderer::Wgpu) {
        Ok(()) => Ok(()),
        Err(_) => run(eframe::Renderer::Glow),
    }
}
