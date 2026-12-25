//! Puts the new program where the old one is. Windows lets a running program be
//! renamed though not replaced, so the old one steps aside and stays until the
//! new one has shown that it works.

use crate::letter::Version;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// `RE Arrange 1.0.0.old` beside `RE Arrange.exe`.
pub fn beside(exe: &Path, version: Version, end: &str) -> PathBuf {
    let name = exe.file_stem().unwrap_or_default().to_string_lossy();
    exe.with_file_name(format!("{name} {version}.{end}"))
}

/// The old one is `own`. Either both files changed places or none did.
pub fn swap(exe: &Path, new: &Path, own: Version) -> io::Result<()> {
    let old = beside(exe, own, "old");
    fs::rename(exe, &old)?;
    fs::rename(new, exe).inspect_err(|_| drop(fs::rename(&old, exe)))
}

/// Takes the swap back.
pub fn back(exe: &Path, own: Version) -> io::Result<()> {
    fs::remove_file(exe)?;
    fs::rename(beside(exe, own, "old"), exe)
}

/// Clears away what earlier updates left here with this `end`, and nothing that is
/// not theirs. A copy that is still running stays for the next time.
pub fn tidy(exe: &Path, end: &str) {
    let name = exe.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let Some(files) = exe.parent().and_then(|folder| fs::read_dir(folder).ok()) else {
        return;
    };
    for file in files.flatten() {
        let theirs = file.file_name().to_str().is_some_and(|file| {
            let rest = file.strip_prefix(&name).and_then(|rest| rest.strip_prefix(' '));
            let version = rest.and_then(|rest| rest.strip_suffix(end)?.strip_suffix('.'));
            version.is_some_and(|version| version.parse::<Version>().is_ok())
        });
        if theirs {
            let _ = fs::remove_file(file.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OWN: Version = Version(1, 0, 0);

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("re-arrange-{name}-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn the_old_one_can_come_back() {
        let folder = folder("swap");
        let (exe, new) = (folder.join("RE Arrange.exe"), folder.join("RE Arrange 1.1.0.new"));
        let read = || fs::read_to_string(&exe).unwrap();
        fs::write(&exe, "old").unwrap();
        assert!(swap(&exe, &new, OWN).is_err(), "there is no new one");
        assert_eq!(read(), "old", "and so nothing has changed");
        fs::write(&new, "new").unwrap();
        swap(&exe, &new, OWN).unwrap();
        assert_eq!(read(), "new");
        back(&exe, OWN).unwrap();
        assert_eq!(read(), "old");
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn tidying_leaves_the_files_of_others_alone() {
        let folder = folder("tidy");
        let stay = [
            "RE Arrange.exe",
            "RE Arrange.old",
            "RE Arrange notes.old",
            "RE Arrange 1.0.old",
            "My 1.0.0.old",
            "RE Arrange 1.0.0.txt",
        ];
        for file in stay.into_iter().chain(["RE Arrange 1.0.0.old", "RE Arrange 1.1.0.new"]) {
            fs::write(folder.join(file), "").unwrap();
        }
        tidy(&folder.join("RE Arrange.exe"), "old");
        assert!(folder.join("RE Arrange 1.1.0.new").exists(), "it may be on its way");
        tidy(&folder.join("RE Arrange.exe"), "new");
        let mut left: Vec<_> = fs::read_dir(&folder)
            .unwrap()
            .map(|f| f.unwrap().file_name().into_string().unwrap())
            .collect();
        left.sort();
        let mut stay = stay.map(String::from);
        stay.sort();
        assert_eq!(left, stay);
        fs::remove_dir_all(folder).unwrap();
    }
}
