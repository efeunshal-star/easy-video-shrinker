use crate::ffmpeg_bin::ffmpeg_path;
use crate::media::{classify, output_path, MediaKind};
use crate::photo::shrink_photo;
use crate::video::{shrink_video, Preset};
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Started { idx: usize },
    Progress { idx: usize, frac: f32 },
    Done { idx: usize, out: PathBuf, before: u64, after: u64 },
    Failed { idx: usize, msg: String },
    AllDone,
}

pub const UNSUPPORTED_MSG: &str = "Desteklenmeyen dosya";

/// Dosyaları ayrı bir iş parçacığında sırayla küçültür; olayları kanala yollar.
pub fn spawn(files: Vec<PathBuf>, preset: Preset) -> Receiver<Event> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut ffmpeg: Option<Result<PathBuf, String>> = None;
        for (idx, input) in files.iter().enumerate() {
            let kind = classify(input);
            if kind == MediaKind::Unsupported {
                let _ = tx.send(Event::Failed { idx, msg: UNSUPPORTED_MSG.into() });
                continue;
            }
            let _ = tx.send(Event::Started { idx });
            let out = output_path(input, kind);
            let result = match kind {
                MediaKind::Photo => shrink_photo(input, &out),
                _ => match ffmpeg.get_or_insert_with(ffmpeg_path) {
                    Ok(bin) => {
                        let tx2 = tx.clone();
                        shrink_video(bin, preset, input, &out, &mut |frac| {
                            let _ = tx2.send(Event::Progress { idx, frac });
                        })
                    }
                    Err(e) => Err(e.clone()),
                },
            };
            let ev = match result {
                Ok(()) => Event::Done {
                    idx,
                    before: file_size(input),
                    after: file_size(&out),
                    out,
                },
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
