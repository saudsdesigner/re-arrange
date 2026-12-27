//! The rings on the folders, the dial that grows out of them, and every
//! movement in between. Knows nothing about windows or graphics libraries.
//!
//! A ring stays quiet until the pointer comes near. Clicked, the same ring
//! grows into a halo of embers, and moving around it shows each file in the
//! middle.

use crate::{
    brain::{Brain, Fact, Inside, Item, Pick, Sign, SIGNS},
    draw::{rect, Face, Ink, Look, Op, Rect, Side, Spring},
    embers,
    eyes::{Span, View},
    peek::{extension, Album, Peek, Wish, LINES},
    words::{self, t},
};
use re_arrange_core::{
    scan::{ExtCount, KindCount, CAME},
    Kind, KINDS,
};
use std::{
    f32::consts::{PI, TAU},
    path::{Path, PathBuf},
    sync::{atomic::Ordering::Relaxed, Arc},
    time::{Duration, Instant},
};

pub trait Measure {
    fn width(&mut self, text: &str, size: f32, face: Face) -> f32;
}

const WIDE: f32 = 312.0;
/// The two lines every block of the panel starts and ends on.
const PAD: f32 = 18.0;
/// Between one block and the next.
const GAP: f32 = 8.0;
const LINE: f32 = 34.0;
/// How many of the heaviest files are shown before all of them are asked for.
const PEEKED: usize = 3;
/// The button below the rows that shows all of them, with the room around it.
const MORE: f32 = 32.0 + PAD + 4.0;

/// The ring next to a name: how far it reaches, and how thick it lies.
const SMALL: f32 = 8.0;
const BAND: f32 = 3.4;
/// The dial, from its middle outwards: the disc where a file is shown, and the
/// halo of embers around it.
const HUB: f32 = 139.0;
const DISC: f32 = 53.0;
/// Where the middle of the halo lies, and how far its embers scatter.
const RING: f32 = 68.0;
const SPREAD: f32 = 6.5;
const REACH: f32 = 86.0;
/// How much wider the disc opens for a file. The embers draw closer together,
/// so nothing slips away from the pointer.
const WIDER: f32 = 9.0;
/// The embers on this ring, beside those of the large one in the window.
const GRAIN: f32 = 0.74;
/// Seconds the ring takes to catch light, once around.
const IGNITE: f32 = 0.7;
/// What a disguised program burns in, what newcomers throw, and what has not
/// been read yet.
const RED: Ink = Ink {
    r: 1.0,
    g: 0.23,
    b: 0.19,
    a: 1.0,
};
const SPARK: Ink = Ink {
    r: 1.0,
    g: 0.94,
    b: 0.80,
    a: 1.0,
};
const ASH: Ink = Ink {
    r: 0.46,
    g: 0.34,
    b: 0.38,
    a: 1.0,
};
/// The panel, lit from above.
const HIGH: Ink = Ink {
    r: 0.133,
    g: 0.067,
    b: 0.106,
    a: 1.0,
};
const LOW: Ink = Ink {
    r: 0.063,
    g: 0.031,
    b: 0.051,
    a: 1.0,
};
/// The shortest a kind's arc gets on the dial, so that it can be pointed at.
const PIECE: f32 = TAU / 28.0 * 0.8;
/// Seconds the embers drift on after the last thing that happened.
const DRIFT: f32 = 8.0;
/// How often they are drawn while nothing else moves.
pub const SLOW: Duration = Duration::from_millis(16);
/// The darkest an enamel gets.
pub const NIGHT: Ink = Ink {
    r: 0.060,
    g: 0.034,
    b: 0.046,
    a: 1.0,
};
/// A kind and how many there are of it, and the endings of the chosen one below.
const CELL: f32 = 24.0;
const CHIP: f32 = 24.0;
/// What is new, what poses, what is far away.
const STRIP: f32 = 28.0;

/// The pointer rests this long on a folder before its kinds are named, so
/// merely passing over the list stays quiet.
const TELL: f32 = 0.45;

/// Names up to this long put their rings in one column, a little past the longest
/// of them. A longer name keeps its ring to itself and drags nobody else along.
const COLUMN: f32 = 260.0;

type Shares = [Spring; 9];

struct Badge {
    path: PathBuf,
    #[cfg(test)]
    name: String,
    row: Rect,
    at: Rect,
    /// How wide it may be before it covers the name or the next column.
    room: f32,
    /// How wide it may grow over the end of a long name.
    most: f32,
    /// Where the column ends, which it grows back from.
    right: f32,
    /// The name runs under it, so it needs a ground of its own.
    over: bool,
    /// Lies on a picture instead of next to a name, so it needs a ground of its own.
    tile: bool,
    show: Spring,
    lift: Spring,
    wait: f32,
    count: f64,
    fact: Option<Fact>,
    shares: Shares,
    /// Seconds the pointer has rested on the row, and the kinds that then come out.
    rest: f32,
    tell: Spring,
    gone: bool,
}

impl Badge {
    fn ring(&self, s: f32) -> Rect {
        let r = SMALL * s;
        rect(self.at.x + s, self.at.cy() - r, 2.0 * r, 2.0 * r)
    }
}

/// One file in the middle of the dial, coming or going.
struct Shot {
    item: usize,
    show: Spring,
    /// Runs once its picture has arrived.
    clear: Spring,
}

/// The opened folder.
struct Panel {
    /// The folder that was clicked, and the ones walked into from there.
    trail: Vec<PathBuf>,
    /// The ring it came from.
    from: Rect,
    at: Rect,
    open: Spring,
    closing: bool,
    /// Runs from 0 to 1 every time the contents change.
    fresh: Spring,
    /// +1 when going deeper, -1 when coming back, 0 when another folder was clicked.
    turn: f32,
    age: f32,
    /// Seconds since the embers began to come out.
    flower: f32,
    /// The embers' own time, and how long they still drift on.
    drift: f32,
    stir: f32,
    /// The first row whose picture was asked for.
    asked: usize,
    shares: Shares,
    count: f64,
    /// What the list and the marks show: all of the folder, or only what was chosen.
    inside: Option<Arc<Inside>>,
    /// Where that was taken from.
    source: Option<Arc<Inside>>,
    /// Only these files, and of a kind only this ending.
    pick: Option<Pick>,
    ending: Option<String>,
    /// The cards: under the pointer, and chosen.
    lit: Shares,
    chosen: Shares,
    /// The strips, by the same rule: one value for the pointer and the choice.
    strips: [Spring; 3],
    chips: Spring,
    /// The rows come in again whenever they are others.
    deal: Spring,
    scroll: Spring,
    over: Option<Spot>,
    glow: Spring,
    glow_at: Spring,
    tall: Spring,
    /// The file being looked at.
    focus: Option<usize>,
    /// Where on the dial that file is. Keeps counting past a full turn.
    needle: Spring,
    /// 0 shows the number, 1 shows files.
    lens: Spring,
    shots: Vec<Shot>,
    /// The colour of the enamel.
    glaze: Ink,
    /// The wheel moved the needle; the pointer has it back once it has moved this far away.
    held: Option<(f32, f32)>,
    /// The file that was clicked. The dial comes back to it.
    pinned: Option<usize>,
    /// How far below its upper end the bar is being held.
    drag: Option<f32>,
    /// Part of a notch, from a touchpad.
    notch: f32,
    /// All of the rows, or only the heaviest few.
    all: bool,
    /// Those few, as places in the list.
    peeked: Vec<usize>,
    /// The kinds that have newcomers, once they were looked for.
    newcomers: Option<[bool; 9]>,
    hunting: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spot {
    Back,
    Close,
    Item(usize),
    Kind(Kind),
    Sign(Sign),
    /// One of the endings of the chosen kind.
    Ending(usize),
    /// Opens the file of this row, or shows where it is.
    Go(usize),
    Find(usize),
    /// The bar beside the rows.
    Bar,
    /// All of the files, or only the heaviest again.
    All,
    Dial,
    Elsewhere,
}

#[derive(Debug)]
pub enum Deed {
    None,
    Open(PathBuf),
    /// Where it is, in the file manager.
    Show(PathBuf),
    /// The bar is being pulled until the button comes up.
    Drag,
}

struct Plan {
    back: Rect,
    close: Rect,
    note: Rect,
    strips: Vec<(Sign, u64, Rect)>,
    kinds: Rect,
    cards: Vec<(KindCount, Rect)>,
    chips: Rect,
    items: Rect,
    more: Option<Rect>,
}

/// Where the dial is right now, and how large compared to its final size.
#[derive(Clone, Copy)]
struct Dial {
    x: f32,
    y: f32,
    k: f32,
    ring: f32,
    width: f32,
    disc: f32,
    /// How far it has opened for a file.
    see: f32,
}

pub struct Scene {
    /// The colours of the file manager, for what lies next to its names.
    pub look: Look,
    /// The panel is always dark, as the window of the program is.
    pub night: Look,
    pub scale: f32,
    /// Where the panel may go: the screen without the taskbar.
    pub room: Rect,
    pub window: Rect,
    brain: Arc<Brain>,
    album: Arc<Album>,
    view: Option<View>,
    badges: Vec<Badge>,
    /// Where the column of rings stands, from the left of a row, before scaling.
    /// It only moves outwards while a folder is shown, so scrolling never shakes it.
    column: f32,
    panel: Option<Panel>,
    /// The folder that is selected, also while it is scrolled out of sight.
    selected: Option<PathBuf>,
    /// Where the file manager was clicked just now.
    tapped: Option<(f32, f32, Instant)>,
    /// 1 when the rows hold still. Rings melt away while the list races past.
    veil: Spring,
    speed: f32,
    pointer: Option<(f32, f32)>,
    embers: Vec<embers::Ember>,
    clock: f32,
    still: bool,
    pub calm: bool,
}

const BEGIN: Spring = Spring {
    x: 0.0,
    v: 0.0,
    to: 1.0,
};
const REST: Shares = [Spring::at(0.0); 9];

impl Scene {
    pub fn new(brain: Arc<Brain>, album: Arc<Album>, look: Look) -> Self {
        Scene {
            look,
            night: look,
            scale: 1.0,
            room: Rect::default(),
            window: Rect::default(),
            brain,
            album,
            view: None,
            badges: Vec::new(),
            column: 0.0,
            panel: None,
            selected: None,
            tapped: None,
            veil: Spring::at(1.0),
            speed: 0.0,
            pointer: None,
            embers: embers::sown(),
            clock: 0.0,
            still: true,
            calm: false,
        }
    }

    // ----------------------------------------------------------- what changed

    pub fn shows(&self, view: &Option<View>) -> bool {
        self.view == *view
    }

    /// Takes in a new look at the file manager. `since` is the time from the one before.
    pub fn see(&mut self, view: Option<View>, since: f32, measure: &mut dyn Measure) {
        let Some(view) = view else {
            self.leave();
            return;
        };
        let s = self.scale;
        let same = self
            .view
            .as_ref()
            .is_some_and(|v| v.path == view.path && v.window == view.window);
        let mut moved = 0.0f32;
        if !same {
            self.column = 0.0;
            // Whatever came while a folder was open has been seen as well.
            if let Some(old) = &self.view {
                self.brain.visited(&old.path);
            }
            self.brain.visited(&view.path);
            for badge in &mut self.badges {
                badge.gone = true;
            }
            self.close();
        }
        for badge in &mut self.badges {
            badge.gone |= !view.rows.iter().any(|r| r.path == badge.path);
        }
        let (from, size) = view.host.names();
        let wide: Vec<f32> = view
            .rows
            .iter()
            .map(|row| measure.width(&row.name, size * s, Face::System))
            .collect();
        for (row, &w) in view.rows.iter().zip(&wide) {
            if row.at.h <= 42.0 * s && w <= COLUMN * s {
                self.column = self.column.max(from + w / s);
            }
        }
        for (i, (row, &w)) in view.rows.iter().zip(&wide).enumerate() {
            let tile = row.at.h > 42.0 * s;
            // A name longer than the column allows ends where it ends.
            let end = if w <= COLUMN * s {
                self.column * s
            } else {
                (from * s + w).max(self.column * s)
            };
            let spot = place(row.at, from * s, end - from * s, w, view.names, s);
            let Stand {
                at,
                room,
                most,
                right,
                over,
            } = spot;
            match self.badges.iter_mut().find(|b| b.path == row.path && (same || !b.gone)) {
                Some(badge) => {
                    moved = moved.max((badge.row.y - row.at.y).abs());
                    (badge.row, badge.at, badge.gone) = (row.at, at, false);
                    (badge.tile, badge.over) = (tile, over);
                    (badge.room, badge.most, badge.right) = (room, most, right);
                }
                None => self.badges.push(Badge {
                    path: row.path.clone(),
                    #[cfg(test)]
                    name: row.name.clone(),
                    row: row.at,
                    at,
                    room,
                    most,
                    right,
                    over,
                    tile,
                    show: Spring::at(0.0),
                    lift: Spring::at(0.0),
                    // One after the other down the list, but never a long wait.
                    wait: if same { 0.0 } else { (i as f32 * 0.022).min(0.4) },
                    count: 0.0,
                    fact: None,
                    shares: REST,
                    rest: 0.0,
                    tell: Spring::at(0.0),
                    gone: false,
                }),
            }
        }
        self.speed = if since > 0.0 { moved / s / since.max(0.004) } else { 0.0 };
        self.veil.to = 1.0 - ((self.speed - 500.0) / 1400.0).clamp(0.0, 1.0);

        let mut picked = view.rows.iter().filter(|r| r.selected).map(|r| &r.path);
        let (now, several) = (picked.next().cloned(), picked.next().is_some());
        // Scrolled out of sight is not the same as let go.
        let hidden = |path: &PathBuf| now.is_none() && !view.rows.iter().any(|r| r.path == *path);
        if same && self.selected.as_ref().is_some_and(hidden) {
        } else if same && (now != self.selected || several) {
            match &now {
                Some(path) if !several => self.open(path.clone()),
                _ => self.close(),
            }
            self.selected = now;
        } else {
            // The selection a folder comes up with is not a click.
            self.selected = now;
        }
        self.view = Some(view);
        self.answer();
        self.ask();
        self.still = false;
    }

    /// The file manager was clicked here. Clicking what is already selected changes
    /// nothing there, but it still asks to see inside.
    pub fn tap(&mut self, x: f32, y: f32) {
        self.tapped = Some((x, y, Instant::now()));
        self.answer();
    }

    fn answer(&mut self) {
        let Some((x, y, when)) = self.tapped else { return };
        if when.elapsed() > Duration::from_millis(900) {
            self.tapped = None;
            return;
        }
        let Some(view) = &self.view else { return };
        let mut picked = view.rows.iter().filter(|r| r.selected);
        let (Some(row), None) = (picked.next(), picked.next()) else {
            return;
        };
        if row.at.has(x, y) {
            let path = row.path.clone();
            (self.tapped, self.selected) = (None, Some(path.clone()));
            let shown = self.panel.as_ref().filter(|p| !p.closing);
            if shown.is_none_or(|p| p.trail[0] != path) {
                self.open(path);
            }
        }
    }

    /// The file manager is gone or shows something that is not a folder.
    pub fn leave(&mut self) {
        for badge in &mut self.badges {
            badge.gone = true;
        }
        self.close();
        if let Some(old) = self.view.take() {
            self.brain.visited(&old.path);
        }
        self.brain.want(&[]);
        self.still = false;
    }

    /// The window is being dragged: step aside until it lands.
    pub fn hide(&mut self) {
        self.veil.to = 0.0;
        self.veil.x = self.veil.x.min(0.6);
        self.close();
        self.still = false;
    }

    /// Something finished counting, or a picture is ready.
    pub fn news(&mut self) {
        self.gather(false);
        self.still = false;
    }

    /// Brings in what the list and the marks should show.
    fn gather(&mut self, again: bool) {
        let Some(panel) = &mut self.panel else { return };
        let Some(folder) = panel.trail.last() else { return };
        // Where the newcomers stand on the halo. Looked for once, while nothing else is.
        let news = panel.newcomers.is_none()
            && panel.pick.is_none()
            && self.brain.fact(folder).is_some_and(|f| f.sign(Sign::New) > 0);
        if news {
            if let Some(new) = self.brain.only(folder, Pick::Sign(Sign::New), !panel.hunting) {
                let mut kinds = [false; 9];
                new.items.iter().for_each(|i| kinds[i.kind as usize] = true);
                panel.newcomers = Some(kinds);
            }
            panel.hunting = true;
        }
        let source = match panel.pick {
            Some(pick) => self.brain.only(folder, pick, again),
            None => self.brain.inside(folder, again),
        };
        let Some(source) = source else { return };
        if panel.source.as_ref().is_some_and(|s| Arc::ptr_eq(s, &source)) {
            return;
        }
        let first = panel.inside.is_none();
        let inside = match &panel.ending {
            Some(ending) => Arc::new(Inside {
                items: source.items.iter().filter(|i| i.ext == *ending).cloned().collect(),
                error: false,
            }),
            None => source.clone(),
        };
        let items = inside.items.len();
        let mut heaviest: Vec<usize> = (0..items).collect();
        heaviest.sort_by_key(|&i| (inside.items[i].folder, std::cmp::Reverse(inside.items[i].size)));
        heaviest.truncate(PEEKED);
        panel.peeked = heaviest;
        (panel.source, panel.inside) = (Some(source), Some(inside));
        if panel.focus.is_some_and(|f| f >= items) {
            panel.focus = None;
            panel.shots.clear();
        }
        panel.shots.retain(|shot| shot.item < items);
        if first && items > 0 {
            panel.deal = BEGIN;
            self.wish();
        }
    }

    /// Shows one kind of file only, or one ending of it. Choosing it again shows all.
    fn choose(&mut self, pick: Option<Pick>, ending: Option<String>) {
        let Some(panel) = self.panel.as_mut().filter(|p| !p.closing) else {
            return;
        };
        let sort = panel.pick != pick;
        (panel.pick, panel.ending) = (pick, ending);
        panel.clear();
        // What was chosen is what is wanted: all of it, and the few again after.
        panel.all = pick.is_some();
        self.gather(sort || pick.is_none());
        self.wish();
        self.still = false;
    }

    fn ask(&self) {
        let mut folders = Vec::new();
        if let Some(panel) = self.panel.as_ref().filter(|p| !p.closing) {
            folders.extend(panel.trail.last().cloned());
        }
        let list = self.view.as_ref().map_or(Rect::default(), |v| v.list);
        for badge in self
            .badges
            .iter()
            .filter(|b| !b.gone && b.row.y < list.bottom() && b.row.bottom() > list.y)
        {
            if !folders.contains(&badge.path) {
                folders.push(badge.path.clone());
            }
        }
        self.brain.want(&folders);
    }

