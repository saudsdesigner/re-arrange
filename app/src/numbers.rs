//! Starts and stops the numbers that lie over the file manager. They run as a
//! second copy of this program, so closing the window does not take them away.

pub const FLAG: &str = "--numbers";

#[cfg(windows)]
pub use real::*;

#[cfg(windows)]
mod real {
    use super::FLAG;
    use crate::{menu_label, style, system};
    use iced::Color;
    use re_arrange_core::shell;
    use re_arrange_glass::draw::{Ink, Look};
    use std::{fs, io, path::PathBuf, process::Command};
    use winreg::enums::*;

    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const NAME: &str = "RE Arrange";
    /// Where Windows notes down what was switched off in the Task Manager.
    const REFUSED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
    /// Its name until version 0.2.
    const OLD: &str = "RE Range";

    pub fn run() {
        // Windows may start it again after it was turned off.
        if !wanted() {
            return;
        }
        crate::updates::tidy();
        // After an update the right-click entry still has the words it was written with.
        crate::words::set_english(system::prefers_english());
        if system::exe().is_ok_and(|exe| shell::is_enabled(&exe)) {
            let _ = crate::right_click(true);
        }
        crate::updates::keep_asking();
        let setup = re_arrange_glass::Setup {
            fonts: &[
                include_bytes!("../assets/plex-400.ttf"),
                include_bytes!("../assets/plex-600.ttf"),
                include_bytes!("../assets/icons.ttf"),
            ],
            look,
            english: system::prefers_english,
            starts_with_windows,
            start_with_windows: |on| drop(start_with_windows(on)),
            visits: || Some(system::settings(NAME)?.join("visits")),
            turned_off: || drop(remember(false)),
        };
        if let Err(err) = re_arrange_glass::run(setup) {
            eprintln!("{err}");
        }
    }

    /// What was switched on under the old name carries on under the new one.
    pub fn take_over() {
        if let (Some(old), Some(new)) = (system::settings(OLD), system::settings(NAME)) {
            if old.is_dir() && !new.exists() {
                let _ = fs::rename(old, new);
            }
        }
        if let Ok(key) = shell::user().and_then(|user| user.open_subkey_with_flags(RUN, KEY_READ | KEY_WRITE)) {
            if key.get_value::<String, _>(OLD).is_ok() && start_with_windows(true).is_ok() {
                let _ = key.delete_value(OLD);
            }
        }
        if let Ok(exe) = system::exe() {
            let _ = shell::take_over(&exe, menu_label());
        }
    }

    pub fn turn(on: bool) -> io::Result<()> {
        // First, because the new copy looks there whether it is wanted.
        remember(on)?;
        if on {
            // A copy from before an update makes way for this one.
            if !re_arrange_glass::current() {
                re_arrange_glass::stop();
                Command::new(system::exe()?).arg(FLAG).spawn()?;
            }
        } else {
            re_arrange_glass::stop();
        }
        Ok(())
    }

    /// Starts them again if they are wanted and have gone.
    pub fn keep() {
        if wanted() && re_arrange_glass::running().is_none() {
            let _ = turn(true);
        }
    }

    /// On unless it was turned off.
    pub fn wanted() -> bool {
        !file().is_some_and(|f| f.exists())
    }

    fn file() -> Option<PathBuf> {
        Some(system::settings(NAME)?.join("numbers-off"))
    }

    fn remember(on: bool) -> io::Result<()> {
        let Some(file) = file() else { return Ok(()) };
        if !on {
            fs::create_dir_all(file.parent().unwrap_or(&file))?;
            return fs::write(file, "");
        }
        gone(fs::remove_file(file))
    }

    pub fn starts_with_windows() -> bool {
        !refused()
            && shell::user()
                .and_then(|user| user.open_subkey(RUN))
                .is_ok_and(|key| key.get_value::<String, _>(NAME).is_ok())
    }

    pub fn start_with_windows(on: bool) -> io::Result<()> {
        let user = shell::user()?;
        let key = user.create_subkey(RUN)?.0;
        if !on {
            return gone(key.delete_value(NAME));
        }
        key.set_value(NAME, &format!("\"{}\" {FLAG}", system::exe()?.display()))?;
        match user.open_subkey_with_flags(REFUSED, KEY_WRITE) {
            Ok(key) => gone(key.delete_value(NAME)),
            Err(_) => Ok(()),
        }
    }

