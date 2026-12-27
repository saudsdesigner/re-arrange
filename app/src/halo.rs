//! The halo: a ring of embers around the count of a folder's files, one arc for
//! every kind, as long as the space it takes. The embers drift, lean out under
//! the pointer and find their new places whenever what is asked about changes.
//! Chosen, a kind closes the ring and its heaviest files lie on it as beads.

use std::{cell::RefCell, collections::HashMap};
use std::{f32::consts::TAU, path::PathBuf};

use iced::{
    advanced::{graphics::text::Paragraph, text as core, text::Paragraph as _},
    alignment, mouse,
    widget::{
        canvas::{self, path::Builder, Action, Event, Frame, Geometry, Path, Stroke},
        text,
    },
    Color, Element, Point, Rectangle, Renderer, Size, Theme,
};
use re_arrange_core::{deep::Ages, KINDS};

use crate::{
    style::{hex, mix, BOLD, FONT, P},
    view::OLD,
    words::{self, t},
    Message,
};

pub const EMBERS: usize = 760;
/// Twelve o'clock: the ring is read clockwise from there.
const TOP: f32 = -TAU / 4.0;
/// The room between two arcs.
const GAP: f32 = 0.07;
/// The shortest an arc gets, so that one program among a thousand photos is seen.
const LEAST: f32 = 0.085;
/// How long the embers take to find their places after a change.
const SETTLE: f32 = 0.75;
/// How far from the middle an ember can be, in radii of the ring.
const REACH: f32 = 1.4;
/// The colour of those left alone for over a year.
const ASH: Color = hex(0xb9a7b0);
/// How wide a line of words comes out. Shaping words is dear and a moving ring
/// asks for the same ones at every frame, so each answer is kept.
pub fn width(words: &str, size: f32, bold: bool) -> f32 {
    thread_local! {
        static KNOWN: RefCell<HashMap<(u32, bool), HashMap<String, f32>>> = RefCell::default();
    }
    let kind = (size.to_bits(), bold);
    if let Some(wide) = KNOWN.with_borrow(|known| known.get(&kind)?.get(words).copied()) {
        return wide;
    }
    let wide = shaped(words, size, bold);
    KNOWN.with_borrow_mut(|known| {
        // Counting numbers leave many behind; none of them is worth holding long.
        if known.values().map(HashMap::len).sum::<usize>() > 2000 {
            known.clear();
        }
        known.entry(kind).or_default().insert(words.to_owned(), wide);
    });
    wide
}

fn shaped(words: &str, size: f32, bold: bool) -> f32 {
    Paragraph::with_text(core::Text {
        content: words,
        bounds: Size::INFINITE,
        size: size.into(),
        line_height: Default::default(),
        font: if bold { BOLD } else { FONT },
        align_x: text::Alignment::Default,
        align_y: alignment::Vertical::Top,
        shaping: text::Shaping::Advanced,
        wrapping: text::Wrapping::None,
    })
    .min_width()
}

/// The colour of the ring while there is nothing to tell of yet.
const IDLE: Color = hex(0xff8f55);

/// What the pointer is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spot {
    Kind(usize),
    Bead(usize),
    Centre,
}

/// The arc of one kind.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arc {
    pub kind: usize,
    pub from: f32,
    pub sweep: f32,
    share: f32,
    /// How much of it was changed in the ages that are asked for.
    kept: f32,
    /// Files and bytes of it, in those ages.
    pub files: u64,
    pub size: u64,
}

impl Arc {
    fn middle(&self) -> f32 {
        self.from + self.sweep / 2.0
    }
}

/// One of the heaviest files of the chosen kind.
#[derive(Clone, Debug, PartialEq)]
pub struct Bead {
    pub name: String,
    pub size: u64,
    /// The folder it lies in, seen from the one looked at.
    pub place: String,
    pub path: PathBuf,
}

/// What the halo is asked to show.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scene {
    pub arcs: Vec<Arc>,
    pub chosen: Option<usize>,
    /// Those of over a year leave the ring for one of their own.
    pub old: bool,
    pub picking: bool,
    pub beads: Vec<Bead>,
    pub files: u64,
    pub size: u64,
}

