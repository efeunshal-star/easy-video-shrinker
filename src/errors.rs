//! Plain-language error messages for non-technical users.

pub const DISK_FULL: &str = "The disk is full";
pub const NO_PERMISSION: &str = "Can't save to this folder (no write permission)";
pub const VIDEO_CORRUPT: &str = "Couldn't process the video (the file may be damaged)";
pub const CANCELLED: &str = "Stopped";

/// ffmpeg'in son stderr satırlarına bakarak mesaj seçer.
pub fn ffmpeg_error_message(stderr_tail: &str) -> String {
    let t = stderr_tail.to_ascii_lowercase();
    if t.contains("no space left") || t.contains("disk full") {
        DISK_FULL.into()
    } else if t.contains("permission denied") || t.contains("read-only file system") {
        NO_PERMISSION.into()
    } else {
        VIDEO_CORRUPT.into()
    }
}

/// Dosya yazma/okuma hatası için mesaj; uygun değilse `fallback`.
pub fn io_error_message(err: &std::io::Error, fallback: &str) -> String {
    use std::io::ErrorKind::*;
    match err.kind() {
        StorageFull => DISK_FULL.into(),
        PermissionDenied | ReadOnlyFilesystem => NO_PERMISSION.into(),
        _ => fallback.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Error, ErrorKind};

    #[test]
    fn ffmpeg_disk_full_is_explained() {
        let tail = "[out#0/mp4 @ 0x1] Error writing trailer: No space left on device\n";
        assert_eq!(ffmpeg_error_message(tail), DISK_FULL);
    }

    #[test]
    fn ffmpeg_permission_problems_are_explained() {
        assert_eq!(ffmpeg_error_message("x_kucuk.mp4: Permission denied"), NO_PERMISSION);
        assert_eq!(ffmpeg_error_message("E:/x_kucuk.mp4: Read-only file system"), NO_PERMISSION);
    }

    #[test]
    fn other_ffmpeg_errors_say_file_may_be_corrupt() {
        assert_eq!(ffmpeg_error_message("bozuk.mp4: Invalid data found when processing input"), VIDEO_CORRUPT);
        assert_eq!(ffmpeg_error_message(""), VIDEO_CORRUPT);
    }

    #[test]
    fn io_errors_are_explained() {
        assert_eq!(io_error_message(&Error::from(ErrorKind::StorageFull), "x"), DISK_FULL);
        assert_eq!(io_error_message(&Error::from(ErrorKind::PermissionDenied), "x"), NO_PERMISSION);
        assert_eq!(io_error_message(&Error::from(ErrorKind::ReadOnlyFilesystem), "x"), NO_PERMISSION);
        assert_eq!(io_error_message(&Error::from(ErrorKind::NotFound), "Couldn't open the photo"), "Couldn't open the photo");
    }
}
