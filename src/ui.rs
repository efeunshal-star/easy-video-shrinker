use crate::media::{classify, MediaKind};
use crate::target::{parse_size_input, Resolution};
use crate::video::Preset;
use crate::worker::{self, Event};
use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke, Vec2};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::Arc;

/// Bayt sayısını okunur hale getirir: 1536 → "1.5 KB".
pub fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut v = bytes as f64 / 1024.0;
    let mut u = 0;
    while v >= 1024.0 && u < UNITS.len() - 1 {
        v /= 1024.0;
        u += 1;
    }
    if v < 10.0 {
        format!("{v:.1} {}", UNITS[u])
    } else {
        format!("{v:.0} {}", UNITS[u])
    }
}

const ACCENT: Color32 = Color32::from_rgb(37, 99, 235);
const GREEN: Color32 = Color32::from_rgb(22, 140, 70);
const RED: Color32 = Color32::from_rgb(200, 40, 40);
const MUTED: Color32 = Color32::from_rgb(110, 110, 120);

enum Status {
    Waiting,
    Working(f32),
    Done { out: PathBuf, after: u64, note: Option<String> },
    Failed(String),
    /// İşlenmedi ama hata değil (ör. zaten küçük).
    Skipped(String),
}

struct Item {
    path: PathBuf,
    size: u64,
    status: Status,
}

pub struct App {
    items: Vec<Item>,
    mode: Mode,
    form: CustomForm,
    rx: Option<Receiver<Event>>,
    finished: bool,
    /// Çalışan işin dosya sırası → listedeki sıra.
    job_map: Vec<usize>,
    cancel: Arc<AtomicBool>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let ctx = &cc.egui_ctx;
        ctx.set_visuals(egui::Visuals::light());
        ctx.all_styles_mut(|style| {
            use egui::{FontId, TextStyle};
            style.text_styles.insert(TextStyle::Body, FontId::proportional(18.0));
            style.text_styles.insert(TextStyle::Button, FontId::proportional(18.0));
            style.text_styles.insert(TextStyle::Heading, FontId::proportional(26.0));
            style.text_styles.insert(TextStyle::Small, FontId::proportional(13.0));
            style.spacing.button_padding = Vec2::new(16.0, 10.0);
            style.spacing.item_spacing = Vec2::new(10.0, 10.0);
        });
        let mut app = Self {
            items: Vec::new(),
            mode: Mode::Instagram,
            form: CustomForm {
                resolution: Resolution::P1080,
                target_on: false,
                target_text: String::new(),
                target_gb: false,
            },
            rx: None,
            finished: false,
            job_map: Vec::new(),
            cancel: Arc::new(AtomicBool::new(false)),
        };
        // Dosyalar exe simgesinin üzerine bırakılırsa listeye eklenir.
        app.add_paths(std::env::args_os().skip(1).map(PathBuf::from).collect());
        app
    }

    fn running(&self) -> bool {
        self.rx.is_some()
    }

    fn add_paths(&mut self, paths: Vec<PathBuf>) {
        if self.running() {
            return;
        }
        if self.finished {
            // Bitmiş dosyaları temizle; durdurulup bekleyenler kalsın.
            self.items.retain(|i| matches!(i.status, Status::Waiting));
            self.finished = false;
        }
        for p in paths {
            let files: Vec<PathBuf> = if p.is_dir() {
                let mut v: Vec<PathBuf> = std::fs::read_dir(&p)
                    .map(|rd| rd.filter_map(|e| e.ok().map(|e| e.path())).collect())
                    .unwrap_or_default();
                v.retain(|f| {
                    f.is_file()
                        && classify(f) != MediaKind::Unsupported
                        && !f.file_stem().is_some_and(|s| s.to_string_lossy().contains("_kucuk"))
                });
                v.sort();
                v
            } else {
                vec![p]
            };
            for f in files {
                if self.items.iter().any(|i| i.path == f) {
                    continue;
                }
                let size = std::fs::metadata(&f).map(|m| m.len()).unwrap_or(0);
                let status = if classify(&f) == MediaKind::Unsupported {
                    Status::Failed(worker::UNSUPPORTED_MSG.into())
                } else {
                    Status::Waiting
                };
                self.items.push(Item { path: f, size, status });
            }
        }
    }

    fn start(&mut self) {
        let Ok(preset) = build_preset(self.mode, &self.form) else { return };
        self.job_map = pending_indices(&self.items);
        let files = self.job_map.iter().map(|&n| self.items[n].path.clone()).collect();
        self.cancel = Arc::new(AtomicBool::new(false));
        self.rx = Some(worker::spawn(files, preset, Arc::clone(&self.cancel)));
        self.finished = false;
    }

    fn stop(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    fn stopping(&self) -> bool {
        self.running() && self.cancel.load(Ordering::Relaxed)
    }

    fn poll(&mut self) {
        let Some(rx) = &self.rx else { return };
        let mut all_done = false;
        while let Ok(ev) = rx.try_recv() {
            let map = &self.job_map;
            let at = |idx: usize| map[idx];
            match ev {
                Event::Started { idx } => self.items[at(idx)].status = Status::Working(0.0),
                Event::Progress { idx, frac } => self.items[at(idx)].status = Status::Working(frac),
                Event::Done { idx, out, after, note, .. } => {
                    self.items[at(idx)].status = Status::Done { out, after, note }
                }
                Event::Skipped { idx, msg } => self.items[at(idx)].status = Status::Skipped(msg),
                Event::Failed { idx, msg } => self.items[at(idx)].status = Status::Failed(msg),
                Event::Cancelled { idx } => self.items[at(idx)].status = Status::Waiting,
                Event::AllDone => all_done = true,
            }
        }
        if all_done {
            self.rx = None;
            self.finished = true;
        }
    }

    fn summary(&self) -> Option<(u64, u64, usize, usize, usize)> {
        if !self.finished {
            return None;
        }
        let (mut before, mut after, mut ok, mut fail, mut skipped) = (0, 0, 0, 0, 0);
        for it in &self.items {
            match &it.status {
                Status::Done { after: a, .. } => {
                    before += it.size;
                    after += a;
                    ok += 1;
                }
                Status::Failed(_) => fail += 1,
                Status::Skipped(_) => skipped += 1,
                _ => {}
            }
        }
        Some((before, after, ok, fail, skipped))
    }

    fn first_output(&self) -> Option<&Path> {
        self.items.iter().find_map(|i| match &i.status {
            Status::Done { out, .. } => Some(out.as_path()),
            _ => None,
        })
    }
}