    /// Asks for the pictures of the rows in sight and around the needle, so they
    /// are there before it arrives.
    fn wish(&self) {
        let Some(panel) = self.panel.as_ref().filter(|p| !p.closing) else {
            return self.album.clear();
        };
        let Some(inside) = &panel.inside else { return };
        let many = inside.items.len();
        let mut wishes: Vec<Wish> = Vec::new();
        let mut ask = |i: usize, make: bool| {
            let Some(item) = inside.items.get(i).filter(|i| !i.folder) else {
                return;
            };
            if !wishes.iter().any(|w| w.path == item.path) {
                wishes.push(Wish {
                    path: item.path.clone(),
                    kind: item.kind,
                    make,
                });
            }
        };
        if let Some(focus) = panel.focus {
            for step in 0..=5.min(many / 2) {
                ask((focus + step) % many, true);
                ask((focus + many - step) % many, true);
            }
        }
        let first = panel.asked;
        let shown = (self.plan(panel).items.h / (LINE * self.scale)).ceil() as usize + 1;
        for i in (first..first + shown).filter_map(|row| panel.item_at(row)) {
            ask(i, inside.items.get(i).is_some_and(|i| i.kind == Kind::Image));
        }
        let middle = panel.focus.unwrap_or(first);
        for step in 0..=(many / 2).min(30) {
            ask((middle + step) % many.max(1), false);
            ask((middle + many - step) % many.max(1), false);
        }
        self.album.want(wishes);
    }

    // ----------------------------------------------------------------- panel

    fn open(&mut self, path: PathBuf) {
        let badge = self.badges.iter().find(|b| b.path == path && !b.gone);
        let from = badge.map_or(self.window, |b| b.ring(self.scale));
        let at = self.panel_place(from);
        self.brain.stop_sorting();
        self.album
            .side
            .store((RING * 3.4 * self.scale).clamp(256.0, 768.0) as u32, Relaxed);
        match &mut self.panel {
            Some(panel) if !panel.closing => {
                panel.trail = vec![path];
                panel.from = from;
                panel.change(0.0);
                panel.all = false;
            }
            _ => {
                self.panel = Some(Panel {
                    trail: vec![path],
                    from,
                    at,
                    open: BEGIN,
                    closing: false,
                    fresh: BEGIN,
                    turn: 0.0,
                    age: 0.0,
                    flower: 0.0,
                    drift: 0.0,
                    stir: DRIFT,
                    asked: 0,
                    // The very ring that was clicked, with its colours where they are.
                    shares: badge.map_or(REST, |b| b.shares),
                    count: badge.map_or(0.0, |b| b.count),
                    inside: None,
                    source: None,
                    pick: None,
                    ending: None,
                    lit: REST,
                    chosen: REST,
                    strips: [Spring::at(0.0); 3],
                    chips: Spring::at(0.0),
                    deal: BEGIN,
                    scroll: Spring::at(0.0),
                    over: None,
                    glow: Spring::at(0.0),
                    glow_at: Spring::at(0.0),
                    tall: Spring::at(420.0),
                    focus: None,
                    needle: Spring::at(0.0),
                    lens: Spring::at(0.0),
                    shots: Vec::new(),
                    glaze: self.look.enamel,
                    held: None,
                    pinned: None,
                    drag: None,
                    notch: 0.0,
                    all: false,
                    peeked: Vec::new(),
                    newcomers: None,
                    hunting: false,
                });
            }
        }
        self.gather(true);
        self.ask();
        self.wish();
        self.still = false;
    }

    /// Beside the window when there is space, so nothing in it is covered.
    fn panel_place(&self, from: Rect) -> Rect {
        let s = self.scale;
        let (w, gap) = (WIDE * s, 10.0 * s);
        let h = 420.0 * s;
        let mut x = if self.window.right() + w + 2.0 * gap <= self.room.right() {
            self.window.right() + gap
        } else if self.window.x - w - 2.0 * gap >= self.room.x {
            self.window.x - w - gap
        } else {
            self.window.right().min(self.room.right()) - w - 2.0 * gap
        };
        let low = self.room.y + gap;
        let y = (from.cy() - HUB * s).min(self.room.bottom() - h - gap).max(low);
        // Never under the pointer: the second click of two belongs to the file manager.
        if let Some((px, _)) = self.pointer.filter(|p| rect(x, y, w, h * 2.0).grow(gap).has(p.0, p.1)) {
            let left = px - w - 3.0 * gap;
            x = if left > self.room.x { left } else { px + 3.0 * gap };
        }
        rect(x, y, w, h)
    }

    fn tallest(&self) -> f32 {
        620.0f32.min(self.room.h / self.scale - 20.0)
    }

    pub fn close(&mut self) {
        if let Some(panel) = &mut self.panel {
            if !panel.closing {
                panel.closing = true;
                panel.open.to = 0.0;
                (panel.over, panel.focus) = (None, None);
                self.still = false;
                self.brain.stop_sorting();
                self.wish();
            }
        }
    }

    fn walk(&mut self, to: Option<PathBuf>) {
        let Some(panel) = &mut self.panel else { return };
        let turn = if to.is_some() { 1.0 } else { -1.0 };
        match to {
            Some(folder) => panel.trail.push(folder),
            None => drop(panel.trail.pop()),
        }
        panel.change(turn);
        // Whoever walks through folders is reading them all.
        panel.all = true;
        self.brain.stop_sorting();
        self.gather(true);
        self.ask();
        self.wish();
        self.still = false;
    }

    /// The part of the screen where the mouse belongs to the panel.
    pub fn reach(&self) -> Option<Rect> {
        let panel = self.panel.as_ref().filter(|p| !p.closing && p.open.x > 0.25)?;
        Some(panel.at)
    }

    fn takes(&self, x: f32, y: f32) -> bool {
        self.reach().is_some_and(|at| at.has(x, y))
    }

    /// The pointer is on something that can be clicked.
    pub fn hot(&self) -> bool {
        let over = self.panel.as_ref().and_then(|p| p.over);
        !matches!(over, None | Some(Spot::Dial | Spot::Elsewhere | Spot::Bar))
    }

    pub fn point(&mut self, pointer: Option<(f32, f32)>) {
        let rolling = self
            .panel
            .as_ref()
            .is_some_and(|p| p.scroll.moving() || p.drag.is_some());
        if pointer == self.pointer && !rolling {
            return;
        }
        // Crossing the same row or the same button again changes nothing.
        let rows = |p: Option<(f32, f32)>| p.and_then(|p| self.badges.iter().position(|b| b.row.has(p.0, p.1)));
        let same_row = rows(pointer) == rows(self.pointer);
        self.pointer = pointer;
        self.still &= same_row;
        if let (Some((_, y)), Some(grip)) = (pointer, self.panel.as_ref().and_then(|p| p.drag)) {
            return self.pull(y - grip);
        }
        let inner = pointer.filter(|p| self.takes(p.0, p.1));
        let over = inner.map(|p| self.spot(p.0, p.1));
        let turned = match (over, inner) {
            (Some(Spot::Item(i) | Spot::Go(i) | Spot::Find(i)), _) => Some(i),
            (Some(Spot::Dial), Some(p)) => self.turned(p),
            _ => self.panel.as_ref().and_then(|p| p.pinned),
        };
        let Some(panel) = &mut self.panel else {
            return;
        };
        if inner.is_some() {
            panel.stir = DRIFT;
            self.still = false;
        }
        if panel.over != over {
            panel.over = over;
            self.still = false;
        }
        self.focus(turned, over == Some(Spot::Dial));
    }

    /// Which file the pointer is at when it is on the dial.
    fn turned(&mut self, (x, y): (f32, f32)) -> Option<usize> {
        let panel = self.panel.as_ref()?;
        let many = panel.inside.as_ref().map_or(0, |i| i.items.len());
        let dial = self.dial(panel);
        let (dx, dy) = (x - dial.x, y - dial.y);
        let now = panel.focus;
        if let Some((hx, hy)) = panel.held {
            if (x - hx).hypot(y - hy) < 14.0 * self.scale {
                return now;
            }
            self.panel.as_mut()?.held = None;
        }
        // Too near the middle to say which way it points.
        if many == 0 || (dx.hypot(dy) < 28.0 * self.scale) {
            return now;
        }
        let angle = dx.atan2(-dy).rem_euclid(TAU);
        Some((angle / TAU * many as f32).round() as usize % many)
    }

    fn focus(&mut self, to: Option<usize>, dial: bool) {
        let list = self.panel.as_ref().map_or(0.0, |p| self.plan(p).items.h / self.scale);
        let Some(panel) = &mut self.panel else { return };
        if panel.focus == to {
            return;
        }
        let many = panel.inside.as_ref().map_or(0, |i| i.items.len());
        let first = panel.focus.is_none();
        panel.focus = to;
        let mut listed = false;
        if let Some(i) = to {
            let angle = i as f32 / many.max(1) as f32 * TAU;
            // The short way round.
            let turns = ((panel.needle.x - angle) / TAU).round();
            panel.needle.to = angle + turns * TAU;
            if first && panel.lens.x < 0.1 {
                panel.needle = Spring::at(angle);
            }
            // Its row, when it is one of those in the list.
            if let Some(row) = panel.row_of(i) {
                listed = true;
                let y = row as f32 * LINE;
                if panel.glow.to == 0.0 && panel.glow.x < 0.1 {
                    panel.glow_at = Spring::at(y);
                }
                panel.glow_at.to = y;
                if dial && list > LINE {
                    let most = (panel.rows() as f32 * LINE - list).max(0.0);
                    if y < panel.scroll.to || y + LINE > panel.scroll.to + list {
                        panel.scroll.to = (y - (list - LINE) / 2.0).clamp(0.0, most);
                    }
                }
            }
            panel.shots.retain(|s| s.item != i);
            // Racing round the dial, only the last few are ever seen.
            let extra = panel.shots.len().saturating_sub(2);
            panel.shots.drain(..extra);
            let ready = panel
                .inside
                .as_ref()
                .and_then(|l| self.album.get(&l.items.get(i)?.path))
                .is_some();
            panel.shots.push(Shot {
                item: i,
                show: BEGIN,
                clear: if ready { Spring::at(1.0) } else { BEGIN },
            });
        }
        panel.lens.to = if to.is_some() { 1.0 } else { 0.0 };
        panel.glow.to = if listed { 1.0 } else { 0.0 };
        self.wish();
        self.still = false;
    }

    pub fn spot(&self, x: f32, y: f32) -> Spot {
        let Some(panel) = &self.panel else {
            return Spot::Elsewhere;
        };
        let s = self.scale;
        let plan = self.plan(panel);
        if plan.close.grow(4.0 * s).has(x, y) {
            return Spot::Close;
        }
        if panel.deep() && plan.back.grow(4.0 * s).has(x, y) {
            return Spot::Back;
        }
        if let Some((sign, _, _)) = plan.strips.iter().find(|(_, _, at)| at.has(x, y)) {
            return Spot::Sign(*sign);
        }
        if let Some((kind, _)) = plan.cards.iter().find(|(_, at)| at.has(x, y)) {
            return Spot::Kind(kind.kind);
        }
        if let Some((i, _)) = self.endings(panel, &plan).iter().find(|(_, at)| at.has(x, y)) {
            return Spot::Ending(*i);
        }
        if plan.more.is_some_and(|at| at.has(x, y)) {
            return Spot::All;
        }
        if let Some(bar) = self.bar(panel, &plan) {
            if bar.grow(5.0 * s).has(x, y) || (plan.items.has(x, y) && (x - bar.cx()).abs() < 8.0 * s) {
                return Spot::Bar;
            }
        }
        if plan.items.has(x, y) {
            let row = ((y - plan.items.y) / s + panel.scroll.x) / LINE;
            if let Some(i) = panel.item_at(row as usize).filter(|_| row >= 0.0) {
                if let Some((go, find)) = self.buttons(panel, &plan, i) {
                    if go.has(x, y) {
                        return Spot::Go(i);
                    }
                    if find.has(x, y) {
                        return Spot::Find(i);
                    }
                }
                return Spot::Item(i);
            }
        }
        if let Some(kind) = self.on_ring(x, y) {
            return Spot::Kind(kind);
        }
        let dial = self.dial(panel);
        if (x - dial.x).hypot(y - dial.y) <= (REACH + 6.0) * s {
            return Spot::Dial;
        }
        Spot::Elsewhere
    }

    pub fn wheel(&mut self, notches: f32) {
        let round = self.pointer.is_some_and(|p| self.on_ring(p.0, p.1).is_some());
        let Some(panel) = &mut self.panel else { return };
        let many = panel.inside.as_ref().map_or(0, |l| l.items.len());
        if (round || panel.over == Some(Spot::Dial)) && many > 0 {
            // One notch, one file. A touchpad sends many small parts of one.
            panel.notch += notches;
            let whole = panel.notch.trunc();
            panel.notch -= whole;
            if whole == 0.0 {
                return;
            }
            let from = panel.focus.map_or(whole.signum() as i64, |f| f as i64);
            (panel.held, panel.over) = (self.pointer, Some(Spot::Dial));
            let to = (from - whole as i64).rem_euclid(many as i64) as usize;
            return self.focus(Some(to), true);
        }
        let most = self.most(self.panel.as_ref().unwrap());
        let panel = self.panel.as_mut().unwrap();
        panel.scroll.to = (panel.scroll.to - notches * LINE * 3.0).clamp(0.0, most);
        self.still = false;
    }

    /// How far the rows can be scrolled.
    fn most(&self, panel: &Panel) -> f32 {
        let many = panel.rows();
        (many as f32 * LINE - self.plan(panel).items.h / self.scale).max(0.0)
    }

    /// The bar beside the rows, when there is more than fits.
    fn bar(&self, panel: &Panel, plan: &Plan) -> Option<Rect> {
        let s = self.scale;
        let full = panel.rows() as f32 * LINE * s;
        if full <= plan.items.h + 1.0 {
            return None;
        }
        let h = (plan.items.h * plan.items.h / full).max(28.0 * s);
        let done = (panel.scroll.x * s / (full - plan.items.h)).clamp(0.0, 1.0);
        let y = plan.items.y + (plan.items.h - h) * done;
        Some(self.flip(panel, rect(plan.items.right() - 4.0 * s, y, 3.0 * s, h)))
    }

    /// The bar's upper end is pulled to `y`.
    fn pull(&mut self, y: f32) {
        let Some(panel) = &self.panel else { return };
        let plan = self.plan(panel);
        let Some(bar) = self.bar(panel, &plan) else { return };
        let done = ((y - plan.items.y) / (plan.items.h - bar.h).max(1.0)).clamp(0.0, 1.0);
        let to = self.most(panel) * done;
        let panel = self.panel.as_mut().unwrap();
        // It stays under the hand, without catching up first.
        panel.scroll = Spring::at(to);
        self.still = false;
    }

    /// The button is up again.
    pub fn let_go(&mut self) {
        if let Some(panel) = &mut self.panel {
            self.still &= panel.drag.take().is_none();
        }
    }

    /// The same place seen in a mirror, for languages that read from the right.
    fn flip(&self, panel: &Panel, at: Rect) -> Rect {
        if words::english() {
            return at;
        }
        rect(2.0 * panel.at.cx() - at.right(), at.y, at.w, at.h)
    }

    /// What can be done with the file of the row that is lit.
    fn buttons(&self, panel: &Panel, plan: &Plan, i: usize) -> Option<(Rect, Rect)> {
        let s = self.scale;
        if panel.focus != Some(i) || panel.inside.as_ref()?.items.get(i)?.folder {
            return None;
        }
        let row = panel.row_of(i)?;
        let y = plan.items.y + (row as f32 * LINE - panel.scroll.x) * s;
        let (w, h) = (26.0 * s, 22.0 * s);
        let at = |n: f32| {
            let x = plan.items.right() - 10.0 * s - n * w - (n - 1.0) * 4.0 * s;
            self.flip(panel, rect(x, y + (LINE * s - h) / 2.0, w, h))
        };
        Some((at(1.0), at(2.0)))
    }

    pub fn click(&mut self, x: f32, y: f32, twice: bool) -> Deed {
        let spot = self.spot(x, y);
        let chosen = match spot {
            Spot::Close => {
                self.close();
                None
            }
            Spot::Back if self.panel.as_ref().is_some_and(|p| p.pick.is_some()) => {
                self.choose(None, None);
                None
            }
            Spot::Back => {
                self.walk(None);
                None
            }
            Spot::Kind(kind) => {
                self.toggle(Pick::Kind(kind));
                None
            }
            Spot::Sign(sign) => {
                self.toggle(Pick::Sign(sign));
                None
            }
            Spot::Ending(i) => {
                let panel = self.panel.as_ref();
                let ending = panel.and_then(|p| self.exts(p).get(i).map(|e| e.ext.clone()));
                if let Some((pick, now)) = panel.map(|p| (p.pick, p.ending.clone())) {
                    self.choose(pick, if ending == now { None } else { ending });
                }
                None
            }
            Spot::Bar => {
                let panel = self.panel.as_ref();
                let bar = panel.and_then(|p| self.bar(p, &self.plan(p)));
                let Some(bar) = bar else { return Deed::None };
                // Beside it, it comes to the pointer.
                let grip = if bar.y <= y && y <= bar.bottom() {
                    y - bar.y
                } else {
                    bar.h / 2.0
                };
                self.panel.as_mut().unwrap().drag = Some(grip);
                self.pull(y - grip);
                return Deed::Drag;
            }
            Spot::Go(i) | Spot::Find(i) => {
                let item = self.panel.as_ref().and_then(|p| p.inside.as_ref()?.items.get(i));
                return match item.map(|i| i.path.clone()) {
                    Some(path) if matches!(spot, Spot::Go(_)) => Deed::Open(path),
                    Some(path) => Deed::Show(path),
                    None => Deed::None,
                };
            }
            Spot::All => {
                if let Some(panel) = &mut self.panel {
                    panel.all = !panel.all;
                    (panel.scroll, panel.deal) = (Spring::at(0.0), BEGIN);
                    panel.glow.to = 0.0;
                    self.wish();
                    self.still = false;
                }
                None
            }
            Spot::Item(i) => Some(i),
            Spot::Dial => self.panel.as_ref().and_then(|p| p.focus),
            Spot::Elsewhere => None,
        };
        let item = chosen.and_then(|i| self.panel.as_ref()?.inside.as_ref()?.items.get(i));
        match item.map(|i| (i.folder, i.path.clone())) {
            Some((true, path)) => self.walk(Some(path)),
            Some((false, path)) if twice => return Deed::Open(path),
            // Kept in the dial, so the pointer can go elsewhere.
            Some((false, _)) => {
                let panel = self.panel.as_mut().unwrap();
                panel.pinned = if panel.pinned == chosen { None } else { chosen };
                self.still = false;
            }
            _ => {}
        }
        Deed::None
    }

    fn toggle(&mut self, pick: Pick) {
        let now = self.panel.as_ref().and_then(|p| p.pick);
        self.choose(if now == Some(pick) { None } else { Some(pick) }, None);
    }

    /// The kind whose piece of the ring this is.
    fn on_ring(&self, x: f32, y: f32) -> Option<Kind> {
        let panel = self.panel.as_ref()?;
        let dial = self.dial(panel);
        let (dx, dy) = (x - dial.x, y - dial.y);
        let r = dx.hypot(dy) / self.scale;
        if r < DISC + WIDER * dial.see + 1.5 || r > RING + SPREAD + 4.5 {
            return None;
        }
        let angle = dx.atan2(-dy).rem_euclid(TAU);
        let pieces = arcs(&panel.shares, 0.0, PIECE);
        let piece = pieces
            .iter()
            .find(|(_, from, sweep)| (*from..from + sweep).contains(&angle))?;
        KINDS.get(piece.0).copied()
    }

    fn facts(&self, panel: &Panel) -> Option<Fact> {
        panel.trail.last().and_then(|f| self.brain.fact(f))
    }

