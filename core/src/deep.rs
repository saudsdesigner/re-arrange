//! What a walk can gather besides the counts, when asked to: how long ago the
//! files were changed, and which are the heavy ones.

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU64, Ordering::Relaxed},
        Arc, Mutex,
    },
    time::{SystemTime, UNIX_EPOCH},
};

use crate::{
    kinds::{Kind, KINDS},
    signs::is_a_programs_name,
};

/// Changed within a week, a month, three, six, a year, two years, or longer ago.
pub const AGES: usize = 7;
const DAYS: [u64; AGES - 1] = [7, 31, 92, 183, 366, 731];
/// Files remembered by name. When there are more, the lighter ones are let go.
const KEEP: usize = 40_000;

/// Files and bytes for each age, by kind.
pub type Ages = [[(u64, u64); KINDS.len()]; AGES];

#[derive(Clone, Debug)]
pub struct Heavy {
    pub folder: Arc<Path>,
    pub name: Box<str>,
    pub size: u64,
    /// Milliseconds since 1970, or 0 when it is not known.
    pub modified: u64,
    pub kind: Kind,
}

impl Heavy {
    pub fn path(&self) -> PathBuf {
        self.folder.join(&*self.name)
    }
}

pub struct Deep {
    now: u64,
    ages: [[[AtomicU64; 2]; KINDS.len()]; AGES],
    /// Nothing as light as this is remembered any more.
    floor: AtomicU64,
    heavy: Mutex<Vec<Heavy>>,
}

impl Default for Deep {
    fn default() -> Self {
        Deep {
            now: now(),
            ages: Default::default(),
            floor: AtomicU64::new(0),
            heavy: Mutex::default(),
        }
    }
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |t| t.as_millis() as u64)
}

/// Which of the ages a file belongs to.
pub fn age(now: u64, modified: u64) -> usize {
    let days = now.saturating_sub(modified) / 86_400_000;
    DAYS.iter().position(|limit| days < *limit).unwrap_or(AGES - 1)
}

impl Deep {
    pub(crate) fn wants(&self, size: u64) -> bool {
        size > 0 && size >= self.floor.load(Relaxed)
    }

    pub(crate) fn count(&self, kind: Kind, modified: u64, size: u64) {
        let slot = &self.ages[age(self.now, modified)][kind as usize];
        slot[0].fetch_add(1, Relaxed);
        slot[1].fetch_add(size, Relaxed);
    }

    pub(crate) fn remember(&self, files: Vec<Heavy>) {
        if files.is_empty() {
            return;
        }
        let mut heavy = self.heavy.lock().unwrap();
        heavy.extend(files);
        if heavy.len() > 2 * KEEP {
            heavy.select_nth_unstable_by_key(KEEP, |f| std::cmp::Reverse(f.size));
            heavy.truncate(KEEP);
            let floor = heavy.iter().map(|f| f.size).min().unwrap_or(0);
            self.floor.fetch_max(floor, Relaxed);
        }
    }

    pub fn ages(&self) -> Ages {
        let read = |slot: &[AtomicU64; 2]| (slot[0].load(Relaxed), slot[1].load(Relaxed));
        std::array::from_fn(|a| std::array::from_fn(|k| read(&self.ages[a][k])))
    }

    /// The remembered files, heaviest first.
    pub fn take(&self) -> Vec<Heavy> {
        let mut files = std::mem::take(&mut *self.heavy.lock().unwrap());
        files.sort_unstable_by(|a, b| b.size.cmp(&a.size).then_with(|| a.name.cmp(&b.name)));
        files.truncate(KEEP);
        files
    }
}

/// True for what programs keep for themselves, which is not the reader's to tidy.
pub fn belongs_to_a_program(root: &Path, folder: &Path) -> bool {
    folder
        .strip_prefix(root)
        .unwrap_or(folder)
        .iter()
        .any(is_a_programs_name)
}

/// Files with the same name and size, as indexes into `files`. The groups that
/// take up the most needlessly come first.
pub fn twins(root: &Path, files: &[Heavy]) -> Vec<Vec<u32>> {
    let mut found: HashMap<(u64, String), Vec<u32>> = HashMap::new();
    for (i, file) in files.iter().enumerate() {
        // Tiny ones are alike by chance, and would free nothing.
        if file.size < 100_000 {
            break;
        }
        if !belongs_to_a_program(root, &file.folder) {
            found
                .entry((file.size, file.name.to_lowercase()))
                .or_default()
                .push(i as u32);
        }
    }
    let mut groups: Vec<_> = found.into_values().filter(|g| g.len() > 1).collect();
    groups.sort_unstable_by_key(|g| {
        let one = files[g[0] as usize].size;
        (std::cmp::Reverse(one * (g.len() as u64 - 1)), g[0])
    });
    groups
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: u64 = 86_400_000;

    fn file(folder: &str, name: &str, size: u64) -> Heavy {
        Heavy {
            folder: Path::new(folder).into(),
            name: name.into(),
            size,
            modified: 0,
            kind: Kind::Other,
        }
    }

    #[test]
    fn ages_run_from_this_week_to_long_ago() {
        let now = 20_000 * DAY;
        let of = |days: u64| age(now, now - days * DAY);
        assert_eq!(
            [0, 6, 7, 40, 100, 200, 400, 731, 5000].map(of),
            [0, 0, 1, 2, 3, 4, 5, 6, 6]
        );
        assert_eq!(age(now, now + DAY), 0, "a clock that runs ahead");
        assert_eq!(age(now, 0), AGES - 1, "not known");
    }

    #[test]
    fn only_the_heaviest_are_remembered() {
        let deep = Deep::default();
        for part in 0..10u64 {
            deep.remember(
                (0..KEEP as u64 / 4)
                    .map(|i| file("a", "x", 1 + part + i * 10))
                    .collect(),
            );
        }
        let kept = deep.take();
        assert_eq!(kept.len(), KEEP);
        assert_eq!(kept[0].size, 10 + (KEEP as u64 / 4 - 1) * 10);
        assert!(kept.windows(2).all(|w| w[0].size >= w[1].size));
        assert!(!deep.wants(1) && deep.wants(kept[KEEP - 1].size));
    }

    #[test]
    fn twins_are_the_readers_own() {
        let root = Path::new("home");
        let mut files = vec![
            file("home/a", "film.mp4", 900_000),
            file("home/b", "Film.mp4", 900_000),
            file("home/c", "film.mp4", 800_000),
            file("home/AppData/x", "lib.bin", 700_000),
            file("home/AppData/y", "lib.bin", 700_000),
            file("home/a", "photo.jpg", 500_000),
            file("home/b", "photo.jpg", 500_000),
            file("home/c", "photo.jpg", 500_000),
            file("home/a", "small.txt", 10),
            file("home/b", "small.txt", 10),
        ];
        files.sort_by_key(|f| std::cmp::Reverse(f.size));
        let names: Vec<_> = twins(root, &files)
            .iter()
            .map(|g| (&*files[g[0] as usize].name, g.len()))
            .collect();
        assert_eq!(names, [("photo.jpg", 3), ("film.mp4", 2)]);
        assert!(!belongs_to_a_program(
            Path::new("home/AppData"),
            Path::new("home/AppData/x")
        ));
    }
}
