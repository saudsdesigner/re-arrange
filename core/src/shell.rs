//! The "right-click a folder" entry. It is a plain menu command that
//! starts RE Arrange as its own process; nothing is loaded into the file manager.

use std::{io, path::Path};

pub use platform::{disable, enable, exists, is_enabled};
#[cfg(windows)]
pub use platform::{take_over, user};

#[cfg(windows)]
mod platform {
    use super::*;
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};

    // Current user only: no administrator rights, and no other program's keys are touched.
    const KEYS: [&str; 3] = [
        r"Software\Classes\Directory\shell\REArrange",
        r"Software\Classes\Directory\Background\shell\REArrange",
        r"Software\Classes\Drive\shell\REArrange",
    ];
    /// The same places from when the program was called RE Range.
    const OLD: [&str; 3] = [
        r"Software\Classes\Directory\shell\RERange",
        r"Software\Classes\Directory\Background\shell\RERange",
        r"Software\Classes\Drive\shell\RERange",
    ];

    /// Where everything the program sets lives.
    pub fn user() -> io::Result<RegKey> {
        let user = RegKey::predef(HKEY_CURRENT_USER);
        if crate::testing() {
            return Ok(user.create_subkey(r"Software\RE Arrange test")?.0);
        }
        Ok(user)
    }

    fn command(exe: &Path) -> String {
        format!("\"{}\" \"%V\"", exe.display())
    }

    pub fn enable(exe: &Path, label: &str) -> io::Result<()> {
        let user = user()?;
        for key in KEYS {
            let (entry, _) = user.create_subkey(key)?;
            entry.set_value("", &label)?;
            entry.set_value("Icon", &format!("\"{}\"", exe.display()))?;
            let (cmd, _) = entry.create_subkey("command")?;
            cmd.set_value("", &command(exe))?;
        }
        Ok(())
    }

    pub fn disable() -> io::Result<()> {
        remove(KEYS)
    }

    /// An entry that was switched on under the old name moves to the new one.
    /// Without one nothing is switched on.
    pub fn take_over(exe: &Path, label: &str) -> io::Result<()> {
        if user()?.open_subkey(OLD[0]).is_err() {
            return Ok(());
        }
        enable(exe, label)?;
        remove(OLD)
    }

    fn remove(keys: [&str; 3]) -> io::Result<()> {
        let user = user()?;
        for key in keys {
            match user.delete_subkey_all(key) {
                Err(err) if err.kind() != io::ErrorKind::NotFound => return Err(err),
                _ => {}
            }
        }
        Ok(())
    }

    /// True when there is an entry, whichever copy of the program it starts.
    pub fn exists() -> bool {
        user().is_ok_and(|user| user.open_subkey(KEYS[0]).is_ok())
    }

    /// True only when the entry starts this very copy of the program.
    pub fn is_enabled(exe: &Path) -> bool {
        user()
            .and_then(|user| user.open_subkey(format!("{}\\command", KEYS[0])))
            .and_then(|key| key.get_value::<String, _>(""))
            .is_ok_and(|value| value == command(exe))
    }

    #[test]
    fn the_menu_entry_comes_and_goes() {
        let exe = Path::new(r"C:\Program Files\RE Arrange\RE Arrange.exe");
        assert!(!is_enabled(exe));
        enable(exe, "اكشف").unwrap();
        assert!(is_enabled(exe));
        assert!(
            !is_enabled(Path::new(r"C:\old\RE Arrange.exe")),
            "another copy is not this one"
        );
        assert!(exists(), "but there is an entry");
        disable().unwrap();
        assert!(!is_enabled(exe) && !exists());
        disable().expect("removing it twice is fine");

        take_over(exe, "اكشف").unwrap();
        assert!(!is_enabled(exe), "it was off, so it stays off");
        for key in OLD {
            user().unwrap().create_subkey(format!("{key}\\command")).unwrap();
        }
        take_over(exe, "اكشف").unwrap();
        assert!(is_enabled(exe));
        assert!(OLD.iter().all(|key| user().unwrap().open_subkey(key).is_err()));
        RegKey::predef(HKEY_CURRENT_USER)
            .delete_subkey_all(r"Software\RE Arrange test")
            .unwrap();
    }
}

