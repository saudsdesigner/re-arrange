#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod feel;
mod halo;
mod kofi;
mod numbers;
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

use feel::Feel;
use iced::{
    event, keyboard,
    keyboard::key::Named,
    mouse,
    widget::{
        operation::{scroll_by, scroll_to},
        scrollable, Id,
    },
    window, Event, Size, Subscription, Task, Theme,
};
use re_arrange_core::{
    deep::{self, Ages, Heavy},
    shell, Entry, EntryType, Listing, Scanner, Totals,
};
use work::{Found, Job, Scan};

const LIST: &str = "list";
const ROW: f32 = 56.0;
/// How far one notch of the wheel takes the list.
const NOTCH: f32 = 3.0 * ROW;
/// Rows a list has at most: past this the files are too light to matter.
const MOST: usize = 400;
/// The embers rest after this long without a touch, so an idle window costs nothing.
const REST: Duration = Duration::from_secs(4);
/// Files the ring shows as beads once their kind is chosen.
const BEADS: usize = 8;
/// Counted folders that are remembered, and the files they may hold together.
const KEPT: usize = 8;
const KEPT_FILES: usize = 60_000;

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
        .scale_factor(|app: &App| app.zoom)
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
    // Written each time, so it follows the program and speaks its language.
    if first || shell::exists() {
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

/// What the list beside the halo is about.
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
    /// The files of one age, or everything untouched for over a year.
    Age(usize),
    Old,
    Kind(usize),
    All,
    Scrolled(scrollable::Viewport),
    /// The wheel turned over the list.
    Wheel(mouse::ScrollDelta),
    /// A button went down, which holds the list where it is.
    Hold,
    /// The row of the list the pointer is on.
    Point(Option<usize>),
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
    /// The system's own name for the window.
    Window(u64),
    Resized(Size),
    Dragging(bool),
    Dropped(PathBuf),
    Frame(Instant),
    /// What the pointer is on in the halo.
    Over(Option<halo::Spot>),
    /// The list beside the halo, opened or put away.
    List(bool),
    /// The pointer or a key moved, so the embers wake.
    Stir,
    /// Another window came to the front.
    Away,
    /// Back to the folder looked at before, and forward again.
    Previous,
    Next,
}

/// Moves the list by `y`; it stops by itself at its two ends.
fn move_list(y: f32) -> Task<Message> {
    scroll_by(Id::new(LIST), scrollable::AbsoluteOffset { x: 0.0, y })
}

pub enum Status {
    Idle,
    Scanning,
    Done(Duration),
    Failed(String),
}

/// One line of the list: a file, and how many like it there are when it is the
/// first of a group of copies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub file: u32,
    pub copies: u32,
}

/// What was counted in a folder, to be shown again without waiting.
struct Kept {
    path: PathBuf,
    folders: Vec<Entry>,
    totals: HashMap<PathBuf, Totals>,
    found: Arc<Found>,
    took: Duration,
}

/// The folders and their totals, gathered out of sight while a remembered count
/// stands on the screen.
type Fresh = (Vec<Entry>, HashMap<PathBuf, Totals>);