impl Scene {
    pub fn new(ages: &Ages, picked: u8, chosen: Option<usize>, beads: Vec<Bead>) -> Scene {
        let asked = |age: usize| picked == 0 || picked & (1 << age) != 0;
        let mut all: Vec<(usize, u64, u64, u64, u64)> = (0..KINDS.len())
            .map(|kind| {
                let mut sum = (kind, 0, 0, 0, 0);
                for (age, kinds) in ages.iter().enumerate() {
                    let (files, size) = kinds[kind];
                    sum.1 += files;
                    sum.2 += size;
                    if asked(age) {
                        sum.3 += files;
                        sum.4 += size;
                    }
                }
                sum
            })
            .filter(|sum| sum.1 > 0)
            .collect();
        all.sort_by_key(|sum| std::cmp::Reverse((sum.2, sum.1)));

        // By the space they take; by their number where all of them are empty.
        let bytes: u64 = all.iter().map(|sum| sum.2).sum();
        let files: u64 = all.iter().map(|sum| sum.1).sum();
        let part = |sum: &(usize, u64, u64, u64, u64)| {
            let part = if bytes > 0 {
                sum.2 as f64 / bytes as f64
            } else {
                sum.1 as f64 / files.max(1) as f64
            };
            (part as f32).max(LEAST)
        };
        let whole: f32 = all.iter().map(part).sum();
        let gap = if all.len() > 1 { GAP } else { 0.0 };
        let mut at = TOP;
        let arcs = all
            .iter()
            .map(|sum| {
                let share = part(sum) / whole;
                let kept = if picked == 0 {
                    1.0
                } else if sum.2 > 0 {
                    sum.4 as f32 / sum.2 as f32
                } else {
                    sum.3 as f32 / sum.1 as f32
                };
                let arc = Arc {
                    kind: sum.0,
                    from: at + gap / 2.0,
                    sweep: share * TAU - gap,
                    share,
                    kept,
                    files: sum.3,
                    size: sum.4,
                };
                at += share * TAU;
                arc
            })
            .collect();
        Scene {
            arcs,
            chosen,
            old: picked == OLD,
            picking: picked != 0,
            beads,
            files: all.iter().map(|sum| sum.3).sum(),
            size: all.iter().map(|sum| sum.4).sum(),
        }
    }

    pub fn arc(&self, kind: usize) -> Option<&Arc> {
        self.arcs.iter().find(|arc| arc.kind == kind)
    }

    /// The kind the middle speaks of.
    fn told(&self, over: Option<Spot>) -> Option<&Arc> {
        let kind = match (self.chosen, over) {
            (Some(kind), _) => Some(kind),
            (None, Some(Spot::Kind(kind))) => Some(kind),
            _ => None,
        };
        kind.and_then(|kind| self.arc(kind))
    }
}

#[derive(Clone, Copy)]
struct Ember {
    /// Its place among all of them, which decides the kind it stands for.
    place: f32,
    start: f32,
    across: f32,
    weight: f32,
    phase: f32,
    speed: f32,
    /// How quickly it follows.
    lag: f32,
    /// Which of them leave first when only some ages are asked for.
    rank: f32,
    /// Where it was along its arc, to see it come round.
    along: f32,
    x: f32,
    y: f32,
    light: f32,
    wide: f32,
    color: Color,
}

pub struct Halo {
    embers: Vec<Ember>,
    pub scene: Scene,
    pub over: Option<Spot>,
    time: f32,
    since: f32,
    /// How far each kind leans out, from 0 to 1.
    hot: [f32; KINDS.len()],
    /// The number in the middle, running to where it belongs.
    count: f64,
    /// Its picture, kept while nothing in it moves: a picture painted again, even
    /// the same one, has its whole place on the screen repainted.
    kept: canvas::Cache,
    still: bool,
}

