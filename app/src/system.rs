//! The few things that differ between operating systems.

use std::{
    io,
    path::{Path, PathBuf},
    process::Command,
};

/// Cleans up a folder path handed over by a file manager.
/// Windows turns `"C:\"` into `C:"` on the way.
pub fn argument(raw: &str) -> PathBuf {
    let path = raw.trim().trim_matches('"');
    if path.len() == 2 && path.ends_with(':') {
        return format!("{path}\\").into();
    }
    path.into()
}

/// Where this program was started from. Asked for once at the very start: Linux tells of
/// the place it is in now, and an update moves it aside while it still runs.
pub fn exe() -> io::Result<PathBuf> {
    static EXE: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    match EXE.get() {
        Some(exe) => Ok(exe.clone()),
        None => std::env::current_exe().map(|exe| EXE.get_or_init(|| exe).clone()),
    }
}

/// Where a reader who likes the program can support it. Without a page there is no button.
pub const SUPPORT: &str = include_str!("../../support.txt").trim_ascii();

/// Opens that page in the reader's own browser.
pub fn support() -> io::Result<()> {
    let open = if cfg!(windows) {
        "explorer.exe"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    Command::new(open).arg(SUPPORT).spawn().map(drop)
}

/// Shows an item in the system's own file manager. Never runs the file.
pub fn reveal(path: &Path, is_folder: bool) -> io::Result<()> {
    #[cfg(windows)]
    let spawned = {
        use std::os::windows::process::CommandExt;
        let select = if is_folder { "" } else { "/select," };
        Command::new("explorer.exe")
            .raw_arg(format!("{select}\"{}\"", path.display()))
            .spawn()
    };
    #[cfg(target_os = "macos")]
    let spawned = {
        let mut open = Command::new("open");
        if !is_folder {
            open.arg("-R");
        }
        open.arg(path).spawn()
    };
    #[cfg(all(unix, not(target_os = "macos")))]
    let spawned = {
        let folder = if is_folder { path } else { path.parent().unwrap_or(path) };
        Command::new("xdg-open").arg(folder).spawn()
    };
    spawned.map(drop)
}

/// A drive, and how full it is where that is known without delay.
#[derive(Clone, Debug, PartialEq)]
pub struct Drive {
    pub path: PathBuf,
    /// A stick or a card, which comes and goes.
    pub removable: bool,
    /// Its free bytes and all of them.
    pub room: Option<(u64, u64)>,
}

#[cfg(windows)]
pub fn drives() -> Vec<Drive> {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetLogicalDrives() -> u32;
        fn GetDriveTypeW(root: *const u16) -> u32;
        fn GetDiskFreeSpaceExW(root: *const u16, free: *mut u64, all: *mut u64, spare: *mut u64) -> i32;
    }
    const REMOVABLE: u32 = 2;
    const FIXED: u32 = 3;
    let mask = unsafe { GetLogicalDrives() };
    (0..26u8)
        .filter(|bit| mask & (1 << bit) != 0)
        .filter_map(|bit| {
            let root = format!("{}:\\", (b'A' + bit) as char);
            let wide: Vec<u16> = root.encode_utf16().chain([0]).collect();
            // Network and optical drives can stall for seconds, so they are not probed.
            let kind = unsafe { GetDriveTypeW(wide.as_ptr()) };
            if !matches!(kind, REMOVABLE | FIXED) {
                return None;
            }
            // An empty card reader answers with a box on the screen, so only
            // the drives that stay are asked how full they are.
            let (mut free, mut all) = (0, 0);
            let answered = kind == FIXED
                && unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut free, &mut all, std::ptr::null_mut()) } != 0;
            Some(Drive {
                path: root.into(),
                removable: kind == REMOVABLE,
                room: (answered && all > 0).then_some((free.min(all), all)),
            })
        })
        .collect()
}

#[cfg(target_os = "macos")]
pub fn drives() -> Vec<Drive> {
    roots(&["/", "/Volumes"])
}

#[cfg(all(unix, not(target_os = "macos")))]
pub fn drives() -> Vec<Drive> {
    roots(&["/"])
}

#[cfg(not(windows))]
fn roots(paths: &[&str]) -> Vec<Drive> {
    paths
        .iter()
        .map(|path| Drive {
            path: path.into(),
            removable: false,
            room: None,
        })
        .collect()
}

