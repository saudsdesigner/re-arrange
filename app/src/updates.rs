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

use crate::{numbers, system, words};
use iced::futures::channel::mpsc::{unbounded, UnboundedReceiver};
use re_arrange_update::{bring, look, place, quiet, End, Letter, Version, HOME};
use std::{
    fs, io,
    path::{Path, PathBuf},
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

/// None while there is no place that new versions could come from, or none to put them.
pub fn wanted() -> Option<bool> {
    home()
        .filter(|_| target().is_some())
        .map(|_| !file("updates-off").is_some_and(|f| f.exists()))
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

fn start(exe: &Path, args: &[&str]) -> io::Result<Child> {
    Command::new(exe).args(args).spawn()
}

/// What a new version takes the place of: this very copy, or the one in the reader's own
/// folder where this one lies among the files of the system.
fn target() -> Option<PathBuf> {
    let exe = system::exe().ok()?;
    #[cfg(target_os = "linux")]
    if own_copy::is_root() {
        return None;
    } else if own_copy::belongs_to_the_system(&exe) {
        return own_copy::path();
    }
    let body = place::body(&exe);
    // Outside its folder there is nothing on macOS that could be exchanged.
    (cfg!(not(target_os = "macos")) || body != exe).then_some(body)
}

/// The file to start in what `target` gives.
fn inside(body: &Path) -> PathBuf {
    match body.extension() {
        Some(end) if cfg!(target_os = "macos") && end == "app" => body.join("Contents/MacOS/re-arrange"),
        _ => body.into(),
    }
}

/// Asks if it is time to.
pub fn ask_if_due() {
    if wanted() == Some(true) && due() {
        let child = system::exe().and_then(|exe| start(&exe, &[FLAG]));
        // On Unix one that has ended stays on the list until somebody asks how it went.
        #[cfg(unix)]
        thread::spawn(|| child.and_then(|mut child| child.wait()));
        #[cfg(windows)]
        drop(child);
    }
}

/// Goes on asking, day after day, for as long as the numbers run.
#[cfg(windows)]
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
        let code = system::exe()
            .and_then(|exe| start(&exe, &[FLAG, NOW]))
            .and_then(|mut child| child.wait());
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
    let _only = match alone(&asked.with_file_name("updating")) {
        Ok(file) => file,
        Err(_) if !now => return Ok(End::Latest),
        Err(err) => return Err(err),
    };
    fs::write(&asked, "")?;

    let Some(body) = target() else { return Ok(End::Latest) };
    let refused = file("refused").and_then(|f| fs::read_to_string(f).ok());
    let Some(letter) = look(&home, own())? else {
        return Ok(End::Latest);
    };
    let version = letter.version;
    if refused.and_then(|text| text.trim().parse().ok()) == Some(version) {
        // It did not start on this computer once already.
        return Ok(End::Latest);
    }
    if let Some(folder) = body.parent().filter(|_| !body.exists()) {
        fs::create_dir_all(folder)?;
    }
    place::tidy(&body, "new");
    let new = place::beside(&body, version, "new");
    use io::ErrorKind::{PermissionDenied, ReadOnlyFilesystem};
    match bring(&home, &letter, &new, &asked.with_file_name("unpacking")) {
        Err(err) if matches!(err.kind(), PermissionDenied | ReadOnlyFilesystem) => return Ok(End::Shut(letter)),
        other => other?,
    }
    while !now && quiet() < STILL {
        thread::sleep(Duration::from_secs(5));
    }
    // It may have been turned off, or renewed by hand, while this one waited.
    if !now && wanted() != Some(true) {
        place::clear(&new);
        return Ok(End::Latest);
    }
    if let Err(err) = place::swap(&body, &new, own()) {
        place::clear(&new);
        return match err.kind() {
            PermissionDenied | ReadOnlyFilesystem => Ok(End::Shut(letter)),
            _ => Err(err),
        };
    }
    if works(&inside(&body)) {
        #[cfg(target_os = "linux")]
        own_copy::note(&body, version)?;
        tell(&letter);
        let _ = fs::remove_file(asked.with_file_name("update-failed"));
        return Ok(End::New(letter));
    }
    place::back(&body, own())?;
    if let Some(file) = file("refused") {
        let _ = fs::write(file, version.to_string());
    }
    if numbers::wanted() {
        numbers::turn(true)?;
    }
    Err(io::Error::other(format!("version {version} did not start")))
}

/// Opens a file that nobody else can hold at the same time.
#[cfg(windows)]
fn alone(file: &Path) -> io::Result<fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    let mut open = fs::File::options();
    open.write(true).create(true).truncate(true).share_mode(0).open(file)
}