impl Default for Halo {
    fn default() -> Self {
        // The same embers every time, from a small generator of numbers.
        let mut seed: u64 = 11;
        let mut chance = move || {
            seed = seed * 16_807 % 2_147_483_647;
            seed as f32 / 2_147_483_647.0
        };
        let embers = (0..EMBERS)
            .map(|i| Ember {
                place: (i as f32 + 0.5) / EMBERS as f32,
                start: chance(),
                across: (chance() + chance() + chance() - 1.5) / 1.5,
                weight: chance(),
                phase: chance() * TAU,
                speed: 0.006 + chance() * 0.012,
                lag: 0.07 + chance() * 0.2,
                rank: chance(),
                along: 0.0,
                x: 0.0,
                y: 0.0,
                light: 0.0,
                wide: 0.0,
                color: IDLE,
            })
            .collect();
        Halo {
            embers,
            scene: Scene::default(),
            over: None,
            time: 0.0,
            since: 0.0,
            hot: [0.0; KINDS.len()],
            count: 0.0,
            kept: canvas::Cache::default(),
            still: false,
        }
    }
}

impl Halo {
    /// Something in it may look different now.
    pub fn changed(&mut self) {
        self.still = false;
        self.kept.clear();
    }

    /// Nothing in it moves for now.
    pub fn keep(&mut self) {
        self.still = true;
    }

    pub fn aim(&mut self, scene: Scene, over: Option<Spot>) {
        if self.scene != scene || self.over != over {
            self.changed();
            self.since = 0.0;
            self.scene = scene;
            self.over = over;
        }
    }

    /// True while the embers are still on their way.
    pub fn settling(&self) -> bool {
        self.since < SETTLE
    }

    /// Everything in its place at once, for those who asked for no motion.
    pub fn land(&mut self) {
        self.advance(0.0, 1.0);
        self.since = SETTLE;
    }

    pub fn step(&mut self, dt: f32) {
        self.changed();
        self.time += dt;
        self.since += dt;
        self.advance(dt, 0.0);
    }

    fn goal(&self) -> u64 {
        self.scene.told(self.over).map_or(self.scene.files, |arc| arc.files)
    }

    /// `jump` of 1 puts everything where it is going.
    fn advance(&mut self, dt: f32, jump: f32) {
        let ease = |time: f32| {
            if jump >= 1.0 {
                1.0
            } else {
                1.0 - (-dt / time).exp()
            }
        };
        let goal = self.goal() as f64;
        self.count += (goal - self.count) * ease(0.06) as f64;
        if (goal - self.count).abs() < 0.6 {
            self.count = goal;
        }
        for (kind, hot) in self.hot.iter_mut().enumerate() {
            let on = self.scene.chosen.is_none() && self.over == Some(Spot::Kind(kind));
            *hot += (on as u8 as f32 - *hot) * ease(0.075);
        }

        let scene = &self.scene;
        let pointed = match self.over {
            Some(Spot::Kind(kind)) if scene.chosen.is_none() => Some(kind),
            _ => None,
        };
        let time = self.time;
        let (mut arc, mut passed) = (0, 0.0);
        for ember in &mut self.embers {
            while arc + 1 < scene.arcs.len() && ember.place > passed + scene.arcs[arc].share {
                passed += scene.arcs[arc].share;
                arc += 1;
            }
            let along = (ember.start + time * ember.speed).fract();
            let came_round = along < ember.along;
            ember.along = along;
            // Faint at both ends of its arc, so that it can start over unseen.
            let ends = (along.min(1.0 - along) * 9.0).min(1.0);
            let breath = (time * 0.9 + ember.phase).sin() * 0.014;
            let mut far = 1.0 + ember.across * 0.16 + breath;
            let mut light = 0.34 + ember.weight * 0.5;
            let mut wide = (5.0 + ember.weight.powi(3) * 19.0) / 215.0;

            let (turn, color) = match scene.arcs.get(arc) {
                None => {
                    light = 0.2;
                    (TAU * ember.place + time * ember.speed * 4.0, IDLE)
                }
                Some(here) => {
                    let mut turn = here.from + along * here.sweep;
                    let mut color = Color::WHITE;
                    light *= ends;
                    let hot = self.hot[here.kind];
                    far += hot * 0.065;
                    light *= 1.0 + hot * 0.55;
                    wide *= 1.0 + hot * 0.18;
                    if pointed.is_some_and(|kind| kind != here.kind) {
                        light *= 0.42;
                    }
                    match scene.chosen {
                        Some(kind) if kind == here.kind => {
                            turn = TOP + ((ember.place - passed) / here.share + time * ember.speed * 0.5) * TAU;
                            far = 1.0 + ember.across * 0.074;
                            light = 0.2 + ember.weight * 0.34;
                            wide *= 0.8;
                        }
                        Some(_) => {
                            far = 1.9 + ember.weight * 0.4;
                            light = 0.0;
                        }
                        None if scene.old && ember.rank < here.kept => {
                            far = 1.27 + ember.across * 0.04;
                            color = ASH;
                            light = 0.55 * ends;
                            wide *= 0.82;
                        }
                        None if scene.old => light *= 0.24,
                        None if scene.picking && ember.rank >= here.kept => light *= 0.14,
                        None => {}
                    }
                    (turn, color)
                }
            };
            // White stands for the colour of its kind, which the drawing knows.
            let color = match scene.arcs.get(arc) {
                Some(here) if color == Color::WHITE => Color {
                    r: here.kind as f32,
                    g: 0.0,
                    b: 0.0,
                    a: 0.0,
                },
                _ => color,
            };
            let (x, y) = (turn.cos() * far, turn.sin() * far);
            let near = ease(ember.lag * 0.65);
            if came_round && self.since >= SETTLE {
                (ember.x, ember.y, ember.light) = (x, y, 0.0);
            } else {
                ember.x += (x - ember.x) * near;
                ember.y += (y - ember.y) * near;
                ember.light += (light - ember.light) * near;
            }
            ember.wide = wide;
            ember.color = color;
        }
    }
}

