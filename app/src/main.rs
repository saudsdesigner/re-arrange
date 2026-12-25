#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod bed;
mod kofi;
mod numbers;
mod papers;
mod style;
mod system;
mod updates;
mod view;
mod words;
mod work;

#[cfg(test)]
mod tests;

use std::{
    cmp::Reverse,
    collections::HashMap,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};

use iced::{
    event, keyboard,
    keyboard::key::Named,
    widget::{canvas, operation::scroll_to, scrollable, Id},
    window, Event, Size, Subscription, Task, Theme,
};
use re_arrange_core::{
    deep::{self, Ages, Heavy, AGES},
    shell, Entry, EntryType, Scanner, Totals,
};
use work::{Found, Job, Scan};

const LIST: &str = "list";
const ROW: f32 = 56.0;
/// Rows a list has at most: past this the files are too light to matter.
const MOST: usize = 400;
const GROW: Duration = Duration::from_millis(420);

fn main() -> iced::Result {
    let _ = system::exe();
    // The numbers over the file manager run alone, without this window or its memory.
    if std::env::args().any(|a| a == numbers::FLAG) {
        numbers::run();
        return Ok(());
    }
    // So do the copies that fetch a new version and that put it in place.
    let asked = |flag: &str| std::env::args().skip(1).any(|a| a == flag);
    if asked(updates::RENEW) {
        std::process::exit(updates::take_over());
    }
    if asked(updates::FLAG) {
        std::process::exit(updates::run(asked(updates::NOW)));
    }
    if asked("--version") {
        println!("RE Arrange {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    updates::hand_over();
    settle();
    let icon = window::icon::from_rgba(include_bytes!("../assets/icon-64.rgba").to_vec(), 64, 64).ok();
    iced::application(App::new, App::update, view::window)
        .title(App::title)
        .theme(|app: &App| -> Theme { style::theme(app.p) })
        .subscription(App::subscription)
        .font(include_bytes!("../assets/plex-400.ttf").as_slice())
        .font(include_bytes!("../assets/plex-600.ttf").as_slice())
        .font(include_bytes!("../assets/icons.ttf").as_slice())
        .default_font(style::FONT)
        .executor::<work::Pool>()
        .window(window::Settings {
            size: Size::new(1220.0, 760.0),
            min_size: Some(Size::new(960.0, 560.0)),
            icon,
            ..Default::default()
        })
        .run()
}

/// The first start switches everything on. After that only the reader's own
/// switches do, and what is on follows the program to wherever it was moved.
fn settle() {
    words::set_english(system::prefers_english());
    numbers::take_over();
    let first = system::first_start();
    let here = system::exe().is_ok_and(|exe| shell::is_enabled(&exe));
    if !here && (first || shell::exists()) {
        let _ = right_click(true);
    }
    if numbers::starts_with_windows() || (first && !numbers::refused()) {
        let _ = numbers::start_with_windows(true);
    }
    if numbers::wanted() {
        let _ = numbers::turn(true);
    }
    updates::tidy();
    updates::ask_if_due();
}

/// What the list below the coals is about.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tab {
    Files,
    Twins,
    Folders,
}

#[derive(Clone, Debug)]
pub enum Message {
    Go(PathBuf),
    Up,
    Reload,
    Pick,
    Picked(Option<PathBuf>),
    Scanned(u64, Scan),
    Tab(Tab),
    /// One heap of coals, or everything untouched for over a year.
    Age(usize),
    Old,
    Kind(usize),
    All,
    Scrolled(scrollable::Viewport),
    Reveal(PathBuf, bool),
    Options(bool),
    Menu(bool),
    Numbers(bool),
    Start(bool),
    Updates(bool),
    /// Whether there is a new version, right now.
    Ask,
    Asked(updates::Asked),
    /// Goes on in the new version.
    Renew,
    Support,
    /// Back in front. The switches may have been turned elsewhere meanwhile.
    Back,
    Language,
    Key(Named),
    Opened(window::Id),
    Resized(Size),
    Dragging(bool),
    Dropped(PathBuf),
    Mode(iced::theme::Mode),
    Frame(Instant),
}

pub enum Status {
    Idle,
    Scanning,
    Done(Duration),
    Failed(String),
}

/// What is on screen right now. It eases towards the real numbers, which is what
/// makes the coals pile up and the counters run.
#[derive(Clone, Copy, PartialEq)]
pub struct Shown {
    pub files: f64,
    pub size: f64,
    pub coals: [f64; AGES],
    pub strong: [f64; AGES],
    pub lit: [f64; AGES],
}

impl Shown {
    const NOTHING: Shown = Shown {
        files: 0.0,
        size: 0.0,
        coals: [0.0; AGES],
        strong: [1.0; AGES],
        lit: [1.0; AGES],
    };

    /// True when something other than the counters moved.
    fn ease(&mut self, to: &Shown, dt: f64) -> bool {
        // Snap once the remainder could no longer be seen.
        let step = |a: &mut f64, b: f64, time: f64, least: f64| {
            let was = *a;
            *a += (b - *a) * (1.0 - (-dt / time).exp());
            if (b - *a).abs() <= least {
                *a = b;
            }
            *a != was
        };
        step(&mut self.files, to.files, 0.07, 0.6);
        step(&mut self.size, to.size, 0.07, (to.size * 0.002).max(1.0));
        let mut moved = false;
        for (mine, theirs, time, least) in [
            (&mut self.coals, to.coals, 0.16, 0.04),
            (&mut self.strong, to.strong, 0.06, 0.01),
            (&mut self.lit, to.lit, 0.09, 0.004),
        ] {
            for (a, b) in mine.iter_mut().zip(theirs) {
                moved |= step(a, b, time, least);
            }
        }
        moved
    }
}

/// One line of the list: a file, and how many like it there are when it is the
/// first of a group of copies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub file: u32,
    pub copies: u32,
}

