//! What is known about each folder, and the walks that find it out.
//!
//! Folders on screen are counted in the background; the one that was clicked
//! goes first. Leaving a folder drops the walks nobody is looking at any more.

use crate::visits::Visits;
use re_arrange_core::{list, signs, Entry, EntryType, Kind, Progress, Report, Scanner, Summary, Totals};
use std::{
    collections::{HashMap, VecDeque},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU64, Ordering::Relaxed},
        Arc, Condvar, Mutex,
    },
    thread,
    time::{Duration, Instant},
};

/// Known numbers are shown at once, and quietly checked again when older than this.
const FRESH: Duration = Duration::from_secs(8);
const KEEP: usize = 4000;
/// Nobody reads further down a list of one kind of file than this.
const LISTED: usize = 2000;

#[derive(Clone)]
pub struct Item {
    pub name: String,
    pub path: PathBuf,
    pub ext: String,
    pub folder: bool,
    pub kind: Kind,
    pub size: u64,
    /// When it arrived, if that is known.
    pub came: Option<u64>,
}

/// What a folder tells beyond its numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sign {
    /// Came since the reader last opened the folder.
    New,
    /// Programs that pose as documents.
    Poses,
    /// Only in the cloud.
    Away,
}

pub const SIGNS: [Sign; 3] = [Sign::New, Sign::Poses, Sign::Away];

/// Which files of a folder are asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pick {
    Kind(Kind),
    Sign(Sign),
}

/// Everything the opened panel shows about one folder.
pub struct Inside {
    pub items: Vec<Item>,
    pub error: bool,
}

#[derive(Clone)]
pub struct Fact {
    pub totals: Totals,
    pub done: bool,
    pub summary: Option<Arc<Summary>>,
    /// How many came since the last visit.
    pub new: u64,
}

impl Fact {
    /// How many files speak for this sign.
    pub fn sign(&self, sign: Sign) -> u64 {
        match (sign, &self.summary) {
            (_, None) => 0,
            (Sign::New, _) => self.new,
            (Sign::Poses, Some(s)) => s.poses,
            (Sign::Away, Some(s)) => s.away,
        }
    }
}

#[derive(Default)]
struct Known {
    totals: Totals,
    summary: Option<Arc<Summary>>,
    at: Option<Instant>,
}

#[derive(Default)]
struct Inner {
    known: HashMap<PathBuf, Known>,
    inside: HashMap<PathBuf, Arc<Inside>>,
    sorted: HashMap<(PathBuf, Pick), Arc<Inside>>,
    queue: VecDeque<PathBuf>,
    running: HashMap<PathBuf, Arc<Progress>>,
}

pub struct Brain {
    inner: Mutex<Inner>,
    work: Condvar,
    scanner: Scanner,
    /// Goes up when nobody waits any more for the files of one kind.
    sorting: AtomicU64,
    visits: Visits,
    wake: Box<dyn Fn() + Send + Sync>,
}

impl Brain {
    pub fn new(visits: Visits, wake: impl Fn() + Send + Sync + 'static) -> Arc<Self> {
        let cores = thread::available_parallelism().map_or(4, |n| n.get());
        let brain = Arc::new(Brain {
            inner: Mutex::default(),
            work: Condvar::new(),
            // Half the machine at most: the file manager comes first.
            scanner: Scanner::new((cores / 2).clamp(2, 8)),
            sorting: AtomicU64::new(0),
            visits,
            wake: Box::new(wake),
        });
        for _ in 0..3 {
            let brain = brain.clone();
            thread::spawn(move || brain.walk());
        }
        brain
    }

    /// These folders are being looked at, most important first. Others can wait forever.
    pub fn want(&self, folders: &[PathBuf]) {
        let mut inner = self.inner.lock().unwrap();
        let inner = &mut *inner;
        for (path, progress) in &inner.running {
            if !folders.contains(path) {
                progress.cancel.store(true, Relaxed);
            }
        }
        inner.queue.clear();
        for path in folders {
            let fresh = inner
                .known
                .get(path)
                .and_then(|k| k.at)
                .is_some_and(|at| at.elapsed() < FRESH);
            let busy = inner.running.get(path).is_some_and(|p| !p.cancel.load(Relaxed));
            if !fresh && !busy {
                inner.queue.push_back(path.clone());
            }
        }
        if inner.known.len() > KEEP {
            inner.known.retain(|path, _| folders.contains(path));
            inner.inside.clear();
        }
        self.work.notify_all();
    }

    /// The reader has seen what is in this folder.
    pub fn visited(&self, folder: &Path) {
        self.visits.mark(folder);
    }