/// Where everything stands in a place of this size.
#[derive(Clone, Copy)]
pub struct Layout {
    pub centre: Point,
    pub radius: f32,
}

impl Layout {
    pub fn new(width: f32, height: f32) -> Layout {
        // The names stand beside the ring, and need their room on all sides.
        let radius = ((width / 2.0 - 74.0) / 1.55).min((height / 2.0 - 22.0) / 1.36);
        Layout {
            centre: Point::new(width / 2.0, height / 2.0),
            radius: radius.clamp(60.0, 210.0),
        }
    }

    /// A shape that moves with the embers. Each claims the same box, so that
    /// the renderer repaints the ring once, and not once for every few shapes.
    fn shape(&self, draw: impl FnOnce(&mut Builder)) -> Path {
        Path::new(|path| {
            for corner in [-REACH, REACH] {
                let at = Point::new(
                    self.centre.x + corner * self.radius,
                    self.centre.y + corner * self.radius,
                );
                path.move_to(at);
                path.line_to(at);
            }
            draw(path);
        })
    }

    fn at(&self, turn: f32, wide: f32, tall: f32) -> Point {
        Point::new(self.centre.x + turn.cos() * wide, self.centre.y + turn.sin() * tall)
    }

    /// The names of the kinds, moved apart where their arcs are short and close.
    pub fn names(&self, scene: &Scene) -> Vec<(usize, Point)> {
        // Beside a small ring they keep their own distance, clear of the embers.
        let mut wide = (self.radius * 1.55).max(self.radius + 80.0);
        let mut tall = (self.radius * 1.36).max(self.radius + 30.0);
        // The ring of the old ones lies further out, and they step aside for it.
        if scene.old {
            wide *= 1.1;
            tall *= 1.08;
        }
        let mut names: Vec<(usize, Point)> = scene
            .arcs
            .iter()
            .filter(|arc| arc.files > 0)
            .map(|arc| (arc.kind, self.at(arc.middle(), wide, tall)))
            .collect();
        for right in [false, true] {
            let mut side: Vec<usize> = (0..names.len())
                .filter(|i| (names[*i].1.x >= self.centre.x) == right)
                .collect();
            side.sort_by(|a, b| names[*a].1.y.total_cmp(&names[*b].1.y));
            for pair in 1..side.len() {
                let (above, below) = (names[side[pair - 1]].1, side[pair]);
                if names[below].1.y - above.y < 38.0 && (names[below].1.x - above.x).abs() < 110.0 {
                    names[below].1.y = above.y + 38.0;
                }
            }
        }
        // None of them is cut by an edge of its place.
        for (_, at) in &mut names {
            at.x = at.x.clamp(62.0, (2.0 * self.centre.x - 62.0).max(62.0));
            at.y = at.y.clamp(20.0, (2.0 * self.centre.y - 20.0).max(20.0));
        }
        names
    }

    pub fn bead(&self, i: usize, of: usize) -> (f32, Point) {
        let turn = TOP + i as f32 / of.max(1) as f32 * TAU;
        (turn, self.at(turn, self.radius, self.radius))
    }

