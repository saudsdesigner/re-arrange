//! A look at a file without opening it: the small picture Windows itself keeps
//! of it, or the first lines when it is text.
//!
//! Files that only exist in the cloud are never fetched for this.

use crate::draw::Pic;
use re_arrange_core::Kind;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs::File,
    io::Read,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU32, AtomicU64, Ordering::Relaxed},
        Arc, Condvar, Mutex,
    },
    thread,
    time::Instant,
};
use windows::{
    core::HSTRING,
    Win32::{
        Foundation::SIZE,
        Graphics::Gdi::{
            DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
            DIB_RGB_COLORS, HBITMAP,
        },
        Storage::FileSystem::{
            GetFileAttributesW, FILE_ATTRIBUTE_OFFLINE, FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS,
            FILE_ATTRIBUTE_RECALL_ON_OPEN, INVALID_FILE_ATTRIBUTES,
        },
        System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED},
        UI::Shell::{
            IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_ICONONLY, SIIGBF_INCACHEONLY,
            SIIGBF_THUMBNAILONLY,
        },
    },
};

/// How many looks are kept while a folder is open.
const KEEP: usize = 96;
pub const LINES: usize = 10;

#[derive(Clone)]
pub enum Peek {
    Picture(Arc<Pic>),
    Text(Arc<Vec<String>>),
    /// There is nothing more to show than its kind.
    Nothing,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Wish {
    pub path: PathBuf,
    pub kind: Kind,
    /// Make the picture if there is none yet. Otherwise only take one that is ready.
    pub make: bool,
}

#[derive(Default)]
struct Inner {
    /// With the moment each arrived.
    done: HashMap<PathBuf, (Peek, Instant)>,
    /// Had no picture ready.
    bare: HashSet<PathBuf>,
    queue: VecDeque<Wish>,
    busy: HashSet<PathBuf>,
}

pub struct Album {
    inner: Mutex<Inner>,
    work: Condvar,
    /// The longer side of a picture, in pixels.
    pub side: AtomicU32,
    wake: Box<dyn Fn() + Send + Sync>,
}

impl Album {
    pub fn new(wake: impl Fn() + Send + Sync + 'static) -> Arc<Self> {
        let album = Arc::new(Album {
            inner: Mutex::default(),
            work: Condvar::new(),
            side: AtomicU32::new(320),
            wake: Box::new(wake),
        });
        for _ in 0..2 {
            let album = album.clone();
            thread::spawn(move || album.make());
        }
        album
    }

    /// What may be looked at next, nearest first. Replaces what was asked before.
    pub fn want(&self, wishes: Vec<Wish>) {
        let mut inner = self.inner.lock().unwrap();
        let inner = &mut *inner;
        if inner.done.len() > KEEP {
            inner.done.retain(|path, _| wishes.iter().any(|w| w.path == *path));
        }
        inner.queue = wishes
            .into_iter()
            .filter(|w| {
                let known = inner.done.contains_key(&w.path) || inner.busy.contains(&w.path);
                !known && (w.make || !inner.bare.contains(&w.path))
            })
            .collect();
        if !inner.queue.is_empty() {
            self.work.notify_all();
        }
    }

    pub fn get(&self, path: &Path) -> Option<Peek> {
        self.inner.lock().unwrap().done.get(path).map(|(peek, _)| peek.clone())
    }

    /// A picture, and the seconds since it came.
    pub fn picture(&self, path: &Path) -> Option<(Arc<Pic>, f32)> {
        match self.inner.lock().unwrap().done.get(path)? {
            (Peek::Picture(pic), since) => Some((pic.clone(), since.elapsed().as_secs_f32())),
            _ => None,
        }
    }

    /// Nothing is open any more: let the memory go.
    pub fn clear(&self) {
        let mut inner = self.inner.lock().unwrap();
        inner.queue.clear();
        inner.done = HashMap::new();
        inner.bare = HashSet::new();
    }

