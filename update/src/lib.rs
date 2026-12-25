//! New versions come by themselves: once a day a small signed text is asked for,
//! and when it tells of a newer version that one is fetched, checked, and put in
//! the place of this one. If it does not start, the old one comes back.

pub mod letter;
mod net;
#[cfg(unix)]
mod pack;
pub mod place;

pub use letter::{Letter, Version};

use sha2::{Digest, Sha512};
use std::{fs, io, io::Write, path::Path, time::Duration};

/// Where new versions are put, with a `/` at its end. Empty until there is such a place.
pub const HOME: &str = include_str!("../home.txt").trim_ascii();
/// The open half of the key that new versions are signed with.
const KEY: &str = include_str!("../key.txt");

/// What one system asks for.
pub struct Parcel {
    /// The letter that tells of a new version.
    pub letter: &'static str,
    /// The file it speaks of, the same one that visitors of the page download.
    pub file: &'static str,
    /// What the letter begins with, so that no system takes one meant for another.
    pub first: &'static str,
}

pub const WINDOWS: Parcel = Parcel {
    letter: "update.txt",
    file: "RE-Arrange.exe",
    first: "RE Arrange update",
};
pub const MACOS: Parcel = Parcel {
    letter: "update-macos.txt",
    file: "RE-Arrange.dmg",
    first: "RE Arrange update for macOS",
};
pub const LINUX: Parcel = Parcel {
    letter: "update-linux.txt",
    file: "RE-Arrange-linux.tar.gz",
    first: "RE Arrange update for Linux",
};
const OWN: Parcel = if cfg!(windows) {
    WINDOWS
} else if cfg!(target_os = "macos") {
    MACOS
} else {
    LINUX
};

/// How it went.
#[derive(Clone, Debug, PartialEq)]
pub enum End {
    /// There is nothing newer.
    Latest,
    /// The new version is in place and works.
    New(Letter),
    /// There is a new version, but the folder of the program cannot be written to.
    Shut(Letter),
}

/// Asks whether there is something newer than `own`.
pub fn look(home: &str, own: Version) -> io::Result<Option<Letter>> {
    let wrong = |what| io::Error::new(io::ErrorKind::InvalidData, what);
    let key = letter::unhex(KEY).ok_or_else(|| wrong("no key"))?;
    let mut text = Vec::new();
    net::fetch(&format!("{home}{}", OWN.letter), 16 << 10, &mut |piece| {
        text.extend_from_slice(piece);
        Ok(())
    })?;
    let letter = Letter::read(&text, &key, OWN.first).ok_or_else(|| wrong("not signed by the maker"))?;
    Ok(Some(letter).filter(|letter| letter.version > own))
}

/// Fetches the file to `file`. It is only left there if it is the very one that was signed.
fn fetch(home: &str, letter: &Letter, file: &Path) -> io::Result<()> {
    let mut out = fs::File::create(file)?;
    let mut hash = Sha512::new();
    // The version in the address keeps a cache on the way from handing out the last one.
    let url = format!("{home}{}?{}", OWN.file, letter.version);
    let result = net::fetch(&url, letter.size, &mut |piece| {
        hash.update(piece);
        out.write_all(piece)
    })
    .and_then(|()| out.sync_all());
    drop(out);
    let result = result.and_then(|()| match hash.finalize()[..] == letter.hash {
        true => Ok(()),
        false => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "not the program that was signed",
        )),
    });
    result.inspect_err(|_| drop(fs::remove_file(file)))
}

/// Lays the new version ready at `new`, on Windows the file as it comes.
#[cfg(windows)]
pub fn bring(home: &str, letter: &Letter, new: &Path, _: &Path) -> io::Result<()> {
    fetch(home, letter, new)
}

/// Lays the new version ready at `new`. What it comes packed in is opened in `work`,
/// a folder of its own that is gone afterwards.
#[cfg(unix)]
pub fn bring(home: &str, letter: &Letter, new: &Path, work: &Path) -> io::Result<()> {
    // A folder that is locked is known before anything was fetched for it.
    pack::reserve(new)?;
    let _ = fs::remove_dir_all(work);
    let result = fs::create_dir_all(work)
        .and_then(|()| fetch(home, letter, &work.join("parcel")))
        .and_then(|()| pack::open(&work.join("parcel"), work, new));
    let _ = fs::remove_dir_all(work);
    result.inspect_err(|_| place::clear(new))
}

/// How long nobody has touched the mouse or the keyboard.
#[cfg(windows)]
pub fn quiet() -> Duration {
    use windows::Win32::{
        System::SystemInformation::GetTickCount,
        UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO},
    };
    let mut last = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    unsafe {
        if !GetLastInputInfo(&mut last).as_bool() {
            return Duration::ZERO;
        }
        Duration::from_millis(GetTickCount().wrapping_sub(last.dwTime) as u64)
    }
}

/// Nothing on the screen changes when the versions change places here, so any moment is quiet.
#[cfg(unix)]
pub fn quiet() -> Duration {
    Duration::MAX
}