    fn bead_size(&self, scene: &Scene, i: usize) -> f32 {
        let most = scene.beads.first().map_or(1, |bead| bead.size.max(1)) as f32;
        let own = scene.beads[i].size as f32;
        (8.0 + 16.0 * (own / most).sqrt()) * (self.radius / 215.0).clamp(0.6, 1.1)
    }

    pub fn under(&self, scene: &Scene, at: Point) -> Option<Spot> {
        let (dx, dy) = (at.x - self.centre.x, at.y - self.centre.y);
        let far = (dx * dx + dy * dy).sqrt();
        if scene.chosen.is_some() {
            let bead = (0..scene.beads.len()).find(|&i| {
                let (_, middle) = self.bead(i, scene.beads.len());
                middle.distance(at) < self.bead_size(scene, i) + 10.0
            });
            return bead
                .map(Spot::Bead)
                .or_else(|| (far < self.radius * 0.62).then_some(Spot::Centre));
        }
        let named = self
            .names(scene)
            .into_iter()
            .find(|(_, place)| (at.x - place.x).abs() < 62.0 && (at.y - place.y).abs() < 20.0);
        if let Some((kind, _)) = named {
            return Some(Spot::Kind(kind));
        }
        if far < self.radius * 0.72 || far > self.radius * 1.22 {
            return None;
        }
        let turn = (dy.atan2(dx) - TOP).rem_euclid(TAU);
        scene
            .arcs
            .iter()
            .filter(|arc| arc.files > 0)
            .find(|arc| {
                let from = arc.from - GAP / 2.0 - TOP;
                turn >= from && turn < from + arc.share * TAU
            })
            .map(|arc| Spot::Kind(arc.kind))
    }
}

pub struct Ring<'a> {
    pub halo: &'a Halo,
    pub p: P,
}

