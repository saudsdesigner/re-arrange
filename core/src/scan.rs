//! Parallel, read-only directory walk.

use std::{
    fs::{self, DirEntry, Metadata},
    io,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
        Arc,
    },
    time::UNIX_EPOCH,
};

use rayon::prelude::*;
use rustc_hash::FxHashMap;
use serde::Serialize;

use crate::{
    deep::{Deep, Heavy},
    kinds::{kind_of, Kind, KINDS},
    signs,
};

const TOP: usize = 5;
const MAX_SKIPPED: usize = 50;
/// Arrivals remembered for each folder. Beyond this it is only said that there are more.
pub const CAME: usize = 100;

// ---------------------------------------------------------------- extensions

/// A lowercase extension of up to 16 bytes packed into an integer, so counting
/// a file needs no allocation. 0 means "no extension".
type ExtKey = u128;

fn ext_key(name: &str) -> ExtKey {
    let Some(dot) = name.rfind('.') else { return 0 };
    let ext = &name[dot + 1..];
    // ".gitignore" is a name, not an extension; "file. 2" or a very long tail is neither.
    if dot == 0 || ext.is_empty() || ext.contains(' ') {
        return 0;
    }
    let mut buf = [0u8; 16];
    if ext.is_ascii() {
        if ext.len() > 16 {
            return 0;
        }
        for (b, c) in buf.iter_mut().zip(ext.bytes()) {
            *b = c.to_ascii_lowercase();
        }
    } else {
        let lower = ext.to_lowercase();
        if lower.len() > 16 {
            return 0;
        }
        buf[..lower.len()].copy_from_slice(lower.as_bytes());
    }
    u128::from_le_bytes(buf)
}

/// The same for an ending that is known beforehand.
const fn key(ext: &str) -> ExtKey {
    let (bytes, mut packed, mut i) = (ext.as_bytes(), 0, 0);
    while i < bytes.len() {
        packed |= (bytes[i] as ExtKey) << (8 * i);
        i += 1;
    }
    packed
}

const fn keys<const N: usize>(exts: [&str; N]) -> [ExtKey; N] {
    let (mut packed, mut i) = ([0; N], 0);
    while i < N {
        packed[i] = key(exts[i]);
        i += 1;
    }
    packed
}

const RUNS: [ExtKey; signs::RUNS.len()] = keys(signs::RUNS);
const UNFINISHED: [ExtKey; signs::UNFINISHED.len()] = keys(signs::UNFINISHED);

fn ext_text(key: ExtKey) -> String {
    with_ext(key, str::to_owned)
}

fn with_ext<R>(key: ExtKey, f: impl FnOnce(&str) -> R) -> R {
    let bytes = key.to_le_bytes();
    let len = bytes.iter().position(|b| *b == 0).unwrap_or(16);
    f(&String::from_utf8_lossy(&bytes[..len]))
}

