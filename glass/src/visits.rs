//! When each folder was last opened in the file manager, so that what came since
//! can be told. Only numbers are kept: no name of a folder or a file is written down.

use re_arrange_core::deep::now;
use std::{
    collections::HashMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::Mutex,
    thread,
};

const KEEP: usize = 5000;
/// Stands for the beginning: folders that were never opened count from there.
const START: u64 = 0;

pub struct Visits {
    pub start: u64,
    at: Mutex<HashMap<u64, u64>>,
    file: Option<PathBuf>,
}

impl Visits {
    /// Without a file nothing outlives the program.
    pub fn open(file: Option<PathBuf>) -> Self {
        let bytes = file.as_ref().and_then(|f| fs::read(f).ok()).unwrap_or_default();
        let number = |b: &[u8]| u64::from_le_bytes(b.try_into().unwrap());
        // The latest note about a folder comes last. Half a note, from a power cut, is no note.
        let mut at: HashMap<u64, u64> = bytes
            .as_chunks::<16>()
            .0
            .iter()
            .map(|note| (number(&note[..8]), number(&note[8..])))
            .collect();
        let start = at.remove(&START).unwrap_or_else(now);
        if at.len() > KEEP {
            let mut times: Vec<u64> = at.values().copied().collect();
            let (_, floor, _) = times.select_nth_unstable_by(KEEP, |a, b| b.cmp(a));
            let floor = *floor;
            at.retain(|_, time| *time > floor);
        }
        // Written anew when it is the first time, or when it has grown long.
        if bytes.is_empty() || !bytes.len().is_multiple_of(16) || bytes.len() / 16 > 2 * at.len() + 1000 {
            if let Some(file) = &file {
                let mut notes = note(START, start).to_vec();
                notes.extend(at.iter().flat_map(|(folder, time)| note(*folder, *time)));
                let _ = file.parent().map(fs::create_dir_all);
                let _ = fs::write(file, notes);
            }
        }
        Visits {
            start,
            at: Mutex::new(at),
            file,
        }
    }

    pub fn last(&self, folder: &Path) -> u64 {
        let at = self.at.lock().unwrap();
        at.get(&number_of(folder)).copied().unwrap_or(self.start)
    }

    /// The reader sees what is in there now.
    pub fn mark(&self, folder: &Path) {
        let (folder, time) = (number_of(folder), now());
        self.at.lock().unwrap().insert(folder, time);
        if let Some(file) = self.file.clone() {
            // A slow disk must not hold up a frame.
            thread::spawn(move || {
                let open = fs::File::options().append(true).open(file);
                open.and_then(|mut f| f.write_all(&note(folder, time)))
            });
        }
    }
}

fn note(folder: u64, time: u64) -> [u8; 16] {
    let mut note = [0; 16];
    note[..8].copy_from_slice(&folder.to_le_bytes());
    note[8..].copy_from_slice(&time.to_le_bytes());
    note
}

/// The same for the same folder in every version of this program (FNV-1a).
fn number_of(folder: &Path) -> u64 {
    let name = folder.to_string_lossy().to_lowercase();
    let name = name.trim_end_matches(['\\', '/']);
    let number = name.bytes().fold(0xcbf2_9ce4_8422_2325u64, |n, b| {
        (n ^ b as u64).wrapping_mul(0x100_0000_01b3)
    });
    number.max(START + 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn visits_are_remembered_without_names() {
        let file = std::env::temp_dir().join(format!("re-arrange-visits-{}", std::process::id()));
        let _ = fs::remove_file(&file);
        let (a, b) = (Path::new(r"C:\Secret\A"), Path::new(r"C:\Secret\B"));
        let visits = Visits::open(Some(file.clone()));
        assert_eq!(visits.last(a), visits.start);
        thread::sleep(Duration::from_millis(5));
        visits.mark(a);
        assert!(
            visits.last(Path::new(r"c:\secret\a\")) > visits.start,
            "the same folder"
        );
        assert_eq!(visits.last(b), visits.start);
        // It is written on another thread.
        for _ in 0..400 {
            if fs::metadata(&file).is_ok_and(|m| m.len() == 32) {
                break;
            }
            thread::sleep(Duration::from_millis(5));
        }
        let mut bytes = fs::read(&file).unwrap();
        assert_eq!(bytes.len(), 32);
        assert!(!String::from_utf8_lossy(&bytes).to_lowercase().contains("secret"));
        // A power cut in the middle of a note loses that note only.
        bytes.extend([1, 2, 3]);
        fs::write(&file, &bytes).unwrap();
        let again = Visits::open(Some(file.clone()));
        assert_eq!((again.start, again.last(a)), (visits.start, visits.last(a)));
        assert_eq!(fs::metadata(&file).unwrap().len(), 32);
        fs::remove_file(&file).unwrap();
    }
}
