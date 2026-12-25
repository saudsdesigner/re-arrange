//! New versions, asked for once a day by a copy of this program that is there
//! for nothing else and ends when it is done. So the numbers, which always run,
//! never carry the weight of going online.

/// Runs that copy. With `NOW` it asks at once and does not wait for a quiet moment.
pub const FLAG: &str = "--update";
pub const NOW: &str = "now";
/// The first thing a new version is started with. It ends well only if it works.
pub const RENEW: &str = "--renew";

/// How asking went, for the window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Asked {
    Looking,
    Latest,
    New,
    /// There is one, but this program may not write to its own folder.
    Shut,
    Failed,
}

#[cfg(windows)]
pub use real::*;

#[cfg(windows)]
mod real {
    use super::*;
    use crate::{numbers, system, words};
    use iced::futures::channel::mpsc::{unbounded, UnboundedReceiver};
    use re_arrange_update::{fetch, look, place, quiet, End, Letter, Version, HOME};
    use std::{
        fs, io,
        os::windows::fs::OpenOptionsExt,
        path::PathBuf,
        process::{Child, Command},
        thread,
        time::{Duration, Instant},
    };

    const DAY: Duration = Duration::from_secs(24 * 60 * 60);
    /// Nobody has touched anything for this long: the numbers can blink unseen.
    const STILL: Duration = Duration::from_secs(60);
    const PATIENCE: Duration = Duration::from_secs(25);

    pub fn own() -> Version {
        env!("CARGO_PKG_VERSION").parse().expect("three numbers")
    }

    fn file(name: &str) -> Option<PathBuf> {
        Some(system::settings("RE Arrange")?.join(name))
    }

    /// Where new versions come from. A trial run may name another place, whose
    /// versions still have to be signed like all others.
    fn home() -> Option<String> {
        let other = re_arrange_core::testing().then(|| std::env::var("RE_ARRANGE_HOME").ok());
        Some(other.flatten().unwrap_or(HOME.into())).filter(|home| !home.is_empty())
    }

    /// None while there is no place that new versions could come from.
    pub fn wanted() -> Option<bool> {
        home().map(|_| !file("updates-off").is_some_and(|f| f.exists()))
    }

    pub fn turn(on: bool) -> io::Result<()> {
        let Some(file) = file("updates-off") else { return Ok(()) };
        if !on {
            fs::create_dir_all(file.parent().unwrap_or(&file))?;
            return fs::write(file, "");
        }
        match fs::remove_file(file) {
            Err(err) if err.kind() != io::ErrorKind::NotFound => Err(err),
            _ => Ok(()),
        }
    }

    /// True when a day has gone by. A clock that was set back counts as well.
    fn due() -> bool {
        let last = file("asked").and_then(|f| fs::metadata(f).ok()?.modified().ok());
        last.is_none_or(|last| last.elapsed().map_or(true, |gone| gone >= DAY))
    }

    fn start(args: &[&str]) -> io::Result<Child> {
        Command::new(std::env::current_exe()?).args(args).spawn()
    }

    /// Asks if it is time to.
    pub fn ask_if_due() {
        if wanted() == Some(true) && due() {
            let _ = start(&[FLAG]);
        }
    }

    /// Goes on asking, day after day, for as long as the numbers run.
    pub fn keep_asking() {
        thread::spawn(|| {
            // The first minutes after logging on belong to everything else.
            thread::sleep(Duration::from_secs(150));
            loop {
                ask_if_due();
                thread::sleep(Duration::from_secs(60 * 60));
            }
        });
    }

    /// Asks because the reader wants to know.
    pub fn ask_now() -> UnboundedReceiver<Asked> {
        let (send, receive) = unbounded();
        thread::spawn(move || {
            let code = start(&[FLAG, NOW]).and_then(|mut child| child.wait());
            let asked = match code.ok().and_then(|code| code.code()) {
                Some(0) => Asked::Latest,
                Some(10) => Asked::New,
                Some(11) => Asked::Shut,
                _ => Asked::Failed,
            };
            drop(send.unbounded_send(asked));
        });
        receive
    }

    /// The whole life of the copy that asks. The number it returns says how it went.
    pub fn run(now: bool) -> i32 {
        words::set_english(system::prefers_english());
        match renew(now) {
            Ok(End::Latest) => 0,
            Ok(End::New(_)) => 10,
            Ok(End::Shut(_)) => 11,
            Err(err) => {
                // The last reason is worth keeping: nobody is there to be told.
                if let Some(file) = file("update-failed") {
                    let _ = fs::write(file, format!("{err}\n"));
                }
                1
            }
        }
    }