    /// Final numbers when they are known, otherwise the count so far.
    pub fn fact(&self, path: &Path) -> Option<Fact> {
        let inner = self.inner.lock().unwrap();
        if let Some(known) = inner.known.get(path) {
            return Some(Fact {
                totals: known.totals,
                done: true,
                new: known.summary.as_ref().filter(|s| !s.came.is_empty()).map_or(0, |s| {
                    let last = self.visits.last(path);
                    s.came.iter().filter(|came| **came > last).count() as u64
                }),
                summary: known.summary.clone(),
            });
        }
        let progress = inner.running.get(path)?;
        let totals = Totals {
            files: progress.files.load(Relaxed),
            folders: progress.folders.load(Relaxed),
            ..Totals::default()
        };
        Some(Fact {
            totals,
            done: false,
            summary: None,
            new: 0,
        })
    }

    /// The names inside a folder. Read once and kept; `again` reads it anew.
    pub fn inside(self: &Arc<Self>, path: &Path, again: bool) -> Option<Arc<Inside>> {
        let known = self.inner.lock().unwrap().inside.get(path).cloned();
        if known.is_none() || again {
            let (brain, path) = (self.clone(), path.to_path_buf());
            thread::spawn(move || {
                let inside = Arc::new(read(&path));
                brain.inner.lock().unwrap().inside.insert(path, inside);
                (brain.wake)();
            });
        }
        known
    }

    /// Every file that was asked for in a folder and in all the folders below it.
    /// The largest come first, or the latest where that is what matters.
    pub fn only(self: &Arc<Self>, path: &Path, pick: Pick, again: bool) -> Option<Arc<Inside>> {
        let key = (path.to_path_buf(), pick);
        let known = self.inner.lock().unwrap().sorted.get(&key).cloned();
        if again {
            let turn = self.sorting.fetch_add(1, Relaxed) + 1;
            let (brain, last) = (self.clone(), self.visits.last(path));
            thread::spawn(move || {
                let wanted = || brain.sorting.load(Relaxed) == turn;
                let Some(items) = gather(&key.0, pick, last, wanted) else {
                    return;
                };
                let inside = Arc::new(Inside { items, error: false });
                brain.inner.lock().unwrap().sorted.insert(key, inside);
                (brain.wake)();
            });
        }
        known
    }

    /// The panel was closed or shows another folder.
    pub fn stop_sorting(&self) {
        self.sorting.fetch_add(1, Relaxed);
        self.inner.lock().unwrap().sorted.clear();
    }

    /// True while a folder on screen is still being counted.
    pub fn busy(&self) -> bool {
        let inner = self.inner.lock().unwrap();
        !inner.queue.is_empty() || !inner.running.is_empty()
    }

    fn walk(&self) {
        loop {
            let (path, progress) = {
                let mut inner = self.inner.lock().unwrap();
                loop {
                    let next = (0..inner.queue.len()).find(|&i| !inner.running.contains_key(&inner.queue[i]));
                    if let Some(path) = next.and_then(|i| inner.queue.remove(i)) {
                        let progress = Arc::new(Progress {
                            since: Some(self.visits.start),
                            ..Progress::default()
                        });
                        inner.running.insert(path.clone(), progress.clone());
                        break (path, progress);
                    }
                    inner = self.work.wait(inner).unwrap();
                }
            };
            (self.wake)();
            // Folders inside this one are answered on the way, for the panel.
            let children = Mutex::new(Vec::new());
            let result = self.scanner.inspect(&path, &progress, &|child, report| {
                if let Report::Child(summary) = report {
                    children.lock().unwrap().push((child.to_path_buf(), summary));
                }
            });
            let mut inner = self.inner.lock().unwrap();
            inner.running.remove(&path);
            if !progress.cancel.load(Relaxed) {
                let now = Some(Instant::now());
                for (child, summary) in children.into_inner().unwrap() {
                    inner.known.insert(child, known(summary, now));
                }
                match result {
                    Ok(summary) => inner.known.insert(path, known(summary, now)),
                    // Not ours to read. One skipped folder is what the numbers then say.
                    Err(_) => {
                        let totals = Totals {
                            skipped: 1,
                            ..Totals::default()
                        };
                        inner.known.insert(
                            path,
                            Known {
                                totals,
                                summary: None,
                                at: now,
                            },
                        )
                    }
                };
            }
            drop(inner);
            self.work.notify_all();
            (self.wake)();
        }
    }
}

fn known(summary: Summary, at: Option<Instant>) -> Known {
    Known {
        totals: summary.totals(),
        summary: Some(Arc::new(summary)),
        at,
    }
}