    /// The endings of the chosen kind, most files first.
    fn exts(&self, panel: &Panel) -> Vec<ExtCount> {
        let Some((kind, summary)) = panel.kind().zip(self.facts(panel).and_then(|f| f.summary)) else {
            return Vec::new();
        };
        summary.exts.iter().filter(|e| e.kind == kind).cloned().collect()
    }

    /// Where the endings that fit lie. Two lines at most.
    fn endings(&self, panel: &Panel, plan: &Plan) -> Vec<(usize, Rect)> {
        let s = self.scale;
        let (mut x, mut line) = (0.0, 0.0);
        let mut out = Vec::new();
        for (i, ext) in self.exts(panel).iter().enumerate() {
            let letters = ending(&ext.ext).chars().count() + words::number(ext.count).len();
            let w = (30.0 + letters as f32 * 7.6) * s;
            if x + w > plan.chips.w {
                (x, line) = (0.0, line + 1.0);
                if line > 1.0 {
                    break;
                }
            }
            let left = if words::english() {
                plan.chips.x + x
            } else {
                plan.chips.right() - x - w
            };
            out.push((i, rect(left, plan.chips.y + line * (CHIP + 6.0) * s, w, CHIP * s)));
            x += w + 6.0 * s;
        }
        out
    }

    // ------------------------------------------------------------------ time

    /// Nothing moves and nothing is being counted: no reason to draw.
    pub fn still(&self) -> bool {
        self.still
    }

    pub fn empty(&self) -> bool {
        self.badges.is_empty() && self.panel.is_none()
    }

    /// Everything has arrived and only the embers still drift, which a few
    /// frames a second are enough for.
    pub fn drifting(&self) -> bool {
        !self.calm && self.still && self.panel.as_ref().is_some_and(|p| !p.closing && p.stir > 0.0)
    }

    pub fn tick(&mut self, dt: f32) {
        // Without animations everything simply arrives.
        let dt = if self.calm { 1.0 } else { dt.min(0.05) };
        self.clock += dt;
        let mut moving = false;
        self.veil.step(dt, 26.0, 1.0);
        moving |= self.veil.moving();

        // While something is being counted its ring keeps turning, otherwise nothing should.
        let counting = self.brain.busy();
        let opened = self.panel.as_ref().filter(|p| !p.closing).map(|p| p.trail[0].clone());
        for badge in &mut self.badges {
            if badge.wait > 0.0 {
                badge.wait -= dt;
                moving = true;
                continue;
            }
            if badge.fact.as_ref().is_none_or(|f| !f.done) || !self.calm {
                let fact = self.brain.fact(&badge.path);
                badge.fact = fact.or(badge.fact.take());
            }
            badge.show.to = if badge.gone { 0.0 } else { 1.0 };
            badge.show.step(dt, if badge.gone { 34.0 } else { 11.0 }, 1.0);
            let near = self.pointer.is_some_and(|p| badge.row.has(p.0, p.1));
            let up = !badge.gone && (near || opened.as_ref() == Some(&badge.path));
            badge.lift.to = if up { 1.0 } else { 0.0 };
            badge.lift.step(dt, 18.0, 0.85);
            let known = badge.fact.as_ref().filter(|f| f.done);
            let ask = near && !badge.gone && opened.is_none() && known.is_some_and(|f| f.totals.files > 0);
            badge.rest = if ask { badge.rest + dt } else { 0.0 };
            badge.tell.to = if badge.rest > TELL { 1.0 } else { 0.0 };
            badge.tell.step(dt, 16.0, 0.95);
            moving |= badge.tell.moving() || (ask && badge.rest <= TELL);
            moving |= share_out(&mut badge.shares, known, dt);
            let files = badge.fact.as_ref().map_or(0, |f| f.totals.files);
            moving |= count_to(&mut badge.count, files, dt);
            moving |= badge.show.moving() || badge.lift.moving() || (known.is_none() && !badge.gone && counting);
        }
        self.badges.retain(|b| !(b.gone && b.show.x < 0.02));

        let gone = self.panel.as_ref().is_some_and(|p| p.closing && p.open.x < 0.02);
        if gone {
            self.panel = None;
            moving = true;
        }
        if let Some(mut panel) = self.panel.take() {
            let busy = self.tick_panel(&mut panel, dt, counting);
            moving |= busy;
            panel.stir = if busy { DRIFT } else { (panel.stir - dt).max(0.0) };
            // They slow down before they stop.
            if !self.calm {
                panel.drift += dt * (panel.stir / 2.0).min(1.0);
            }
            // Other rows have come into sight.
            let first = (panel.scroll.to / LINE).max(0.0) as usize;
            let other = panel.asked != first && !panel.closing;
            panel.asked = first;
            self.panel = Some(panel);
            if other {
                self.wish();
            }
        }
        self.still = !moving;
    }

    fn tick_panel(&self, panel: &mut Panel, dt: f32, counting: bool) -> bool {
        let s = self.scale;
        panel.age += dt;
        let (pace, damp) = if panel.closing { (25.0, 1.0) } else { (13.5, 0.8) };
        panel.open.step(dt, pace, damp);
        panel.fresh.step(dt, 10.0, 1.0);
        panel.scroll.step(dt, 22.0, 1.0);
        panel.glow.step(dt, 24.0, 1.0);
        panel.glow_at.step(dt, 34.0, 0.9);
        panel.needle.step(dt, 30.0, 0.82);
        panel.lens.step(dt, 15.0, 0.86);
        let hint = match panel.over {
            Some(Spot::Kind(kind)) => Some(kind),
            _ => None,
        };
        let mut moving = false;
        for (i, kind) in KINDS.iter().enumerate() {
            panel.lit[i].to = if hint == Some(*kind) { 1.0 } else { 0.0 };
            panel.chosen[i].to = if panel.kind() == Some(*kind) { 1.0 } else { 0.0 };
            panel.lit[i].step(dt, 22.0, 1.0);
            panel.chosen[i].step(dt, 17.0, 0.9);
            moving |= panel.lit[i].moving() || panel.chosen[i].moving();
        }
        for (strip, sign) in panel.strips.iter_mut().zip(SIGNS) {
            let on = panel.over == Some(Spot::Sign(sign)) || panel.pick == Some(Pick::Sign(sign));
            strip.to = if on { 1.0 } else { 0.0 };
            strip.step(dt, 20.0, 1.0);
            moving |= strip.moving();
        }
        panel.chips.step(dt, 17.0, 0.95);
        panel.deal.step(dt, 11.0, 1.0);
        let plan = self.plan(panel);
        let last = self.endings(panel, &plan).last().map(|(_, at)| at.bottom());
        panel.chips.to = last.map_or(0.0, |bottom| (bottom - plan.chips.y) / s + 6.0);
        moving |= [
            panel.chips,
            panel.deal,
            panel.open,
            panel.fresh,
            panel.scroll,
            panel.glow,
            panel.glow_at,
            panel.needle,
            panel.lens,
        ]
        .iter()
        .any(Spring::moving);

        if panel.flower < BLOOM {
            // The embers wait for the ring to have grown.
            let read = panel
                .trail
                .last()
                .and_then(|f| self.brain.fact(f))
                .is_some_and(|f| f.done);
            if panel.open.x > 0.45 && read {
                panel.flower += dt;
            }
            moving = true;
        }
        if let Some(inside) = &panel.inside {
            let plan = self.plan(panel);
            let first = panel.asked;
            // A picture that has just come is still fading in.
            moving |= (first..first + (plan.items.h / (LINE * s)).ceil() as usize + 1)
                .filter_map(|row| inside.items.get(panel.item_at(row)?))
                .any(|i| self.album.picture(&i.path).is_some_and(|(_, age)| age < FADE));
            let above = (plan.items.y - panel.at.y) / s;
            let rows = panel.rows().max(1) as f32 * LINE + if inside.items.is_empty() { 12.0 } else { 0.0 };
            let asks = inside.items.len() > PEEKED && panel.pick.is_none();
            let more = if asks { MORE } else { PAD - 4.0 };
            panel.tall.to = (above + rows + more).min(self.tallest());
            // Everything that was passed on the way is done with once the last one is there.
            let done = panel.shots.last().is_some_and(|s| s.show.x > 0.985);
            if done {
                let last = panel.shots.len() - 1;
                panel.shots.drain(..last);
            }
            for shot in &mut panel.shots {
                shot.show.step(dt, 26.0, 1.0);
                let item = &inside.items[shot.item];
                if !item.folder && self.album.get(&item.path).is_some() {
                    shot.clear.step(dt, 20.0, 1.0);
                    moving |= shot.clear.moving();
                }
                moving |= shot.show.moving();
            }
            if panel.focus.is_none() && panel.lens.x < 0.01 {
                panel.shots.clear();
            }
        }
        panel.tall.step(dt, 15.0, 0.9);
        panel.at.h = panel.tall.x * s;
        let low = self.room.y + 10.0 * s;
        let lowest = self.room.bottom() - panel.tall.to * s - 10.0 * s;
        let y = (panel.from.cy() - HUB * s).min(lowest).max(low);
        if panel.trail.len() == 1 && panel.age < 0.35 {
            panel.at.y = y;
        }
        panel.at.y = panel.at.y.min(lowest.max(low));
        moving |= panel.tall.moving();

        let fact = panel.trail.last().and_then(|f| self.brain.fact(f));
        let known = fact.as_ref().filter(|f| f.done);
        moving |= match panel.pick {
            // Its piece of the ring swells where it is, and the others fall back.
            Some(Pick::Kind(_)) => share_out(&mut panel.shares, known, dt),
            // The ring shows the kinds of these files only.
            Some(Pick::Sign(_)) => match &panel.inside {
                Some(inside) => {
                    let many = inside.items.len().max(1) as f32;
                    let of = |i: usize| inside.items.iter().filter(|item| item.kind as usize == i).count();
                    let parts: [f32; 9] = std::array::from_fn(|i| of(i) as f32 / many);
                    share_to(&mut panel.shares, |i| parts[i], dt)
                }
                None => true,
            },
            None => share_out(&mut panel.shares, known, dt),
        };
        let files = self.told(panel, hint).map_or(0, |t| t.0);
        moving |= count_to(&mut panel.count, files, dt) || (known.is_none() && counting);

        // The enamel takes the colour of what is being looked at.
        let item = panel.focus.and_then(|i| panel.inside.as_ref()?.items.get(i));
        let kind = match item {
            Some(item) => (!item.folder).then_some(item.kind),
            None => hint.or(panel.kind()),
        };
        let to = kind.map_or(self.look.enamel, |k| self.look.gems[k as usize]);
        let far = (panel.glaze.r - to.r).abs() + (panel.glaze.g - to.g).abs() + (panel.glaze.b - to.b).abs();
        if far > 0.006 {
            panel.glaze = panel.glaze.mix(to, 1.0 - (-dt * 9.0).exp());
            moving = true;
        }
        moving
    }

    /// How many files the dial speaks of, and how large they are together.
    fn told(&self, panel: &Panel, hint: Option<Kind>) -> Option<(u64, u64)> {
        let fact = self.facts(panel)?;
        let whole = (fact.totals.files, fact.totals.size);
        let sign = match (panel.over, panel.pick) {
            (Some(Spot::Sign(sign)), _) => Some(sign),
            (_, Some(Pick::Sign(sign))) if hint.is_none() => Some(sign),
            _ => None,
        };
        if let Some(sign) = sign {
            let size = match (sign, &panel.inside) {
                (Sign::Away, _) => fact.summary.as_ref().map_or(0, |s| s.away_size),
                (_, Some(inside)) if panel.pick == Some(Pick::Sign(sign)) => inside.items.iter().map(|i| i.size).sum(),
                _ => 0,
            };
            return Some((fact.sign(sign), size));
        }
        let Some(kind) = hint.or(panel.kind()) else {
            return Some(whole);
        };
        let summary = fact.summary?;
        if hint.is_none_or(|h| Some(h) == panel.kind()) {
            if let Some(ending) = &panel.ending {
                let ext = summary.exts.iter().find(|e| e.ext == *ending)?;
                return Some((ext.count, ext.size));
            }
        }
        let kind = summary.kinds.iter().find(|k| k.kind == kind)?;
        Some((kind.count, kind.size))
    }

    // --------------------------------------------------------------- drawing

    pub fn draw(&mut self, ops: &mut Vec<Op>, measure: &mut dyn Measure) {
        ops.clear();
        let list = self.view.as_ref().map(|v| v.list);
        if let Some(list) = list.or(self.badges.first().map(|b| b.row.grow(400.0))) {
            ops.push(Op::Clip(list));
            for badge in &self.badges {
                self.draw_badge(badge, ops, measure);
            }
            ops.push(Op::Unclip);
        }
        let day = std::mem::replace(&mut self.look, self.night);
        self.draw_panel(ops, measure);
        self.look = day;
    }

    fn draw_badge(&self, badge: &Badge, ops: &mut Vec<Op>, measure: &mut dyn Measure) {
        let (s, look) = (self.scale, &self.look);
        let show = badge.show.x.clamp(0.0, 1.0);
        let alpha = show * self.veil.x;
        if alpha < 0.01 {
            return;
        }
        let done = badge.fact.as_ref().is_some_and(|f| f.done);
        let empty = done && badge.fact.as_ref().is_some_and(|f| f.totals.files == 0);
        let shut = empty && badge.fact.as_ref().is_some_and(|f| f.totals.skipped > 0);
        let text = if shut {
            t("محمي", "Locked").to_string()
        } else if empty {
            t("فاضي", "Empty").to_string()
        } else {
            words::number(badge.count.round() as u64)
        };
        let mut text = text;
        let lift = badge.lift.x.clamp(0.0, 1.0);
        let size = 12.0 * s;
        // Beside the number: how many are new, and a warning when something poses.
        let mut marks = Vec::new();
        let mut wide = 0.0;
        if let Some(fact) = badge.fact.as_ref().filter(|f| f.done) {
            for sign in [Sign::New, Sign::Poses] {
                let many = fact.sign(sign);
                if many > 0 {
                    let text = match sign {
                        Sign::New => sign_count(sign, many),
                        _ => about_sign(sign).2.to_string(),
                    };
                    let w = match sign {
                        Sign::New => measure.width(&text, 10.5 * s, Face::Bold) + 11.0 * s,
                        _ => 14.0 * s,
                    };
                    marks.push((sign, text, wide + 8.0 * s, w));
                    wide += w + 8.0 * s;
                }
            }
        }
        // The number is never left out for a long name: it stands on a ground over
        // the name's end. Only a column too narrow for any of it takes things
        // away: what is new, then the warning, then the number.
        let circle = 2.0 * SMALL * s;
        let number = circle + 7.0 * s + measure.width(&text, size, Face::Bold);
        while number + wide > badge.most && !marks.is_empty() {
            let at = marks.iter().position(|m| m.0 == Sign::New).unwrap_or(0);
            marks.remove(at);
            wide = 0.0;
            for mark in &mut marks {
                mark.2 = wide + 8.0 * s;
                wide += mark.3 + 8.0 * s;
            }
        }
        // Still too wide, as millions can be: the short way of saying it.
        let mut number = number;
        if number > badge.most && !empty {
            text = words::short_number(badge.count.round() as u64);
            number = circle + 7.0 * s + measure.width(&text, size, Face::Bold);
        }
        let bare = number > badge.most;
        let shown = if bare { circle } else { number + wide };
        let covers = badge.over || shown > badge.room;
        let mut spot = badge.at;
        spot.x = spot.x.min(badge.right - shown);
        let ring = rect(spot.x + s, spot.cy() - SMALL * s, circle, circle);
        // On a picture, over the end of a name, or on the colour of a selected
        // row, it needs a ground of its own.
        let opened = self.panel.as_ref().is_some_and(|p| p.trail[0] == badge.path);
        if badge.tile || covers || opened {
            let ground = if badge.tile || covers { 1.0 } else { lift };
            let w = shown + 11.0 * s;
            ops.push(Op::Fill {
                at: rect(spot.x - 5.0 * s, spot.y, w, spot.h),
                round: spot.h / 2.0,
                ink: look.surface.fade(0.86 * alpha * ground),
            });
        }
        let tell = badge.tell.x.clamp(0.0, 1.0);
        let mut after = Vec::new();
        if let Some(summary) = badge
            .fact
            .as_ref()
            .filter(|_| tell > 0.01)
            .and_then(|f| f.summary.as_ref())
        {
            let mut kinds: Vec<_> = summary.kinds.iter().collect();
            kinds.sort_by_key(|k| std::cmp::Reverse(k.count));
            let start = ring.x + shown + 13.0 * s;
            let mut x = start;
            for kind in kinds.iter().take(4) {
                let word = format!("{} {}", words::kind(kind.kind), words::number(kind.count));
                let w = measure.width(&word, size, Face::Plain);
                after.push((x, w, word, look.kinds[kind.kind as usize]));
                x += 13.0 * s + w + 14.0 * s;
            }
            // It covers what lies in the columns beside the name, so it has a ground.
            let (left, h) = (ring.x - 7.0 * s, 26.0 * s);
            let w = (start - left - 4.0 * s) + (x - start) * badge.tell.x;
            let at = rect(left, spot.cy() - h / 2.0, w, h);
            for (grow, ink) in [
                (
                    3.0,
                    Ink {
                        r: 0.0,
                        g: 0.0,
                        b: 0.0,
                        a: 0.10,
                    },
                ),
                (
                    1.5,
                    Ink {
                        r: 0.0,
                        g: 0.0,
                        b: 0.0,
                        a: 0.14,
                    },
                ),
                (0.0, look.surface),
            ] {
                ops.push(Op::Fill {
                    at: at.grow(grow * s),
                    round: h / 2.0 + grow * s,
                    ink: ink.fade(alpha * (tell * 2.0).min(1.0)),
                });
            }
            ops.push(Op::Line {
                at,
                round: h / 2.0,
                ink: look.line.fade(alpha * tell),
                width: s,
            });
        }
        for (i, (x, w, word, tone)) in after.into_iter().enumerate() {
            let a = alpha * (tell * 2.6 - 0.7 - i as f32 * 0.3).clamp(0.0, 1.0);
            let x = x + (1.0 - a) * -8.0 * s;
            ops.push(Op::Fill {
                at: rect(x, spot.cy() - 3.5 * s, 7.0 * s, 7.0 * s),
                round: 3.5 * s,
                ink: tone.fade(a),
            });
            ops.push(Op::Text {
                text: word,
                at: rect(x + 13.0 * s, spot.y, w + 4.0 * s, spot.h),
                size,
                face: Face::Plain,
                ink: look.ink.fade(a),
                side: Side::Left,
            });
        }
        // A small circle of embers in the colours of what is inside, which
        // swells a little when the pointer comes near.
        let band = Dial {
            x: ring.cx(),
            y: ring.cy(),
            k: 0.0,
            ring: (SMALL - BAND / 2.0 + 0.5 * lift) * s,
            width: (BAND + 0.6 * lift) * s,
            disc: 0.0,
            see: 0.0,
        };
        // First the light it gives off, wider and faint.
        let halo = Dial {
            width: band.width * 2.1,
            ..band
        };
        self.draw_ring(
            &badge.shares,
            halo,
            show,
            |_, ink| ink.fade(alpha * (0.14 + 0.08 * lift)),
            &REST,
            0.0,
            false,
            ops,
        );
        self.draw_ring(
            &badge.shares,
            band,
            show,
            |_, ink| ink.fade(alpha * (0.94 + 0.06 * lift)),
            &REST,
            alpha,
            !done,
            ops,
        );
        let ink = if empty {
            look.ink2
        } else {
            look.ink2.mix(look.ink, lift)
        };
        let after_text = ring.right() + 6.0 * s + measure.width(&text, size, Face::Bold);
        for (sign, text, x, w) in marks {
            let (x, cy) = (after_text + x, spot.cy());
            if sign == Sign::New {
                // It opens from its middle once the number stands.
                let grown = ((show - 0.5) * 2.0).clamp(0.0, 1.0);
                let (w2, h) = (w * grown, 15.0 * s);
                ops.push(Op::Fill {
                    at: rect(x + (w - w2) / 2.0, cy - h / 2.0, w2, h),
                    round: h / 2.0,
                    ink: look.gold.fade(alpha),
                });
            }
            ops.push(Op::Text {
                text,
                at: rect(x, cy - 10.0 * s, w, 20.0 * s),
                size: if sign == Sign::New { 10.5 } else { 13.0 } * s,
                face: if sign == Sign::New { Face::Bold } else { Face::Icon },
                ink: if sign == Sign::New { NIGHT } else { look.warn }.fade(alpha),
                side: Side::Center,
            });
        }
        // The kinds that come out under the pointer name the number with them.
        if !bare || tell > 0.01 {
            ops.push(Op::Text {
                text,
                at: rect(ring.right() + 6.0 * s, spot.y, 200.0 * s, spot.h),
                size,
                face: if empty { Face::Plain } else { Face::Bold },
                ink: ink.fade(if bare { alpha * tell } else { alpha }),
                side: Side::Left,
            });
        }
    }

