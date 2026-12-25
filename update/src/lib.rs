//! New versions come by themselves: once a day a small signed text is asked for,
//! and when it tells of a newer version that one is fetched, checked, and put in
//! the place of this one while nobody is at the computer. If it does not start,
//! the old one comes back.

pub mod letter;
#[cfg(windows)]
mod net;
pub mod place;

pub use letter::{Letter, Version};

/// Where new versions are put, with a `/` at its end. Empty until there is such a place.
pub const HOME: &str = include_str!("../home.txt").trim_ascii();
#[cfg(windows)]
/// The open half of the key that new versions are signed with.
const KEY: &str = include_str!("../key.txt");

pub const LETTER: &str = "update.txt";
pub const PROGRAM: &str = "RE-Arrange.exe";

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

#[cfg(windows)]
pub use real::*;

#[cfg(windows)]
mod real {
    use super::*;
    use sha2::{Digest, Sha512};
    use std::{fs, io, io::Write, path::Path, time::Duration};
    use windows::Win32::{
        System::SystemInformation::GetTickCount,
        UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO},
    };

    /// Asks whether there is something newer than `own`.
    pub fn look(home: &str, own: Version) -> io::Result<Option<Letter>> {
        let wrong = |what| io::Error::new(io::ErrorKind::InvalidData, what);
        let key = letter::unhex(KEY).ok_or_else(|| wrong("no key"))?;
        let mut text = Vec::new();
        net::fetch(&format!("{home}{LETTER}"), 16 << 10, &mut |piece| {
            text.extend_from_slice(piece);
            Ok(())
        })?;
        let letter = Letter::read(&text, &key).ok_or_else(|| wrong("not signed by the maker"))?;
        Ok(Some(letter).filter(|letter| letter.version > own))
    }

    /// Fetches the program to `file`. It is only left there if it is the very one that was signed.
    pub fn fetch(home: &str, letter: &Letter, file: &Path) -> io::Result<()> {
        let mut out = fs::File::create(file)?;
        let mut hash = Sha512::new();
        // The version in the address keeps a cache on the way from handing out the last one.
        let url = format!("{home}{PROGRAM}?{}", letter.version);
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

    /// How long nobody has touched the mouse or the keyboard.
    pub fn quiet() -> Duration {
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
}