    fn make(&self) {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        loop {
            let wish = {
                let mut inner = self.inner.lock().unwrap();
                loop {
                    if let Some(wish) = inner.queue.pop_front() {
                        inner.busy.insert(wish.path.clone());
                        break wish;
                    }
                    inner = self.work.wait(inner).unwrap();
                }
            };
            let peek = look(&wish, self.side.load(Relaxed) as i32);
            let mut inner = self.inner.lock().unwrap();
            inner.busy.remove(&wish.path);
            match peek {
                Some(peek) => drop(inner.done.insert(wish.path, (peek, Instant::now()))),
                None => drop(inner.bare.insert(wish.path)),
            }
            drop(inner);
            (self.wake)();
        }
    }
}

/// Nothing at all means there was no picture ready and none was made.
fn look(wish: &Wish, side: i32) -> Option<Peek> {
    let name = HSTRING::from(wish.path.as_os_str());
    let is = unsafe { GetFileAttributesW(&name) };
    if is == INVALID_FILE_ATTRIBUTES {
        return Some(Peek::Nothing);
    }
    let away = FILE_ATTRIBUTE_OFFLINE | FILE_ATTRIBUTE_RECALL_ON_OPEN | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS;
    let away = is & away.0 != 0;
    let ext = extension(&wish.path);
    if is_text(wish.kind, &ext) {
        let lines = if away || secret(&wish.path, &ext) {
            None
        } else {
            first_lines(&wish.path)
        };
        return Some(lines.map_or(Peek::Nothing, |l| Peek::Text(Arc::new(l))));
    }
    let icon = matches!(ext.as_str(), "exe" | "lnk" | "ico");
    let mut how = if icon { SIIGBF_ICONONLY } else { SIIGBF_THUMBNAILONLY };
    if away || !wish.make {
        how |= SIIGBF_INCACHEONLY;
    }
    let side = if icon { side * 2 / 5 } else { side };
    match picture(&name, side, how, icon) {
        Some(pic) => Some(Peek::Picture(Arc::new(pic))),
        None if wish.make => Some(Peek::Nothing),
        None => None,
    }
}

fn picture(name: &HSTRING, side: i32, how: windows::Win32::UI::Shell::SIIGBF, icon: bool) -> Option<Pic> {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    unsafe {
        let item: IShellItemImageFactory = SHCreateItemFromParsingName(name, None).ok()?;
        let bitmap = item.GetImage(SIZE { cx: side, cy: side }, how).ok()?;
        let bits = pixels(bitmap);
        let _ = DeleteObject(bitmap.into());
        let (w, h, bits) = bits?;
        Some(Pic {
            id: NEXT.fetch_add(1, Relaxed),
            w,
            h,
            bits,
            icon,
        })
    }
}

unsafe fn pixels(bitmap: HBITMAP) -> Option<(u32, u32, Vec<u8>)> {
    let mut is = BITMAP::default();
    let size = size_of::<BITMAP>() as i32;
    if GetObjectW(bitmap.into(), size, Some((&mut is as *mut BITMAP).cast())) == 0 {
        return None;
    }
    let (w, h) = (is.bmWidth, is.bmHeight.abs());
    if w <= 0 || h <= 0 || w > 2048 || h > 2048 {
        return None;
    }
    let mut info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            // Top line first.
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits = vec![0u8; (w * h * 4) as usize];
    let screen = GetDC(None);
    let out = Some(bits.as_mut_ptr().cast());
    let read = GetDIBits(screen, bitmap, 0, h as u32, out, &mut info, DIB_RGB_COLORS);
    ReleaseDC(None, screen);
    if read == 0 {
        return None;
    }
    if bits.as_chunks::<4>().0.iter().all(|p| p[3] == 0) {
        // Pictures without transparency leave that part empty.
        bits.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p[3] = 255);
    } else {
        for p in bits.as_chunks_mut::<4>().0 {
            for i in 0..3 {
                p[i] = p[i].min(p[3]);
            }
        }
    }
    Some((w as u32, h as u32, bits))
}