pub struct App {
    pub p: style::P,
    pub size: Size,
    pub places: Vec<([&'static str; 2], PathBuf)>,
    pub drives: Vec<PathBuf>,
    pub motion: bool,

    pub path: Option<PathBuf>,
    pub status: Status,
    /// The folders directly inside, heaviest first, and when each was counted.
    pub folders: Vec<Entry>,
    pub totals: HashMap<PathBuf, (Totals, Instant)>,
    pub ages: Ages,
    pub files: u64,
    pub found: Option<Arc<Found>>,

    pub tab: Tab,
    /// One bit for each heap that is asked for; none means all of them.
    pub picked: u8,
    pub kind: Option<usize>,
    pub lines: Vec<Line>,
    pub scroll: f32,

    pub shown: Shown,
    pub bed: canvas::Cache,

    pub options: bool,
    pub menu: bool,
    /// The numbers over the file manager, which run as a program of their own.
    pub numbers: bool,
    /// Those come back by themselves when the computer starts.
    pub starts: bool,
    /// Whether new versions come by themselves. None where there are none to come.
    pub updates: Option<bool>,
    pub asked: Option<updates::Asked>,
    /// A newer version is in place while this one is still open.
    pub ready: Option<String>,
    /// What this version brought, if it came as an update.
    pub news: Option<[String; 2]>,
    pub notice: Option<String>,
    pub dragging: bool,
    pub now: Instant,

    scanner: Arc<Scanner>,
    job: Option<Job>,
    scan: u64,
}

impl App {
    fn new() -> (Self, Task<Message>) {
        words::set_english(system::prefers_english());
        let places: Vec<_> = [
            (["التنزيلات", "Downloads"], dirs::download_dir()),
            (["سطح المكتب", "Desktop"], dirs::desktop_dir()),
            (["المستندات", "Documents"], dirs::document_dir()),
            (["الصور", "Pictures"], dirs::picture_dir()),
            (["الفيديو", "Videos"], dirs::video_dir()),
            (["المجلد الرئيسي", "Home"], dirs::home_dir()),
        ]
        .into_iter()
        .filter_map(|(name, path)| Some((name, path?)))
        .collect();

        // Past about eight threads the disk layer only gets busier, not faster.
        let cores = std::thread::available_parallelism().map_or(4, |n| n.get());
        let mut app = App {
            p: &style::LIGHT,
            size: Size::new(1220.0, 760.0),
            places,
            drives: system::drives(),
            motion: system::motion(),
            path: None,
            status: Status::Idle,
            folders: vec![],
            totals: HashMap::new(),
            ages: Ages::default(),
            files: 0,
            found: None,
            tab: Tab::Files,
            picked: 0,
            kind: None,
            lines: vec![],
            scroll: 0.0,
            shown: Shown::NOTHING,
            bed: canvas::Cache::new(),
            options: false,
            menu: system::exe().is_ok_and(|exe| shell::is_enabled(&exe)),
            numbers: numbers::wanted(),
            starts: numbers::starts_with_windows(),
            updates: updates::wanted(),
            asked: None,
            ready: updates::ready(),
            news: updates::new_here(),
            notice: None,
            dragging: false,
            now: Instant::now(),
            scanner: Arc::new(Scanner::new(cores.clamp(2, 8))),
            job: None,
            scan: 0,
        };
        // Without being asked for a folder it looks where things pile up first.
        let first = match std::env::args().nth(1) {
            _ if cfg!(test) => None,
            Some(raw) => Some(system::argument(&raw)),
            None => app.places.first().map(|(_, path)| path.clone()),
        };
        let start = first.map_or(Task::none(), |path| app.go(path));
        (app, Task::batch([iced::system::theme().map(Message::Mode), start]))
    }

    fn title(&self) -> String {
        match &self.path {
            Some(path) => format!("{} - RE Arrange", work::title(path)),
            None => "RE Arrange".into(),
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        let events = event::listen_with(|event, _, id| match event {
            Event::Window(window::Event::Opened { .. }) => Some(Message::Opened(id)),
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(key),
                ..
            }) => Some(Message::Key(key)),
            Event::Window(window::Event::Focused) => Some(Message::Back),
            Event::Window(window::Event::Resized(size)) => Some(Message::Resized(size)),
            Event::Window(window::Event::FileHovered(_)) => Some(Message::Dragging(true)),
            Event::Window(window::Event::FilesHoveredLeft) => Some(Message::Dragging(false)),
            Event::Window(window::Event::FileDropped(path)) => Some(Message::Dropped(path)),
            _ => None,
        });
        let mut all = vec![events, iced::system::theme_changes().map(Message::Mode)];
        // The clock runs only while something moves, so an open window costs nothing.
        if self.moving() {
            all.push(Subscription::run(work::ticks).map(Message::Frame));
        }
        Subscription::batch(all)
    }

    fn moving(&self) -> bool {
        self.motion
            && (self.shown != self.target()
                || self.tab == Tab::Folders
                    && self.visible().any(|i| {
                        self.totals
                            .get(&self.folders[i].path)
                            .is_some_and(|(_, since)| self.now.saturating_duration_since(*since) < GROW)
                    }))
    }

    /// 0 to 1, slowing into place.
    pub fn grown(&self, since: Instant) -> f32 {
        if !self.motion {
            return 1.0;
        }
        let t = self.now.saturating_duration_since(since).as_secs_f32() / GROW.as_secs_f32();
        1.0 - (1.0 - t.min(1.0)).powi(4)
    }

    pub fn rows(&self) -> usize {
        match self.tab {
            Tab::Folders => self.folders.len(),
            _ => self.lines.len(),
        }
    }

    /// Only the rows on screen are ever built, whatever the folder holds.
    pub fn visible(&self) -> std::ops::Range<usize> {
        let first = (self.scroll / ROW) as usize;
        let count = (self.size.height / ROW) as usize + 2;
        first.min(self.rows())..(first + count).min(self.rows())
    }

    pub fn has(&self, age: usize) -> bool {
        self.picked == 0 || self.picked & (1 << age) != 0
    }

    /// Files and bytes that were changed in one of `ages`, of one kind or of all.
    pub fn sum(&self, ages: impl Fn(usize) -> bool, kind: Option<usize>) -> (u64, u64) {
        let mut sum = (0, 0);
        for (_, kinds) in self.ages.iter().enumerate().filter(|(age, _)| ages(*age)) {
            for (k, (count, size)) in kinds.iter().enumerate() {
                if kind.is_none_or(|kind| kind == k) {
                    sum = (sum.0 + count, sum.1 + size);
                }
            }
        }
        sum
    }

    fn target(&self) -> Shown {
        let all = self.sum(|_| true, None).1.max(1) as f64;
        let mut to = Shown {
            files: self.files as f64,
            size: self.sum(|_| true, None).1 as f64,
            ..Shown::NOTHING
        };
        for age in 0..AGES {
            let size = self.sum(|a| a == age, None).1 as f64;
            // Whole ones, and at least one where there is anything at all.
            to.coals[age] = (size / all * bed::COALS)
                .round()
                .max(if size > 0.0 { 1.0 } else { 0.0 });
            if !self.has(age) {
                to.strong[age] = 0.24;
            }
            if let Some(kind) = self.kind {
                to.lit[age] = self.ages[age][kind].1 as f64 / size.max(1.0);
            }
        }
        to
    }

    /// Without motion everything is in its place at once.
    fn land(&mut self) {
        if !self.motion {
            self.shown = self.target();
        }
        self.bed.clear();
    }

    fn go(&mut self, path: PathBuf) -> Task<Message> {
        self.scan += 1;
        let id = self.scan;
        let (job, events) = work::scan(path.clone(), self.scanner.clone());
        self.job = Some(job);
        self.path = Some(path);
        self.status = Status::Scanning;
        self.folders.clear();
        self.totals.clear();
        self.ages = Ages::default();
        self.files = 0;
        self.found = None;
        self.picked = 0;
        self.kind = None;
        self.notice = None;
        self.land();
        Task::batch([
            Task::run(events, move |event| Message::Scanned(id, event)),
            self.choose(),
        ])
    }

    /// Fills the list with what is asked for now, and starts at its top.
    fn choose(&mut self) -> Task<Message> {
        let mut lines = Vec::new();
        if let Some(found) = &self.found {
            let now = deep::now();
            let fits = |file: &Heavy| {
                self.kind.is_none_or(|kind| kind == file.kind as usize) && self.has(deep::age(now, file.modified))
            };
            if self.tab == Tab::Twins {
                for group in &found.twins {
                    if lines.len() >= MOST {
                        break;
                    }
                    if group.iter().any(|i| fits(&found.files[*i as usize])) {
                        lines.extend(group.iter().enumerate().map(|(n, i)| Line {
                            file: *i,
                            copies: if n == 0 { group.len() as u32 } else { 0 },
                        }));
                    }
                }
            } else {
                let files = found.files.iter().enumerate().filter(|(_, file)| fits(file));
                lines.extend(files.take(MOST).map(|(i, _)| Line {
                    file: i as u32,
                    copies: 0,
                }));
            }
        }
        self.lines = lines;
        self.scroll = 0.0;
        scroll_to(Id::new(LIST), scrollable::AbsoluteOffset { x: 0.0, y: 0.0 })
    }

    /// The coals and the kinds are about files, so asking there brings their list up.
    fn ask(&mut self, picked: u8, kind: Option<usize>) -> Task<Message> {
        (self.picked, self.kind) = (picked, kind);
        if self.tab == Tab::Folders {
            self.tab = Tab::Files;
        }
        self.land();
        self.choose()
    }

    fn weigh(&mut self) {
        let totals = &self.totals;
        self.folders.sort_by_cached_key(|e| {
            (
                Reverse(totals.get(&e.path).map_or(0, |(t, _)| t.size)),
                words::natural(&e.name),
            )
        });
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Go(path) => return self.go(path),
            Message::Up => {
                if let Some(parent) = self.path.as_ref().and_then(|p| p.parent()) {
                    return self.go(parent.into());
                }
            }
            Message::Reload => {
                if let Some(path) = self.path.clone() {
                    return self.go(path);
                }
            }
            Message::Pick => {
                let mut dialog = rfd::AsyncFileDialog::new().set_title(words::t("اختيار مجلد", "Choose a folder"));
                if let Some(path) = &self.path {
                    dialog = dialog.set_directory(path);
                }
                let pick = dialog.pick_folder();
                return Task::perform(pick, |f| Message::Picked(f.map(|f| f.path().into())));
            }
            Message::Picked(path) => {
                if let Some(path) = path {
                    return self.go(path);
                }
            }
            Message::Dropped(path) => {
                self.dragging = false;
                let folder = if path.is_dir() {
                    Some(path.as_path())
                } else {
                    path.parent()
                };
                if let Some(folder) = folder {
                    return self.go(folder.into());
                }
            }
            Message::Dragging(on) => self.dragging = on,
            Message::Scanned(id, event) if id == self.scan => return self.scanned(event),
            Message::Scanned(..) => {}
            Message::Tab(tab) => {
                self.tab = tab;
                return self.choose();
            }
            Message::Age(age) => {
                let one = 1 << age;
                return self.ask(if self.picked == one { 0 } else { one }, self.kind);
            }
            Message::Old => {
                return self.ask(if self.picked == view::OLD { 0 } else { view::OLD }, self.kind);
            }
            Message::Kind(kind) => {
                return self.ask(self.picked, if self.kind == Some(kind) { None } else { Some(kind) });
            }
            Message::All => return self.ask(0, None),
            Message::Scrolled(viewport) => self.scroll = viewport.absolute_offset().y,
            Message::Reveal(path, is_folder) => self.show(path, is_folder),
            Message::Options(open) => self.options = open,
            Message::Menu(on) => match right_click(on) {
                Ok(()) => (self.menu, self.notice) = (on, None),
                Err(err) => {
                    let what = words::t(
                        "تعذّر تغيير قائمة الزر الأيمن:",
                        "The right-click menu could not be changed:",
                    );
                    self.notice = Some(format!("{what} {err}"));
                }
            },
            Message::Numbers(on) => match numbers::turn(on) {
                Ok(()) => (self.numbers, self.notice) = (on, None),
                Err(err) => {
                    let what = words::t("تعذّر تشغيل الأرقام:", "The numbers could not be turned on:");
                    self.notice = Some(format!("{what} {err}"));
                }
            },
            Message::Start(on) => match numbers::start_with_windows(on) {
                Ok(()) => (self.starts, self.notice) = (on, None),
                Err(err) => {
                    let what = words::t(
                        "تعذّر تغيير التشغيل مع ويندوز:",
                        "Starting with Windows could not be changed:",
                    );
                    self.notice = Some(format!("{what} {err}"));
                }
            },
            Message::Updates(on) => match updates::turn(on) {
                Ok(()) => (self.updates, self.notice) = (Some(on), None),
                Err(err) => {
                    let what = words::t("تعذّر تغيير التحديث التلقائي:", "Updating could not be changed:");
                    self.notice = Some(format!("{what} {err}"));
                }
            },
            Message::Ask => {
                self.asked = Some(updates::Asked::Looking);
                return Task::run(updates::ask_now(), Message::Asked);
            }
            Message::Asked(how) => {
                self.asked = Some(how);
                self.ready = updates::ready();
            }
            Message::Renew => match updates::open(self.path.as_deref()) {
                Ok(()) => return iced::exit(),
                Err(err) => {
                    let what = words::t("تعذّر فتح الإصدار الجديد:", "The new version could not be opened:");
                    self.notice = Some(format!("{what} {err}"));
                }
            },
            Message::Support => {
                if let Err(err) = system::support() {
                    let what = words::t("تعذّر فتح المتصفح:", "The browser could not be opened:");
                    self.notice = Some(format!("{what} {err}"));
                }
            }
            Message::Back => {
                numbers::keep();
                self.menu = system::exe().is_ok_and(|exe| shell::is_enabled(&exe));
                self.numbers = numbers::wanted();
                self.starts = numbers::starts_with_windows();
                self.updates = updates::wanted();
                self.ready = updates::ready();
                // Only on Windows is there a copy that always runs and asks every day.
                if cfg!(not(windows)) {
                    updates::ask_if_due();
                }
            }
            Message::Language => {
                let english = !words::english();
                words::set_english(english);
                // Not being able to save the choice is no reason to refuse it now.
                let _ = system::remember_english(english);
                if self.menu {
                    let _ = right_click(true);
                }
                self.bed.clear();
            }
            Message::Key(key) => match key {
                Named::Backspace => return self.update(Message::Up),
                Named::F5 => return self.update(Message::Reload),
                Named::Escape if self.options => self.options = false,
                Named::Escape => return self.update(Message::All),
                _ => {}
            },
            Message::Opened(id) => {
                updates::arrived();
                return window::raw_id::<Message>(id).then(|window| {
                    system::wear_icon(window);
                    Task::none()
                });
            }
            Message::Resized(size) => self.size = size,
            Message::Mode(mode) => {
                self.p = if mode == iced::theme::Mode::Dark {
                    &style::DARK
                } else {
                    &style::LIGHT
                };
                self.bed.clear();
            }
            Message::Frame(now) => {
                let dt = now.saturating_duration_since(self.now).as_secs_f64().min(0.05);
                self.now = now.max(self.now);
                let target = self.target();
                if self.shown.ease(&target, dt) {
                    self.bed.clear();
                }
            }
        }
        Task::none()
    }