    fn renew(now: bool) -> io::Result<End> {
        let (Some(home), Some(asked)) = (home(), file("asked")) else {
            return Ok(End::Latest);
        };
        fs::create_dir_all(asked.parent().unwrap_or(&asked))?;
        // Held open, and by one at a time.
        let _only = match fs::File::options()
            .write(true)
            .create(true)
            .truncate(true)
            .share_mode(0)
            .open(asked.with_file_name("updating"))
        {
            Ok(file) => file,
            Err(_) if !now => return Ok(End::Latest),
            Err(err) => return Err(err),
        };
        fs::write(&asked, "")?;

        let exe = std::env::current_exe()?;
        let refused = file("refused").and_then(|f| fs::read_to_string(f).ok());
        let Some(letter) = look(&home, own())? else {
            return Ok(End::Latest);
        };
        let version = letter.version;
        if refused.and_then(|text| text.trim().parse().ok()) == Some(version) {
            // It did not start on this computer once already.
            return Ok(End::Latest);
        }
        place::tidy(&exe, "new");
        let new = place::beside(&exe, version, "new");
        match fetch(&home, &letter, &new) {
            Err(err) if err.kind() == io::ErrorKind::PermissionDenied => return Ok(End::Shut(letter)),
            other => other?,
        }
        while !now && quiet() < STILL {
            thread::sleep(Duration::from_secs(5));
        }
        // It may have been turned off, or renewed by hand, while this one waited.
        if !now && wanted() != Some(true) {
            return fs::remove_file(new).map(|()| End::Latest);
        }
        place::swap(&exe, &new, own())?;
        if works() {
            tell(&letter);
            let _ = fs::remove_file(asked.with_file_name("update-failed"));
            return Ok(End::New(letter));
        }
        place::back(&exe, own())?;
        if let Some(file) = file("refused") {
            let _ = fs::write(file, version.to_string());
        }
        if numbers::wanted() {
            numbers::turn(true)?;
        }
        Err(io::Error::other(format!("version {version} did not start")))
    }

    /// Lets the new version put itself in the place of the old one.
    fn works() -> bool {
        let Ok(mut child) = start(&[RENEW]) else { return false };
        let since = Instant::now();
        while since.elapsed() < PATIENCE {
            match child.try_wait() {
                Ok(Some(code)) => return code.success(),
                Ok(None) => thread::sleep(Duration::from_millis(50)),
                Err(_) => break,
            }
        }
        let _ = child.kill();
        let _ = child.wait();
        false
    }

    /// What the new version does first: its numbers take over from the old ones.
    pub fn take_over() -> i32 {
        if !numbers::wanted() {
            return 0;
        }
        if numbers::turn(true).is_err() {
            return 1;
        }
        for _ in 0..200 {
            if re_arrange_glass::current() {
                return 0;
            }
            thread::sleep(Duration::from_millis(50));
        }
        1
    }

    fn tell(letter: &Letter) {
        if let Some(file) = file("news") {
            let _ = fs::write(
                file,
                format!("{}\n{}\n{}\n", letter.version, letter.news[0], letter.news[1]),
            );
        }
    }

    /// The version that was put in place last, and what is new in it.
    fn news() -> Option<(Version, [String; 2])> {
        let text = fs::read_to_string(file("news")?).ok()?;
        let mut lines = text.lines();
        Some((
            lines.next()?.parse().ok()?,
            [lines.next()?.into(), lines.next()?.into()],
        ))
    }

    /// The newer version that waits where this one, still open, was started from.
    pub fn ready() -> Option<String> {
        let (version, _) = news()?;
        let exe = std::env::current_exe().ok()?;
        (version > own() && place::beside(&exe, own(), "old").exists()).then(|| version.to_string())
    }

    /// What is new in this very version, if it came as an update.
    pub fn new_here() -> Option<[String; 2]> {
        news().filter(|(version, _)| *version == own()).map(|(_, news)| news)
    }

    /// Clears away the version before this one.
    pub fn tidy() {
        if let Ok(exe) = std::env::current_exe() {
            place::tidy(&exe, "old");
        }
    }

    /// Opens the new version on the same folder.
    pub fn open(folder: Option<&std::path::Path>) -> io::Result<()> {
        let mut new = Command::new(std::env::current_exe()?);
        if let Some(folder) = folder {
            new.arg(folder);
        }
        new.spawn().map(drop)
    }

    #[test]
    fn asked_once_a_day_and_never_when_off() {
        let file = file("asked").unwrap();
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        let _ = fs::remove_file(&file);
        assert!(due(), "never asked");
        fs::write(&file, "").unwrap();
        assert!(!due(), "just asked");
        let set = |time| {
            fs::File::options()
                .write(true)
                .open(&file)
                .unwrap()
                .set_modified(time)
                .unwrap()
        };
        let now = std::time::SystemTime::now();
        set(now - DAY + Duration::from_secs(60));
        assert!(!due());
        set(now - DAY);
        assert!(due());
        set(now + DAY);
        assert!(due(), "the clock was set back");
        fs::remove_file(&file).unwrap();
    }
}

/// macOS and Linux do not have this yet.
#[cfg(not(windows))]
mod none {
    use super::Asked;
    use iced::futures::channel::mpsc::{unbounded, UnboundedReceiver};

    pub fn wanted() -> Option<bool> {
        None
    }
    pub fn turn(_: bool) -> std::io::Result<()> {
        Ok(())
    }
    pub fn ask_if_due() {}
    pub fn ask_now() -> UnboundedReceiver<Asked> {
        unbounded().1
    }
    pub fn run(_: bool) -> i32 {
        0
    }
    pub fn take_over() -> i32 {
        0
    }
    pub fn ready() -> Option<String> {
        None
    }
    pub fn new_here() -> Option<[String; 2]> {
        None
    }
    pub fn tidy() {}
    pub fn open(_: Option<&std::path::Path>) -> std::io::Result<()> {
        Ok(())
    }
}
#[cfg(not(windows))]
pub use none::*;
