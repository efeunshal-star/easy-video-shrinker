#![cfg_attr(windows, windows_subsystem = "windows")]

fn options(renderer: eframe::Renderer) -> eframe::NativeOptions {
    eframe::NativeOptions {
        renderer,
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Küçült — Video ve Fotoğraf Küçültücü")
            .with_inner_size([760.0, 720.0])
            .with_min_inner_size([620.0, 560.0])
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

fn main() -> eframe::Result {
    // Önce modern çizici (DirectX/Vulkan); açılamazsa eski bilgisayarlar için OpenGL.
    match run(eframe::Renderer::Wgpu) {
        Ok(()) => Ok(()),
        Err(_) => run(eframe::Renderer::Glow),
    }
}