    /// A ring of kinds, as long as each one's share of the files.
    #[allow(clippy::too_many_arguments)]
    fn draw_ring(
        &self,
        shares: &Shares,
        dial: Dial,
        drawn: f32,
        tone: impl Fn(usize, Ink) -> Ink,
        swell: &Shares,
        alpha: f32,
        counting: bool,
        ops: &mut Vec<Op>,
    ) {
        let arc = |from, sweep, wide: f32, ink| Op::Arc {
            x: dial.x,
            y: dial.y,
            r: dial.ring,
            from,
            sweep,
            width: dial.width * wide,
            ink,
        };
        let total: f32 = shares.iter().map(|s| s.x.max(0.0)).sum();
        ops.push(arc(0.0, TAU, 1.0, self.look.ink2.fade(alpha * 0.2)));
        if counting && total < 0.01 {
            let from = (self.clock * 5.2) % TAU;
            ops.push(arc(from, 1.5, 1.0, self.look.ink2.fade(alpha * 0.8)));
            return;
        }
        // The gap between two kinds is the same width at every size.
        // Narrower on the small ring, which has little length to spare.
        let part = 0.3 + 0.25 * dial.k.clamp(0.0, 1.0);
        let gap = 1.5 * dial.width.min(3.0 * self.scale) / dial.ring.max(1.0) * part;
        // On the dial there is room for a petal on every piece.
        let least = (gap * 2.2).max(PIECE * dial.k.min(1.0));
        for (kind, from, sweep) in arcs(shares, gap, least) {
            // The whole ring is drawn once around, from the top.
            let end = (from + sweep).min(drawn * TAU);
            if end > from {
                let whole = sweep >= TAU - 0.001 && drawn >= 0.999;
                let sweep = if whole { TAU } else { end - from };
                let wide = 1.0 + 0.9 * swell[kind].x;
                ops.push(arc(from, sweep, wide, tone(kind, self.look.kinds[kind])));
            }
        }
    }

    /// Where the contents lie: they travel with the panel while it opens.
    fn floor(&self, panel: &Panel) -> Rect {
        let body = panel.from.mix(&panel.at, panel.open.x);
        rect(body.cx() - panel.at.w / 2.0, body.y, panel.at.w, panel.at.h)
    }

    fn dial(&self, panel: &Panel) -> Dial {
        let s = self.scale;
        let open = panel.open.x;
        let m = |a: f32, b: f32| a + (b - a) * open;
        let ring = m((SMALL - BAND / 2.0) * s, RING * s).max(1.0);
        let k = ring / RING;
        let see = panel.lens.x.clamp(0.0, 1.0) * open.clamp(0.0, 1.0);
        Dial {
            x: m(panel.from.cx(), panel.at.cx()),
            y: m(panel.from.cy(), panel.at.y + HUB * s),
            k,
            ring: ring + 0.7 * WIDER * see * k,
            width: m(BAND * s, 3.0 * s).max(0.5),
            disc: (DISC + WIDER * see) * k,
            see,
        }
    }

    fn plan(&self, panel: &Panel) -> Plan {
        let s = self.scale;
        let p = self.floor(panel);
        let side = |r: Rect| {
            if words::english() {
                r
            } else {
                rect(2.0 * p.x + p.w - r.right(), r.y, r.w, r.h)
            }
        };
        let facts = self.facts(panel);
        let signs: Vec<_> = facts
            .iter()
            .flat_map(|f| SIGNS.map(|sign| (sign, f.sign(sign))))
            .filter(|(_, many)| *many > 0)
            .collect();
        let summary = facts.and_then(|f| f.summary);
        let mut kinds = summary.map_or(Vec::new(), |s| s.kinds.clone());
        kinds.sort_by_key(|k| std::cmp::Reverse(k.count));
        let x = p.x + PAD * s;
        let w = p.w - 2.0 * PAD * s;
        // Under the name: what the numbers say.
        let lead = if panel.deep() { 34.0 * s } else { 0.0 };
        let note = side(rect(x + lead, p.y + 35.0 * s, w - lead - 34.0 * s, 16.0 * s));
        // The kinds, three to a line at most, and every line from edge to edge. A file under
        // the pointer is named in their place.
        let top = p.y + (HUB + REACH + 2.0) * s;
        let lines = kinds.len().div_ceil(3);
        // As high as a name and a line under it need, with the cells in the middle.
        let block = lines as f32 * (CELL + 4.0) - 4.0;
        let tall = (block + 2.0 * GAP).max(44.0);
        let high = if lines > 0 { tall * s } else { 0.0 };
        let region = rect(x, top, w, high);
        let mut cards = Vec::with_capacity(kinds.len());
        let mut left = kinds.into_iter();
        for line in 0..lines {
            let many = left.len().div_ceil(lines - line);
            let wide = (w - (many - 1) as f32 * 6.0 * s) / many as f32;
            for (i, kind) in left.by_ref().take(many).enumerate() {
                let at = rect(
                    x + i as f32 * (wide + 6.0 * s),
                    top + ((tall - block) / 2.0 + line as f32 * (CELL + 4.0)) * s,
                    wide,
                    CELL * s,
                );
                cards.push((kind, side(at)));
            }
        }
        // What is new, what poses and what is far away, side by side.
        let top = region.bottom();
        let told = signs.len().max(1) as f32;
        let strips: Vec<_> = signs
            .into_iter()
            .enumerate()
            .map(|(i, (sign, many))| {
                let at = rect(x + i as f32 * w / told, top, w / told, STRIP * s);
                (sign, many, side(at))
            })
            .collect();
        let top = strips.last().map_or(top, |(_, _, at)| at.bottom() + 4.0 * s);
        let chips = rect(x, top + 2.0 * s, w, panel.chips.x * s);
        let top = chips.bottom();
        // What was chosen is shown whole, so there is nothing to ask for.
        let many = panel.inside.as_ref().map_or(0, |l| l.items.len());
        let more = (many > PEEKED && panel.pick.is_none()).then(|| rect(x, p.bottom() - (32.0 + PAD) * s, w, 32.0 * s));
        let low = if more.is_some() { MORE } else { PAD - 4.0 };
        Plan {
            back: side(rect(x, p.y + 19.0 * s, 26.0 * s, 26.0 * s)),
            close: side(rect(p.right() - PAD * s - 26.0 * s, p.y + 19.0 * s, 26.0 * s, 26.0 * s)),
            note,
            strips,
            kinds: region,
            cards,
            chips,
            items: rect(
                p.x + 8.0 * s,
                top,
                p.w - 16.0 * s,
                (p.bottom() - top - low * s).max(0.0),
            ),
            more,
        }
    }

    fn draw_panel(&self, ops: &mut Vec<Op>, measure: &mut dyn Measure) {
        let Some(panel) = &self.panel else { return };
        let (s, look) = (self.scale, &self.look);
        let open = panel.open.x;
        let body = panel.from.mix(&panel.at, open);
        let solid = (open * 6.0).clamp(0.0, 1.0);
        // It starts as round as the ring it grows out of.
        let round = (body.w.min(body.h) / 2.0).min((6.0 + 60.0 * (1.0 - open).max(0.0) + 18.0) * s);
        for i in 1..=8 {
            let i = i as f32;
            let at = rect(body.x, body.y + 7.0 * s, body.w, body.h).grow(i * 3.0 * s);
            let ink = Ink {
                r: 0.0,
                g: 0.0,
                b: 0.02,
                a: if look.dark { 0.055 } else { 0.016 },
            };
            ops.push(Op::Fill {
                at,
                round: round + i * 3.0 * s,
                ink: ink.fade(solid),
            });
        }
        ops.push(Op::Fill {
            at: body,
            round,
            ink: look.surface.fade(solid),
        });
        ops.push(Op::Plate {
            at: body,
            round,
            top: HIGH.fade(solid),
            foot: LOW.fade(solid),
        });
        ops.push(Op::Line {
            at: body,
            round,
            ink: look.gold.fade(0.24 * solid),
            width: s,
        });

        let plan = self.plan(panel);
        let rtl = !words::english();
        let p = self.floor(panel);
        let flip = |r: Rect| {
            if rtl {
                rect(2.0 * p.x + p.w - r.right(), r.y, r.w, r.h)
            } else {
                r
            }
        };
        let start = if rtl { Side::Right } else { Side::Left };
        // Each part follows the one above it, a moment later.
        let part = |i: f32| {
            let t = ((panel.fresh.x * 1.9 - i * 0.16).clamp(0.0, 1.0)) * ((open - 0.5) / 0.4).clamp(0.0, 1.0);
            (t, (1.0 - t) * 12.0 * s)
        };
        let turn = |t: f32| panel.turn * (1.0 - t) * 26.0 * s * if rtl { -1.0 } else { 1.0 };
        let folder = panel.trail.last().map(PathBuf::as_path).unwrap_or(Path::new(""));
        let fact = self.brain.fact(folder);
        let totals = fact.as_ref().map(|f| f.totals).unwrap_or_default();
        let done = fact.as_ref().is_some_and(|f| f.done);

        ops.push(Op::Clip(body.grow(-s)));
        // Name, what its numbers say, and the way back and out.
        let (a, dy) = part(0.0);
        let deep = panel.deep();
        let lead = if deep { 34.0 * s } else { 0.0 };
        let name = folder
            .file_name()
            .unwrap_or(folder.as_os_str())
            .to_string_lossy()
            .into_owned();
        let room = p.w - 2.0 * PAD * s - lead - 34.0 * s;
        let name = fit(&name, 15.0 * s, Face::Bold, room, measure);
        let at = flip(rect(p.x + PAD * s + lead, p.y + 14.0 * s + dy * 0.4, room, 21.0 * s));
        ops.push(Op::Text {
            text: name,
            at: rect(at.x + turn(a), at.y, at.w, at.h),
            size: 15.0 * s,
            face: Face::Bold,
            ink: look.ink.fade(a),
            side: start,
        });
        let hint = match panel.over {
            Some(Spot::Kind(kind)) => Some(kind),
            _ => None,
        };
        let told = self.told(panel, hint).unwrap_or_default();
        let sign = match (panel.over, panel.pick) {
            (Some(Spot::Sign(sign)), _) => Some(sign),
            (_, Some(Pick::Sign(sign))) if hint.is_none() => Some(sign),
            _ => None,
        };
        let says = if !done {
            t("يعدّ الملفات…", "Counting…").to_string()
        } else if let Some(sign) = sign {
            let many = if told.1 > 0 {
                apart(&words::size(told.1))
            } else {
                words::files(told.0)
            };
            format!("{} · {many}", about_sign(sign).0)
        } else if hint.or(panel.kind()).is_some() {
            format!(
                "{} {} · {}",
                words::percent(told.0, totals.files),
                t("من الملفات", "of the files"),
                apart(&words::size(told.1))
            )
        } else {
            let mut says = format!("{} · {}", words::files(told.0), apart(&words::size(told.1)));
            if totals.folders > 0 {
                says = format!("{says} · {}", words::folders(totals.folders));
            }
            says
        };
        ops.push(Op::Text {
            text: fit(&says, 11.0 * s, Face::Plain, plan.note.w, measure),
            at: rect(plan.note.x, plan.note.y + dy * 0.4, plan.note.w, plan.note.h),
            size: 11.0 * s,
            face: Face::Plain,
            ink: look.ink2.fade(a),
            side: start,
        });
        let button = |ops: &mut Vec<Op>, at: Rect, icon: char, on: bool| {
            if on {
                ops.push(Op::Fill {
                    at,
                    round: 9.0 * s,
                    ink: look.hover.fade(a),
                });
            }
            ops.push(Op::Line {
                at,
                round: 9.0 * s,
                ink: look.gold.fade(0.16 * a),
                width: s,
            });
            ops.push(Op::Text {
                text: icon.to_string(),
                at,
                size: 14.0 * s,
                face: Face::Icon,
                ink: if on { look.ink } else { look.ink2 }.fade(a),
                side: Side::Center,
            });
        };
        button(ops, plan.close, '\u{e1b2}', panel.over == Some(Spot::Close));
        if deep {
            let icon = if rtl { '\u{e06f}' } else { '\u{e06e}' };
            button(ops, plan.back, icon, panel.over == Some(Spot::Back));
        }

        self.draw_dial(panel, fact.as_ref(), ops, measure);

        let shown = panel
            .shots
            .last()
            .and_then(|s| panel.inside.as_ref()?.items.get(s.item));
        // A file that is looked at is named where the kinds are, unless they are pointed at.
        let naming = match panel.over {
            Some(Spot::Kind(_) | Spot::Sign(_)) => 0.0,
            _ => panel.lens.x.clamp(0.0, 1.0),
        };
        if done && plan.kinds.h > 0.0 {
            let (a, dy) = part(1.0);
            ops.push(Op::Fill {
                at: rect(plan.kinds.x, plan.kinds.y, plan.kinds.w, s),
                round: 0.0,
                ink: look.gold.fade(0.11 * a),
            });
            if let Some(item) = shown.filter(|_| naming > 0.01) {
                let a = a * naming;
                let line = |y: f32, h: f32| rect(plan.kinds.x, plan.kinds.y + y * s + dy, plan.kinds.w, h * s);
                ops.push(Op::Text {
                    text: in_order(fit(&item.name, 13.5 * s, Face::Bold, plan.kinds.w, measure)),
                    at: line(5.0, 20.0),
                    size: 13.5 * s,
                    face: Face::Bold,
                    ink: look.ink.fade(a),
                    side: Side::Center,
                });
                ops.push(Op::Text {
                    text: fit(&self.about(item, folder), 11.0 * s, Face::Plain, plan.kinds.w, measure),
                    at: line(25.0, 16.0),
                    size: 11.0 * s,
                    face: Face::Plain,
                    ink: look.ink2.fade(a),
                    side: Side::Center,
                });
            }
        }

        if done {
            if let (Some(first), Some(last)) = (plan.strips.first(), plan.strips.last()) {
                let (a, dy) = part(1.1);
                let (from, to) = (first.2.x.min(last.2.x), first.2.right().max(last.2.right()));
                ops.push(Op::Fill {
                    at: rect(from, first.2.y + dy, to - from, first.2.h),
                    round: 10.0 * s,
                    ink: look.ivory.fade(0.035 * a),
                });
            }
            for (i, (sign, many, at)) in plan.strips.iter().enumerate() {
                let (a, dy) = part(1.1 + i as f32 * 0.2);
                let at = rect(at.x, at.y + dy, at.w, at.h);
                self.draw_strip(panel, *sign, *many, at, a, ops, measure);
            }
        }
        if done && !plan.cards.is_empty() {
            let looked = shown.filter(|i| !i.folder && panel.focus.is_some()).map(|i| i.kind);
            let any = panel.chosen.iter().map(|c| c.x).fold(0.0, f32::max);
            for (i, (kind, at)) in plan.cards.iter().enumerate() {
                let (a, dy) = part(1.2 + i as f32 * 0.12);
                let at = rect(at.x, at.y + dy, at.w, at.h);
                let away = looked.is_some_and(|k| k != kind.kind);
                let away = if away && panel.pick.is_none() { 0.35 } else { 0.0 };
                let on = panel.chosen[kind.kind as usize].x;
                let a = a * (1.0 - away) * (1.0 - 0.5 * any * (1.0 - on.clamp(0.0, 1.0))) * (1.0 - naming);
                self.draw_card(panel, kind, at, a, ops, measure);
            }
            self.draw_endings(panel, &plan, ops);
        } else if totals.skipped > 0 {
            let (a, dy) = part(1.4);
            ops.push(Op::Text {
                text: t("هذا المجلد محمي من النظام", "The system protects this folder").to_string(),
                at: rect(plan.items.x, plan.items.y + dy, plan.items.w, 24.0 * s),
                size: 13.0 * s,
                face: Face::Plain,
                ink: look.warn.fade(a),
                side: Side::Center,
            });
        }
        let deal = |i: f32| {
            let t = (panel.deal.x * 1.9 - (i - 1.6) * 0.16).clamp(0.0, 1.0) * part(1.6).0;
            (t, (1.0 - t) * 12.0 * s)
        };
        self.draw_items(panel, &plan, &deal, &turn, &flip, ops, measure);
        if let (Some(at), Some(inside)) = (plan.more, &panel.inside) {
            let (a, _) = deal(1.6);
            let near = panel.over == Some(Spot::All);
            let round = 11.0 * s;
            ops.push(Op::Plate {
                at,
                round,
                top: look.gold.fade(a * if near { 0.2 } else { 0.1 }),
                foot: look.gold.fade(a * if near { 0.1 } else { 0.03 }),
            });
            ops.push(Op::Line {
                at,
                round,
                ink: look.gold.fade(a * 0.4),
                width: s,
            });
            let text = if panel.all {
                t("عرض أقل", "Show less").to_string()
            } else {
                let many = words::number(inside.items.len() as u64);
                format!("{}  ·  {many}", t("كل الملفات", "All files"))
            };
            ops.push(Op::Text {
                text,
                at,
                size: 12.0 * s,
                face: Face::Bold,
                ink: look.gold.mix(look.ivory, 0.45).fade(a),
                side: Side::Center,
            });
        }
        ops.push(Op::Unclip);
        // The clicked ring leaves its row and grows; until it has room the dial is drawn on top.
        if open < 0.25 {
            self.draw_ring(
                &panel.shares,
                self.dial(panel),
                1.0,
                |_, ink| ink,
                &REST,
                1.0,
                !done,
                ops,
            );
        }
    }