pub fn extension(path: &Path) -> String {
    path.extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

fn is_text(kind: Kind, ext: &str) -> bool {
    (kind == Kind::Code && !matches!(ext, "wasm" | "jsxbin"))
        || matches!(ext, "txt" | "md" | "csv" | "tsv" | "log" | "srt" | "vtt" | "tex")
}

/// Passwords and keys stay closed: somebody may be looking over a shoulder.
fn secret(path: &Path, ext: &str) -> bool {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    name.starts_with('.')
        || matches!(ext, "env" | "pem" | "pfx" | "ppk")
        || ["secret", "password", "credential"].iter().any(|w| name.contains(w))
}

fn first_lines(path: &Path) -> Option<Vec<String>> {
    let mut start = Vec::with_capacity(4096);
    // Opened the way that still lets others write, rename and delete it.
    File::open(path).ok()?.take(4096).read_to_end(&mut start).ok()?;
    let text = match start.as_slice() {
        [0xff, 0xfe, rest @ ..] => {
            let wide: Vec<u16> = rest.as_chunks().0.iter().map(|&p| u16::from_le_bytes(p)).collect();
            String::from_utf16_lossy(&wide)
        }
        bytes if bytes.contains(&0) => return None,
        bytes => String::from_utf8_lossy(bytes)
            .trim_start_matches('\u{feff}')
            .to_string(),
    };
    let lines: Vec<String> = text
        .lines()
        .map(|l| l.trim_end().replace('\t', "  "))
        .skip_while(String::is_empty)
        .take(LINES)
        .map(|l| l.chars().filter(|c| !c.is_control()).take(26).collect())
        .collect();
    (!lines.is_empty()).then_some(lines)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        time::{Duration, Instant},
    };

    #[test]
    fn text_shows_its_first_lines_and_secrets_stay_closed() {
        let root = std::env::temp_dir().join(format!("re-arrange-peek-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let write = |name: &str, bytes: &[u8]| {
            fs::write(root.join(name), bytes).unwrap();
            root.join(name)
        };
        let see = |path: &Path, kind| {
            look(
                &Wish {
                    path: path.into(),
                    kind,
                    make: true,
                },
                256,
            )
            .unwrap()
        };
        let main = write("main.rs", "\n\nfn main() {\n\tprintln!(\"مرحبا\");\n}".as_bytes());
        assert!(
            matches!(see(&main, Kind::Code), Peek::Text(l) if l[0] == "fn main() {" && l[1].starts_with("  println"))
        );
        for (name, kind) in [
            (".env", Kind::Code),
            ("passwords.txt", Kind::Document),
            ("gone.txt", Kind::Document),
        ] {
            let path = if name == "gone.txt" {
                root.join(name)
            } else {
                write(name, b"KEY=1")
            };
            assert!(matches!(see(&path, kind), Peek::Nothing), "{name}");
        }
        let odd = write("odd.txt", &[1, 0, 2, 0]);
        assert!(matches!(see(&odd, Kind::Document), Peek::Nothing));

        // Two by two pixels, written out by hand: Windows makes the picture.
        let mut bmp = Vec::from(*b"BM");
        for v in [54u32 + 16, 0, 54, 40, 2, 2, 1 | 24 << 16, 0, 16, 0, 0, 0, 0] {
            bmp.extend(v.to_le_bytes());
        }
        bmp.extend([0, 0, 255, 0, 0, 255, 0, 0, 0, 0, 255, 0, 0, 255, 0, 0]);
        let red = write("red.bmp", &bmp);
        let album = Album::new(|| ());
        album.want(vec![Wish {
            path: red.clone(),
            kind: Kind::Image,
            make: true,
        }]);
        let begin = Instant::now();
        let peek = loop {
            if let Some(peek) = album.get(&red) {
                break peek;
            }
            assert!(begin.elapsed() < Duration::from_secs(10), "no picture came");
            thread::sleep(Duration::from_millis(5));
        };
        match peek {
            Peek::Picture(pic) => {
                let middle = &pic.bits[((pic.h / 2 * pic.w + pic.w / 2) * 4) as usize..][..4];
                assert!(middle[2] > 200 && middle[0] < 60 && middle[3] == 255, "{middle:?}");
            }
            _ => panic!("not a picture"),
        }
        // The file is free again as soon as the picture is made.
        fs::remove_file(&red).unwrap();
        fs::remove_dir_all(&root).unwrap();
    }
}