impl<'a> Ring<'a> {
    pub fn view(self) -> Element<'a, Message> {
        canvas::Canvas::new(self).width(iced::Fill).height(iced::Fill).into()
    }

    fn color(&self, ember: Color) -> Color {
        // See `advance`: a see-through colour carries the number of a kind.
        if ember.a == 0.0 {
            self.p.kinds[ember.r as usize]
        } else {
            ember
        }
    }

    /// Words with their middle at `at`. They are measured and placed here,
    /// because iced 0.14 throws a single right-to-left line far off its place
    /// once it is asked to align it.
    fn write(&self, frame: &mut Frame, words: String, at: Point, size: f32, color: Color, bold: bool) {
        let font = if bold { BOLD } else { FONT };
        let wide = width(&words, size, bold);
        frame.fill_text(canvas::Text {
            content: words,
            position: Point::new((at.x - wide / 2.0).round(), at.y),
            color,
            size: size.into(),
            font,
            align_y: alignment::Vertical::Center,
            shaping: text::Shaping::Advanced,
            ..canvas::Text::default()
        });
    }

    fn paint(&self, frame: &mut Frame, size: Size) {
        let layout = Layout::new(size.width, size.height);
        let scene = &self.halo.scene;
        let tint = match (scene.chosen, self.halo.over) {
            (Some(kind), _) | (None, Some(Spot::Kind(kind))) => self.p.kinds[kind],
            _ => IDLE,
        };
        self.glow(frame, layout, tint);
        self.embers(frame, layout);
        match scene.chosen {
            Some(kind) => self.beads(frame, layout, kind),
            None => self.names(frame, layout),
        }
        // With no folder there is nothing to count; the window says what to do.
        if !scene.arcs.is_empty() || self.halo.count > 0.0 {
            self.middle(frame, layout);
        }
    }

    fn glow(&self, frame: &mut Frame, layout: Layout, tint: Color) {
        for (wide, light) in [(0.72, 6.0), (0.44, 6.0), (0.22, 7.0)] {
            frame.stroke(
                &Path::circle(layout.centre, layout.radius),
                Stroke::default()
                    .with_width(layout.radius * wide)
                    .with_color(tint.scale_alpha(light / 255.0)),
            );
        }
    }

    /// Embers of one colour and brightness are filled together, as one shape:
    /// a thousand shapes of their own would keep a processor busy.
    fn embers(&self, frame: &mut Frame, layout: Layout) {
        const LEVELS: f32 = 5.0;
        let r = layout.radius;
        type Lot = Vec<(Point, f32)>;
        let mut lots: Vec<((Color, u8), [Lot; 3])> = Vec::new();
        for ember in &self.halo.embers {
            let light = (ember.light * 1.45).min(1.0);
            if light < 0.03 {
                continue;
            }
            let key = (self.color(ember.color), (light * LEVELS).ceil() as u8);
            let lot = match lots.iter().position(|lot| lot.0 == key) {
                Some(lot) => lot,
                None => {
                    lots.push((key, Default::default()));
                    lots.len() - 1
                }
            };
            let at = Point::new(layout.centre.x + ember.x * r, layout.centre.y + ember.y * r);
            let wide = ember.wide * r;
            let [far, near, core] = &mut lots[lot].1;
            if wide > 10.0 {
                far.push((at, wide * 0.44));
            }
            if wide > 4.5 {
                near.push((at, wide * 0.26));
            }
            core.push((at, (wide * 0.14).max(0.9)));
        }
        lots.sort_by_key(|lot| lot.0 .1);
        for ((color, level), circles) in &lots {
            let light = *level as f32 / LEVELS;
            let shades = [
                color.scale_alpha(light * 0.11),
                color.scale_alpha(light * 0.3),
                mix(*color, Color::WHITE, 0.34).scale_alpha(light * 0.95),
            ];
            for (lot, shade) in circles.iter().zip(shades) {
                if lot.is_empty() {
                    continue;
                }
                let shape = layout.shape(|path| {
                    for (at, wide) in lot {
                        path.circle(*at, *wide);
                    }
                });
                frame.fill(&shape, shade);
            }
        }
    }

    fn middle(&self, frame: &mut Frame, layout: Layout) {
        let (p, halo) = (self.p, self.halo);
        let scene = &halo.scene;
        let (c, r) = (layout.centre, layout.radius);
        let small = |part: f32, least: f32| (r * part).max(least);
        let down = |part: f32| Point::new(c.x, c.y + r * part);
        if let Some(Spot::Bead(i)) = halo.over {
            if let Some(bead) = scene.beads.get(i) {
                let color = scene.chosen.map_or(p.accent, |kind| p.kinds[kind]);
                let room = (r / 8.0) as usize;
                self.write(
                    frame,
                    words::short(&bead.name, room.max(14)),
                    down(-0.12),
                    small(0.11, 14.0),
                    p.ink,
                    true,
                );
                self.write(
                    frame,
                    words::size(bead.size),
                    down(0.09),
                    small(0.16, 18.0),
                    color,
                    true,
                );
                self.write(
                    frame,
                    words::short(&bead.place, room.max(20)),
                    down(0.3),
                    small(0.072, 12.0),
                    p.ink2,
                    false,
                );
                return;
            }
        }
        let told = scene.told(halo.over);
        let count = halo.count.round() as u64;
        // A count in the millions is drawn smaller, to stay inside the ring.
        let digits = words::number(count);
        let mut size = small(0.36, 30.0);
        let wide = width(&digits, size, true);
        if wide > r * 1.35 {
            size *= r * 1.35 / wide;
        }
        self.write(frame, digits, down(-0.07), size, p.rail_ink, true);
        let (what, color) = match told {
            Some(arc) => (words::kind(KINDS[arc.kind]), p.kinds[arc.kind]),
            None => (words::noun_files(halo.goal()), p.ink2),
        };
        self.write(frame, what.into(), down(0.26), small(0.095, 13.0), color, true);
        let size = told.map_or(scene.size, |arc| arc.size);
        self.write(frame, words::size(size), down(0.42), small(0.08, 12.0), p.ink2, false);
    }

    fn names(&self, frame: &mut Frame, layout: Layout) {
        let (p, halo) = (self.p, self.halo);
        for (kind, at) in layout.names(&halo.scene) {
            let Some(arc) = halo.scene.arc(kind) else { continue };
            let pointed = matches!(halo.over, Some(Spot::Kind(_)));
            let on = halo.over == Some(Spot::Kind(kind));
            let faint = if pointed && !on { 0.45 } else { 1.0 };
            let name = if on { p.kinds[kind] } else { p.rail_ink };
            self.write(
                frame,
                words::kind(KINDS[kind]).into(),
                Point::new(at.x, at.y - 9.0),
                if on { 16.0 } else { 14.5 },
                name.scale_alpha(faint),
                true,
            );
            let detail = format!("{} · {}", words::brief(arc.files), words::size(arc.size));
            self.write(
                frame,
                detail,
                Point::new(at.x, at.y + 10.0),
                12.0,
                p.ink2.scale_alpha(faint),
                false,
            );
        }
    }

    fn beads(&self, frame: &mut Frame, layout: Layout, kind: usize) {
        let (p, halo) = (self.p, self.halo);
        let scene = &halo.scene;
        let color = p.kinds[kind];
        for (i, bead) in scene.beads.iter().enumerate() {
            let on = halo.over == Some(Spot::Bead(i));
            let (turn, at) = layout.bead(i, scene.beads.len());
            let size = layout.bead_size(scene, i) * if on { 1.2 } else { 1.0 };
            for (grow, light) in [(2.3, 0.07), (1.7, 0.12), (1.3, 0.2)] {
                let glow = layout.shape(|path| path.circle(at, size * grow));
                frame.fill(&glow, color.scale_alpha(light));
            }
            frame.fill(
                &layout.shape(|path| path.circle(at, size)),
                if on { p.rail_ink } else { color },
            );
            let shine = Point::new(at.x - size * 0.3, at.y - size * 0.3);
            let glint = layout.shape(|path| path.circle(shine, size * 0.26));
            frame.fill(&glint, Color::WHITE.scale_alpha(0.4));
            let out = layout.radius * 1.4;
            let place = layout.at(turn, out * 1.12, out);
            let ink = if on { p.rail_ink } else { p.ink };
            self.write(
                frame,
                words::short(&bead.name, 18),
                Point::new(place.x, place.y - 8.0),
                13.0,
                ink,
                true,
            );
            self.write(
                frame,
                words::size(bead.size),
                Point::new(place.x, place.y + 10.0),
                11.5,
                p.ink2,
                false,
            );
        }
    }
}