    /// What the folder tells beyond its numbers. A click shows the files it is about.
    #[allow(clippy::too_many_arguments)]
    fn draw_strip(
        &self,
        panel: &Panel,
        sign: Sign,
        many: u64,
        at: Rect,
        alpha: f32,
        ops: &mut Vec<Op>,
        measure: &mut dyn Measure,
    ) {
        if alpha < 0.01 {
            return;
        }
        let (s, look) = (self.scale, &self.look);
        let on = panel.strips[sign as usize].x.clamp(0.0, 1.0);
        let picked = panel.pick == Some(Pick::Sign(sign));
        let inner = rect(at.x + 2.0 * s, at.y + 2.0 * s, at.w - 4.0 * s, at.h - 4.0 * s);
        // Good news is gold, a warning is red, and what is far away stays pale.
        let tone = match sign {
            Sign::New => look.gold,
            Sign::Poses => RED.mix(look.ivory, 0.2),
            Sign::Away => look.ink2,
        };
        if on > 0.01 || picked {
            let wash = 0.14 * on + if picked { 0.12 } else { 0.0 };
            ops.push(Op::Fill {
                at: inner,
                round: 8.0 * s,
                ink: tone.fade(alpha * wash),
            });
        }
        if picked {
            ops.push(Op::Line {
                at: inner,
                round: 8.0 * s,
                ink: tone.fade(alpha * 0.8),
                width: s,
            });
        }
        // The number and one word, together in the middle.
        let count = sign_count(sign, many);
        let word = about_sign(sign).3;
        let wide = measure.width(&count, 12.0 * s, Face::Bold);
        let used = measure.width(word, 11.0 * s, Face::Plain);
        let left = at.cx() - (wide + used + 5.0 * s) / 2.0;
        let (number, name) = if words::english() {
            (left, left + wide + 5.0 * s)
        } else {
            (left + used + 5.0 * s, left)
        };
        ops.push(Op::Text {
            text: count,
            at: rect(number, at.y, wide + s, at.h),
            size: 12.0 * s,
            face: Face::Bold,
            ink: tone.mix(look.ivory, 0.15).fade(alpha),
            side: Side::Center,
        });
        ops.push(Op::Text {
            text: word.to_string(),
            at: rect(name, at.y, used + s, at.h),
            size: 11.0 * s,
            face: Face::Plain,
            ink: look.ivory.fade(alpha * 0.8),
            side: Side::Center,
        });
    }

    /// One kind of file: a stroke of its colour, how many, and its name.
    fn draw_card(
        &self,
        panel: &Panel,
        kind: &KindCount,
        at: Rect,
        alpha: f32,
        ops: &mut Vec<Op>,
        measure: &mut dyn Measure,
    ) {
        if alpha < 0.01 {
            return;
        }
        let (s, look, i) = (self.scale, &self.look, kind.kind as usize);
        let (lit, on) = (panel.lit[i].x.clamp(0.0, 1.0), panel.chosen[i].x.clamp(0.0, 1.0));
        let tone = look.embers[i];
        let round = 8.0 * s;
        ops.push(Op::Fill {
            at,
            round,
            ink: look.ivory.fade(alpha * 0.035),
        });
        if lit > 0.01 || on > 0.01 {
            ops.push(Op::Fill {
                at,
                round,
                ink: tone.fade(alpha * (0.12 * lit + 0.16 * on)),
            });
        }
        let mut count = words::number(kind.count);
        let mut wide = measure.width(&count, 12.0 * s, Face::Bold);
        // Millions would push the name out of its cell.
        if wide > at.w * 0.4 {
            count = words::short_number(kind.count);
            wide = measure.width(&count, 12.0 * s, Face::Bold);
        }
        // Mark, its gap, the number, its gap: what stands before the name.
        let lead = (3.0 + 5.0 + 4.0) * s + wide;
        let room = at.w - lead - 8.0 * s;
        let mut name = words::kind(kind.kind);
        if measure.width(name, 10.5 * s, Face::Plain) > room {
            // "Design & fonts" is "Design", and "ملفات مضغوطة" is "مضغوطة".
            let short = name.strip_prefix("ملفات ").unwrap_or(name);
            name = short.split(" & ").next().unwrap_or(short);
            name = name.split(" و").next().unwrap_or(name);
        }
        let name = fit(name, 10.5 * s, Face::Plain, room, measure);
        let used = measure.width(&name, 10.5 * s, Face::Plain).min(room);
        let rtl = !words::english();
        let begin = at.cx() - (lead + used) / 2.0;
        // Everything is measured from the side the line is read from.
        let from = |near: f32, w: f32| {
            let x = if rtl {
                2.0 * at.cx() - (begin + near) - w
            } else {
                begin + near
            };
            rect(x, at.y, w, at.h)
        };
        let mark = from(0.0, 3.0 * s);
        ops.push(Op::Fill {
            at: rect(mark.x, at.cy() - 5.5 * s, mark.w, 11.0 * s),
            round: 1.5 * s,
            ink: tone.fade(alpha),
        });
        ops.push(Op::Text {
            text: count,
            at: from(8.0 * s, wide + s),
            size: 12.0 * s,
            face: Face::Bold,
            ink: look.ivory.fade(alpha),
            side: Side::Center,
        });
        ops.push(Op::Text {
            text: name,
            at: from(lead, used + s),
            size: 10.5 * s,
            face: Face::Plain,
            ink: look.ivory.fade(alpha * (0.66 + 0.34 * lit.max(on))),
            side: Side::Center,
        });
    }

    /// The endings of the chosen kind, each with its number.
    fn draw_endings(&self, panel: &Panel, plan: &Plan, ops: &mut Vec<Op>) {
        let (s, look) = (self.scale, &self.look);
        let Some(kind) = panel.kind() else { return };
        let (tone, exts) = (look.embers[kind as usize], self.exts(panel));
        let come = panel.chosen[kind as usize].x.clamp(0.0, 1.0);
        for (i, at) in self.endings(panel, plan) {
            let a = (come * 2.2 - 0.6 - i as f32 * 0.1).clamp(0.0, 1.0);
            let on = panel.ending.as_ref() == Some(&exts[i].ext);
            let near = panel.over == Some(Spot::Ending(i));
            let at = rect(at.x, at.y + (1.0 - a) * 8.0 * s, at.w, at.h);
            ops.push(Op::Fill {
                at,
                round: at.h / 2.0,
                ink: if on {
                    tone
                } else {
                    tone.fade(if near { 0.30 } else { 0.16 })
                }
                .fade(a),
            });
            ops.push(Op::Text {
                text: format!("{}  {}", ending(&exts[i].ext), words::number(exts[i].count)),
                at,
                size: 12.0 * s,
                face: Face::Bold,
                ink: if on { NIGHT } else { look.ivory }.fade(a),
                side: Side::Center,
            });
        }
    }

    /// What the second line says about one file or folder.
    fn about(&self, item: &Item, folder: &Path) -> String {
        if !item.folder {
            // Of one kind they come from everywhere below, so say from where.
            let inner = item.path.parent().and_then(|p| p.strip_prefix(folder).ok());
            if let Some(inner) = inner.and_then(Path::file_name) {
                let inner = words::short(&inner.to_string_lossy(), 24);
                let size = apart(&words::size(item.size));
                return format!("{} {inner}{} {size}", t("داخل", "In"), t("،", ","));
            }
            return format!(
                "{}{} {}",
                words::kind(item.kind),
                t("،", ","),
                apart(&words::size(item.size))
            );
        }
        match self.brain.fact(&item.path) {
            Some(f) if f.done && f.totals.files == 0 => t("فاضي", "Empty").to_string(),
            Some(f) if f.done => format!(
                "{}{} {}",
                words::files(f.totals.files),
                t("،", ","),
                apart(&words::size(f.totals.size))
            ),
            _ => t("مجلد", "Folder").to_string(),
        }
    }

    fn draw_dial(&self, panel: &Panel, fact: Option<&Fact>, ops: &mut Vec<Op>, measure: &mut dyn Measure) {
        let (s, look) = (self.scale, &self.look);
        let dial = self.dial(panel);
        let k = dial.k;
        let done = fact.is_some_and(|f| f.done);
        let here = ((panel.open.x - 0.2) / 0.5).clamp(0.0, 1.0);
        let lens = panel.lens.x.clamp(0.0, 1.0);

        // The light the ring gives off, in the colour of what is asked about.
        let hint = match panel.over {
            Some(Spot::Kind(kind)) => Some(kind),
            _ => None,
        };
        let tint = hint
            .or(panel.kind())
            .map_or(look.embers[0], |k| look.embers[k as usize]);
        for (wide, light) in [(30.0, 0.022), (20.0, 0.028), (11.0, 0.036)] {
            ops.push(Op::Arc {
                x: dial.x,
                y: dial.y,
                r: (RING + 0.7 * WIDER * dial.see) * k,
                from: 0.0,
                sweep: TAU,
                width: wide * k,
                ink: tint.fade(here * light),
            });
        }
        // The middle takes a little of the colour too.
        ops.push(Op::Glaze {
            x: dial.x,
            y: dial.y,
            r: dial.disc,
            inner: panel.glaze.mix(NIGHT, 0.3).fade(here * 0.75),
            outer: panel.glaze.mix(NIGHT, 0.6).fade(0.0),
        });

        let number = here * (1.0 - lens);
        if number > 0.01 {
            let files = panel.count.round() as u64;
            let all = words::files(files);
            let digits = words::number(files);
            let hint = match panel.over {
                Some(Spot::Kind(kind)) => Some(kind),
                _ => None,
            };
            let (big, small) = match (hint.or(panel.kind()), all.strip_prefix(&digits)) {
                (Some(kind), _) => match panel
                    .ending
                    .as_ref()
                    .filter(|_| hint.is_none_or(|h| Some(h) == panel.kind()))
                {
                    Some(end) => (digits, ending(end)),
                    None => (digits, words::kind(kind).to_string()),
                },
                (None, Some(noun)) => (digits, noun.trim().to_string()),
                (None, None) => (all, String::new()),
            };
            let most = 34.0 * k;
            let wide = measure.width(&big, 34.0 * s, Face::Bold) / s * k;
            let size = if wide > 84.0 * k { most * 84.0 * k / wide } else { most };
            let up = if small.is_empty() { 0.0 } else { 7.0 * k };
            let at = |dy: f32, h: f32| rect(dial.x - dial.disc, dial.y + dy - h / 2.0, 2.0 * dial.disc, h);
            ops.push(Op::Text {
                text: big,
                at: at(-up, size * 1.3),
                size,
                face: Face::Bold,
                ink: look.ivory.fade(number),
                side: Side::Center,
            });
            ops.push(Op::Text {
                text: small,
                at: at(size * 0.5 + 5.0 * k, 16.0 * k),
                size: 11.0 * k,
                face: Face::Plain,
                ink: look.ivory.fade(number * 0.86),
                side: Side::Center,
            });
        }
        if let Some(inside) = panel.inside.as_ref().filter(|_| lens > 0.01) {
            for shot in &panel.shots {
                let alpha = shot.show.x.clamp(0.0, 1.0) * lens * here;
                self.draw_shot(&inside.items[shot.item], shot, dial, alpha, ops, measure);
            }
        }
        let leave = if panel.closing {
            ((panel.open.x - 0.35) / 0.5).clamp(0.0, 1.0)
        } else {
            1.0
        };
        // The ring that grew out of the little one gives way to the embers.
        let come = if done {
            (panel.flower / 0.2).clamp(0.0, 1.0) * leave
        } else {
            // While it is read the little ring hands over to the ash.
            ((panel.open.x - 0.45) / 0.4).clamp(0.0, 1.0) * leave
        };
        if come < 1.0 {
            let tone = |kind: usize, _| look.embers[kind].fade(1.0 - come);
            self.draw_ring(&panel.shares, dial, 1.0, tone, &REST, 1.0 - come, !done, ops);
        }
        self.draw_halo(panel, fact, dial, leave, ops);
    }

    /// Fired enamel: bright where the light falls, almost night at the edge.
    fn draw_enamel(&self, dial: Dial, tone: Ink, alpha: f32, ops: &mut Vec<Op>) {
        ops.push(Op::Glaze {
            x: dial.x,
            y: dial.y,
            r: dial.disc,
            inner: tone.mix(NIGHT, 0.26).fade(alpha),
            outer: tone.mix(NIGHT, 0.68).fade(alpha),
        });
    }

    /// The halo: every kind has an arc of embers as long as its share of the
    /// folder. It catches light once around, the chosen kind swells, newcomers
    /// throw sparks and a disguised program burns red.
    fn draw_halo(&self, panel: &Panel, fact: Option<&Fact>, dial: Dial, leave: f32, ops: &mut Vec<Op>) {
        let (look, k) = (&self.look, dial.k);
        // While the folder is still being read, a light goes round its ash.
        if !fact.is_some_and(|f| f.done) {
            let here = ((panel.open.x - 0.45) / 0.4).clamp(0.0, 1.0) * leave;
            let head = (self.clock * 0.55).fract();
            let whole = [(Kind::Other as usize, 0.0, TAU)];
            for ember in embers::lay(&self.embers, &whole, panel.drift) {
                let behind = (head - ember.angle / TAU).rem_euclid(1.0);
                let hot = (-behind * 9.0).exp();
                let light = here * (0.14 + 0.86 * hot) * (0.5 + 0.5 * ember.weight);
                if light < 0.03 {
                    continue;
                }
                let (sin, cos) = ember.angle.sin_cos();
                let r = (RING + ember.across * SPREAD) * k;
                ops.push(Op::Dot {
                    x: dial.x + r * sin,
                    y: dial.y - r * cos,
                    r: (0.65 + 1.75 * ember.weight.powi(3)) * (1.0 + 0.7 * hot) * GRAIN * k,
                    ink: ASH.mix(SPARK, hot).fade(light),
                });
            }
            return;
        }
        // Moving things are only worth it while the embers still drift.
        let live = if self.calm {
            0.0
        } else {
            (panel.stir / 2.0).clamp(0.0, 1.0)
        };
        let any = panel.lit.iter().map(|l| l.x).fold(0.0, f32::max);
        let picked = panel.chosen.iter().map(|c| c.x).fold(0.0, f32::max).clamp(0.0, 1.0);
        let gap = 0.07;
        let arcs = arcs(&panel.shares, gap, PIECE);
        let middle = |kind: usize| arcs.iter().find(|a| a.0 == kind).map(|a| a.1 + a.2 / 2.0);
        let off_from = |angle: f32, at: f32| (angle - at + PI).rem_euclid(TAU) - PI;
        // A program that poses as something else burns on the arc of the programs.
        let poses = fact.is_some_and(|f| f.sign(Sign::Poses) > 0) && panel.pick.is_none();
        let threat = poses
            .then(|| middle(Kind::Program as usize).or_else(|| middle(Kind::Code as usize)))
            .flatten();
        // Two quick beats and a rest, like a heart.
        let throb = (panel.drift * 4.4).sin().max(0.0).powi(6);
        let beat = (throb + 0.6 * (panel.drift * 4.4 - 1.1).sin().max(0.0).powi(6)) * live;
        let newcomers = panel.newcomers.filter(|_| panel.pick.is_none());
        let head = panel.flower / IGNITE;
        for ember in embers::lay(&self.embers, &arcs, panel.drift) {
            let turn = ember.angle / TAU;
            let up = (rise(panel.flower - turn * IGNITE) * leave).max(0.0);
            let away = off_from(ember.angle, panel.needle.x);
            let near = (-(away / 0.3).powi(2)).exp() * dial.see;
            let hot = panel.lit[ember.kind].x;
            let others = (any - hot).max(0.0);
            let mine = panel.chosen[ember.kind].x.clamp(0.0, 1.0);
            let aside = 0.4 * dial.see * (1.0 - near);
            let burns = threat.map_or(0.0, |at| (-(off_from(ember.angle, at) / 0.22).powi(2)).exp());
            // The light that goes round first, hottest at its head.
            let catching = if panel.flower < IGNITE + 0.2 {
                (-((turn - head) / 0.07).powi(2)).exp() * leave
            } else {
                0.0
            };
            let light = ember.ends.max(burns)
                * up.min(1.0)
                * (0.5 + 0.5 * ember.weight)
                * (1.0 - 0.7 * others)
                * (1.0 - 0.78 * picked * (1.0 - mine))
                * (1.0 - aside)
                * (1.0 + 0.4 * hot + 0.5 * near + 0.5 * mine + burns + catching);
            // Ahead of the light going round, it is still ash.
            if up <= 0.0 && !panel.closing {
                let (sin, cos) = ember.angle.sin_cos();
                let r = (RING + ember.across * SPREAD) * k;
                ops.push(Op::Dot {
                    x: dial.x + r * sin,
                    y: dial.y - r * cos,
                    r: (0.65 + 1.75 * ember.weight.powi(3)) * GRAIN * k,
                    ink: ASH.fade(0.3 * ember.ends * ((panel.open.x - 0.45) / 0.4).clamp(0.0, 1.0)),
                });
                continue;
            }
            if light < 0.03 {
                continue;
            }
            let swell = 1.0 + 0.5 * mine;
            let off = ember.across * SPREAD * (1.0 - 0.45 * dial.see) * swell;
            let lean = 2.5 * hot + 4.0 * near + 4.0 * mine + 3.0 * burns * beat;
            let r = (RING + 0.7 * WIDER * dial.see + off + lean) * k * (0.86 + 0.14 * up.min(1.0));
            let (sin, cos) = ember.angle.sin_cos();
            let (x, y) = (dial.x + r * sin, dial.y - r * cos);
            let grown = 1.0 + 0.2 * hot + 0.3 * near + 0.45 * mine + burns * (0.3 + 0.6 * beat) + 0.8 * catching;
            let size = (0.65 + 1.75 * ember.weight.powi(3)) * grown * GRAIN * k;
            let mut tone = look.embers[ember.kind];
            tone = tone.mix(RED, (burns * 1.4).min(1.0)).mix(SPARK, catching.min(1.0));
            let light = light.min(1.0);
            // Only the larger ones are worth a glow of their own.
            if ember.weight > 0.62 {
                ops.push(Op::Dot {
                    x,
                    y,
                    r: size * 3.6,
                    ink: tone.fade(light * 0.11),
                });
            }
            if ember.weight > 0.35 {
                ops.push(Op::Dot {
                    x,
                    y,
                    r: size * 1.9,
                    ink: tone.fade(light * 0.27),
                });
            }
            ops.push(Op::Dot {
                x,
                y,
                r: size,
                ink: tone.mix(look.ivory, 0.3 * (1.0 - burns)).fade(light),
            });
        }
        // Sparks rise from the kinds that have newcomers, and die down with the drift.
        let shown = live * leave * ((panel.flower - IGNITE) / 0.3).clamp(0.0, 1.0) * (1.0 - picked);
        let Some(newcomers) = newcomers.filter(|_| shown > 0.01) else {
            return;
        };
        for &(kind, _, sweep) in arcs.iter().filter(|a| newcomers[a.0]).take(3) {
            let Some(at) = middle(kind) else { continue };
            for i in 0..14 {
                let own = (i as f32 * 0.618 + kind as f32 * 0.21).fract();
                let life = (panel.drift * (0.45 + 0.3 * own) + own * 3.0).fract();
                let spread = ((i as f32 * 0.414).fract() - 0.5) * sweep.min(0.6);
                let angle = at + spread + 0.05 * (life * 9.0 + i as f32).sin();
                let r = (RING + 2.0 + life * 20.0 + 0.7 * WIDER * dial.see) * k;
                let (sin, cos) = angle.sin_cos();
                ops.push(Op::Dot {
                    x: dial.x + r * sin,
                    y: dial.y - r * cos,
                    r: ((1.0 - life) * 1.7 + 0.3) * k,
                    ink: SPARK.fade((1.0 - life) * 0.9 * shown),
                });
            }
        }
    }