/// Gives the window its icon in the very sizes the title bar and the taskbar
/// show, so the system does not have to shrink a bigger one.
#[cfg(windows)]
pub fn wear_icon(window: u64) {
    #[link(name = "user32")]
    extern "system" {
        fn GetDpiForWindow(window: isize) -> u32;
        fn GetSystemMetricsForDpi(index: i32, dpi: u32) -> i32;
        fn LoadImageW(module: isize, name: usize, kind: u32, w: i32, h: i32, flags: u32) -> isize;
        fn SendMessageW(window: isize, message: u32, w: usize, l: isize) -> isize;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(name: *const u16) -> isize;
    }
    const OWN_ICON: usize = 1;
    const IMAGE_ICON: u32 = 1;
    const WM_SETICON: u32 = 0x80;
    const SM_CXSMICON: i32 = 49;
    let window = window as isize;
    unsafe {
        let dpi = GetDpiForWindow(window).max(96);
        // The taskbar draws at 24 points, less than the "big" size of old.
        let sizes = [GetSystemMetricsForDpi(SM_CXSMICON, dpi), (24 * dpi / 96) as i32];
        for (which, size) in sizes.into_iter().enumerate() {
            let icon = LoadImageW(GetModuleHandleW(std::ptr::null()), OWN_ICON, IMAGE_ICON, size, size, 0);
            if icon != 0 {
                SendMessageW(window, WM_SETICON, which, icon);
            }
        }
    }
}

#[cfg(not(windows))]
pub fn wear_icon(_: u64) {}

/// Follows the system's "show animations" setting.
#[cfg(windows)]
pub fn motion() -> bool {
    #[link(name = "user32")]
    extern "system" {
        fn SystemParametersInfoW(action: u32, param: u32, value: *mut i32, flags: u32) -> i32;
    }
    const SPI_GETCLIENTAREAANIMATION: u32 = 0x1042;
    let mut on = 1;
    unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, &mut on, 0) };
    on != 0
}

#[cfg(not(windows))]
pub fn motion() -> bool {
    true
}

/// The inside of a window in the sizes of the desktop, however large its contents
/// are drawn.
#[cfg(windows)]
pub fn inside(window: u64) -> Option<(f32, f32)> {
    #[repr(C)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }
    #[link(name = "user32")]
    extern "system" {
        fn GetClientRect(window: isize, rect: *mut Rect) -> i32;
        fn GetDpiForWindow(window: isize) -> u32;
    }
    let mut rect = Rect {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let (told, dpi) = unsafe {
        let told = GetClientRect(window as isize, &mut rect) != 0;
        (told, GetDpiForWindow(window as isize))
    };
    let step = dpi as f32 / 96.0;
    (told && dpi > 0 && rect.right > 0 && rect.bottom > 0)
        .then(|| (rect.right as f32 / step, rect.bottom as f32 / step))
}

#[cfg(not(windows))]
pub fn inside(_: u64) -> Option<(f32, f32)> {
    None
}

/// How many pictures a second the main screen shows.
#[cfg(windows)]
pub fn refresh() -> u32 {
    #[link(name = "user32")]
    extern "system" {
        fn GetDC(window: isize) -> isize;
        fn ReleaseDC(window: isize, dc: isize) -> i32;
    }
    #[link(name = "gdi32")]
    extern "system" {
        fn GetDeviceCaps(dc: isize, index: i32) -> i32;
    }
    const VREFRESH: i32 = 116;
    unsafe {
        let screen = GetDC(0);
        let rate = GetDeviceCaps(screen, VREFRESH);
        ReleaseDC(0, screen);
        rate.max(0) as u32
    }
}

/// Where the system does not say, a rate that any screen of today can use.
#[cfg(not(windows))]
pub fn refresh() -> u32 {
    120
}

/// The folder of the few small files the program remembers things in.
pub fn settings(name: &str) -> Option<PathBuf> {
    let apart = if cfg!(test) || re_arrange_core::testing() {
        " test"
    } else {
        ""
    };
    Some(dirs::config_dir()?.join(format!("{name}{apart}")))
}

/// The chosen language.
fn language_file() -> Option<PathBuf> {
    Some(settings("RE Arrange")?.join("language"))
}

/// True once ever. Not being able to note it down counts as no, or else what the
/// reader switches off would come back with every start.
pub fn first_start() -> bool {
    settings("RE Arrange").is_some_and(|folder| first_in(&folder))
}

fn first_in(folder: &std::path::Path) -> bool {
    std::fs::create_dir_all(folder).is_ok()
        && std::fs::File::options()
            .write(true)
            .create_new(true)
            .open(folder.join("set-up"))
            .is_ok()
}

#[test]
fn the_first_start_comes_once() {
    let folder = std::env::temp_dir().join(format!("re-arrange-first-{}", std::process::id()));
    assert!(first_in(&folder));
    assert!(!first_in(&folder));
    std::fs::remove_dir_all(&folder).unwrap();
    std::fs::write(&folder, "in the way").unwrap();
    assert!(!first_in(&folder), "nothing can be noted down there");
    std::fs::remove_file(&folder).unwrap();
}

/// English, unless the reader has chosen otherwise.
pub fn prefers_english() -> bool {
    language_file()
        .and_then(|file| std::fs::read_to_string(file).ok())
        .is_none_or(|saved| saved.trim() == "en")
}

pub fn remember_english(on: bool) -> io::Result<()> {
    let Some(file) = language_file() else { return Ok(()) };
    std::fs::create_dir_all(file.parent().unwrap_or(&file))?;
    std::fs::write(file, if on { "en" } else { "ar" })
}