/// Küçültülmeyi bekleyen dosya var mı? ("Küçült" düğmesi buna göre açılır.)
/// Ekrandaki üç seçenek.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Instagram,
    YouTube,
    Custom,
}

/// "Özel ayar" alanları.
#[derive(Debug, Clone, PartialEq)]
struct CustomForm {
    resolution: Resolution,
    target_on: bool,
    target_text: String,
    target_gb: bool,
}

pub const BAD_SIZE_MSG: &str = "Geçerli bir boyut yazın (ör. 500)";

/// Ekrandaki seçimlerden kodlama ayarını üretir; boyut yanlış yazıldıysa Türkçe hata.
fn build_preset(mode: Mode, form: &CustomForm) -> Result<Preset, String> {
    match mode {
        Mode::Instagram => Ok(Preset::Instagram),
        Mode::YouTube => Ok(Preset::YouTube),
        Mode::Custom => {
            let target_bytes = if form.target_on {
                Some(parse_size_input(&form.target_text, form.target_gb).ok_or(BAD_SIZE_MSG)?)
            } else {
                None
            };
            Ok(Preset::Custom { resolution: form.resolution, target_bytes })
        }
    }
}

fn has_pending(items: &[Item]) -> bool {
    !pending_indices(items).is_empty()
}

/// Küçültülecek (bekleyen) dosyaların sıra numaraları.
fn pending_indices(items: &[Item]) -> Vec<usize> {
    items
        .iter()
        .enumerate()
        .filter(|(_, i)| matches!(i.status, Status::Waiting))
        .map(|(n, _)| n)
        .collect()
}

fn open_folder(file: &Path) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut arg = std::ffi::OsString::from("/select,\"");
        arg.push(file.as_os_str());
        arg.push("\"");
        let _ = std::process::Command::new("explorer").raw_arg(arg).spawn();
    }
    #[cfg(not(windows))]
    {
        if let Some(dir) = file.parent() {
            let _ = std::process::Command::new("xdg-open").arg(dir).spawn();
        }
    }
}

fn big_button(ui: &mut egui::Ui, text: &str, fill: Color32, enabled: bool) -> egui::Response {
    let b = egui::Button::new(RichText::new(text).size(21.0).color(Color32::WHITE).strong())
        .fill(fill)
        .corner_radius(CornerRadius::same(10));
    let w = ui.available_width();
    ui.add_enabled_ui(enabled, |ui| ui.add_sized([w, 52.0], b)).inner
}

