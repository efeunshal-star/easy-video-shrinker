use crate::ffmpeg_bin::ffmpeg_path;
use crate::media::{classify, output_path, MediaKind};
use crate::photo::shrink_photo;
use crate::video::{shrink_video, Preset, VideoOutcome, ALREADY_SMALL_MSG};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::sync::mpsc::Receiver;

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Started { idx: usize },
    Progress { idx: usize, frac: f32 },
    Done { idx: usize, out: PathBuf, before: u64, after: u64, note: Option<String> },
    /// İşlenmedi ama hata da değil (ör. dosya zaten hedeften küçük).
    Skipped { idx: usize, msg: String },
    Failed { idx: usize, msg: String },
    /// Kullanıcı durdurdu; bu dosya yarım kaldı (yeniden "Bekliyor" olur).
    Cancelled { idx: usize },
    AllDone,
}

pub const UNSUPPORTED_MSG: &str = "Desteklenmeyen dosya";

/// Dosyaları ayrı bir iş parçacığında sırayla küçültür; olayları kanala yollar.
pub fn spawn(files: Vec<PathBuf>, preset: Preset, cancel: Arc<AtomicBool>) -> Receiver<Event> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut ffmpeg: Option<Result<PathBuf, String>> = None;
        for (idx, input) in files.iter().enumerate() {
            if cancel.load(Ordering::Relaxed) {
                break;
            }
            let kind = classify(input);
            if kind == MediaKind::Unsupported {
                let _ = tx.send(Event::Failed { idx, msg: UNSUPPORTED_MSG.into() });
                continue;
            }
            let _ = tx.send(Event::Started { idx });
            let out = output_path(input, kind);
            let result = match kind {
                MediaKind::Photo => shrink_photo(input, &out).map(|()| VideoOutcome::Done { note: None }),
                _ => match ffmpeg.get_or_insert_with(ffmpeg_path) {
                    Ok(bin) => {
                        let tx2 = tx.clone();
                        shrink_video(bin, preset, input, &out, &cancel, &mut |frac| {
                            let _ = tx2.send(Event::Progress { idx, frac });
                        })
                    }
                    Err(e) => Err(e.clone()),
                },
            };
            let ev = match result {
                Ok(VideoOutcome::Done { note }) => Event::Done {
                    idx,
                    before: file_size(input),
                    after: file_size(&out),
                    out,
                    note,
                },
                Ok(VideoOutcome::AlreadySmall) => Event::Skipped { idx, msg: ALREADY_SMALL_MSG.into() },
                Err(msg) if msg == crate::errors::CANCELLED => {
                    let _ = tx.send(Event::Cancelled { idx });
                    break;
                }
                Err(msg) => Event::Failed { idx, msg },
            };
            let _ = tx.send(ev);
        }
        let _ = tx.send(Event::AllDone);
    });
    rx
}

fn file_size(p: &Path) -> u64 {
    std::fs::metadata(p).map(|m| m.len()).unwrap_or(0)
}