impl canvas::Program<Message> for Ring<'_> {
    /// The last thing told to be under the pointer.
    type State = Option<Spot>;

    fn update(
        &self,
        told: &mut Option<Spot>,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        let Event::Mouse(event) = event else { return None };
        let layout = Layout::new(bounds.width, bounds.height);
        let scene = &self.halo.scene;
        let spot = cursor.position_in(bounds).and_then(|at| layout.under(scene, at));
        match event {
            mouse::Event::ButtonPressed(mouse::Button::Left) => {
                let say = match spot? {
                    Spot::Kind(kind) => Message::Kind(kind),
                    Spot::Bead(i) => Message::Reveal(scene.beads.get(i)?.path.clone(), false),
                    Spot::Centre => Message::Kind(scene.chosen?),
                };
                Some(Action::publish(say).and_capture())
            }
            _ if *told != spot => {
                *told = spot;
                Some(Action::publish(Message::Over(spot)))
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        _: &Option<Spot>,
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        if self.halo.still {
            let kept = self
                .halo
                .kept
                .draw(renderer, bounds.size(), |frame| self.paint(frame, bounds.size()));
            return vec![kept];
        }
        let mut frame = Frame::new(renderer, bounds.size());
        self.paint(&mut frame, bounds.size());
        vec![frame.into_geometry()]
    }

    fn mouse_interaction(&self, _: &Option<Spot>, bounds: Rectangle, cursor: mouse::Cursor) -> mouse::Interaction {
        let layout = Layout::new(bounds.width, bounds.height);
        match cursor
            .position_in(bounds)
            .and_then(|at| layout.under(&self.halo.scene, at))
        {
            Some(_) => mouse::Interaction::Pointer,
            None => mouse::Interaction::None,
        }
    }
}

/// A folder's kinds as a small closed ring.
pub struct Donut {
    /// The colour of each kind and its part of the whole.
    pub slices: Vec<(Color, f32)>,
    pub track: Color,
}

impl Donut {
    pub fn view<'a, Message: 'a>(self, side: f32) -> Element<'a, Message> {
        canvas::Canvas::new(self).width(side).height(side).into()
    }
}