/// Nothing when it was called off on the way.
fn gather(root: &Path, pick: Pick, last: u64, wanted: impl Fn() -> bool) -> Option<Vec<Item>> {
    let new = pick == Pick::Sign(Sign::New);
    let asked = |entry: &Entry| match pick {
        Pick::Kind(kind) => entry.kind == kind,
        Pick::Sign(Sign::New) => entry.came.is_some_and(|came| came > last),
        Pick::Sign(Sign::Poses) => signs::poses(&entry.name),
        Pick::Sign(Sign::Away) => entry.away,
    };
    let first = |items: &mut Vec<Item>| {
        let weight = |i: &Item| if new { i.came.unwrap_or(0) } else { i.size };
        items.sort_by(|a, b| weight(b).cmp(&weight(a)).then_with(|| a.path.cmp(&b.path)));
        items.truncate(LISTED);
    };
    let mut items = Vec::new();
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        if !wanted() {
            return None;
        }
        if new && signs::is_a_programs(&folder) {
            continue;
        }
        let Ok(listing) = list(&folder) else { continue };
        for entry in listing.entries {
            match entry.entry_type {
                EntryType::Folder => folders.push(entry.path),
                EntryType::File if asked(&entry) => items.push(item(entry)),
                _ => {}
            }
        }
        if items.len() > LISTED * 10 {
            first(&mut items);
        }
    }
    first(&mut items);
    Some(items)
}

fn item(entry: Entry) -> Item {
    Item {
        folder: entry.entry_type == EntryType::Folder,
        name: entry.name,
        path: entry.path,
        ext: entry.ext,
        kind: entry.kind,
        size: entry.size,
        came: entry.came,
    }
}

fn read(path: &Path) -> Inside {
    let Ok(listing) = list(path) else {
        return Inside {
            items: Vec::new(),
            error: true,
        };
    };
    let mut items: Vec<Item> = listing.entries.into_iter().filter(|e| !e.hidden).map(item).collect();
    items.sort_by_cached_key(|i| (!i.folder, crate::words::natural(&i.name)));
    Inside { items, error: false }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// Waits for the numbers of one folder.
    fn count(brain: &Brain, folder: &Path) -> Fact {
        brain.inner.lock().unwrap().known.clear();
        brain.want(&[folder.to_path_buf()]);
        for _ in 0..2000 {
            if let Some(fact) = brain.fact(folder).filter(|f| f.done) {
                return fact;
            }
            thread::sleep(Duration::from_millis(2));
        }
        panic!("never counted");
    }

    fn names(brain: &Arc<Brain>, folder: &Path, pick: Pick) -> Vec<String> {
        brain.stop_sorting();
        brain.only(folder, pick, true);
        for _ in 0..2000 {
            if let Some(inside) = brain.only(folder, pick, false) {
                return inside.items.iter().map(|i| i.name.clone()).collect();
            }
            thread::sleep(Duration::from_millis(2));
        }
        panic!("never listed");
    }

    #[test]
    fn a_folder_tells_what_came_since_the_last_visit() {
        let root = std::env::temp_dir().join(format!("re-arrange-new-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let pause = || thread::sleep(Duration::from_millis(30));
        fs::create_dir_all(root.join("in/node_modules")).unwrap();
        fs::write(root.join("before.txt"), "x").unwrap();
        pause();
        let brain = Brain::new(Visits::open(None), || ());
        pause();
        assert_eq!(count(&brain, &root).new, 0, "it was there before the program");

        fs::write(root.join("a.txt"), "x").unwrap();
        pause();
        fs::write(root.join("in/b.pdf.exe"), "much more").unwrap();
        // None of these is something the reader waits for.
        fs::write(root.join("film.mp4.crdownload"), "x").unwrap();
        fs::write(root.join("in/node_modules/c.js"), "x").unwrap();
        fs::write(root.join("before.txt"), "changed, but not new").unwrap();
        let fact = count(&brain, &root);
        assert_eq!(SIGNS.map(|s| fact.sign(s)), [2, 1, 0]);
        assert_eq!(names(&brain, &root, Pick::Sign(Sign::New)), ["b.pdf.exe", "a.txt"]);
        assert_eq!(names(&brain, &root, Pick::Sign(Sign::Poses)), ["b.pdf.exe"]);

        // Opening the folder is all it takes. A folder inside keeps its own news.
        pause();
        brain.visited(&root);
        assert_eq!(count(&brain, &root).new, 0);
        assert_eq!(count(&brain, &root.join("in")).new, 1);
        fs::remove_dir_all(&root).unwrap();
    }
}