#[cfg(unix)]
fn alone(file: &Path) -> io::Result<fs::File> {
    let file = fs::File::create(file)?;
    file.try_lock()?;
    Ok(file)
}

/// Lets the new version put itself in the place of the old one.
fn works(exe: &Path) -> bool {
    let Ok(mut child) = start(exe, &[RENEW]) else {
        return false;
    };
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
    #[cfg(windows)]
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
    let body = target()?;
    // The first copy in a folder of its own had none before it.
    let there =
        place::beside(&body, own(), "old").exists() || (body.exists() && inside(&body) != system::exe().ok()?);
    (version > own() && there).then(|| version.to_string())
}

/// What is new in this very version, if it came as an update.
pub fn new_here() -> Option<[String; 2]> {
    news().filter(|(version, _)| *version == own()).map(|(_, news)| news)
}

/// Clears away the version before this one.
pub fn tidy() {
    if let Some(body) = target() {
        place::tidy(&body, "old");
    }
}

/// Opens the new version on the same folder.
pub fn open(folder: Option<&Path>) -> io::Result<()> {
    let body = target().ok_or(io::ErrorKind::NotFound)?;
    #[cfg(not(target_os = "macos"))]
    let mut new = Command::new(inside(&body));
    // Only so does it come to the front with its name and icon.
    #[cfg(target_os = "macos")]
    let mut new = Command::new("/usr/bin/open");
    #[cfg(target_os = "macos")]
    new.arg("-n").arg(&body).args(folder.map(|_| "--args"));
    if let Some(folder) = folder {
        new.arg(folder);
    }
    new.spawn().map(drop)
}

/// A package for Linux puts the program where only an administrator may change it. New
/// versions then go into the reader's own folder, and the installed one starts the newest.
#[cfg(target_os = "linux")]
mod own_copy {
    use super::*;
    use std::os::unix::{fs::MetadataExt, process::CommandExt};

    fn folder() -> Option<PathBuf> {
        let apart = if re_arrange_core::testing() { " test" } else { "" };
        Some(dirs::data_dir()?.join(format!("RE Arrange{apart}")))
    }

    pub fn path() -> Option<PathBuf> {
        Some(folder()?.join("re-arrange"))
    }

    /// Whoever may do everything never runs or replaces what a reader could have changed.
    pub fn is_root() -> bool {
        fs::metadata("/proc/self").map_or(true, |own| own.uid() == 0)
    }

    pub fn belongs_to_the_system(exe: &Path) -> bool {
        ["/usr", "/opt", "/bin"].iter().any(|place| exe.starts_with(place))
    }

    /// Only a copy that has been noted down as working is ever started.
    pub fn note(body: &Path, version: Version) -> io::Result<()> {
        match folder().filter(|folder| body.starts_with(folder)) {
            Some(folder) => fs::write(folder.join("version"), version.to_string()),
            None => Ok(()),
        }
    }

    pub fn hand_over() {
        let (Some(folder), Some(copy), Ok(exe)) = (folder(), path(), system::exe()) else {
            return;
        };
        if is_root() || !belongs_to_the_system(&exe) || !copy.exists() {
            return;
        }
        let version = fs::read_to_string(folder.join("version")).unwrap_or_default();
        if version
            .trim()
            .parse::<Version>()
            .map_or(true, |version| version <= own())
        {
            return;
        }
        // It takes this mark away once its window is there. Where it is still lying about,
        // the last start came to nothing, and this version is the better one.
        let mark = folder.join("starting");
        if let Ok(last) = fs::metadata(&mark).and_then(|mark| mark.modified()) {
            if last.elapsed().is_ok_and(|gone| gone > Duration::from_secs(30)) {
                let _ = fs::remove_file(folder.join("version"));
                let _ = fs::remove_file(&mark);
                if let Some(file) = file("refused") {
                    let _ = fs::write(file, version);
                }
            }
            return;
        }
        if fs::write(&mark, "").is_ok() {
            // Comes back only if it could not be started.
            let _ = Command::new(&copy).args(std::env::args_os().skip(1)).exec();
            let _ = fs::remove_file(mark);
        }
    }

    pub fn arrived() {
        if let Some(folder) = folder().filter(|folder| system::exe().is_ok_and(|exe| exe.starts_with(folder))) {
            let _ = fs::remove_file(folder.join("starting"));
        }
    }
}
#[cfg(target_os = "linux")]
pub use own_copy::{arrived, hand_over};
#[cfg(not(target_os = "linux"))]
pub fn hand_over() {}
#[cfg(not(target_os = "linux"))]
pub fn arrived() {}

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
