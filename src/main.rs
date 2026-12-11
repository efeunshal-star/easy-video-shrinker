#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Küçült — Video ve Fotoğraf Küçültücü")
            .with_inner_size([760.0, 720.0])
            .with_min_inner_size([620.0, 560.0])
            .with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native("Küçült", options, Box::new(|cc| Ok(Box::new(kucult::ui::App::new(cc)))))
}
