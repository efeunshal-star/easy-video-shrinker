use easy_video_shrinker::video::Preset;
use easy_video_shrinker::worker::{spawn, Event, UNSUPPORTED_MSG};
use std::process::Command;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

#[test]
fn queue_processes_in_order_and_skips_unsupported() {
    let d = tempfile::tempdir().unwrap();
    let png = d.path().join("foto.png");
    image::RgbImage::new(64, 48).save(&png).unwrap();
    let doc = d.path().join("belge.docx");
    std::fs::write(&doc, b"x").unwrap();
    let vid = d.path().join("klip.mp4");
    assert!(Command::new("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-y", "-f", "lavfi", "-i",
               "testsrc=size=320x240:rate=25:duration=1", "-c:v", "libx264", "-preset", "ultrafast"])
        .arg(&vid)
        .status()
        .unwrap()
        .success());

    let rx = spawn(vec![png.clone(), doc, vid.clone()], Preset::Instagram, Arc::new(AtomicBool::new(false)));
    let events: Vec<Event> = rx.iter().filter(|e| !matches!(e, Event::Progress { .. })).collect();

    assert_eq!(events.len(), 6, "{events:?}");
    assert_eq!(events[0], Event::Started { idx: 0 });
    assert!(matches!(&events[1], Event::Done { idx: 0, out, .. } if out == &d.path().join("foto_small.jpg")));
    assert_eq!(events[2], Event::Failed { idx: 1, msg: UNSUPPORTED_MSG.into() });
    assert_eq!(events[3], Event::Started { idx: 2 });
    assert!(matches!(&events[4], Event::Done { idx: 2, out, before, after, .. }
        if out == &d.path().join("klip_small.mp4") && *before > 0 && *after > 0));
    assert_eq!(events[5], Event::AllDone);
}

#[test]
fn cancelled_queue_processes_nothing_more() {
    let d = tempfile::tempdir().unwrap();
    let png = d.path().join("foto.png");
    image::RgbImage::new(64, 48).save(&png).unwrap();
    let rx = spawn(vec![png], Preset::Instagram, Arc::new(AtomicBool::new(true)));
    let events: Vec<Event> = rx.iter().collect();
    assert_eq!(events, vec![Event::AllDone]);
    assert!(!d.path().join("foto_small.jpg").exists());
}

#[test]
fn video_already_below_target_is_skipped_not_failed() {
    use easy_video_shrinker::target::Resolution;
    let d = tempfile::tempdir().unwrap();
    let vid = d.path().join("klip.mp4");
    assert!(Command::new("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-y", "-f", "lavfi", "-i",
               "testsrc=size=320x240:rate=25:duration=1", "-c:v", "libx264", "-preset", "ultrafast"])
        .arg(&vid)
        .status()
        .unwrap()
        .success());
    let preset = Preset::Custom { resolution: Resolution::P720, target_bytes: Some(500_000_000) };
    let rx = spawn(vec![vid], preset, Arc::new(AtomicBool::new(false)));
    let events: Vec<Event> = rx.iter().filter(|e| !matches!(e, Event::Progress { .. })).collect();
    assert_eq!(events, vec![
        Event::Started { idx: 0 },
        Event::Skipped { idx: 0, msg: easy_video_shrinker::video::ALREADY_SMALL_MSG.into() },
        Event::AllDone,
    ]);
}