/// A Finder Quick Action: right-click a folder, then Quick Actions.
#[cfg(target_os = "macos")]
mod platform {
    use super::*;
    use std::{fs, path::PathBuf};

    fn bundle() -> io::Result<PathBuf> {
        let home = std::env::var_os("HOME").ok_or(io::ErrorKind::NotFound)?;
        Ok(PathBuf::from(home).join("Library/Services/RE Arrange.workflow"))
    }

    pub fn enable(exe: &Path, label: &str) -> io::Result<()> {
        let contents = bundle()?.join("Contents");
        fs::create_dir_all(&contents)?;
        fs::write(contents.join("Info.plist"), files::service_info(label))?;
        fs::write(contents.join("document.wflow"), files::service_action(exe))
    }

    pub fn disable() -> io::Result<()> {
        gone(fs::remove_dir_all(bundle()?))
    }

    pub fn exists() -> bool {
        bundle().is_ok_and(|b| b.exists())
    }

    pub fn is_enabled(exe: &Path) -> bool {
        bundle()
            .and_then(|b| fs::read_to_string(b.join("Contents/document.wflow")))
            .is_ok_and(|text| text == files::service_action(exe))
    }
}

/// One small file for each of the common file managers: Files (GNOME),
/// Dolphin (KDE) and Nemo (Cinnamon).
#[cfg(all(unix, not(target_os = "macos")))]
mod platform {
    use super::*;
    use std::{fs, os::unix::fs::PermissionsExt, path::PathBuf};

    fn entries(exe: &Path, label: &str) -> io::Result<[(PathBuf, String); 3]> {
        let data = match std::env::var_os("XDG_DATA_HOME") {
            Some(dir) => PathBuf::from(dir),
            None => PathBuf::from(std::env::var_os("HOME").ok_or(io::ErrorKind::NotFound)?).join(".local/share"),
        };
        Ok([
            (data.join("nautilus/scripts/RE Arrange"), files::nautilus(exe)),
            (
                data.join("kio/servicemenus/re-arrange.desktop"),
                files::dolphin(exe, label),
            ),
            (
                data.join("nemo/actions/re-arrange.nemo_action"),
                files::nemo(exe, label),
            ),
        ])
    }

    pub fn enable(exe: &Path, label: &str) -> io::Result<()> {
        for (path, text) in entries(exe, label)? {
            fs::create_dir_all(path.parent().unwrap_or(&path))?;
            fs::write(&path, text)?;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755))?;
        }
        Ok(())
    }

    pub fn disable() -> io::Result<()> {
        for (path, _) in entries(Path::new(""), "")? {
            gone(fs::remove_file(path))?;
        }
        Ok(())
    }

    pub fn exists() -> bool {
        entries(Path::new(""), "").is_ok_and(|[(path, _), ..]| path.exists())
    }

    pub fn is_enabled(exe: &Path) -> bool {
        entries(exe, "")
            .and_then(|[(path, text), ..]| Ok(fs::read_to_string(path)? == text))
            .unwrap_or(false)
    }
}