    fn scanned(&mut self, event: Scan) -> Task<Message> {
        self.now = Instant::now();
        match event {
            Scan::Listed(list) => {
                let folders = list.entries.iter().filter(|e| e.entry_type == EntryType::Folder);
                self.folders = folders.cloned().collect();
                self.weigh();
            }
            Scan::Batch(batch) => {
                for (path, totals) in &batch.children {
                    self.totals.insert(path.clone(), (*totals, self.now));
                }
                self.files = batch.files;
                self.ages = batch.ages;
                if !batch.children.is_empty() {
                    self.weigh();
                }
            }
            Scan::Done(Ok(found), took) => {
                self.files = found.summary.files;
                self.ages = found.ages;
                self.found = Some(found);
                self.status = Status::Done(took);
                self.job = None;
                self.land();
                return self.choose();
            }
            Scan::Done(Err(why), _) => {
                self.status = Status::Failed(why);
                self.job = None;
            }
        }
        self.land();
        Task::none()
    }

    fn show(&mut self, path: PathBuf, is_folder: bool) {
        if let Err(err) = system::reveal(&path, is_folder) {
            self.notice = Some(format!(
                "{} {err}",
                words::t("تعذّر فتح مدير الملفات:", "The file manager could not be opened:")
            ));
        }
    }
}

fn menu_label() -> &'static str {
    words::t("اكشف المجلد بـ RE Arrange", "Look inside with RE Arrange")
}

fn right_click(on: bool) -> std::io::Result<()> {
    if on {
        shell::enable(&system::exe()?, menu_label())
    } else {
        shell::disable()
    }
}
