//! What a folder can tell beyond its numbers: files that came since the last
//! visit, programs that pose as documents, and files that are only in the cloud.
//! All of it is read from the listing itself. No file is opened for it.

use std::{ffi::OsStr, fs::Metadata, path::Path, time::UNIX_EPOCH};

/// Endings that start a program when they are double-clicked.
pub(crate) const RUNS: [&str; 13] = [
    "exe", "scr", "com", "pif", "bat", "cmd", "vbs", "vbe", "jse", "wsf", "hta", "msi", "cpl",
];
/// A download that is still on its way.
pub(crate) const UNFINISHED: [&str; 6] = ["tmp", "crdownload", "part", "partial", "download", "opdownload"];

/// True for a program whose name looks like that of a document or a picture,
/// as in "invoice.pdf.exe". It says what the name does, not what the program does.
pub fn poses(name: &str) -> bool {
    let Some((stem, ext)) = name.rsplit_once('.') else {
        return false;
    };
    if !RUNS.iter().any(|run| run.eq_ignore_ascii_case(ext)) {
        return false;
    }
    // These turn the order of the letters around, so "exe" can be read as "fdp.exe".
    if name.contains(['\u{202d}', '\u{202e}']) {
        return true;
    }
    // Spaces can push the real ending out of sight.
    let shown = stem
        .trim_end()
        .rsplit_once('.')
        .map(|(_, ext)| ext.to_ascii_lowercase());
    shown.is_some_and(|ext| {
        matches!(
            &*ext,
            "pdf"
                | "doc"
                | "docx"
                | "xls"
                | "xlsx"
                | "ppt"
                | "pptx"
                | "txt"
                | "rtf"
                | "jpg"
                | "jpeg"
                | "png"
                | "gif"
                | "webp"
                | "mp4"
                | "mov"
                | "avi"
                | "mkv"
                | "mp3"
                | "wav"
        )
    })
}

/// When a file arrived in its folder, in milliseconds since 1970.
pub(crate) fn came(meta: &Metadata) -> Option<u64> {
    let since = meta.created().ok()?.duration_since(UNIX_EPOCH).ok()?;
    Some(since.as_millis() as u64)
}

/// The name is here but the contents are not: opening it would fetch it first.
#[cfg(windows)]
pub(crate) fn away(meta: &Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const OFFLINE: u32 = 0x1000;
    const RECALL_ON_OPEN: u32 = 0x4_0000;
    const RECALL_ON_DATA_ACCESS: u32 = 0x40_0000;
    meta.file_attributes() & (OFFLINE | RECALL_ON_OPEN | RECALL_ON_DATA_ACCESS) != 0
}

#[cfg(target_os = "macos")]
pub(crate) fn away(meta: &Metadata) -> bool {
    use std::os::macos::fs::MetadataExt;
    const DATALESS: u32 = 0x4000_0000;
    meta.st_flags() & DATALESS != 0
}

#[cfg(not(any(windows, target_os = "macos")))]
pub(crate) fn away(_: &Metadata) -> bool {
    false
}

/// Folders that programs keep for themselves. What comes and goes in there is
/// nothing the reader waits for.
pub fn is_a_programs(folder: &Path) -> bool {
    folder.file_name().is_some_and(is_a_programs_name)
}

pub(crate) fn is_a_programs_name(name: &OsStr) -> bool {
    const THEIRS: [&str; 11] = [
        "appdata",
        "windows",
        "program files",
        "program files (x86)",
        "programdata",
        "$recycle.bin",
        "system volume information",
        "library",
        "node_modules",
        "target",
        "__pycache__",
    ];
    let name = name.to_string_lossy();
    name.starts_with('.') || THEIRS.iter().any(|t| t.eq_ignore_ascii_case(&name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_that_poses_as_a_document_is_told() {
        for name in [
            "invoice.pdf.exe",
            "صورة.JPG.scr",
            "photo.png                    .exe",
            "annexe\u{202e}fdp.exe",
            "list.txt.bat",
        ] {
            assert!(poses(name), "{name}");
        }
        for name in [
            "setup.exe",
            "Setup 1.2.exe",
            "report.pdf",
            "archive.zip.exe",
            "report.pdf.lnk",
            "a.tar.gz",
            ".exe",
            "exe",
            "photo.jpg.txt",
            "\u{202e}نص.txt",
        ] {
            assert!(!poses(name), "{name}");
        }
    }
}
