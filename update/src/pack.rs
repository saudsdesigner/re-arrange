//! Opens what a new version comes packed in, with the tools every system has for it.

use std::{
    fs, io,
    path::Path,
    process::{Command, Stdio},
};

fn run(tool: &str, args: &[&dyn AsRef<std::ffi::OsStr>]) -> io::Result<()> {
    let mut command = Command::new(tool);
    for arg in args {
        command.arg(arg.as_ref());
    }
    let out = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()?;
    if out.status.success() {
        return Ok(());
    }
    let why = String::from_utf8_lossy(&out.stderr);
    Err(io::Error::other(format!("{tool}: {}", why.trim())))
}

/// On macOS the program is a folder.
#[cfg(target_os = "macos")]
pub fn reserve(new: &Path) -> io::Result<()> {
    fs::create_dir(new)
}

#[cfg(target_os = "macos")]
pub fn open(parcel: &Path, work: &Path, new: &Path) -> io::Result<()> {
    let disk = work.join("disk");
    fs::create_dir(&disk)?;
    run(
        "/usr/bin/hdiutil",
        &[
            &"attach",
            &"-quiet",
            &"-readonly",
            &"-nobrowse",
            &"-noautoopen",
            &"-mountpoint",
            &disk,
            &parcel,
        ],
    )?;
    let copied = run("/usr/bin/ditto", &[&disk.join("RE Arrange.app"), &new]);
    if run("/usr/bin/hdiutil", &[&"detach", &"-quiet", &disk]).is_err() {
        run("/usr/bin/hdiutil", &[&"detach", &"-quiet", &"-force", &disk])?;
    }
    copied?;
    // Every byte is as it was when the program was put together.
    run("/usr/bin/codesign", &[&"--verify", &"--strict", &new])
}

#[cfg(not(target_os = "macos"))]
pub fn reserve(new: &Path) -> io::Result<()> {
    fs::File::create(new).map(drop)
}

#[cfg(not(target_os = "macos"))]
pub fn open(parcel: &Path, work: &Path, new: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    const INSIDE: &str = "RE Arrange/re-arrange";
    run("tar", &[&"-xzf", &parcel, &"-C", &work, &INSIDE])?;
    fs::copy(work.join(INSIDE), new)?;
    fs::set_permissions(new, fs::Permissions::from_mode(0o755))?;
    fs::File::open(new)?.sync_all()
}