/// Already not there is as good as removed.
#[cfg(unix)]
fn gone(result: io::Result<()>) -> io::Result<()> {
    match result {
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

/// The text of those files. Built on every system so it can be tested on any.
#[cfg(any(unix, test))]
mod files {
    use std::path::Path;

    /// A path as one word for `sh`, whatever characters it holds.
    fn sh(path: &Path) -> String {
        format!("'{}'", path.display().to_string().replace('\'', r"'\''"))
    }

    /// A path as one word on a desktop file's `Exec` line.
    fn exec(path: &Path) -> String {
        let mut out = String::from("\"");
        for c in path.display().to_string().chars() {
            match c {
                '%' => out.push_str("%%"),
                '"' | '`' | '$' => out.extend(["\\\\", &c.to_string()]),
                '\\' => out.push_str("\\\\\\\\"),
                _ => out.push(c),
            }
        }
        out + "\""
    }

    fn xml(text: &str) -> String {
        text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
    }

    #[cfg_attr(target_os = "macos", allow(dead_code))]
    pub fn nautilus(exe: &Path) -> String {
        format!(
            "#!/bin/sh\nfor folder in \"$@\"; do\n  {} \"$PWD/$folder\" &\ndone\n",
            sh(exe)
        )
    }

    #[cfg_attr(target_os = "macos", allow(dead_code))]
    pub fn dolphin(exe: &Path, label: &str) -> String {
        format!(
            "[Desktop Entry]\nType=Service\nMimeType=inode/directory;\nActions=look\n\n\
             [Desktop Action look]\nName={label}\nExec={} %f\n",
            exec(exe)
        )
    }

    #[cfg_attr(target_os = "macos", allow(dead_code))]
    pub fn nemo(exe: &Path, label: &str) -> String {
        format!(
            "[Nemo Action]\nName={label}\nExec={} %F\nSelection=s\nExtensions=dir;\nQuote=double\n",
            exec(exe)
        )
    }

    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub fn service_info(label: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>NSServices</key><array><dict>
<key>NSMenuItem</key><dict><key>default</key><string>{}</string></dict>
<key>NSMessage</key><string>runWorkflowAsService</string>
<key>NSRequiredContext</key><dict><key>NSApplicationIdentifier</key><string>com.apple.finder</string></dict>
<key>NSSendFileTypes</key><array><string>public.folder</string></array>
</dict></array>
</dict></plist>
"#,
            xml(label)
        )
    }

    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub fn service_action(exe: &Path) -> String {
        let script = format!(
            "for folder in \"$@\"; do\n  {} \"$folder\" >/dev/null 2>&1 &\ndone",
            sh(exe)
        );
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>AMApplicationVersion</key><string>2.10</string>
<key>AMDocumentVersion</key><string>2</string>
<key>actions</key><array><dict><key>action</key><dict>
<key>AMAccepts</key><dict><key>Container</key><string>List</string><key>Optional</key><true/><key>Types</key><array><string>com.apple.cocoa.string</string></array></dict>
<key>AMActionVersion</key><string>2.0.3</string>
<key>AMProvides</key><dict><key>Container</key><string>List</string><key>Types</key><array><string>com.apple.cocoa.string</string></array></dict>
<key>ActionBundlePath</key><string>/System/Library/Automator/Run Shell Script.action</string>
<key>ActionName</key><string>Run Shell Script</string>
<key>ActionParameters</key><dict>
<key>COMMAND_STRING</key><string>{}</string>
<key>CheckedForUserDefaultShell</key><true/>
<key>inputMethod</key><integer>1</integer>
<key>shell</key><string>/bin/sh</string>
<key>source</key><string></string>
</dict>
<key>BundleIdentifier</key><string>com.apple.RunShellScript</string>
<key>CFBundleVersion</key><string>2.0.3</string>
<key>Class Name</key><string>RunShellScriptAction</string>
</dict></dict></array>
<key>connectors</key><dict/>
<key>workflowMetaData</key><dict>
<key>serviceInputTypeIdentifier</key><string>com.apple.Automator.fileSystemObject.folder</string>
<key>serviceOutputTypeIdentifier</key><string>com.apple.Automator.nothing</string>
<key>serviceApplicationBundleID</key><string>com.apple.finder</string>
<key>workflowTypeIdentifier</key><string>com.apple.Automator.servicesMenu</string>
</dict>
</dict></plist>
"#,
            xml(&script)
        )
    }

    #[test]
    fn awkward_paths_stay_one_word() {
        let exe = Path::new("/home/a b/it's & 100%/re-arrange");
        assert!(nautilus(exe).contains(r"'/home/a b/it'\''s & 100%/re-arrange' "));
        assert!(dolphin(exe, "x").contains("Exec=\"/home/a b/it's & 100%%/re-arrange\" %f"));
        assert!(nemo(exe, "x").contains("100%%/re-arrange\" %F"));
        assert!(service_action(exe).contains("&amp; 100%/re-arrange"));
        assert!(service_info("a < b").contains("a &lt; b"));
    }
}
