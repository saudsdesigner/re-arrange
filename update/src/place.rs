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

/// What gives way to a new version: the program itself, or on macOS the folder around it
/// that looks like one file.
pub fn body(exe: &Path) -> PathBuf {
    let app = exe
        .ancestors()
        .nth(3)
        .filter(|app| app.extension().is_some_and(|end| end == "app"));
    match app {
        Some(app) if cfg!(target_os = "macos") => app.into(),
        _ => exe.into(),
    }
}

/// Away with it, be it a file or such a folder.
pub fn clear(it: &Path) {
    let _ = match it.symlink_metadata() {
        Ok(what) if what.is_dir() => fs::remove_dir_all(it),
        _ => fs::remove_file(it),
    };
}

/// The old one is `own`. Either both files changed places or none did. The first
/// version in a place has none to push aside.
pub fn swap(exe: &Path, new: &Path, own: Version) -> io::Result<()> {
    let old = beside(exe, own, "old");
    clear(&old);
    if !new.exists() {
        return Err(io::ErrorKind::NotFound.into());
    }
    if !exe.exists() {
        return fs::rename(new, exe);
    }
    fs::rename(exe, &old)?;
    fs::rename(new, exe).inspect_err(|_| drop(fs::rename(&old, exe)))
}

/// Takes the swap back.
pub fn back(exe: &Path, own: Version) -> io::Result<()> {
    let old = beside(exe, own, "old");
    clear(exe);
    match old.exists() {
        true => fs::rename(old, exe),
        false => Ok(()),
    }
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
            clear(&file.path());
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
    fn the_first_one_in_a_place_pushes_none_aside() {
        let folder = folder("first");
        let (exe, new) = (folder.join("re-arrange"), folder.join("re-arrange 1.1.0.new"));
        fs::write(&new, "new").unwrap();
        swap(&exe, &new, OWN).unwrap();
        assert_eq!(fs::read_to_string(&exe).unwrap(), "new");
        back(&exe, OWN).unwrap();
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 0, "and leaves none behind");
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn folders_change_places_too() {
        let folder = folder("folders");
        let (app, new) = (folder.join("RE Arrange.app"), folder.join("RE Arrange 1.1.0.new"));
        let read = || fs::read_to_string(app.join("Contents/what")).unwrap();
        for (place, what) in [(&app, "old"), (&new, "new"), (&beside(&app, OWN, "old"), "older")] {
            fs::create_dir_all(place.join("Contents")).unwrap();
            fs::write(place.join("Contents/what"), what).unwrap();
        }
        swap(&app, &new, OWN).unwrap();
        assert_eq!(read(), "new");
        back(&app, OWN).unwrap();
        assert_eq!(read(), "old");
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_program_in_an_app_is_the_app() {
        let app = Path::new("/Applications/RE Arrange.app");
        let inside = app.join("Contents/MacOS/re-arrange");
        assert_eq!(body(&inside), if cfg!(target_os = "macos") { app } else { &inside });
        let plain = Path::new("/usr/bin/re-arrange");
        assert_eq!(body(plain), plain);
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
