use kucult::selftest::run_self_test;
use std::path::Path;

#[test]
fn self_test_passes_with_working_ffmpeg() {
    let d = tempfile::tempdir().unwrap();
    let summary = run_self_test(d.path(), Path::new("ffmpeg")).expect("kendi kendine test geçmeli");
    assert!(summary.contains("video"), "{summary}");
    assert!(summary.contains("fotoğraf"), "{summary}");
    assert!(summary.contains("hedef boyut"), "{summary}");
}

#[test]
fn self_test_fails_without_ffmpeg() {
    let d = tempfile::tempdir().unwrap();
    assert!(run_self_test(d.path(), Path::new("/yok/ffmpeg")).is_err());
}