fn choice_button(ui: &mut egui::Ui, text: &str, sub: &str, selected: bool, width: f32) -> egui::Response {
    let (fill, fg, stroke) = if selected {
        (ACCENT, Color32::WHITE, Stroke::new(2.0, ACCENT))
    } else {
        (Color32::WHITE, Color32::from_rgb(40, 40, 50), Stroke::new(1.5, Color32::from_rgb(200, 200, 210)))
    };
    let mut job = egui::text::LayoutJob::default();
    RichText::new(text).size(19.0).strong().color(fg).append_to(
        &mut job, ui.style(), egui::FontSelection::Default, egui::Align::Center);
    RichText::new(format!("\n{sub}")).size(14.0).color(fg).append_to(
        &mut job, ui.style(), egui::FontSelection::Default, egui::Align::Center);
    job.halign = egui::Align::Center;
    ui.add(
        egui::Button::new(job)
            .fill(fill)
            .stroke(stroke)
            .corner_radius(CornerRadius::same(10))
            .min_size(Vec2::new(width, 64.0)),
    )
}

impl eframe::App for App {
    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = root.ctx().clone();
        let ctx = &ctx;
        self.poll();
        if self.running() {
            ctx.request_repaint_after(std::time::Duration::from_millis(150));
        }

        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
        if !dropped.is_empty() {
            self.add_paths(dropped);
        }
        let hovering = ctx.input(|i| !i.raw.hovered_files.is_empty());

