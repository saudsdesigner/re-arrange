//! cargo run --release --example bench -- <folder> [threads]
use re_arrange_core::{Progress, Scanner};
use std::{sync::Mutex, time::Instant};

fn main() {
    let mut args = std::env::args().skip(1);
    let root = args.next().expect("folder");
    let cores = std::thread::available_parallelism().map_or(4, |n| n.get());
    let threads = args.next().and_then(|t| t.parse().ok()).unwrap_or(cores);
    let scanner = Scanner::new(threads);
    let first = Mutex::new(None);
    let start = Instant::now();
    let s = scanner
        .inspect(root.as_ref(), &Progress::default(), &|_, _| {
            first.lock().unwrap().get_or_insert_with(|| start.elapsed());
        })
        .unwrap();
    let took = start.elapsed();
    let first = first.into_inner().unwrap().unwrap_or(took);
    println!(
        "{root} | threads {threads} | files {} folders {} | {:.1} GB | total {:.0} ms | first result {:.1} ms | skipped {} | peak RAM {:.1} MB",
        s.files, s.folders, s.size as f64 / 1e9, took.as_secs_f64() * 1e3, first.as_secs_f64() * 1e3, s.skipped_count, peak_mb()
    );
}

#[cfg(windows)]
fn peak_mb() -> f64 {
    #[repr(C)]
    #[derive(Default)]
    struct Counters {
        cb: u32,
        faults: u32,
        peak_ws: usize,
        rest: [usize; 7],
    }
    extern "system" {
        fn GetCurrentProcess() -> isize;
        fn K32GetProcessMemoryInfo(p: isize, c: *mut Counters, cb: u32) -> i32;
    }
    let mut c = Counters::default();
    let size = std::mem::size_of::<Counters>() as u32;
    unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, size) };
    c.peak_ws as f64 / 1e6
}
#[cfg(not(windows))]
fn peak_mb() -> f64 {
    f64::NAN
}