/// A small ring's picture, and what was painted in it.
#[derive(Default)]
pub struct Painted {
    picture: canvas::Cache,
    of: RefCell<(Vec<(Color, f32)>, Color)>,
}

impl<Message> canvas::Program<Message> for Donut {
    type State = Painted;

    fn draw(
        &self,
        kept: &Painted,
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        // Painted again only when it changes, like the large one.
        let mut of = kept.of.borrow_mut();
        if of.0 != self.slices || of.1 != self.track {
            kept.picture.clear();
            *of = (self.slices.clone(), self.track);
        }
        vec![kept
            .picture
            .draw(renderer, bounds.size(), |frame| self.paint(frame, bounds.size()))]
    }
}

impl Donut {
    fn paint(&self, frame: &mut Frame, size: Size) {
        let middle = frame.center();
        let wide = (size.width * 0.15).max(3.0);
        let radius = (size.width - wide) / 2.0 - 1.0;
        let line = |color: Color| Stroke::default().with_width(wide).with_color(color);
        if self.slices.iter().map(|(_, part)| part).sum::<f32>() < 0.99 {
            frame.stroke(&Path::circle(middle, radius), line(self.track));
        }
        let gap = if self.slices.len() > 1 { 0.12 } else { 0.0 };
        let mut at = TOP;
        for (color, part) in &self.slices {
            let sweep = part * TAU;
            let arc = Path::new(|path| {
                path.arc(canvas::path::Arc {
                    center: middle,
                    radius,
                    start_angle: iced::Radians(at + gap / 2.0),
                    end_angle: iced::Radians(at + sweep - gap / 2.0 + 0.001),
                })
            });
            frame.stroke(&arc, line(*color));
            at += sweep;
        }
    }
}

/// What is written over the ring while there is no folder to show.
pub fn nothing_yet() -> (&'static str, &'static str) {
    (
        t("اختر مجلد من فوق", "Choose a folder above"),
        t("أو اسحبه وأفلته هنا", "or drag one into this window"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder() -> Ages {
        let mut ages = Ages::default();
        ages[0][3] = (30, 900);
        ages[6][3] = (7, 100);
        ages[1][0] = (200, 995);
        ages[0][7] = (1, 5);
        ages
    }

    #[test]
    fn the_arcs_go_round_once_and_the_small_are_still_seen() {
        let scene = Scene::new(&folder(), 0, None, vec![]);
        assert_eq!(scene.arcs.iter().map(|a| a.kind).collect::<Vec<_>>(), [3, 0, 7]);
        assert_eq!((scene.files, scene.size), (238, 2000));
        let round: f32 = scene.arcs.iter().map(|a| a.share).sum();
        assert!((round - 1.0).abs() < 1e-4);
        assert!(scene.arcs[2].share > 0.07, "one file of five bytes");

        let old = Scene::new(&folder(), OLD, None, vec![]);
        assert!(old.old && old.picking);
        assert_eq!((old.files, old.size), (7, 100));
        assert_eq!(old.arcs[0].from, scene.arcs[0].from, "asking for some moves nothing");
    }

    #[test]
    fn a_pointer_on_an_arc_or_a_name_finds_its_kind() {
        let scene = Scene::new(&folder(), 0, None, vec![]);
        let layout = Layout::new(700.0, 500.0);
        for arc in &scene.arcs {
            let on = layout.at(arc.middle(), layout.radius, layout.radius);
            assert_eq!(layout.under(&scene, on), Some(Spot::Kind(arc.kind)));
        }
        for (kind, at) in layout.names(&scene) {
            assert_eq!(layout.under(&scene, at), Some(Spot::Kind(kind)));
        }
        assert_eq!(layout.under(&scene, layout.centre), None);
    }

    #[test]
    fn it_comes_to_rest() {
        let mut halo = Halo::default();
        halo.aim(Scene::new(&folder(), 0, None, vec![]), None);
        assert!(halo.settling());
        for _ in 0..100 {
            halo.step(0.016);
        }
        assert!(!halo.settling());
        assert_eq!(halo.count, 238.0);
        halo.aim(Scene::new(&folder(), 0, Some(3), vec![]), None);
        halo.land();
        assert_eq!(halo.count, 37.0);
    }
}