// -------------------------------------------------------------------- output

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct KindCount {
    pub kind: Kind,
    pub count: u64,
    pub size: u64,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ExtCount {
    pub ext: String,
    pub kind: Kind,
    pub count: u64,
    pub size: u64,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct BigFile {
    pub path: PathBuf,
    pub name: String,
    pub size: u64,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Skipped {
    pub path: PathBuf,
    /// "denied" or "error"
    pub reason: &'static str,
    pub detail: String,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub files: u64,
    pub folders: u64,
    /// Shortcuts to elsewhere (symlinks, junctions). Counted, never followed.
    pub links: u64,
    pub hidden: u64,
    pub size: u64,
    /// Levels of folders below this one.
    pub depth: u32,
    /// Milliseconds since 1970 of the newest file.
    pub newest: Option<u64>,
    pub kinds: Vec<KindCount>,
    pub exts: Vec<ExtCount>,
    pub largest: Vec<BigFile>,
    /// When the latest files arrived, for those that came after `Progress::since`.
    pub came: Vec<u64>,
    /// Programs whose names pose as documents.
    pub poses: u64,
    /// Files that are only in the cloud, and how large they would be.
    pub away: u64,
    pub away_size: u64,
    pub skipped_count: u64,
    pub skipped: Vec<Skipped>,
    pub cancelled: bool,
}

/// How many papers a folder's fingerprint has at most.
pub const PAPERS: usize = 28;

/// A folder's look at a glance. Each paper stands for an equal share of its
/// files: which kind they are, and how heavy one of them is, from 1 to 15.
pub type Print = [Option<(Kind, u8)>; PAPERS];

/// `groups` are (kind, files, bytes), already in the order they should appear.
pub fn fingerprint(groups: &[(Kind, u64, u64)]) -> Print {
    let files: u64 = groups.iter().map(|g| g.1).sum();
    let papers = files.min(PAPERS as u64);
    let mut print = [None; PAPERS];
    let (mut group, mut passed) = (0, 0);
    for (i, paper) in print.iter_mut().take(papers as usize).enumerate() {
        // The file standing in the middle of this paper's share.
        let file = (2 * i as u64 + 1) * files / (2 * papers);
        while file >= passed + groups[group].1 {
            passed += groups[group].1;
            group += 1;
        }
        let (kind, count, size) = groups[group];
        // From 256 bytes up to a gigabyte, on a scale where doubling is one step.
        let weight = ((size / count).max(1) as f64).log2();
        *paper = Some((kind, 1 + ((weight - 8.0) / 22.0 * 14.0).round().clamp(0.0, 14.0) as u8));
    }
    print
}

/// The few numbers a list row needs. Small, because one is kept per folder.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Totals {
    pub files: u64,
    pub folders: u64,
    pub size: u64,
    pub skipped: u64,
    pub print: Print,
}

/// What a walk hands over as soon as a folder is finished.
#[derive(Clone, Debug)]
pub enum Report {
    /// A folder directly inside the root.
    Child(Summary),
    /// A folder one level further down.
    Grandchild(Totals),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum EntryType {
    Folder,
    File,
    Link,
}

#[derive(Clone, Debug, Serialize)]
pub struct Entry {
    pub name: String,
    pub path: PathBuf,
    #[serde(rename = "type")]
    pub entry_type: EntryType,
    pub ext: String,
    pub kind: Kind,
    pub size: u64,
    pub modified: Option<u64>,
    pub hidden: bool,
    /// When it arrived here, unless it is hidden or still on its way.
    pub came: Option<u64>,
    pub away: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct Listing {
    pub path: PathBuf,
    pub parent: Option<PathBuf>,
    pub entries: Vec<Entry>,
}

// ------------------------------------------------------------------- walking

#[derive(Default)]
struct Tally {
    files: u64,
    folders: u64,
    links: u64,
    hidden: u64,
    size: u64,
    depth: u32,
    newest: u64,
    exts: FxHashMap<ExtKey, (u64, u64)>,
    /// Sorted, biggest first, at most TOP.
    largest: Vec<(u64, PathBuf)>,
    came: Vec<u64>,
    poses: u64,
    away: u64,
    away_size: u64,
    skipped_count: u64,
    skipped: Vec<Skipped>,
}

impl Summary {
    pub fn totals(&self) -> Totals {
        // By kind, and within a kind the commonest extension first.
        let mut groups: Vec<_> = self.exts.iter().map(|e| (e.kind, e.count, e.size)).collect();
        groups.sort_by_key(|g| g.0 as usize);
        Totals {
            files: self.files,
            folders: self.folders,
            size: self.size,
            skipped: self.skipped_count,
            print: fingerprint(&groups),
        }
    }
}

impl Tally {
    fn big(&mut self, size: u64, path: impl FnOnce() -> PathBuf) {
        if size == 0 || (self.largest.len() == TOP && size <= self.largest[TOP - 1].0) {
            return;
        }
        let at = self.largest.partition_point(|(s, _)| *s >= size);
        self.largest.insert(at, (size, path()));
        self.largest.truncate(TOP);
    }

    /// Only the latest arrivals are kept.
    fn trim(&mut self) {
        if self.came.len() > CAME {
            self.came.select_nth_unstable_by_key(CAME, |t| std::cmp::Reverse(*t));
            self.came.truncate(CAME);
        }
    }

    /// Everything in `dir` has been counted.
    fn whole(mut self, dir: &Path) -> Tally {
        if !self.came.is_empty() && signs::is_a_programs(dir) {
            self.came.clear();
        }
        self
    }

    fn skip(&mut self, path: &Path, err: &io::Error) {
        // Deleted between being listed and being visited: nothing left to report.
        if err.kind() == io::ErrorKind::NotFound {
            return;
        }
        self.skipped_count += 1;
        if self.skipped.len() < MAX_SKIPPED {
            self.skipped.push(Skipped {
                path: path.to_path_buf(),
                reason: if err.kind() == io::ErrorKind::PermissionDenied {
                    "denied"
                } else {
                    "error"
                },
                detail: err.to_string(),
            });
        }
    }

    fn merge(mut self, mut other: Tally) -> Tally {
        if other.exts.len() > self.exts.len() {
            std::mem::swap(&mut self.exts, &mut other.exts);
        }
        for (key, (count, size)) in other.exts {
            let slot = self.exts.entry(key).or_default();
            slot.0 += count;
            slot.1 += size;
        }
        for (size, path) in other.largest {
            self.big(size, || path);
        }
        let room = MAX_SKIPPED - self.skipped.len();
        self.skipped.extend(other.skipped.into_iter().take(room));
        self.files += other.files;
        self.folders += other.folders;
        self.links += other.links;
        self.hidden += other.hidden;
        self.size += other.size;
        self.skipped_count += other.skipped_count;
        self.depth = self.depth.max(other.depth);
        self.newest = self.newest.max(other.newest);
        self.poses += other.poses;
        self.away += other.away;
        self.away_size += other.away_size;
        self.came.append(&mut other.came);
        self.trim();
        self
    }

    fn totals(&self) -> Totals {
        let mut groups: Vec<_> = self
            .exts
            .iter()
            .map(|(key, (count, size))| (kind_of(&ext_text(*key)), *count, *size, *key))
            .collect();
        groups.sort_by_key(|g| (g.0 as usize, std::cmp::Reverse(g.1), g.3));
        let groups: Vec<_> = groups.into_iter().map(|g| (g.0, g.1, g.2)).collect();
        Totals {
            files: self.files,
            folders: self.folders,
            size: self.size,
            skipped: self.skipped_count,
            print: fingerprint(&groups),
        }
    }

    fn summary(&self, cancelled: bool) -> Summary {
        let mut exts: Vec<ExtCount> = self
            .exts
            .iter()
            .map(|(key, (count, size))| {
                let ext = ext_text(*key);
                ExtCount {
                    kind: kind_of(&ext),
                    ext,
                    count: *count,
                    size: *size,
                }
            })
            .collect();
        exts.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.ext.cmp(&b.ext)));

        let kinds = KINDS
            .iter()
            .filter_map(|kind| {
                let (count, size) = exts
                    .iter()
                    .filter(|e| e.kind == *kind)
                    .fold((0, 0), |(c, s), e| (c + e.count, s + e.size));
                (count > 0).then_some(KindCount {
                    kind: *kind,
                    count,
                    size,
                })
            })
            .collect();

        Summary {
            files: self.files,
            folders: self.folders,
            links: self.links,
            hidden: self.hidden,
            size: self.size,
            depth: self.depth,
            newest: (self.newest > 0).then_some(self.newest),
            kinds,
            exts,
            largest: self
                .largest
                .iter()
                .map(|(size, path)| BigFile {
                    name: file_name(path),
                    path: path.clone(),
                    size: *size,
                })
                .collect(),
            came: self.came.clone(),
            poses: self.poses,
            away: self.away,
            away_size: self.away_size,
            skipped_count: self.skipped_count,
            skipped: self.skipped.clone(),
            cancelled,
        }
    }
}

/// Live counters another thread can read while a walk is running.
#[derive(Default)]
pub struct Progress {
    pub files: AtomicU64,
    pub folders: AtomicU64,
    pub cancel: AtomicBool,
    /// Ages and heavy files are gathered as well when this is there.
    pub deep: Option<Deep>,
    /// Arrivals after this moment are gathered as well when this is there.
    pub since: Option<u64>,
}

/// One folder level: everything directly inside, plus the subfolders still to visit.
fn read_level(dir: &Path, progress: &Progress) -> io::Result<(Tally, Vec<PathBuf>)> {
    let mut tally = Tally::default();
    let mut subfolders = Vec::new();
    let mut heavy = Vec::new();
    let mut here: Option<Arc<Path>> = None;
    for entry in fs::read_dir(dir)? {
        let entry = match entry {
            Ok(entry) => entry,
            Err(err) => {
                tally.skip(dir, &err);
                break;
            }
        };
        let Ok(file_type) = entry.file_type() else { continue };
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if file_type.is_symlink() {
            tally.links += 1;
        } else if file_type.is_dir() {
            tally.folders += 1;
            tally.hidden += is_hidden_dir(&name, &entry) as u64;
            subfolders.push(entry.path());
        } else {
            // On Windows this comes with the listing itself and costs nothing extra.
            let meta = entry.metadata().ok();
            let size = meta.as_ref().map_or(0, |m| m.len());
            tally.files += 1;
            tally.size += size;
            let hidden = is_hidden(&name, meta.as_ref());
            tally.hidden += hidden as u64;
            let changed = meta.as_ref().and_then(modified).unwrap_or(0);
            tally.newest = tally.newest.max(changed);
            let ext = ext_key(&name);
            if RUNS.contains(&ext) && signs::poses(&name) {
                tally.poses += 1;
            }
            if let Some(meta) = &meta {
                if signs::away(meta) {
                    tally.away += 1;
                    tally.away_size += size;
                }
                let since = progress.since.filter(|_| !hidden && !UNFINISHED.contains(&ext));
                tally
                    .came
                    .extend(since.and_then(|since| signs::came(meta).filter(|came| *came > since)));
            }
            if let Some(deep) = &progress.deep {
                let kind = with_ext(ext, kind_of);
                deep.count(kind, changed, size);
                if deep.wants(size) {
                    heavy.push(Heavy {
                        folder: here.get_or_insert_with(|| dir.into()).clone(),
                        name: (&*name).into(),
                        size,
                        modified: changed,
                        kind,
                    });
                    // A folder of millions must not gather them all before letting go.
                    if heavy.len() >= 8192 {
                        deep.remember(std::mem::take(&mut heavy));
                    }
                }
            }
            let slot = tally.exts.entry(ext).or_default();
            slot.0 += 1;
            slot.1 += size;
            tally.big(size, || entry.path());
        }
    }
    if let Some(deep) = &progress.deep {
        deep.remember(heavy);
    }
    tally.trim();
    progress.files.fetch_add(tally.files, Relaxed);
    progress.folders.fetch_add(tally.folders, Relaxed);
    Ok((tally, subfolders))
}

fn walk(dir: &Path, progress: &Progress) -> Tally {
    if progress.cancel.load(Relaxed) {
        return Tally::default();
    }
    match read_level(dir, progress) {
        Ok((tally, subfolders)) => descend(tally, subfolders, |sub| walk(sub, progress)).whole(dir),
        Err(err) => {
            let mut tally = Tally::default();
            tally.skip(dir, &err);
            tally
        }
    }
}

fn descend(tally: Tally, subfolders: Vec<PathBuf>, visit: impl Fn(&Path) -> Tally + Sync) -> Tally {
    if subfolders.is_empty() {
        return tally;
    }
    let mut below = subfolders
        .par_iter()
        .map(|sub| visit(sub))
        .reduce(Tally::default, Tally::merge);
    below.depth += 1;
    tally.merge(below)
}

pub type OnReport<'a> = &'a (dyn Fn(&Path, Report) + Sync);

/// Walks everything under `root`. `report` is called from worker threads the
/// moment a folder in the first two levels is finished, before the whole walk is.
pub fn inspect(root: &Path, progress: &Progress, report: OnReport) -> io::Result<Summary> {
    let live = || !progress.cancel.load(Relaxed);
    let (tally, children) = read_level(root, progress)?;
    let total = descend(tally, children, |child| {
        let tally = match read_level(child, progress) {
            Ok((tally, grandchildren)) if live() => descend(tally, grandchildren, |grandchild| {
                let tally = walk(grandchild, progress);
                if live() {
                    report(grandchild, Report::Grandchild(tally.totals()));
                }
                tally
            })
            .whole(child),
            Ok((tally, _)) => tally,
            Err(err) => {
                let mut tally = Tally::default();
                tally.skip(child, &err);
                tally
            }
        };
        if live() {
            report(child, Report::Child(tally.summary(false)));
        }
        tally
    });
    Ok(total.whole(root).summary(!live()))
}

/// A dedicated thread pool, so one long walk never holds up another request.
pub struct Scanner(rayon::ThreadPool);

impl Scanner {
    pub fn new(threads: usize) -> Self {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .thread_name(|i| format!("re-arrange-scan-{i}"))
            // Folder trees can nest very deeply; this is reserved, not committed.
            .stack_size(32 * 1024 * 1024)
            .build()
            .expect("could not start scan threads");
        Scanner(pool)
    }

    pub fn inspect(&self, root: &Path, progress: &Progress, report: OnReport) -> io::Result<Summary> {
        self.0.install(|| inspect(root, progress, report))
    }
}

/// Lists what is directly inside `dir`.
pub fn list(dir: &Path) -> io::Result<Listing> {
    let mut entries = Vec::new();
    for entry in fs::read_dir(dir)? {
        let Ok(entry) = entry else { continue };
        let Ok(file_type) = entry.file_type() else { continue };
        let name = entry.file_name().to_string_lossy().into_owned();
        let meta = entry.metadata().ok();
        let entry_type = if file_type.is_symlink() {
            EntryType::Link
        } else if file_type.is_dir() {
            EntryType::Folder
        } else {
            EntryType::File
        };
        let is_file = entry_type == EntryType::File;
        let key = if is_file { ext_key(&name) } else { 0 };
        let ext = ext_text(key);
        let hidden = is_hidden(&name, meta.as_ref());
        let whole = is_file && !hidden && !UNFINISHED.contains(&key);
        entries.push(Entry {
            came: meta.as_ref().filter(|_| whole).and_then(signs::came),
            away: is_file && meta.as_ref().is_some_and(signs::away),
            hidden,
            path: entry.path(),
            kind: kind_of(&ext),
            ext,
            size: if is_file {
                meta.as_ref().map_or(0, |m| m.len())
            } else {
                0
            },
            modified: meta.as_ref().and_then(modified),
            entry_type,
            name,
        });
    }
    Ok(Listing {
        path: dir.to_path_buf(),
        parent: dir.parent().map(Path::to_path_buf),
        entries,
    })
}

// ------------------------------------------------------------------- helpers

fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}

fn modified(meta: &Metadata) -> Option<u64> {
    let since = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    Some(since.as_millis() as u64)
}

#[cfg(windows)]
fn is_hidden(_name: &str, meta: Option<&Metadata>) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
    meta.is_some_and(|m| m.file_attributes() & FILE_ATTRIBUTE_HIDDEN != 0)
}

#[cfg(not(windows))]
fn is_hidden(name: &str, _meta: Option<&Metadata>) -> bool {
    name.starts_with('.')
}

#[cfg(windows)]
fn is_hidden_dir(name: &str, entry: &DirEntry) -> bool {
    is_hidden(name, entry.metadata().ok().as_ref())
}

#[cfg(not(windows))]
fn is_hidden_dir(name: &str, _entry: &DirEntry) -> bool {
    is_hidden(name, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extensions() {
        let ext = |name| ext_text(ext_key(name));
        assert_eq!(ext("Photo.JPG"), "jpg");
        assert_eq!(ext("a.tar.gz"), "gz");
        assert_eq!(ext(".gitignore"), "");
        assert_eq!(ext("README"), "");
        assert_eq!(ext("نهاية."), "");
        assert_eq!(ext("Dr. Ahmad notes"), "");
        assert_eq!(ext("ملف.صورة"), "صورة");
        assert_eq!(ext("x.averyveryverylongtail"), "");
    }
}