pub struct App {
    pub p: style::P,
    pub size: Size,
    /// How much larger everything is drawn, to fill a large window.
    pub zoom: f32,
    window: Option<u64>,
    /// The sign, the names and the folder of each of the usual places.
    pub places: Vec<(char, [&'static str; 2], PathBuf)>,
    pub drives: Vec<system::Drive>,
    /// The folders that were looked at before this one, and after it.
    pub past: Vec<PathBuf>,
    ahead: Vec<PathBuf>,
    kept: Vec<Kept>,
    fresh: Option<Fresh>,
    pub motion: bool,

    pub path: Option<PathBuf>,
    pub status: Status,
    /// The folders directly inside, heaviest first, and when each was counted.
    pub folders: Vec<Entry>,
    pub totals: HashMap<PathBuf, Totals>,
    pub ages: Ages,
    pub files: u64,
    pub found: Option<Arc<Found>>,

    pub tab: Tab,
    /// One bit for each heap that is asked for; none means all of them.
    pub picked: u8,
    pub kind: Option<usize>,
    pub lines: Vec<Line>,
    pub scroll: f32,
    /// How the list is moving.
    pub feel: Feel,

    pub halo: halo::Halo,
    pub over: Option<halo::Spot>,
    pub beads: Vec<halo::Bead>,
    /// Whether the list of files stands beside the halo.
    pub list: bool,
    focused: bool,
    stirred: Instant,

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
            ('\u{e0b2}', ["التنزيلات", "Downloads"], dirs::download_dir()),
            ('\u{e11d}', ["سطح المكتب", "Desktop"], dirs::desktop_dir()),
            ('\u{e0cc}', ["المستندات", "Documents"], dirs::document_dir()),
            ('\u{e0f6}', ["الصور", "Pictures"], dirs::picture_dir()),
            ('\u{e0d0}', ["الفيديو", "Videos"], dirs::video_dir()),
            ('\u{e0f5}', ["المجلد الرئيسي", "Home"], dirs::home_dir()),
        ]
        .into_iter()
        .filter_map(|(sign, name, path)| Some((sign, name, path?)))
        .collect();

        // Past about eight threads the disk layer only gets busier, not faster.
        let cores = std::thread::available_parallelism().map_or(4, |n| n.get());
        let mut app = App {
            p: &style::DARK,
            size: Size::new(1220.0, 760.0),
            zoom: 1.0,
            window: None,
            places,
            drives: system::drives(),
            past: vec![],
            ahead: vec![],
            kept: vec![],
            fresh: None,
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
            feel: Feel::default(),
            halo: halo::Halo::default(),
            over: None,
            beads: vec![],
            list: false,
            focused: true,
            stirred: Instant::now(),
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
            None => app.places.first().map(|(_, _, path)| path.clone()),
        };
        let start = first.map_or(Task::none(), |path| app.go(path));
        app.aim();
        (app, start)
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
                modifiers,
                ..
            }) => Some(match key {
                Named::ArrowLeft if modifiers.alt() => Message::Previous,
                Named::ArrowRight if modifiers.alt() => Message::Next,
                Named::ArrowUp if modifiers.alt() => Message::Up,
                Named::BrowserBack => Message::Previous,
                Named::BrowserForward => Message::Next,
                key => Message::Key(key),
            }),
            // The two buttons on the side of a mouse, as in a browser.
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Back)) => Some(Message::Previous),
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Forward)) => Some(Message::Next),
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => Some(Message::Hold),
            Event::Window(window::Event::Focused) => Some(Message::Back),
            Event::Window(window::Event::Unfocused) => Some(Message::Away),
            Event::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::WheelScrolled { .. }) => Some(Message::Stir),
            Event::Window(window::Event::Resized(size)) => Some(Message::Resized(size)),
            Event::Window(window::Event::FileHovered(_)) => Some(Message::Dragging(true)),
            Event::Window(window::Event::FilesHoveredLeft) => Some(Message::Dragging(false)),
            Event::Window(window::Event::FileDropped(path)) => Some(Message::Dropped(path)),
            _ => None,
        });
        let mut all = vec![events];
        // The clock runs only while something moves, so an open window costs
        // nothing once the embers rest, and it is slower while they merely drift.
        if self.feel.moving() || (self.motion && self.halo.settling()) {
            all.push(Subscription::run(work::ticks).map(Message::Frame));
        } else if self.drifting() {
            all.push(Subscription::run(work::drift).map(Message::Frame));
        }
        Subscription::batch(all)
    }

    fn drifting(&self) -> bool {
        self.motion && self.focused && self.now.saturating_duration_since(self.stirred) < REST
    }

    /// Tells the halo what there is to show now.
    fn aim(&mut self) {
        let scene = halo::Scene::new(&self.ages, self.picked, self.kind, self.beads.clone());
        self.halo.aim(scene, self.over);
        // Without motion everything is in its place at once.
        if !self.motion {
            self.halo.land();
        }
    }

    pub fn rows(&self) -> usize {
        match self.tab {
            Tab::Folders => self.folders.len(),
            _ => self.lines.len(),
        }
    }

    /// Only the rows on screen are ever built, whatever the folder holds.
    pub fn visible(&self) -> std::ops::Range<usize> {
        // One row more at each side: a moving list is a frame ahead of its rows.
        let first = ((self.scroll / ROW) as usize).saturating_sub(1);
        let count = (self.size.height / ROW) as usize + 4;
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

    /// Goes to a folder, and remembers the one that is left.
    fn go(&mut self, path: PathBuf) -> Task<Message> {
        if let Some(left) = self.path.clone().filter(|left| *left != path) {
            self.past.push(left);
            self.ahead.clear();
        }
        self.enter(path)
    }

    /// One step back through the folders looked at, or one forward.
    fn walk(&mut self, back: bool) -> Task<Message> {
        let (from, to) = match back {
            true => (&mut self.past, &mut self.ahead),
            false => (&mut self.ahead, &mut self.past),
        };
        let Some(path) = from.pop() else {
            return Task::none();
        };
        to.extend(self.path.clone());
        self.enter(path)
    }

    fn enter(&mut self, path: PathBuf) -> Task<Message> {
        self.scan += 1;
        let id = self.scan;
        let (job, events) = work::scan(path.clone(), self.scanner.clone());
        self.job = Some(job);
        let known = self.kept.iter().position(|kept| kept.path == path);
        self.path = Some(path);
        self.status = Status::Scanning;
        self.folders.clear();
        self.totals.clear();
        self.ages = Ages::default();
        self.files = 0;
        self.found = None;
        self.picked = 0;
        self.kind = None;
        self.over = None;
        self.beads.clear();
        self.notice = None;
        // A folder that was counted before is on the screen at once, and counted
        // again behind it.
        self.fresh = known.map(|_| Fresh::default());
        if let Some(i) = known {
            let kept = self.kept.remove(i);
            (self.folders, self.totals) = (kept.folders.clone(), kept.totals.clone());
            (self.files, self.ages) = (kept.found.summary.files, kept.found.ages);
            self.found = Some(kept.found.clone());
            self.status = Status::Done(kept.took);
            self.kept.push(kept);
        }
        Task::batch([
            Task::run(events, move |event| Message::Scanned(id, event)),
            self.choose(),
        ])
    }

    /// Remembers what the folder on the screen came to.
    fn keep(&mut self, took: Duration) {
        let (Some(path), Some(found)) = (self.path.clone(), self.found.clone()) else {
            return;
        };
        self.kept.retain(|kept| kept.path != path);
        self.kept.push(Kept {
            path,
            folders: self.folders.clone(),
            totals: self.totals.clone(),
            found,
            took,
        });
        let many = |kept: &[Kept]| kept.iter().map(|kept| kept.found.files.len()).sum::<usize>();
        while self.kept.len() > KEPT || (self.kept.len() > 1 && many(&self.kept) > KEPT_FILES) {
            self.kept.remove(0);
        }
    }

    /// Fills the list with what is asked for now, and starts at its top.
    fn choose(&mut self) -> Task<Message> {
        self.fill();
        self.scroll = 0.0;
        self.feel.come();
        if !self.motion {
            self.feel.land();
        }
        scroll_to(Id::new(LIST), scrollable::AbsoluteOffset { x: 0.0, y: 0.0 })
    }

    /// A turn of the wheel over the list.
    fn wheel(&mut self, delta: mouse::ScrollDelta) -> Task<Message> {
        match delta {
            mouse::ScrollDelta::Lines { y, .. } => {
                self.feel.wheel(-y * NOTCH);
                self.animate(Instant::now())
            }
            // A touchpad already moves in small steps, so it is followed as it is.
            mouse::ScrollDelta::Pixels { y, .. } => {
                self.feel.hold();
                move_list(-y)
            }
        }
    }

    /// Moves the list on along its way.
    fn animate(&mut self, now: Instant) -> Task<Message> {
        let step = if self.motion {
            self.feel.step(now)
        } else {
            self.feel.land()
        };
        if step.gone {
            self.list = false;
        }
        if step.scroll == 0.0 {
            Task::none()
        } else {
            move_list(step.scroll)
        }
    }

    /// Brings the list beside the halo, or puts it away.
    fn show_list(&mut self, open: bool) {
        if open {
            // Asked for while it was leaving, or while there was none.
            if !self.list || self.feel.away() > 0.0 {
                self.feel.come();
            }
            self.list = true;
        } else if self.list {
            self.feel.go();
        }
        // Without motion it is there, or gone, at once.
        if !self.motion && self.feel.land().gone {
            self.list = false;
        }
    }

    /// Fills the list, leaving the reader where they are in it.
    fn fill(&mut self) {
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
        self.beads = self.heaviest();
    }

    /// The heaviest files of the chosen kind, which the ring shows as beads.
    fn heaviest(&self) -> Vec<halo::Bead> {
        let (Some(kind), Some(found)) = (self.kind, &self.found) else {
            return vec![];
        };
        let now = deep::now();
        found
            .files
            .iter()
            .filter(|file| file.kind as usize == kind && self.has(deep::age(now, file.modified)))
            .take(BEADS)
            .map(|file| halo::Bead {
                name: file.name.to_string(),
                size: file.size,
                place: view::place(self, file),
                path: file.path(),
            })
            .collect()
    }

    /// Ages and kinds are about files, so asking there brings their list up.
    fn ask(&mut self, picked: u8, kind: Option<usize>) -> Task<Message> {
        (self.picked, self.kind) = (picked, kind);
        if self.tab == Tab::Folders {
            self.tab = Tab::Files;
        }
        self.choose()
    }

    fn weigh(&mut self) {
        let totals = &self.totals;
        self.folders.sort_by_cached_key(|e| {
            (
                Reverse(totals.get(&e.path).map_or(0, |t| t.size)),
                words::natural(&e.name),
            )
        });
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        // The ring's picture holds while only the list moves.
        let beside = matches!(
            message,
            Message::Wheel(_)
                | Message::Scrolled(_)
                | Message::Point(_)
                | Message::Hold
                | Message::Stir
                | Message::Frame(_)
        );
        if !beside {
            self.halo.changed();
        } else if !self.halo.settling() && !self.drifting() {
            self.halo.keep();
        }
        let task = self.act(message);
        self.aim();
        task
    }

    fn act(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Go(path) => return self.go(path),
            Message::Previous => return self.walk(true),
            Message::Next => return self.walk(false),
            Message::Up => {
                if let Some(parent) = self.path.as_ref().and_then(|p| p.parent()) {
                    return self.go(parent.into());
                }
            }
            Message::Reload => {
                if let Some(path) = self.path.clone() {
                    // Asked to count again, it shows that it does.
                    self.kept.retain(|kept| kept.path != path);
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
                self.list = true;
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
            Message::Wheel(delta) => return self.wheel(delta),
            Message::Hold => self.feel.hold(),
            Message::Point(row) => {
                // Under the last row there is room, but nothing to light.
                if self.feel.point(row.filter(|row| *row < self.rows())) {
                    return self.animate(Instant::now());
                }
            }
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
                self.focused = true;
                self.wake();
                // A stick may have come or gone, and a drive filled up.
                self.drives = system::drives();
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
            }
            Message::Key(key) => match key {
                Named::Backspace => return self.act(Message::Up),
                Named::F5 => return self.act(Message::Reload),
                Named::Escape if self.options => self.options = false,
                Named::Escape if self.kind.is_none() && self.picked == 0 => self.show_list(false),
                Named::Escape => return self.act(Message::All),
                _ => {}
            },
            Message::Opened(id) => {
                updates::arrived();
                return window::raw_id::<Message>(id).map(Message::Window);
            }
            Message::Window(window) => {
                system::wear_icon(window);
                self.window = Some(window);
                self.measure();
            }
            // A minimised window has no size to lay anything out in.
            Message::Resized(size) if size.width >= 1.0 && size.height >= 1.0 => {
                // The size told of may be counted in steps that have changed since.
                if !self.measure() {
                    self.size = size;
                }
            }
            Message::Resized(_) => {}
            Message::Over(spot) => {
                self.over = spot;
                self.wake();
            }
            Message::List(open) => self.show_list(open),
            Message::Stir => self.wake(),
            Message::Away => self.focused = false,
            Message::Frame(now) => {
                let dt = now.saturating_duration_since(self.now).as_secs_f64().min(0.05);
                self.now = now.max(self.now);
                // While the list moves it has the frames to itself: the ring only
                // finishes a change, and its embers wait.
                if self.halo.settling() || (self.drifting() && !self.feel.gliding()) {
                    self.halo.step(dt as f32);
                } else {
                    self.halo.keep();
                }
                return self.animate(now);
            }
        }
        Task::none()
    }

    /// Fits to the window as the system has it, where the system says.
    fn measure(&mut self) -> bool {
        let Some((width, height)) = self.window.and_then(system::inside) else {
            return false;
        };
        self.fit(Size::new(width, height));
        true
    }

    /// `room` is the inside of the window in the sizes of the desktop. A large one
    /// shows everything larger, where it would otherwise leave a small ring in the
    /// middle of nothing.
    fn fit(&mut self, room: Size) {
        let fill = (room.width / 1700.0).min(room.height / 950.0).clamp(1.0, 1.2);
        self.zoom = (fill * 20.0).floor() / 20.0;
        self.size = Size::new(room.width / self.zoom, room.height / self.zoom);
    }

    fn wake(&mut self) {
        self.stirred = Instant::now();
        // The clock stood still while the embers rested.
        if !self.drifting() || self.now + REST < self.stirred {
            self.now = self.stirred;
        }
    }

    fn scanned(&mut self, event: Scan) -> Task<Message> {
        self.now = Instant::now();
        let inner = |list: &Listing| -> Vec<Entry> {
            let folders = list.entries.iter().filter(|e| e.entry_type == EntryType::Folder);
            folders.cloned().collect()
        };
        // Behind a remembered count, nothing moves until the new one is whole.
        if let Some((folders, totals)) = &mut self.fresh {
            match event {
                Scan::Listed(list) => *folders = inner(&list),
                Scan::Batch(batch) => totals.extend(batch.children.iter().cloned()),
                Scan::Done(Ok(found), took) => {
                    (self.folders, self.totals) = self.fresh.take().unwrap_or_default();
                    (self.files, self.ages) = (found.summary.files, found.ages);
                    self.found = Some(found);
                    self.status = Status::Done(took);
                    self.job = None;
                    self.weigh();
                    self.keep(took);
                    self.fill();
                }
                Scan::Done(Err(why), _) => {
                    self.fresh = None;
                    self.kept.retain(|kept| Some(&kept.path) != self.path.as_ref());
                    self.status = Status::Failed(why);
                    self.job = None;
                }
            }
            return Task::none();
        }
        match event {
            Scan::Listed(list) => {
                self.folders = inner(&list);
                self.weigh();
            }
            Scan::Batch(batch) => {
                for (path, totals) in &batch.children {
                    self.totals.insert(path.clone(), *totals);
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
                self.keep(took);
                return self.choose();
            }
            Scan::Done(Err(why), _) => {
                self.status = Status::Failed(why);
                self.job = None;
            }
        }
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