    /// One file in the middle of the dial.
    fn draw_shot(
        &self,
        item: &Item,
        shot: &Shot,
        dial: Dial,
        alpha: f32,
        ops: &mut Vec<Op>,
        measure: &mut dyn Measure,
    ) {
        if alpha < 0.01 {
            return;
        }
        // Everything on it was drawn for a disc of 88.
        let (s, look, k) = (self.scale, &self.look, dial.k * (DISC / 88.0));
        let tone = look.gems[item.kind as usize];
        let square = |r: f32| rect(dial.x - r, dial.y - r, 2.0 * r, 2.0 * r);
        let peek = self.album.get(&item.path).filter(|_| !item.folder);
        let clear = if peek.is_some() {
            shot.clear.x.clamp(0.0, 1.0)
        } else {
            0.0
        };
        // Its own ground, so the one before it is covered and not mixed in.
        let ground = if item.folder { look.enamel } else { tone };
        self.draw_enamel(dial, ground, alpha, ops);
        if item.folder {
            let fact = self.brain.fact(&item.path);
            let done = fact.as_ref().is_some_and(|f| f.done);
            let mut shares = REST;
            share_out(&mut shares, fact.as_ref().filter(|f| f.done), 10.0);
            let small = Dial {
                ring: 52.0 * k,
                width: 6.0 * k,
                ..dial
            };
            let tone = |i: usize, _| look.embers[i].fade(alpha);
            self.draw_ring(&shares, small, 1.0, tone, &REST, alpha, !done, ops);
            let files = fact.map_or(0, |f| f.totals.files);
            let text = words::number(files);
            let wide = measure.width(&text, 27.0 * s, Face::Bold) / s * k;
            ops.push(Op::Text {
                text,
                at: square(40.0 * k),
                size: 27.0 * k * (80.0 * k / wide.max(1.0)).min(1.0),
                face: Face::Bold,
                ink: look.ivory.fade(alpha),
                side: Side::Center,
            });
            return;
        }
        let sheet = alpha
            * match &peek {
                Some(Peek::Nothing) | None => 1.0,
                _ => 1.0 - clear,
            };
        if sheet > 0.01 {
            // An ivory page, with the ending written on it in the colour of its kind.
            let at = rect(dial.x - 31.0 * k, dial.y - 41.0 * k, 62.0 * k, 82.0 * k);
            for i in 1..=4 {
                ops.push(Op::Fill {
                    at: rect(at.x, at.y + 3.0 * k, at.w, at.h).grow(i as f32 * 1.6 * k),
                    round: (7.0 + i as f32 * 1.6) * k,
                    ink: NIGHT.fade(sheet * 0.13),
                });
            }
            ops.push(Op::Plate {
                at,
                round: 7.0 * k,
                top: look.ivory.fade(sheet),
                foot: look.ivory.mix(tone, 0.16).fade(sheet),
            });
            let deep = tone.mix(NIGHT, 0.44);
            ops.push(Op::Text {
                text: sign(item.kind).to_string(),
                at: rect(at.x, at.y + 11.0 * k, at.w, 28.0 * k),
                size: 22.0 * k,
                face: Face::Icon,
                ink: deep.fade(sheet),
                side: Side::Center,
            });
            let ending: String = extension(&item.path).to_uppercase().chars().take(6).collect();
            let wide = measure.width(&ending, 16.0 * s, Face::Bold) / s * k;
            ops.push(Op::Text {
                text: ending,
                at: rect(at.x, at.y + 46.0 * k, at.w, 24.0 * k),
                size: 16.0 * k * (50.0 * k / wide.max(1.0)).min(1.0),
                face: Face::Bold,
                ink: deep.fade(sheet),
                side: Side::Center,
            });
        }
        let alpha = alpha * clear;
        match peek {
            Some(Peek::Picture(pic)) if pic.icon => ops.push(Op::Image {
                pic,
                at: square((44.0 + 4.0 * clear) * k),
                round: 0.0,
                alpha,
            }),
            Some(Peek::Picture(pic)) => {
                // Settles into the circle from slightly too large.
                let r = dial.disc;
                ops.push(Op::Image {
                    pic,
                    at: square(r),
                    round: r,
                    alpha,
                });
            }
            Some(Peek::Text(lines)) => {
                // Small letters, but not so small that they cannot be read.
                let step = 9.6 * dial.k;
                let (most, half) = (LINES.min(8), dial.disc * 0.76);
                let top = dial.y - lines.len().min(most) as f32 * step / 2.0;
                for (i, line) in lines.iter().take(most).enumerate() {
                    let rtl = line
                        .chars()
                        .find(|c| c.is_alphabetic())
                        .is_some_and(|c| matches!(c, '\u{590}'..='\u{8ff}'));
                    ops.push(Op::Text {
                        text: line.clone(),
                        at: rect(dial.x - half, top + i as f32 * step, 2.0 * half, step),
                        size: 7.4 * dial.k,
                        face: Face::Code,
                        ink: look.ivory.fade(alpha * (1.0 - i as f32 * 0.05)),
                        side: if rtl { Side::Right } else { Side::Left },
                    });
                }
            }
            _ => {}
        }
    }

    #[allow(clippy::too_many_arguments)]
    /// An arrow that leaves for opening, a folder for where it is.
    fn draw_sign(&self, at: Rect, open: bool, ink: Ink, ops: &mut Vec<Op>) {
        let s = self.scale;
        let (x, y) = (at.cx(), at.cy());
        let points: &[&[(f32, f32)]] = if open {
            &[&[(-4.0, 4.0), (4.0, -4.0)], &[(-2.5, -4.0), (4.0, -4.0), (4.0, 2.5)]]
        } else {
            &[&[
                (-6.0, 4.5),
                (-6.0, -4.5),
                (-1.8, -4.5),
                (0.0, -2.6),
                (6.0, -2.6),
                (6.0, 4.5),
                (-6.0, 4.5),
            ]]
        };
        for pair in points.iter().flat_map(|line| line.windows(2)) {
            ops.push(Op::Stroke {
                from: (x + pair[0].0 * s, y + pair[0].1 * s),
                to: (x + pair[1].0 * s, y + pair[1].1 * s),
                width: 1.5 * s,
                ink,
            });
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_items(
        &self,
        panel: &Panel,
        plan: &Plan,
        part: &dyn Fn(f32) -> (f32, f32),
        turn: &dyn Fn(f32) -> f32,
        flip: &dyn Fn(Rect) -> Rect,
        ops: &mut Vec<Op>,
        measure: &mut dyn Measure,
    ) {
        let (s, look) = (self.scale, &self.look);
        let (start, end) = if words::english() {
            (Side::Left, Side::Right)
        } else {
            (Side::Right, Side::Left)
        };
        let (a, _) = part(1.6);
        let Some(inside) = &panel.inside else { return };
        if inside.items.is_empty() {
            let text = if inside.error {
                t("ما قدرنا نفتحه", "It could not be opened")
            } else {
                t("ما فيه شي داخله", "Nothing inside")
            };
            let at = rect(plan.items.x, plan.items.y, plan.items.w, 44.0 * s);
            ops.push(Op::Text {
                text: text.into(),
                at,
                size: 13.0 * s,
                face: Face::Plain,
                ink: look.ink2.fade(a),
                side: Side::Center,
            });
            return;
        }
        ops.push(Op::Clip(plan.items));
        let top = plan.items.y - panel.scroll.x * s;
        if panel.glow.x > 0.01 {
            let at = rect(plan.items.x, top + panel.glow_at.x * s, plan.items.w, LINE * s);
            ops.push(Op::Fill {
                at,
                round: 10.0 * s,
                ink: look.hover.fade(panel.glow.x * a),
            });
            ops.push(Op::Line {
                at,
                round: 10.0 * s,
                ink: look.gold.fade(panel.glow.x * a * 0.14),
                width: s,
            });
        }
        let first = (panel.scroll.x / LINE).max(0.0) as usize;
        let heaviest = inside.items.iter().filter(|i| !i.folder).map(|i| i.size).max();
        let heaviest = heaviest.unwrap_or(0).max(1) as f32;
        let shown = (plan.items.h / (LINE * s)).ceil() as usize + 1;
        // Pictures get a place of their own, and every name the same one beside it.
        let marked = (0..panel.rows())
            .filter_map(|row| inside.items.get(panel.item_at(row)?))
            .any(|i| i.folder || i.kind == Kind::Image);
        for row_at in first..(first + shown).min(panel.rows()) {
            let Some(i) = panel.item_at(row_at) else { continue };
            let item = &inside.items[i];
            let (a, dy) = part(1.7 + (row_at - first) as f32 * 0.17);
            if a < 0.01 {
                continue;
            }
            let row = rect(
                plan.items.x + turn(a),
                top + row_at as f32 * LINE * s + dy,
                plan.items.w,
                LINE * s,
            );
            // On the line of what is above, at both ends.
            let (x, wide) = (row.x + 10.0 * s, row.w - 20.0 * s);
            let line = |from: f32, w: f32| flip(rect(x + from, row.y + 3.0 * s, w, 23.0 * s));
            let pic = if item.folder {
                None
            } else {
                self.album.picture(&item.path)
            };
            let lead = if marked { 24.0 * s } else { 0.0 };
            if item.folder {
                let at = line(0.0, 16.0 * s);
                self.draw_sign(at, false, look.gold.fade(a), ops);
            } else if let Some((pic, age)) = pic {
                let come = if self.calm { 1.0 } else { (age / FADE).min(1.0) };
                let round = if pic.icon { 0.0 } else { 5.0 * s };
                let at = flip(rect(x, row.cy() - 11.0 * s, 19.0 * s, 19.0 * s));
                ops.push(Op::Image {
                    pic,
                    at,
                    round,
                    alpha: a * come,
                });
            } else if marked {
                ops.push(Op::Text {
                    text: sign(item.kind).to_string(),
                    at: line(0.0, 19.0 * s),
                    size: 13.0 * s,
                    face: Face::Icon,
                    ink: look.embers[item.kind as usize].fade(a),
                    side: Side::Center,
                });
            }
            // The two buttons take the place of the ending and the size.
            let keys = if self.buttons(panel, plan, i).is_some() {
                panel.glow.x.clamp(0.0, 1.0)
            } else {
                0.0
            };
            let (ending_w, size_w) = (36.0 * s, 54.0 * s);
            let room = wide - lead - ending_w - size_w - 8.0 * s;
            let letters = item.ext.chars().count();
            let written = !item.folder && (1..=5).contains(&letters);
            // A program keeps its whole name: a second ending in it is a warning.
            let name = match item.name.rsplit_once('.') {
                Some((stem, _)) if written && item.kind != Kind::Program && !stem.is_empty() => stem,
                _ => &item.name,
            };
            ops.push(Op::Text {
                text: in_order(fit(name, 12.0 * s, Face::Plain, room, measure)),
                at: line(lead, room),
                size: 12.0 * s,
                face: Face::Plain,
                ink: look.ink.fade(a),
                side: start,
            });
            if item.folder {
                let note = match self.brain.fact(&item.path) {
                    Some(f) if f.done && f.totals.files == 0 => t("فاضي", "Empty").to_string(),
                    Some(f) if f.done => words::files(f.totals.files),
                    _ => String::new(),
                };
                ops.push(Op::Text {
                    text: note,
                    at: line(wide - ending_w - size_w, ending_w + size_w),
                    size: 11.0 * s,
                    face: Face::Plain,
                    ink: look.ink2.fade(a),
                    side: end,
                });
                continue;
            }
            let tone = look.embers[item.kind as usize];
            let kept = a * (1.0 - keys);
            let (text, size, face) = if written {
                let size = if letters > 4 { 8.0 } else { 9.0 };
                (item.ext.to_uppercase(), size, Face::Bold)
            } else {
                (sign(item.kind).to_string(), 12.0, Face::Icon)
            };
            ops.push(Op::Text {
                text,
                at: line(wide - ending_w - size_w, ending_w),
                size: size * s,
                face,
                ink: tone.fade(kept),
                side: Side::Center,
            });
            ops.push(Op::Text {
                text: words::size(item.size),
                at: line(wide - size_w, size_w),
                size: 11.0 * s,
                face: Face::Plain,
                ink: look.ink.fade(kept * 0.85),
                side: end,
            });
            // How much it weighs beside the heaviest one here.
            let track = rect(x, row.y + 28.0 * s, wide, 2.0 * s);
            ops.push(Op::Fill {
                at: flip(track),
                round: s,
                ink: look.ivory.fade(a * 0.05),
            });
            let full = (wide * item.size as f32 / heaviest).max(4.0 * s);
            ops.push(Op::Fill {
                at: flip(rect(track.x, track.y, full, track.h)),
                round: s,
                ink: tone.fade(a * 0.9),
            });
        }
        // More above or below: the rows sink into the page instead of being cut.
        let (above, below) = (panel.scroll.x, self.most(panel) - panel.scroll.x);
        let (page, soft) = (LOW.mix(HIGH, 0.2).fade(a), 22.0 * s);
        for (more, y, down) in [(above, plan.items.y, false), (below, plan.items.bottom() - soft, true)] {
            let page = page.fade(more / 20.0);
            let (top, foot) = if down {
                (page.fade(0.0), page)
            } else {
                (page, page.fade(0.0))
            };
            ops.push(Op::Plate {
                at: rect(plan.items.x, y, plan.items.w, soft),
                round: 0.0,
                top,
                foot,
            });
        }
        if let Some((go, find)) = panel.focus.and_then(|i| self.buttons(panel, plan, i)) {
            let a = a * panel.glow.x.clamp(0.0, 1.0);
            for (at, spot, here) in [
                (go, Spot::Go(panel.focus.unwrap_or(0)), true),
                (find, Spot::Find(panel.focus.unwrap_or(0)), false),
            ] {
                let near = panel.over == Some(spot);
                ops.push(Op::Fill {
                    at,
                    round: 7.0 * s,
                    ink: look.gold.fade(a * if near { 0.28 } else { 0.12 }),
                });
                self.draw_sign(
                    at,
                    here,
                    look.gold.mix(look.ivory, if near { 0.7 } else { 0.2 }).fade(a),
                    ops,
                );
            }
        }
        if let Some(bar) = self.bar(panel, plan) {
            let near = panel.drag.is_some() || panel.over == Some(Spot::Bar);
            let bar = if near { bar.grow(1.5 * s) } else { bar };
            ops.push(Op::Fill {
                at: bar,
                round: bar.w / 2.0,
                ink: look.ink2.fade(if near { 0.8 } else { 0.35 } * a),
            });
        }
        ops.push(Op::Unclip);
    }
}

/// Where a row's ring goes, and what there is room for there.
struct Stand {
    at: Rect,
    room: f32,
    most: f32,
    right: f32,
    over: bool,
}

/// Right after the name in a list, on the corner in a grid of icons.
fn place(row: Rect, from: f32, aligned: f32, own: f32, names: Option<Span>, s: f32) -> Stand {
    let (w, h) = (64.0 * s, 22.0 * s);
    let free = |at| Stand {
        at,
        room: f32::INFINITY,
        most: f32::INFINITY,
        right: f32::INFINITY,
        over: false,
    };
    if row.h > 64.0 * s && row.w < row.h * 1.9 {
        return free(rect((row.right() - w).max(row.x), row.y + 4.0 * s, w, h));
    }
    if row.h > 42.0 * s {
        return free(rect((row.right() - w - 6.0 * s).max(row.x), row.cy() - h / 2.0, w, h));
    }
    let y = row.cy() - h / 2.0;
    let ring = 2.0 * SMALL * s + s;
    // With other columns beside the names, it never leaves the column of names.
    if let Some(names) = names {
        // Some of a long name always stays readable.
        let kept = from + 40.0 * s;
        let (x, room, most, right, over) = if names.mirrored {
            // Names start at the right; the rings line up at the far end.
            let x = names.left + 4.0 * s;
            let room = names.right - from - own - 6.0 * s - x;
            let most = names.right - kept - x;
            (x, room.max(ring), most.max(ring), f32::INFINITY, room < ring)
        } else {
            let right = names.right - 6.0 * s;
            let name = row.x + from + own;
            let mut x = (row.x + from + aligned + 10.0 * s).min(right - w);
            if x < name + 6.0 * s {
                x = (name + 6.0 * s).min(right - ring);
            }
            let most = right - (row.x + kept);
            (x, right - x, most.max(right - x), right, name > x)
        };
        return Stand {
            at: rect(x, y, w, h),
            room,
            most,
            right,
            over,
        };
    }
    let from = row.x + from;
    // Names too long for their column are cut there; do not wander off after them.
    let x = (from + aligned + 10.0 * s).min(row.x + (row.w * 0.52).max(row.w - 480.0 * s) - w);
    free(rect(x.max(from), y, w, h))
}

/// How long a picture takes to appear in its row.
const FADE: f32 = 0.22;

/// How long the marks take to come out, all of them together.
const BLOOM: f32 = 1.15;

/// Comes up quickly, goes a little too far and settles.
fn rise(t: f32) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }
    1.0 - (-9.5 * t).exp() * ((13.0 * t).cos() + 0.73 * (13.0 * t).sin())
}

impl Panel {
    /// The chosen kind of file, when it is a kind that was chosen.
    fn kind(&self) -> Option<Kind> {
        match self.pick {
            Some(Pick::Kind(kind)) => Some(kind),
            _ => None,
        }
    }

    /// How many rows the list has.
    fn rows(&self) -> usize {
        let many = self.inside.as_ref().map_or(0, |l| l.items.len());
        if self.all {
            many
        } else {
            many.min(self.peeked.len())
        }
    }

    /// The place in the list of what a row shows.
    fn item_at(&self, row: usize) -> Option<usize> {
        if row >= self.rows() {
            return None;
        }
        if self.all || self.rows() <= 1 {
            Some(row)
        } else if self.inside.as_ref()?.items.len() <= PEEKED {
            // All of them fit, in their own order.
            Some(row)
        } else {
            self.peeked.get(row).copied()
        }
    }

    fn row_of(&self, item: usize) -> Option<usize> {
        (0..self.rows()).find(|&row| self.item_at(row) == Some(item))
    }

    /// There is something to go back to.
    fn deep(&self) -> bool {
        self.trail.len() > 1 || self.pick.is_some()
    }

    /// The rows make way for others.
    fn clear(&mut self) {
        self.inside = None;
        self.source = None;
        (self.scroll, self.deal) = (Spring::at(0.0), BEGIN);
        (self.focus, self.held) = (None, None);
        (self.pinned, self.drag) = (None, None);
        self.shots.clear();
        self.lens = Spring::at(0.0);
        self.glow.to = 0.0;
        self.peeked.clear();
    }