    /// Switched off in the Task Manager: the first number there is then odd.
    pub fn refused() -> bool {
        shell::user()
            .and_then(|user| user.open_subkey(REFUSED))
            .and_then(|key| key.get_raw_value(NAME))
            .is_ok_and(|value| value.bytes.first().is_some_and(|b| b % 2 == 1))
    }

    /// Already not there is as good as removed.
    fn gone(result: io::Result<()>) -> io::Result<()> {
        match result {
            Err(err) if err.kind() != io::ErrorKind::NotFound => Err(err),
            _ => Ok(()),
        }
    }

    fn look(dark: bool) -> Look {
        let p = if dark { &style::DARK } else { &style::LIGHT };
        let ink = |c: Color| Ink {
            r: c.r,
            g: c.g,
            b: c.b,
            a: c.a,
        };
        Look {
            dark,
            surface: ink(p.surface),
            line: ink(p.line),
            ink: ink(p.ink),
            ink2: ink(p.ink2),
            accent: ink(p.accent),
            tint: ink(p.tint),
            hover: ink(p.hover),
            warn: ink(p.warn),
            rim: ink(p.accent),
            front: ink(p.front),
            on_front: ink(p.on_front),
            kinds: p.kinds.map(ink),
            gold: ink(style::WIRE),
            ivory: ink(p.on_front),
            enamel: ink(style::ENAMEL),
            gems: style::GEMS.map(ink),
            embers: style::DARK.kinds.map(ink),
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use re_arrange_glass::{draw::Ink, scene::NIGHT};

        fn light(i: Ink) -> f32 {
            let part = |c: f32| {
                if c <= 0.04045 {
                    c / 12.92
                } else {
                    ((c + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * part(i.r) + 0.7152 * part(i.g) + 0.0722 * part(i.b)
        }

        #[test]
        fn starting_with_windows_can_be_switched() {
            // From here on everything is written to a place for tests.
            std::env::set_var("RE_ARRANGE_WATCH", "0");
            assert!(!starts_with_windows());
            start_with_windows(true).unwrap();
            assert!(starts_with_windows());

            // The Task Manager has a switch of its own, which counts as well.
            let task_manager = shell::user().unwrap().create_subkey(REFUSED).unwrap().0;
            let note = |first: u8| winreg::RegValue {
                bytes: vec![first, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
                vtype: REG_BINARY,
            };
            task_manager.set_raw_value(NAME, &note(2)).unwrap();
            assert!(starts_with_windows());
            task_manager.set_raw_value(NAME, &note(3)).unwrap();
            assert!(refused() && !starts_with_windows());
            start_with_windows(true).unwrap();
            assert!(
                !refused() && starts_with_windows(),
                "asking for it here is the last word"
            );

            start_with_windows(false).unwrap();
            assert!(!starts_with_windows());
            start_with_windows(false).expect("switching it off twice is fine");
        }

        #[test]
        fn words_can_be_read_on_every_enamel() {
            for dark in [true, false] {
                let look = super::look(dark);
                for enamel in look.gems.into_iter().chain([look.enamel]) {
                    let apart = |t: f32, strength: f32| {
                        let ground = enamel.mix(NIGHT, t);
                        let words = ground.mix(look.ivory, strength);
                        (light(words) + 0.05) / (light(ground) + 0.05)
                    };
                    // The cards: a name, and the fainter size under it. Then the number on the dial.
                    assert!(apart(0.36, 1.0) > 4.5, "{enamel:?} {}", apart(0.36, 1.0));
                    assert!(apart(0.45, 0.84) > 4.5, "{enamel:?} {}", apart(0.45, 0.84));
                    assert!(apart(0.26, 1.0) > 3.0, "{enamel:?} {}", apart(0.26, 1.0));
                }
            }
        }
    }
}

/// macOS and Linux do not have this yet.
#[cfg(not(windows))]
mod none {
    pub fn run() {}
    pub fn take_over() {}
    pub fn keep() {}
    pub fn wanted() -> bool {
        false
    }
    pub fn refused() -> bool {
        false
    }
    pub fn starts_with_windows() -> bool {
        false
    }
    pub fn start_with_windows(_: bool) -> std::io::Result<()> {
        Ok(())
    }
    pub fn turn(_: bool) -> std::io::Result<()> {
        Ok(())
    }
}
#[cfg(not(windows))]
pub use none::*;
