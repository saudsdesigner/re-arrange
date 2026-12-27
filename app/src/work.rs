//! Background threads. They exist only while there is something to scan.

use std::{
    path::{Path, PathBuf},
    sync::{
        atomic::Ordering::Relaxed,
        mpsc::{channel, RecvTimeoutError},
        Arc, Mutex, OnceLock,
    },
    thread,
    time::{Duration, Instant},
};

use crate::words::t;
use iced::futures::channel::mpsc::{self, unbounded, UnboundedReceiver};
use re_arrange_core::{
    deep::{twins, Ages, Deep, Heavy},
    list, Listing, Progress, Report, Scanner, Summary, Totals,
};

/// How often finished folders are handed to the window: about every third frame.
const BEAT: Duration = Duration::from_millis(33);

#[derive(Clone, Debug)]
pub enum Scan {
    Listed(Arc<Listing>),
    Batch(Arc<Batch>),
    Done(Result<Arc<Found>, String>, Duration),
}

/// Everything there is to know once the walk is over.
#[derive(Debug)]
pub struct Found {
    pub summary: Summary,
    pub ages: Ages,
    /// Heaviest first.
    pub files: Vec<Heavy>,
    /// Those that look like copies of each other.
    pub twins: Vec<Vec<u32>>,
}

#[derive(Debug, Default)]
pub struct Batch {
    pub children: Vec<(PathBuf, Totals)>,
    pub ages: Ages,
    pub files: u64,
    pub folders: u64,
}

/// The embers merely drifting are slow, and nobody waits on them: sixty a second is
/// smooth, and costs a third of following a fast screen.
const DRIFT: Duration = Duration::from_micros(16_667);

/// While something is on its way, one beat for each picture the reader's screen shows,
/// from 60 to 240 a second. A computer that cannot keep up drops beats and stays in step.
fn frame() -> Duration {
    static FRAME: OnceLock<Duration> = OnceLock::new();
    *FRAME.get_or_init(|| Duration::from_secs(1) / crate::system::refresh().clamp(60, 240))
}

/// Carries messages to the window. The library's default starts one thread per
/// core for this; one is plenty, since the scanning has threads of its own.
pub struct Pool(iced::futures::executor::ThreadPool);

impl iced::Executor for Pool {
    fn new() -> std::io::Result<Self> {
        iced::futures::executor::ThreadPool::builder()
            .pool_size(1)
            .create()
            .map(Pool)
    }

    fn spawn(&self, future: impl std::future::Future<Output = ()> + Send + 'static) {
        self.0.spawn_ok(future);
    }

    fn block_on<T>(&self, future: impl std::future::Future<Output = T>) -> T {
        iced::futures::executor::block_on(future)
    }
}

/// Dropping a job stops its walk.
pub struct Job(Arc<Progress>);

impl Drop for Job {
    fn drop(&mut self) {
        self.0.cancel.store(true, Relaxed);
    }
}

pub fn scan(path: PathBuf, scanner: Arc<Scanner>) -> (Job, UnboundedReceiver<Scan>) {
    let progress = Arc::new(Progress {
        deep: Some(Deep::default()),
        ..Default::default()
    });
    let job = Job(progress.clone());
    let (send, receive) = unbounded();

    thread::spawn(move || {
        let start = Instant::now();
        let send = |event| drop(send.unbounded_send(event));
        match list(&path) {
            Ok(listing) => send(Scan::Listed(Arc::new(listing))),
            Err(err) => return send(Scan::Done(Err(explain(&err)), start.elapsed())),
        }

        let batch = Mutex::new(Batch::default());
        let flush = || {
            let mut batch = std::mem::take(&mut *batch.lock().unwrap());
            batch.files = progress.files.load(Relaxed);
            batch.folders = progress.folders.load(Relaxed);
            batch.ages = progress.deep.as_ref().map(Deep::ages).unwrap_or_default();
            send(Scan::Batch(Arc::new(batch)));
        };
        let (finish, finished) = channel::<()>();
        let result = thread::scope(|scope| {
            scope.spawn(|| {
                let finished = finished;
                while finished.recv_timeout(BEAT) == Err(RecvTimeoutError::Timeout) {
                    flush();
                }
            });
            let result = scanner.inspect(&path, &progress, &|path, report| {
                if let Report::Child(summary) = report {
                    batch.lock().unwrap().children.push((path.into(), summary.totals()));
                }
            });
            drop(finish);
            result
        });
        flush();
        let result = result.map(|summary| {
            let deep = progress.deep.as_ref().expect("asked for above");
            let files = deep.take();
            Arc::new(Found {
                summary,
                ages: deep.ages(),
                twins: twins(&path, &files),
                files,
            })
        });
        send(Scan::Done(result.map_err(|e| explain(&e)), start.elapsed()));
    });
    (job, receive)
}

/// Beats for as long as someone listens. `window::frames` is not used because,
/// without a GPU to wait for, it redraws as fast as the CPU can.
pub fn ticks() -> mpsc::Receiver<Instant> {
    every(frame())
}

pub fn drift() -> mpsc::Receiver<Instant> {
    every(DRIFT)
}

/// Evenly spaced beats. There is room for one: a beat the window has no time
/// for is dropped, never queued, so movement cannot fall behind the pointer.
fn every(beat: Duration) -> mpsc::Receiver<Instant> {
    let (mut send, receive) = mpsc::channel(0);
    thread::spawn(move || {
        let mut next = Instant::now();
        loop {
            if send.try_send(Instant::now()).is_err_and(|e| e.is_disconnected()) {
                break;
            }
            next = (next + beat).max(Instant::now());
            thread::sleep(next.saturating_duration_since(Instant::now()));
        }
    });
    receive
}

pub fn explain(err: &std::io::Error) -> String {
    use std::io::ErrorKind::*;
    match err.kind() {
        PermissionDenied => t(
            "هذا المجلد محمي، وحسابك ما عنده صلاحية يقرأ محتواه.",
            "This folder is protected, and your account is not allowed to read it.",
        )
        .into(),
        NotFound => t(
            "المجلد غير موجود. ممكن انحذف أو تغيّر مكانه.",
            "This folder is not there. It may have been deleted or moved.",
        )
        .into(),
        NotADirectory => t("هذا ملف وليس مجلد.", "This is a file, not a folder.").into(),
        _ => format!("{} {err}", t("تعذّرت قراءة المجلد:", "The folder could not be read:")),
    }
}

pub fn title(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}