        egui::Panel::bottom("imza").show_separator_line(false).show(root, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(4.0);
                ui.label(RichText::new("Efekan Ünsal tarafından yapılmıştır").size(13.0).color(MUTED));
                ui.add_space(4.0);
            });
        });

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(Color32::from_rgb(245, 246, 250)).inner_margin(24))
            .show(root, |ui| {
                ui.heading(RichText::new("Video ve Fotoğraf Küçültücü").strong());
                ui.label(RichText::new("Sosyal medyaya yüklemeden önce dosyalarınızı küçültün.").color(MUTED));
                ui.add_space(8.0);

                // Sürükle-bırak alanı
                let running = self.running();
                let w = ui.available_width();
                let drop_fill = if hovering { Color32::from_rgb(225, 235, 255) } else { Color32::WHITE };
                egui::Frame::new()
                    .fill(drop_fill)
                    .stroke(Stroke::new(2.0, if hovering { ACCENT } else { Color32::from_rgb(190, 195, 210) }))
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(18)
                    .show(ui, |ui| {
                        ui.set_width(w - 40.0);
                        ui.vertical_centered(|ui| {
                            ui.label(RichText::new("⬇").size(34.0).color(ACCENT));
                            ui.label(RichText::new("Video ve fotoğrafları buraya sürükleyin").size(20.0).strong());
                            ui.label(RichText::new("ya da aşağıdaki düğmelerle seçin").color(MUTED));
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                let bw = (ui.available_width() - 10.0) / 2.0;
                                let single = ui.add_enabled(!running, egui::Button::new("📄  Bir dosya seç")
                                    .min_size(Vec2::new(bw, 44.0)).corner_radius(CornerRadius::same(8)));
                                let multi = ui.add_enabled(!running, egui::Button::new("📁  Birden çok dosya seç")
                                    .min_size(Vec2::new(bw, 44.0)).corner_radius(CornerRadius::same(8)));
                                let dialog = || rfd::FileDialog::new()
                                    .set_title("Dosya seçin")
                                    .add_filter("Video ve fotoğraf",
                                        &["mp4", "mov", "mkv", "avi", "m4v", "mts", "m2ts", "jpg", "jpeg", "png", "webp",
                                          "MP4", "MOV", "JPG", "JPEG", "PNG"]);
                                if single.clicked() {
                                    if let Some(f) = dialog().pick_file() {
                                        self.add_paths(vec![f]);
                                    }
                                }
                                if multi.clicked() {
                                    if let Some(fs) = dialog().pick_files() {
                                        self.add_paths(fs);
                                    }
                                }
                            });
                        });
                    });

                ui.add_space(10.0);
                ui.label(RichText::new("Nerede paylaşacaksınız?").strong());
                ui.horizontal(|ui| {
                    let bw = (ui.available_width() - 20.0) / 3.0;
                    ui.add_enabled_ui(!running, |ui| {
                        if choice_button(ui, "Instagram / TikTok", "1080p, en küçük boyut", self.mode == Mode::Instagram, bw).clicked() {
                            self.mode = Mode::Instagram;
                        }
                        if choice_button(ui, "YouTube", "4K korunur", self.mode == Mode::YouTube, bw).clicked() {
                            self.mode = Mode::YouTube;
                        }
                        if choice_button(ui, "Özel ayar", "Çözünürlük ve boyut", self.mode == Mode::Custom, bw).clicked() {
                            self.mode = Mode::Custom;
                        }
                    });
                });
                if self.mode == Mode::Custom {
                    egui::Frame::new()
                        .fill(Color32::WHITE)
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(12)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.add_enabled_ui(!running, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("Çözünürlük:").strong());
                                    for (res, label) in [
                                        (Resolution::Original, "Orijinal"),
                                        (Resolution::P1080, "1080p"),
                                        (Resolution::P720, "720p"),
                                        (Resolution::P480, "480p"),
                                    ] {
                                        ui.selectable_value(&mut self.form.resolution, res, label);
                                    }
                                });
                                ui.horizontal(|ui| {
                                    ui.checkbox(&mut self.form.target_on, RichText::new("Hedef boyut:").strong());
                                    ui.add_enabled_ui(self.form.target_on, |ui| {
                                        ui.add(
                                            egui::TextEdit::singleline(&mut self.form.target_text)
                                                .hint_text("ör. 500")
                                                .desired_width(90.0),
                                        );
                                        ui.selectable_value(&mut self.form.target_gb, false, "MB");
                                        ui.selectable_value(&mut self.form.target_gb, true, "GB");
                                        ui.label(RichText::new("(her video için)").color(MUTED));
                                    });
                                });
                                if let Err(msg) = build_preset(self.mode, &self.form) {
                                    if !self.form.target_text.trim().is_empty() {
                                        ui.label(RichText::new(msg).color(RED));
                                    } else {
                                        ui.label(RichText::new("Kaç MB olsun? Bir sayı yazın.").color(MUTED));
                                    }
                                }
                            });
                        });
                }

                ui.add_space(6.0);
                if running {
                    ui.horizontal(|ui| {
                        let stop_w = 150.0;
                        let label = if self.stopping() { "Durduruluyor…" } else { "Küçültülüyor…" };
                        ui.add_enabled_ui(false, |ui| {
                            ui.add_sized(
                                [ui.available_width() - stop_w - 10.0, 52.0],
                                egui::Button::new(RichText::new(label).size(21.0).color(Color32::WHITE).strong())
                                    .fill(GREEN)
                                    .corner_radius(CornerRadius::same(10)),
                            );
                        });
                        let stop = egui::Button::new(RichText::new("■  Durdur").size(19.0).color(Color32::WHITE).strong())
                            .fill(RED)
                            .corner_radius(CornerRadius::same(10));
                        if ui.add_enabled(!self.stopping(), stop.min_size(Vec2::new(stop_w, 52.0))).clicked() {
                            self.stop();
                        }
                    });
                } else {
                    let label = if self.finished && has_pending(&self.items) { "Devam et" } else { "Küçült" };
                    let settings_ok = build_preset(self.mode, &self.form).is_ok();
                    if big_button(ui, label, GREEN, has_pending(&self.items) && settings_ok).clicked() {
                        self.start();
                    }
                }

                if let Some((before, after, ok, fail, skipped)) = self.summary() {
                    ui.add_space(4.0);
                    let stopped = has_pending(&self.items);
                    let (box_fill, text_color) = if stopped {
                        (Color32::from_rgb(255, 244, 214), Color32::from_rgb(150, 95, 0))
                    } else {
                        (Color32::from_rgb(230, 246, 236), GREEN)
                    };
                    egui::Frame::new()
                        .fill(box_fill)
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(12)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let waiting = pending_indices(&self.items).len();
                                let mut text = if waiting > 0 {
                                    format!("■ Durduruldu: {ok} dosya bitti, {waiting} dosya bekliyor")
                                } else {
                                    format!("✔ Bitti: {ok} dosya, {} → {}", human_size(before), human_size(after))
                                };
                                if fail > 0 {
                                    text.push_str(&format!("  ({fail} dosya yapılamadı)"));
                                }
                                if skipped > 0 {
                                    text.push_str(&format!("  ({skipped} dosya zaten küçüktü)"));
                                }
                                ui.label(RichText::new(text).strong().color(text_color));
                                if let Some(out) = self.first_output() {
                                    let out = out.to_path_buf();
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui.button("📂  Klasörü aç").clicked() {
                                            open_folder(&out);
                                        }
                                    });
                                }
                            });
                        });
                }

                ui.add_space(6.0);
                let mut remove: Option<usize> = None;
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    for (idx, it) in self.items.iter().enumerate() {
                        egui::Frame::new()
                            .fill(Color32::WHITE)
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(10)
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    let icon = match classify(&it.path) {
                                        MediaKind::Photo => "🖼",
                                        MediaKind::Video => "🎬",
                                        MediaKind::Unsupported => "❔",
                                    };
                                    let name = it.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                                    ui.label(icon);
                                    ui.label(RichText::new(name).strong());
                                    ui.label(RichText::new(human_size(it.size)).color(MUTED));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        match &it.status {
                                            Status::Waiting => {
                                                if !running && ui.small_button("✖ Kaldır").clicked() {
                                                    remove = Some(idx);
                                                }
                                                ui.label(RichText::new("Bekliyor").color(MUTED));
                                            }
                                            Status::Working(f) => {
                                                let text = if *f > 0.0 {
                                                    format!("%{:.0}", f * 100.0)
                                                } else {
                                                    "İşleniyor…".to_string()
                                                };
                                                ui.label(RichText::new(text).color(ACCENT).strong());
                                                ui.add(egui::Spinner::new().size(20.0).color(ACCENT));
                                            }
                                            Status::Done { after, .. } => {
                                                ui.label(RichText::new(format!("✔ {}", human_size(*after))).color(GREEN).strong());
                                            }
                                            Status::Skipped(msg) => {
                                                ui.label(RichText::new(format!("– {msg}")).color(MUTED));
                                            }
                                            Status::Failed(msg) => {
                                                if !running && !self.finished && ui.small_button("✖ Kaldır").clicked() {
                                                    remove = Some(idx);
                                                }
                                                ui.label(RichText::new(format!("✖ {msg}")).color(RED));
                                            }
                                        }
                                    });
                                });
                                if let Status::Done { note: Some(note), .. } = &it.status {
                                    ui.label(RichText::new(format!("⚠ {note}")).size(15.0).color(Color32::from_rgb(150, 95, 0)));
                                }
                            });
                        ui.add_space(4.0);
                    }
                });
                if let Some(i) = remove {
                    self.items.remove(i);
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(status: Status) -> Item {
        Item { path: PathBuf::from("a.mp4"), size: 1, status }
    }

    #[test]
    fn start_is_only_possible_with_waiting_files() {
        assert!(!has_pending(&[]));
        assert!(has_pending(&[item(Status::Waiting)]));
        let finished = [
            item(Status::Done { out: PathBuf::from("a_kucuk.mp4"), after: 1, note: None }),
            item(Status::Failed("Desteklenmeyen dosya".into())),
        ];
        assert!(!has_pending(&finished), "bitmiş liste yeniden küçültülmemeli");
    }

    #[test]
    fn only_waiting_files_are_sent_again_after_stop() {
        let items = [
            item(Status::Done { out: PathBuf::from("a_kucuk.mp4"), after: 1, note: None }),
            item(Status::Waiting),
            item(Status::Failed("Desteklenmeyen dosya".into())),
            item(Status::Waiting),
        ];
        assert_eq!(pending_indices(&items), vec![1, 3]);
    }

    fn form(on: bool, text: &str, gb: bool) -> CustomForm {
        CustomForm { resolution: Resolution::P720, target_on: on, target_text: text.into(), target_gb: gb }
    }

    #[test]
    fn platform_modes_ignore_custom_form() {
        assert_eq!(build_preset(Mode::Instagram, &form(true, "bozuk", false)), Ok(Preset::Instagram));
        assert_eq!(build_preset(Mode::YouTube, &form(true, "", false)), Ok(Preset::YouTube));
    }

    #[test]
    fn custom_mode_without_target_uses_resolution_only() {
        assert_eq!(
            build_preset(Mode::Custom, &form(false, "bozuk", false)),
            Ok(Preset::Custom { resolution: Resolution::P720, target_bytes: None })
        );
    }

    #[test]
    fn custom_mode_with_target_parses_size() {
        assert_eq!(
            build_preset(Mode::Custom, &form(true, "1,5", true)),
            Ok(Preset::Custom { resolution: Resolution::P720, target_bytes: Some(1_610_612_736) })
        );
        assert_eq!(build_preset(Mode::Custom, &form(true, "", false)), Err(BAD_SIZE_MSG.to_string()));
    }

    #[test]
    fn sizes_are_human_readable() {
        assert_eq!(human_size(500), "500 B");
        assert_eq!(human_size(1536), "1.5 KB");
        assert_eq!(human_size(250 * 1024 * 1024), "250 MB");
        assert_eq!(human_size(2_254_857_830), "2.1 GB");
    }
}
