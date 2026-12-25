use re_arrange_core::{fingerprint, inspect, list, Kind, Progress, Report, PAPERS};
use std::{collections::HashMap, fs, path::PathBuf, sync::Mutex};

struct Temp(PathBuf);
impl Temp {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("re-arrange-{name}-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        Temp(dir)
    }
    fn file(&self, path: &str, size: usize) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, vec![0u8; size]).unwrap();
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn counts_everything_at_every_level() {
    let t = Temp::new("counts");
    t.file("شعار.PSD", 300);
    t.file("صور/أ.jpg", 10);
    t.file("صور/ب.PNG", 20);
    t.file("صور/قديم/ج.jpg", 30);
    t.file("كود/main.rs", 5);
    t.file("README", 1);
    fs::create_dir_all(t.0.join("فاضي")).unwrap();

    let children = Mutex::new(HashMap::new());
    let grandchildren = Mutex::new(HashMap::new());
    let total = inspect(&t.0, &Progress::default(), &|path, report| {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        match report {
            Report::Child(s) => drop(children.lock().unwrap().insert(name, s)),
            Report::Grandchild(s) => drop(grandchildren.lock().unwrap().insert(name, s)),
        }
    })
    .unwrap();

    assert_eq!((total.files, total.folders, total.size, total.depth), (6, 4, 366, 2));
    assert_eq!(total.largest[0].name, "شعار.PSD");
    let images = total.kinds.iter().find(|k| k.kind == Kind::Image).unwrap();
    assert_eq!((images.count, images.size), (3, 60));
    // Six files, so six papers: three images, the design file, the code, the rest.
    let papers: Vec<_> = total.totals().print.iter().flatten().map(|p| p.0).collect();
    assert_eq!(
        papers,
        [
            Kind::Image,
            Kind::Image,
            Kind::Image,
            Kind::Design,
            Kind::Code,
            Kind::Other
        ]
    );

    let children = children.into_inner().unwrap();
    assert_eq!(children.len(), 3);
    assert_eq!((children["صور"].files, children["صور"].folders), (3, 1));
    assert_eq!(children["فاضي"].files, 0);
    assert_eq!(grandchildren.into_inner().unwrap()["قديم"].files, 1);
    assert_eq!(list(&t.0).unwrap().entries.len(), 5);
}

#[test]
fn a_cancelled_walk_stops() {
    let t = Temp::new("cancel");
    t.file("a/b/c.txt", 1);
    let progress = Progress::default();
    progress.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
    let total = inspect(&t.0, &progress, &|_, _| panic!("no reports after cancel")).unwrap();
    assert!(total.cancelled);
}

#[test]
fn a_missing_folder_is_an_error_not_a_crash() {
    assert!(inspect("/no/such/folder".as_ref(), &Progress::default(), &|_, _| {}).is_err());
}

/// Another program holding a file with no sharing at all must not matter, and
/// RE Arrange must not stop that program from deleting it afterwards.
#[cfg(windows)]
#[test]
fn files_locked_by_another_program_are_still_counted() {
    use std::os::windows::fs::OpenOptionsExt;
    let t = Temp::new("locked");
    t.file("in use.docx", 42);
    let path = t.0.join("in use.docx");
    let held = fs::OpenOptions::new().write(true).share_mode(0).open(&path).unwrap();
    assert!(fs::read(&path).is_err(), "the lock is real");
    let total = inspect(&t.0, &Progress::default(), &|_, _| {}).unwrap();
    assert_eq!((total.files, total.size, total.skipped_count), (1, 42, 0));
    drop(held);
    fs::remove_file(&path).unwrap();
}

/// A junction pointing back at its parent would loop forever if followed.
#[cfg(windows)]
#[test]
fn junction_loops_are_not_followed() {
    let t = Temp::new("loop");
    t.file("a/x.txt", 1);
    let link = t.0.join("a").join("back");
    let made = std::process::Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .arg(&link)
        .arg(&t.0)
        .output()
        .unwrap();
    assert!(made.status.success());
    let total = inspect(&t.0, &Progress::default(), &|_, _| {}).unwrap();
    assert_eq!((total.files, total.folders, total.links), (1, 1, 1));
    let inside = list(&t.0.join("a")).unwrap();
    assert!(inside
        .entries
        .iter()
        .any(|e| e.entry_type == re_arrange_core::EntryType::Link));
    fs::remove_dir(&link).unwrap();
}

#[test]
fn a_fingerprint_shows_share_and_weight() {
    let print = fingerprint(&[(Kind::Video, 100, 100 << 30), (Kind::Code, 300, 300 << 8)]);
    let papers: Vec<_> = print.iter().flatten().collect();
    assert_eq!(papers.len(), PAPERS);
    assert_eq!(papers.iter().filter(|p| p.0 == Kind::Video).count(), PAPERS / 4);
    assert_eq!(
        (papers[0].1, papers[PAPERS - 1].1),
        (15, 1),
        "a gigabyte stands tall, 256 bytes barely show"
    );
    assert!(fingerprint(&[]).iter().all(Option::is_none));
}