    /// Other contents from here on. `turn` says which way they come in.
    fn change(&mut self, turn: f32) {
        self.clear();
        self.turn = turn;
        (self.fresh, self.over) = (BEGIN, None);
        (self.pick, self.ending) = (None, None);
        (self.newcomers, self.hunting) = (None, false);
        self.flower = 0.0;
    }
}

/// Its name, what it means, its picture, and one word for it.
fn about_sign(sign: Sign) -> (&'static str, &'static str, char, &'static str) {
    match sign {
        Sign::New => (
            t("جديد من آخر زيارة", "New since your last visit"),
            t("وصلت بعد آخر مرة فتحت المجلد", "Arrived after you last opened it"),
            '\u{e412}',
            t("جديد", "New"),
        ),
        Sign::Poses => (
            t("برنامج متنكّر", "Program in disguise"),
            t("اسمه يوهمك إنه صورة أو مستند", "Its name looks like a document"),
            '\u{e193}',
            t("متنكّر", "Fake"),
        ),
        Sign::Away => (
            t("في السحابة فقط", "Only in the cloud"),
            t("ما تفتح بدون إنترنت", "Needs the internet to open"),
            '\u{e088}',
            t("سحابة", "Cloud"),
        ),
    }
}

/// "+3" for what is new. There can be more than are remembered.
fn sign_count(sign: Sign, many: u64) -> String {
    match sign {
        Sign::New if many >= CAME as u64 => format!("\u{200e}+{}", CAME - 1),
        Sign::New => format!("\u{200e}+{many}"),
        _ => words::number(many),
    }
}

/// Keeps "400 KB" in this order inside an Arabic line.
fn apart(text: &str) -> String {
    format!("\u{200e}{text}")
}

/// The same for what follows the last Arabic letter of a name, as in "منتج 08.jpg".
fn in_order(name: String) -> String {
    let arabic = |c: char| matches!(c, '\u{590}'..='\u{8ff}');
    match name.char_indices().rfind(|(_, c)| arabic(*c)) {
        Some((i, c)) => {
            let (head, tail) = name.split_at(i + c.len_utf8());
            // A dot or a space in between belongs to the Arabic side.
            let word = tail.trim_start_matches(|c: char| !c.is_alphanumeric());
            format!("{head}{}{}", &tail[..tail.len() - word.len()], apart(word))
        }
        None => name,
    }
}

/// "psd" as it is written on a chip.
fn ending(ext: &str) -> String {
    if ext.is_empty() {
        return t("بدون امتداد", "No extension").to_string();
    }
    ext.to_uppercase()
}

/// Moves every share towards what is known now. True while one still moves.
fn share_out(shares: &mut Shares, fact: Option<&Fact>, dt: f32) -> bool {
    let Some(summary) = fact.and_then(|f| f.summary.as_ref()) else {
        return false;
    };
    let part = |i| {
        let kind = summary.kinds.iter().find(|k| k.kind as usize == i);
        kind.map_or(0.0, |k| k.count as f32 / summary.files.max(1) as f32)
    };
    share_to(shares, part, dt)
}

fn share_to(shares: &mut Shares, part: impl Fn(usize) -> f32, dt: f32) -> bool {
    let mut moving = false;
    for (i, share) in shares.iter_mut().enumerate() {
        share.to = part(i);
        if dt >= 1.0 {
            *share = Spring::at(share.to);
        }
        share.step(dt, 12.0, 1.0);
        moving |= share.moving();
    }
    moving
}

/// The picture that stands for a kind.
fn sign(kind: Kind) -> char {
    match kind {
        Kind::Image => '\u{e0f6}',
        Kind::Video => '\u{e0d0}',
        Kind::Audio => '\u{e55a}',
        Kind::Design => '\u{e131}',
        Kind::Document => '\u{e0cc}',
        Kind::Code => '\u{e206}',
        Kind::Archive => '\u{e129}',
        Kind::Program => '\u{e426}',
        Kind::Other => '\u{e4b3}',
    }
}

/// Kind, start and length of every piece of a ring. None is shorter than `least`,
/// so even one file in a thousand can be seen.
fn arcs(shares: &Shares, gap: f32, least: f32) -> Vec<(usize, f32, f32)> {
    let total: f32 = shares.iter().map(|s| s.x.max(0.0)).sum();
    if total < 0.01 {
        return Vec::new();
    }
    let mut pieces: Vec<(usize, f32)> = shares
        .iter()
        .enumerate()
        .filter(|(_, s)| s.x > 0.0005)
        .map(|(kind, s)| {
            // One that comes or goes takes and gives back its place bit by bit.
            let here = if s.to > 0.0 { 2.0 * s.x / s.to } else { s.x * 100.0 };
            (kind, (s.x / total * TAU).max(least * here.min(1.0)))
        })
        .collect();
    if let [(kind, _)] = pieces[..] {
        return vec![(kind, 0.0, TAU)];
    }
    let sum: f32 = pieces.iter().map(|p| p.1).sum();
    let mut from = 0.0;
    for piece in &mut pieces {
        piece.1 *= TAU / sum;
    }
    pieces
        .into_iter()
        .map(|(kind, size)| {
            from += size;
            (kind, from - size + gap / 2.0, (size - gap).max(0.01))
        })
        .collect()
}

/// Rolls a number towards the real one. True while it is still rolling.
fn count_to(count: &mut f64, to: u64, dt: f32) -> bool {
    let to = to as f64;
    let left = to - *count;
    if left.abs() < 0.6 {
        *count = to;
        return false;
    }
    *count += left * (1.0 - (-dt as f64 * 9.0).exp());
    true
}

/// Cuts a name in the middle so its beginning and its extension both stay.
fn fit(name: &str, size: f32, face: Face, room: f32, measure: &mut dyn Measure) -> String {
    let full = measure.width(name, size, face);
    if full <= room {
        return name.into();
    }
    let mut max = (name.chars().count() as f32 * room / full) as usize;
    loop {
        let short = words::short(name, max.max(8));
        if max <= 8 || measure.width(&short, size, face) <= room {
            return short;
        }
        max -= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eyes::{Host, Row};
    use std::{fs, thread::sleep, time::Duration};

    struct Fake;
    impl Measure for Fake {
        fn width(&mut self, text: &str, size: f32, _: Face) -> f32 {
            text.chars().count() as f32 * size * 0.5
        }
    }

    struct Temp(PathBuf);
    impl Temp {
        fn new(name: &str, files: &[&str]) -> Self {
            let root = std::env::temp_dir().join(format!("re-arrange-glass-{name}-{}", std::process::id()));
            for file in files {
                let path = root.join(file);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(path, "x").unwrap();
            }
            Temp(root)
        }

        fn view(&self, folders: &[&str], picked: Option<&str>) -> Option<View> {
            let row = |(i, name): (usize, &&str)| Row {
                name: name.to_string(),
                path: self.0.join(name),
                at: rect(110.0, 200.0 + i as f32 * 30.0, 700.0, 30.0),
                selected: picked == Some(*name),
            };
            Some(View {
                window: 1,
                path: self.0.clone(),
                list: rect(100.0, 200.0, 720.0, 500.0),
                rows: folders.iter().enumerate().map(row).collect(),
                host: Host::Rustyfiles,
                dark: None,
                names: None,
            })
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn scene() -> Scene {
        let ink = Ink {
            r: 0.5,
            g: 0.5,
            b: 0.5,
            a: 1.0,
        };
        let look = Look {
            dark: true,
            surface: ink,
            line: ink,
            ink,
            ink2: ink,
            accent: ink,
            tint: ink,
            hover: ink,
            warn: ink,
            rim: ink,
            front: ink,
            on_front: ink,
            kinds: [ink; 9],
            gold: ink,
            ivory: ink,
            enamel: ink,
            gems: [ink; 9],
            embers: [ink; 9],
        };
        let mut scene = Scene::new(
            Brain::new(crate::visits::Visits::open(None), || ()),
            Album::new(|| ()),
            look,
        );
        scene.window = rect(80.0, 80.0, 1100.0, 800.0);
        scene.room = rect(0.0, 0.0, 2560.0, 1392.0);
        scene
    }

    /// Lets it run until nothing moves. It must always come to rest.
    /// Runs on until nothing moves and nothing new has come for a while. Lists are
    /// read on another thread, which can be slow to start on a busy computer.
    fn settle(scene: &mut Scene) {
        let mut quiet = 0;
        for _ in 0..4000 {
            scene.news();
            scene.tick(0.005);
            // An open panel also waits for the list of what it shows.
            let listed = scene.panel.as_ref().is_none_or(|p| p.inside.is_some());
            quiet = if listed && scene.still() && !scene.brain.busy() {
                quiet + 1
            } else {
                0
            };
            if quiet > 12 {
                return;
            }
            sleep(if quiet > 0 {
                Duration::from_millis(5)
            } else {
                Duration::from_micros(300)
            });
        }
        panic!("it never came to rest");
    }

    fn numbers(scene: &Scene) -> Vec<(&str, u64)> {
        scene
            .badges
            .iter()
            .filter(|b| !b.gone)
            .map(|b| (b.name.as_str(), b.count.round() as u64))
            .collect()
    }

    fn opened(scene: &Scene) -> Option<&Path> {
        scene
            .panel
            .as_ref()
            .filter(|p| !p.closing)
            .and_then(|p| p.trail.last())
            .map(PathBuf::as_path)
    }

    fn press(scene: &mut Scene, item: usize, twice: bool) -> Deed {
        let items = scene.plan(scene.panel.as_ref().unwrap()).items;
        scene.click(items.cx(), items.y + (item as f32 + 0.5) * LINE, twice)
    }

    /// Explorer's date column once lay under the rings.
    #[test]
    fn rings_stay_inside_the_column_of_names() {
        let row = rect(100.0, 200.0, 600.0, 28.0);
        let names = |mirrored| {
            Some(Span {
                left: 100.0,
                right: 360.0,
                mirrored,
            })
        };
        // A short name: the ring stands in the column with the others.
        let spot = place(row, 24.0, 150.0, 60.0, names(false), 1.0);
        assert!(spot.at.x + spot.room <= 356.0 && spot.room >= 64.0 && !spot.over);
        // A longer one leaves less room, never a ring past the column.
        let spot = place(row, 24.0, 200.0, 200.0, names(false), 1.0);
        assert!(spot.at.x >= 100.0 + 24.0 + 200.0 && spot.at.x + spot.room <= 356.0);
        // A name that fills the column: the number still shows, over its end.
        let spot = place(row, 24.0, 250.0, 400.0, names(false), 1.0);
        assert!(spot.over && spot.room < 24.0 && spot.at.x + spot.room <= 356.0);
        assert!(spot.most >= 150.0 && spot.right <= 356.0);
        // Read from the right, the rings line up at the column's left end.
        let spot = place(row, 24.0, 150.0, 60.0, names(true), 1.0);
        assert!(spot.at.x >= 100.0 && spot.at.x + spot.room <= 360.0 - 24.0 - 60.0);
        // Without columns nothing changes.
        assert!(place(row, 24.0, 150.0, 60.0, None, 1.0).room.is_infinite());
    }

    #[test]
    fn a_long_name_keeps_its_number_inside_the_column() {
        let long = "n".repeat(120);
        let file = format!("{long}/a.txt");
        let temp = Temp::new("long", &[file.as_str()]);
        let mut view = temp.view(&[long.as_str()], None).unwrap();
        view.names = Some(Span {
            left: 100.0,
            right: 360.0,
            mirrored: false,
        });
        let mut scene = scene();
        scene.see(Some(view), 0.01, &mut Fake);
        settle(&mut scene);
        let mut ops = Vec::new();
        scene.draw(&mut ops, &mut Fake);
        let number = ops.iter().find_map(|op| match op {
            Op::Text { text, at, size, .. } if text == "1" => Some(at.x + Fake.width(text, *size, Face::Bold)),
            _ => None,
        });
        let end = number.expect("the number is shown");
        assert!(end <= 360.0, "{end}");
    }

    #[test]
    fn a_billion_files_still_fit_beside_the_name() {
        assert_eq!(words::short_number(9_999), "9,999");
        let temp = Temp::new("billion", &["a/x.txt"]);
        // A wide column has room for every digit, a narrow one for the short way.
        for (right, full) in [(600.0, true), (250.0, false)] {
            let mut view = temp.view(&["a"], None).unwrap();
            view.names = Some(Span {
                left: 100.0,
                right,
                mirrored: false,
            });
            let mut scene = scene();
            scene.see(Some(view), 0.01, &mut Fake);
            settle(&mut scene);
            scene.badges[0].count = 1_000_000_000.0;
            let mut ops = Vec::new();
            scene.draw(&mut ops, &mut Fake);
            let shown = ops.iter().find_map(|op| match op {
                Op::Text { text, at, size, .. } if text.starts_with('1') => {
                    Some((text.clone(), at.x + Fake.width(text, *size, Face::Bold)))
                }
                _ => None,
            });
            let (text, end) = shown.unwrap_or_else(|| panic!("no number at {right}"));
            assert_eq!(text == "1,000,000,000", full, "{text}");
            assert!(end <= right, "{text} ends at {end}");
        }
    }

    #[test]
    fn numbers_arrive_and_a_click_opens_the_contents() {
        let temp = Temp::new(
            "open",
            &["صور/1.jpg", "صور/2.jpg", "صور/قديم/3.png", "صور/قديم/4.png", "كود/a.rs"],
        );
        let mut scene = scene();
        let names = ["صور", "كود"];
        // A folder that comes up already selected was not clicked.
        scene.see(temp.view(&names, Some("كود")), 0.0, &mut Fake);
        settle(&mut scene);
        assert_eq!(numbers(&scene), [("صور", 4), ("كود", 1)]);
        assert_eq!(opened(&scene), None);

        scene.see(temp.view(&names, Some("صور")), 0.01, &mut Fake);
        settle(&mut scene);
        assert_eq!(opened(&scene), Some(temp.0.join("صور").as_path()));
        let panel = scene.panel.as_ref().unwrap();
        let inside: Vec<_> = panel
            .inside
            .as_ref()
            .unwrap()
            .items
            .iter()
            .map(|i| i.name.as_str())
            .collect();
        assert_eq!(inside, ["قديم", "1.jpg", "2.jpg"]);
        assert_eq!(panel.count, 4.0);
        assert!(
            panel.at.x >= scene.window.right(),
            "there is room beside the window, so nothing is covered"
        );

        // Into a folder, back out, and a file only opens on the second click.
        press(&mut scene, 0, false);
        settle(&mut scene);
        assert_eq!(opened(&scene), Some(temp.0.join("صور").join("قديم").as_path()));
        assert_eq!(scene.panel.as_ref().unwrap().count, 2.0);
        let back = scene.plan(scene.panel.as_ref().unwrap()).back;
        scene.click(back.cx(), back.cy(), false);
        settle(&mut scene);
        assert_eq!(opened(&scene), Some(temp.0.join("صور").as_path()));
        assert!(matches!(press(&mut scene, 1, false), Deed::None));
        assert!(matches!(press(&mut scene, 1, true), Deed::Open(p) if p.ends_with("1.jpg")));

        // Closed by hand it stays closed while the same folder is still selected.
        let close = scene.plan(scene.panel.as_ref().unwrap()).close;
        scene.click(close.cx(), close.cy(), false);
        scene.see(temp.view(&names, Some("صور")), 0.01, &mut Fake);
        settle(&mut scene);
        assert!(scene.panel.is_none());
    }

    #[test]
    fn everything_leaves_with_the_file_manager() {
        let temp = Temp::new("leave", &["أ/1.txt", "ب/2.txt"]);
        let mut scene = scene();
        scene.see(temp.view(&["أ", "ب"], None), 0.0, &mut Fake);
        settle(&mut scene);
        scene.see(temp.view(&["أ", "ب"], Some("أ")), 0.01, &mut Fake);
        scene.tick(0.05);
        scene.leave();
        settle(&mut scene);
        assert!(scene.empty());
        let mut ops = Vec::new();
        scene.draw(&mut ops, &mut Fake);
        assert!(!ops
            .iter()
            .any(|op| matches!(op, Op::Fill { .. } | Op::Text { .. } | Op::Arc { .. })));
    }

    #[test]
    fn a_folder_that_vanishes_does_no_harm() {
        let temp = Temp::new("vanish", &["موجود/1.txt"]);
        let mut scene = scene();
        scene.see(temp.view(&["موجود", "انحذف"], None), 0.0, &mut Fake);
        scene.see(temp.view(&["موجود", "انحذف"], Some("انحذف")), 0.01, &mut Fake);
        settle(&mut scene);
        assert_eq!(numbers(&scene), [("موجود", 1), ("انحذف", 0)]);
        assert!(scene.panel.as_ref().unwrap().inside.as_ref().unwrap().error);
    }

    #[test]
    fn springs_come_to_rest_where_they_were_sent() {
        for dt in [0.001, 0.005, 0.016, 0.05, 1.0] {
            let mut spring = Spring {
                x: 0.0,
                v: 0.0,
                to: 1.0,
            };
            for _ in 0..(6.0 / dt) as u32 + 1 {
                spring.step(dt, 19.0, 0.6);
                assert!(spring.x > -0.5 && spring.x < 1.5, "{dt}: {}", spring.x);
            }
            assert!(!spring.moving(), "{dt}");
        }
    }

    /// A point on the dial, as part of a full turn from the top.
    fn on_dial(scene: &Scene, turn: f32, r: f32) -> Option<(f32, f32)> {
        let dial = scene.dial(scene.panel.as_ref().unwrap());
        let (sin, cos) = (turn * TAU).sin_cos();
        Some((dial.x + r * sin, dial.y - r * cos))
    }

    #[test]
    fn moving_around_the_dial_shows_every_file() {
        let temp = Temp::new("dial", &["كل/أ/1.txt", "كل/b.rs", "كل/c.rs", "كل/d.rs"]);
        let mut scene = scene();
        scene.see(temp.view(&["كل"], None), 0.0, &mut Fake);
        settle(&mut scene);
        scene.see(temp.view(&["كل"], Some("كل")), 0.01, &mut Fake);
        settle(&mut scene);
        let focus = |scene: &Scene| scene.panel.as_ref().unwrap().focus;
        for (turn, item) in [(0.0, 0), (0.25, 1), (0.5, 2), (0.74, 3), (0.99, 0)] {
            scene.point(on_dial(&scene, turn, 86.0));
            assert_eq!(focus(&scene), Some(item), "at {turn}");
            settle(&mut scene);
        }
        // The needle went on past the top instead of all the way back.
        assert!((scene.panel.as_ref().unwrap().needle.x - TAU).abs() < 0.01);

        // The first lines of the file are there to be drawn.
        scene.point(on_dial(&scene, 0.25, 86.0));
        settle(&mut scene);
        let mut ops = Vec::new();
        scene.draw(&mut ops, &mut Fake);
        assert!(ops
            .iter()
            .any(|op| matches!(op, Op::Text { text, face: Face::Code, .. } if text == "x")));

        // In the middle it stays, one notch of the wheel is one file, and a click goes into a folder.
        scene.point(on_dial(&scene, 0.5, 5.0));
        assert_eq!(focus(&scene), Some(1));
        scene.wheel(1.0);
        assert_eq!(focus(&scene), Some(0));
        scene.wheel(1.0);
        assert_eq!(focus(&scene), Some(3));
        scene.wheel(-1.0);
        assert_eq!(focus(&scene), Some(0));
        let (x, y) = on_dial(&scene, 0.0, 5.0).unwrap();
        scene.click(x, y, false);
        settle(&mut scene);
        assert_eq!(opened(&scene), Some(temp.0.join("كل").join("أ").as_path()));

        // Away from it, the number is back.
        scene.point(Some((0.0, 0.0)));
        settle(&mut scene);
        assert_eq!(focus(&scene), None);
        assert_eq!(scene.panel.as_ref().unwrap().lens.x, 0.0);
    }

    #[test]
    fn a_ring_is_always_full_and_every_kind_can_be_seen() {
        let mut shares = REST;
        assert!(arcs(&shares, 0.1, 0.22).is_empty());
        shares[2] = Spring::at(1.0);
        assert_eq!(arcs(&shares, 0.1, 0.22), [(2, 0.0, TAU)]);
        shares[5] = Spring::at(0.001);
        shares[7] = Spring::at(0.4);
        let pieces = arcs(&shares, 0.1, 0.22);
        assert_eq!(pieces.iter().map(|p| p.0).collect::<Vec<_>>(), [2, 5, 7]);
        assert!(pieces.iter().all(|p| p.2 > 0.09), "{pieces:?}");
        let length: f32 = pieces.iter().map(|p| p.2 + 0.1).sum();
        assert!((length - TAU).abs() < 0.001);
    }

    #[test]
    fn the_embers_drift_for_a_while_and_then_rest() {
        let temp = Temp::new("drift", &["و/a.jpg", "و/b.mp4"]);
        let mut scene = scene();
        scene.see(temp.view(&["و"], None), 0.0, &mut Fake);
        settle(&mut scene);
        scene.see(temp.view(&["و"], Some("و")), 0.01, &mut Fake);
        settle(&mut scene);
        assert!(scene.drifting(), "an open panel lives");
        (0..400).for_each(|_| scene.tick(0.05));
        assert!(!scene.drifting(), "and costs nothing once nobody touches it");
        scene.close();
        assert!(!scene.drifting());
    }

    #[test]
    fn the_dial_does_not_change_its_mind_under_a_resting_pointer() {
        let temp = Temp::new("rest", &["و/a.psd", "و/b.jpg", "و/c.mp4", "و/d.txt", "و/e.rs"]);
        let mut scene = scene();
        scene.see(temp.view(&["و"], None), 0.0, &mut Fake);
        settle(&mut scene);
        scene.see(temp.view(&["و"], Some("و")), 0.01, &mut Fake);
        settle(&mut scene);
        // Everything arrives at once, so many places can be tried.
        scene.calm = true;
        let arrive = |scene: &mut Scene| (0..4).for_each(|_| scene.tick(1.0));
        let mut kinds = 0;
        for before in [130.0, 5.0, 300.0] {
            for r in (50..150).step_by(2) {
                scene.point(on_dial(&scene, 0.3, before));
                arrive(&mut scene);
                let at = on_dial(&scene, 0.3, r as f32).unwrap();
                scene.point(Some(at));
                let first = scene.panel.as_ref().unwrap().over;
                arrive(&mut scene);
                assert_eq!(first, Some(scene.spot(at.0, at.1)), "at {r} coming from {before}");
                kinds += matches!(first, Some(Spot::Kind(_))) as u32;
            }
        }
        assert!(kinds > 20, "the ring can be pointed at");
    }

    #[test]
    fn a_click_keeps_a_file_and_its_buttons_act() {
        let temp = Temp::new("keep", &["ح/a.txt", "ح/b.txt", "ح/c.txt"]);
        let mut scene = scene();
        scene.see(temp.view(&["ح"], None), 0.0, &mut Fake);
        settle(&mut scene);
        scene.see(temp.view(&["ح"], Some("ح")), 0.01, &mut Fake);
        settle(&mut scene);
        let focus = |scene: &Scene| scene.panel.as_ref().unwrap().focus;
        let items = scene.plan(scene.panel.as_ref().unwrap()).items;
        let row = |i: usize| (items.cx(), items.y + (i as f32 + 0.5) * LINE);
        let edge = (items.x + 4.0, scene.panel.as_ref().unwrap().at.y + 60.0);

        // Pointed at it is only shown, clicked it stays, clicked again it is let go.
        scene.point(Some(row(1)));
        assert_eq!(focus(&scene), Some(1));
        scene.point(Some(edge));
        assert_eq!(focus(&scene), None);
        for kept in [Some(1), None] {
            scene.point(Some(row(1)));
            assert!(matches!(press(&mut scene, 1, false), Deed::None));
            scene.point(Some(edge));
            settle(&mut scene);
            assert_eq!(focus(&scene), kept);
        }

        scene.point(Some(row(2)));
        settle(&mut scene);
        let file = temp.0.join("ح").join("c.txt");
        let panel = scene.panel.as_ref().unwrap();
        let (go, find) = scene.buttons(panel, &scene.plan(panel), 2).unwrap();
        assert!(matches!(scene.click(go.cx(), go.cy(), false), Deed::Open(p) if p == file));
        assert!(matches!(scene.click(find.cx(), find.cy(), false), Deed::Show(p) if p == file));
        assert!(matches!(press(&mut scene, 2, true), Deed::Open(p) if p == file));
    }

    #[test]
    fn rows_follow_the_wheel_and_the_bar() {
        let names: Vec<String> = (0..60).map(|i| format!("ك/{i:02}.txt")).collect();
        let temp = Temp::new("wheel", &names.iter().map(String::as_str).collect::<Vec<_>>());
        let mut scene = scene();
        scene.see(temp.view(&["ك"], None), 0.0, &mut Fake);
        settle(&mut scene);
        scene.see(temp.view(&["ك"], Some("ك")), 0.01, &mut Fake);
        settle(&mut scene);
        let to = |scene: &Scene| scene.panel.as_ref().unwrap().scroll.to;
        let plan = |scene: &Scene| scene.plan(scene.panel.as_ref().unwrap());
        let all = plan(&scene).more.unwrap();
        scene.click(all.cx(), all.cy(), false);
        settle(&mut scene);
        let items = plan(&scene).items;
        scene.point(Some((items.cx(), items.cy())));
        scene.wheel(-1.0);
        assert_eq!(to(&scene), 3.0 * LINE);
        // A touchpad sends a notch in many parts.
        for _ in 0..10 {
            scene.wheel(-0.1);
        }
        assert!((to(&scene) - 6.0 * LINE).abs() < 0.01);
        settle(&mut scene);
        // Another row has come under the pointer that did not move.
        scene.wheel(500.0);
        settle(&mut scene);
        assert_eq!(to(&scene), 0.0);

        // On the dial, parts of a notch wait until there is a whole one.
        scene.point(on_dial(&scene, 0.0, 86.0));
        for _ in 0..3 {
            scene.wheel(-0.3);
            assert_eq!(scene.panel.as_ref().unwrap().focus, Some(0));
        }
        scene.wheel(-0.3);
        assert_eq!(scene.panel.as_ref().unwrap().focus, Some(1));

        // The bar is pulled to the end and let go.
        let panel = scene.panel.as_ref().unwrap();
        let bar = scene.bar(panel, &scene.plan(panel)).unwrap();
        let most = scene.most(panel);
        scene.point(Some((bar.cx(), bar.cy())));
        assert!(matches!(scene.click(bar.cx(), bar.cy(), false), Deed::Drag));
        scene.point(Some((bar.cx() + 80.0, items.bottom() + 200.0)));
        assert!((to(&scene) - most).abs() < 0.5);
        scene.let_go();
        scene.point(Some((items.cx(), items.cy())));
        assert!((to(&scene) - most).abs() < 0.5, "it is not pulled any more");
    }

    /// The middle of the card of a kind, or of one of the endings below the cards.
    fn card(scene: &Scene, kind: Kind) -> (f32, f32) {
        let plan = scene.plan(scene.panel.as_ref().unwrap());
        let Some((_, at)) = plan.cards.iter().find(|c| c.0.kind == kind) else {
            let fact = scene.facts(scene.panel.as_ref().unwrap());
            let fact = fact.map(|f| (f.done, f.totals, f.summary.map(|s| s.kinds.len())));
            panic!("no card for {kind:?}: {fact:?}, busy {}", scene.brain.busy());
        };
        (at.cx(), at.cy())
    }

    fn names(scene: &Scene) -> Vec<&str> {
        let inside = scene.panel.as_ref().unwrap().inside.as_ref().unwrap();
        inside.items.iter().map(|i| i.name.as_str()).collect()
    }

    #[test]
    fn the_three_heaviest_come_first_and_the_rest_on_request() {
        let temp = Temp::new("heavy", &["ث/a.txt", "ث/b.txt", "ث/c.txt", "ث/d.txt", "ث/داخل/e.txt"]);
        for (name, bytes) in [("b.txt", 900), ("d.txt", 500), ("c.txt", 100)] {
            fs::write(temp.0.join("ث").join(name), vec![b'x'; bytes]).unwrap();
        }
        let mut scene = scene();
        scene.see(temp.view(&["ث"], None), 0.0, &mut Fake);
        settle(&mut scene);
        scene.see(temp.view(&["ث"], Some("ث")), 0.01, &mut Fake);
        settle(&mut scene);
        let rows = |scene: &Scene| {
            let panel = scene.panel.as_ref().unwrap();
            let items = &panel.inside.as_ref().unwrap().items;
            (0..panel.rows())
                .map(|row| items[panel.item_at(row).unwrap()].name.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(rows(&scene), ["b.txt", "d.txt", "c.txt"]);

        let all = scene.plan(scene.panel.as_ref().unwrap()).more.unwrap();
        scene.click(all.cx(), all.cy(), false);
        settle(&mut scene);
        assert_eq!(rows(&scene), ["داخل", "a.txt", "b.txt", "c.txt", "d.txt"]);
        let all = scene.plan(scene.panel.as_ref().unwrap()).more.unwrap();
        scene.click(all.cx(), all.cy(), false);
        settle(&mut scene);
        assert_eq!(rows(&scene).len(), 3);
    }

    #[test]
    fn choosing_a_kind_shows_all_of_its_files_and_their_endings() {
        let temp = Temp::new(
            "kinds",
            &["م/a.psd", "م/b.jpg", "م/داخل/c.psd", "م/داخل/عميق/d.ai", "م/n.txt"],
        );
        fs::write(temp.0.join("م/داخل/عميق/d.ai"), "much more").unwrap();
        let mut scene = scene();
        scene.see(temp.view(&["م"], None), 0.0, &mut Fake);
        settle(&mut scene);
        scene.see(temp.view(&["م"], Some("م")), 0.01, &mut Fake);
        settle(&mut scene);
        assert_eq!(names(&scene), ["داخل", "a.psd", "b.jpg", "n.txt"]);

        // Under the pointer it is only spoken of.
        let at = card(&scene, Kind::Design);
        scene.point(Some(at));
        settle(&mut scene);
        assert_eq!(scene.panel.as_ref().unwrap().count, 3.0);
        assert_eq!(names(&scene).len(), 4);

        // Chosen, its files come from every folder below, largest first, and its piece swells.
        scene.click(at.0, at.1, false);
        settle(&mut scene);
        assert_eq!(names(&scene), ["d.ai", "a.psd", "c.psd"]);
        let panel = scene.panel.as_ref().unwrap();
        assert_eq!(arcs(&panel.shares, 0.1, PIECE).len(), 3, "the others stay beside it");
        assert_eq!(panel.chosen[Kind::Design as usize].x, 1.0);
        let chips = scene.endings(panel, &scene.plan(panel));
        let exts: Vec<_> = scene.exts(panel).iter().map(|e| (e.ext.clone(), e.count)).collect();
        assert_eq!(exts, [("psd".to_string(), 2), ("ai".to_string(), 1)]);

        // One ending of it, and all of it again.
        let (x, y) = (chips[0].1.cx(), chips[0].1.cy());
        scene.click(x, y, false);
        settle(&mut scene);
        assert_eq!(names(&scene), ["a.psd", "c.psd"]);
        assert_eq!(scene.panel.as_ref().unwrap().count, 2.0);
        scene.click(x, y, false);
        settle(&mut scene);
        assert_eq!(names(&scene).len(), 3);

        // The way back first leads out of the kind, not out of the folder.
        let back = scene.plan(scene.panel.as_ref().unwrap()).back;
        scene.click(back.cx(), back.cy(), false);
        scene.point(None);
        settle(&mut scene);
        assert_eq!(names(&scene).len(), 4);
        assert_eq!(scene.panel.as_ref().unwrap().count, 5.0);
        assert!(scene.panel.as_ref().unwrap().chips.x < 0.1);

        // A piece of the ring is as good as its card.
        let design = arcs(&scene.panel.as_ref().unwrap().shares, 0.0, PIECE)
            .into_iter()
            .find(|a| a.0 == Kind::Design as usize)
            .unwrap();
        let (x, y) = on_dial(&scene, (design.1 + design.2 / 2.0) / TAU, RING).unwrap();
        scene.click(x, y, false);
        settle(&mut scene);
        assert_eq!(scene.panel.as_ref().unwrap().pick, Some(Pick::Kind(Kind::Design)));
    }

    #[test]
    fn a_folder_tells_what_is_new_and_what_poses() {
        let temp = Temp::new("signs", &["م/قديم.txt"]);
        sleep(Duration::from_millis(30));
        let mut scene = scene();
        sleep(Duration::from_millis(30));
        fs::create_dir_all(temp.0.join("م/داخل")).unwrap();
        fs::write(temp.0.join("م/داخل/صورة.jpg.exe"), "x").unwrap();
        sleep(Duration::from_millis(30));
        fs::write(temp.0.join("م/جديد.psd"), "x").unwrap();
        scene.see(temp.view(&["م"], None), 0.0, &mut Fake);
        settle(&mut scene);
        let words = |scene: &mut Scene| {
            let mut ops = Vec::new();
            scene.draw(&mut ops, &mut Fake);
            let text = |op: Op| match op {
                Op::Text { text, .. } => Some(text),
                _ => None,
            };
            ops.into_iter().filter_map(text).collect::<Vec<_>>()
        };
        let first = words(&mut scene);
        assert!(first.contains(&"\u{200e}+2".to_string()), "{first:?}");

        scene.see(temp.view(&["م"], Some("م")), 0.01, &mut Fake);
        settle(&mut scene);
        let strips = |scene: &Scene| scene.plan(scene.panel.as_ref().unwrap()).strips;
        let told: Vec<_> = strips(&scene).iter().map(|s| (s.0, s.1)).collect();
        assert_eq!(told, [(Sign::New, 2), (Sign::Poses, 1)]);

        // Each shows its own files, from every folder below, and lets go of them again.
        let press = |scene: &mut Scene, i: usize| {
            let at = strips(scene)[i].2;
            scene.click(at.cx(), at.cy(), false);
            settle(scene);
        };
        press(&mut scene, 0);
        assert_eq!(names(&scene), ["جديد.psd", "صورة.jpg.exe"], "the latest first");
        assert_eq!(scene.panel.as_ref().unwrap().count, 2.0);
        press(&mut scene, 1);
        assert_eq!(names(&scene), ["صورة.jpg.exe"]);
        press(&mut scene, 1);
        assert_eq!(names(&scene).len(), 3);
        scene.close();
        settle(&mut scene);

        // Opened and left again, nothing in it is new any more. The disguise stays.
        let inside = View {
            path: temp.0.join("م"),
            rows: Vec::new(),
            ..temp.view(&["م"], None).unwrap()
        };
        scene.see(Some(inside), 0.01, &mut Fake);
        settle(&mut scene);
        scene.see(temp.view(&["م"], None), 0.01, &mut Fake);
        settle(&mut scene);
        let after = words(&mut scene);
        assert!(!after.iter().any(|w| w.contains('+')), "{after:?}");
        assert!(after.contains(&about_sign(Sign::Poses).2.to_string()));
    }

    #[test]
    fn it_stays_open_until_something_else_is_chosen() {
        let temp = Temp::new("stay", &["a/1.txt", "b/2.txt"]);
        let a = temp.0.join("a");
        let mut scene = scene();
        // It came up selected, which is no click. Clicking it then still opens it.
        scene.see(temp.view(&["a", "b"], Some("a")), 0.0, &mut Fake);
        settle(&mut scene);
        assert_eq!(opened(&scene), None);
        scene.tap(300.0, 215.0);
        assert_eq!(opened(&scene), Some(a.as_path()));
        settle(&mut scene);

        // Clicking anywhere in the panel leaves it open.
        let at = scene.panel.as_ref().unwrap().at;
        for (x, y) in [(0.5, 0.25), (0.5, 0.5), (0.1, 0.4), (0.5, 0.7), (0.9, 0.95)] {
            scene.click(at.x + at.w * x, at.y + at.h * y, false);
            settle(&mut scene);
            assert_eq!(opened(&scene), Some(a.as_path()), "after a click at {x}, {y}");
        }

        // Neither does scrolling the folder out of sight and back, or clicking it again.
        scene.see(temp.view(&["b"], None), 0.01, &mut Fake);
        assert_eq!(opened(&scene), Some(a.as_path()));
        scene.see(temp.view(&["a", "b"], Some("a")), 0.01, &mut Fake);
        scene.tap(300.0, 215.0);
        settle(&mut scene);
        assert_eq!(opened(&scene), Some(a.as_path()));
        assert!(scene.panel.as_ref().unwrap().age > 0.5, "it is still the same one");

        // Closed by hand, the next click brings it back.
        scene.close();
        settle(&mut scene);
        assert_eq!(opened(&scene), None);
        scene.tap(300.0, 215.0);
        assert_eq!(opened(&scene), Some(a.as_path()));

        // A click that arrives before its selection is seen counts as well.
        scene.tap(300.0, 245.0);
        assert_eq!(opened(&scene), Some(a.as_path()));
        scene.see(temp.view(&["a", "b"], Some("b")), 0.01, &mut Fake);
        assert_eq!(opened(&scene), Some(temp.0.join("b").as_path()));

        // Letting go of it closes it.
        scene.see(temp.view(&["a", "b"], None), 0.01, &mut Fake);
        assert_eq!(opened(&scene), None);
    }

    #[test]
    fn it_never_opens_under_the_pointer() {
        let mut scene = scene();
        scene.window = scene.room;
        for x in [100.0, 1200.0, 2300.0, 2500.0] {
            scene.pointer = Some((x, 400.0));
            let at = scene.panel_place(rect(400.0, 390.0, 12.0, 12.0));
            assert!(!at.has(x, 400.0), "{at:?} covers {x}");
            assert!(at.x >= scene.room.x && at.right() <= scene.room.right(), "{at:?}");
        }
    }

    #[test]
    fn endings_stay_readable_after_arabic() {
        assert_eq!(in_order("منتج 08.jpg".into()), "منتج \u{200e}08.jpg");
        assert_eq!(in_order("report 2.pdf".into()), "report 2.pdf");
        assert_eq!(in_order("برنامج.msi".into()), "برنامج.\u{200e}msi");
    }

    #[test]
    fn resting_on_a_folder_names_its_kinds() {
        let temp = Temp::new("tell", &["a/1.jpg", "a/2.jpg", "a/3.mp4"]);
        let mut scene = scene();
        scene.see(temp.view(&["a"], None), 0.0, &mut Fake);
        settle(&mut scene);
        let said = |scene: &mut Scene| {
            let mut ops = Vec::new();
            scene.draw(&mut ops, &mut Fake);
            let text = |op: &Op| match op {
                Op::Text { text, ink, .. } if ink.a > 0.01 => Some(text.clone()),
                _ => None,
            };
            ops.iter().filter_map(text).collect::<Vec<_>>()
        };
        scene.point(Some((300.0, 215.0)));
        scene.tick(0.05);
        assert_eq!(said(&mut scene), ["3"], "passing by stays quiet");
        settle(&mut scene);
        assert_eq!(said(&mut scene).len(), 3);
        assert!(said(&mut scene).iter().any(|t| t.ends_with(" 2")));
        scene.point(Some((300.0, 600.0)));
        settle(&mut scene);
        assert_eq!(said(&mut scene), ["3"]);
    }
}
