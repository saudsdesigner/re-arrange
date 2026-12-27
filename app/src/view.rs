//! Everything on screen: the places at the top, under them the halo of the
//! folder, and beside it, when asked for, the list of what lies inside.
//! Arabic runs from the right and English from the left; `flow` and `start` decide.

use std::path::Path;

use iced::{
    alignment::{Horizontal, Vertical},
    widget::{
        button, column, container, mouse_area, opaque, row, scrollable, space, stack, text, text::Wrapping, toggler,
        tooltip, Column, Row,
    },
    Center, Color, Element, Fill, FillPortion, Padding,
};
use re_arrange_core::{
    deep::{self, belongs_to_a_program, Heavy, AGES},
    scan::Print,
    signs, Entry, KINDS,
};

use crate::{
    halo::{self, Donut, Ring},
    kofi::Cup,
    style::*,
    system::{self, Drive},
    updates::Asked,
    words::{self, t},
    work, App, Line, Message, Status, Tab, LIST, ROW,
};

type El<'a> = Element<'a, Message>;

const BAR: f32 = 56.0;
const HERO: f32 = 80.0;
const TABS: f32 = 56.0;
/// The one line that everything in the window starts and ends on.
const EDGE: f32 = 32.0;
/// How far the ground of a button reaches past its words. A button on the edge
/// steps out by this much, so that its words are on the line and not its ground.
const OUT: f32 = 12.0;
/// The scroll bar has this strip to itself, whether it is there or not.
const STRIP: f32 = 12.0;
/// How far the list rises as it comes in.
const RISE: f32 = 14.0;
/// Folders that stand under the halo; the rest are in their list.
const PILLS: usize = 4;
/// The files nobody has changed for over a year.
pub const OLD: u8 = 0b110_0000;

/// Lays children out in the reading direction.
fn flow<'a>(mut items: Vec<El<'a>>) -> Row<'a, Message> {
    if !words::english() {
        items.reverse();
    }
    Row::with_children(items).align_y(Center)
}

/// The side a line of text begins on.
fn start() -> Horizontal {
    if words::english() {
        Horizontal::Left
    } else {
        Horizontal::Right
    }
}

fn end() -> Horizontal {
    if words::english() {
        Horizontal::Right
    } else {
        Horizontal::Left
    }
}

/// Places text at the start of a cell. The text itself must stay unaligned: iced
/// 0.14 draws a single right-to-left line in the wrong place once `align_x` is
/// set on it, and then repaints the wrong area when it changes.
fn cell<'a>(content: impl Into<El<'a>>, width: impl Into<iced::Length>) -> El<'a> {
    container(content).width(width).align_x(start()).into()
}

/// A file name, kept in the window's own direction in English so that an Arabic
/// name does not push its extension to the front.
fn named(name: &str, max: usize) -> String {
    let name = words::short(name, max);
    if words::english() {
        format!("\u{200e}{name}")
    } else {
        name
    }
}

fn icon<'a>(glyph: char, size: f32, color: Color) -> El<'a> {
    text(glyph).font(ICONS).size(size).line_height(1.0).color(color).into()
}

fn label<'a>(s: impl text::IntoFragment<'a>, size: f32, color: Color) -> text::Text<'a> {
    text(s).size(size).color(color).wrapping(Wrapping::None)
}

fn dot<'a>(color: Color, size: f32) -> El<'a> {
    container(space().width(size).height(size))
        .style(rounded(color, size / 2.0))
        .into()
}

fn gap<'a>() -> El<'a> {
    space().width(Fill).into()
}

/// The list takes this much beside the halo.
fn list_width(app: &App) -> f32 {
    (app.size.width * 0.42).clamp(440.0, 540.0).round()
}

fn listed(app: &App) -> bool {
    app.list && app.path.is_some() && !matches!(app.status, Status::Failed(_))
}

pub fn window(app: &App) -> El<'_> {
    let p = app.p;
    let ring = Ring { halo: &app.halo, p }.view();
    let stage: El = match (&app.path, &app.status) {
        (None, _) => {
            let (title, body) = halo::nothing_yet();
            stack![ring, quiet(p, '\u{e247}', title, body)].into()
        }
        (_, Status::Failed(why)) => quiet(
            p,
            '\u{e193}',
            t("ما قدرنا نفتح هذا المجلد", "This folder could not be opened"),
            why,
        ),
        _ => {
            // In a tall window what stands under the halo stays close to it.
            let together = container(column![ring, under(app)]).max_height(800.0);
            column![hero(app), container(together).center_y(Fill)].into()
        }
    };
    let mut body: Vec<El> = vec![container(stage).width(Fill).height(Fill).into()];
    if listed(app) {
        // What is in the list stands on the window's line at its outer side. Its rows
        // already keep `OUT` around their words, and `STRIP` on the right for the bar.
        let (left, right) = if words::english() {
            (OUT, EDGE - OUT - STRIP)
        } else {
            (EDGE - OUT, OUT - STRIP)
        };
        // Coming and going, it fades through a veil of its own colour. The veil's
        // place is always there, so the list keeps where it was scrolled to.
        let away = app.feel.away();
        let veil: El = if away > 0.0 {
            container(space().width(Fill).height(Fill))
                .style(fill(Color { a: away, ..p.surface }))
                .into()
        } else {
            space().into()
        };
        body.push(
            container(stack![list(app), veil])
                .width(list_width(app))
                .height(Fill)
                .padding(Padding::ZERO.left(left).right(right))
                .style(fill(p.surface))
                .into(),
        );
    }
    // The window's own colour comes from the theme. A box of that size painted here
    // would be drawn over again, the whole of it, at every frame of the halo.
    let mut layers = vec![container(column![bar(app), flow(body).align_y(Vertical::Top)])
        .width(Fill)
        .height(Fill)
        .into()];
    if app.options {
        layers.push(
            mouse_area(space().width(Fill).height(Fill))
                .on_press(Message::Options(false))
                .into(),
        );
        layers.push(
            container(opaque(options(app)))
                .width(Fill)
                .align_x(end())
                .padding([BAR - 2.0, EDGE])
                .into(),
        );
    }
    if app.dragging {
        let card = column![
            icon('\u{e339}', 40.0, p.accent),
            text(t("أفلته هنا", "Drop it here")).size(20).font(BOLD).color(p.ink),
            label(
                t("ويطلع لك محتواه مباشرة", "and see what is inside right away"),
                14.0,
                p.ink2
            ),
        ]
        .spacing(10)
        .align_x(Center);
        let veil = Color { a: 0.72, ..p.surface };
        layers.push(
            container(container(card).padding([32, 56]).style(floating(p.surface, p.accent)))
                .center(Fill)
                .style(fill(veil))
                .into(),
        );
    }
    stack(layers).into()
}

/// The sign of a kind, in the order of the kinds.
fn sign(kind: usize) -> char {
    [
        '\u{e0f6}', '\u{e0d0}', '\u{e55a}', '\u{e131}', '\u{e0cc}', '\u{e206}', '\u{e129}', '\u{e426}', '\u{e4b3}',
    ][kind]
}

/// Whether every place has room for its name in the bar, beside its sign.
fn wordy(app: &App, roomy: bool, state: &str) -> bool {
    let letters = |drive: &Drive| {
        let name = drive.path.display().to_string();
        halo::width(name.trim_end_matches(['\\', ':']), 14.0, false).max(8.0)
    };
    // A button is its sign, its words and the ground around them.
    let places: f32 = app
        .places
        .iter()
        .map(|(_, name, _)| halo::width(t(name[0], name[1]), 14.0, false) + 44.0)
        .sum();
    let drives: f32 = app.drives.iter().map(|drive| letters(drive) + 45.0).sum();
    let other = halo::width(t("مجلد ثاني", "Other folder"), 14.0, false) + 49.0;
    let state = halo::width(state, 13.5, false) + 41.0;
    let name = if roomy {
        halo::width("RE", 18.0, true) + halo::width("Arrange", 18.0, true) + 25.0
    } else {
        0.0
    };
    name + places + drives + other + state + 2.0 * EDGE <= app.size.width
}

/// The room a place keeps at each side of what it shows.
fn inside_of(wordy: bool) -> f32 {
    if wordy {
        10.0
    } else {
        9.0
    }
}

/// What a sign or an arrow does, said when the pointer rests on it.
fn explained<'a>(p: P, what: impl Into<El<'a>>, words: String, at: tooltip::Position) -> El<'a> {
    let tip = container(label(words, 13.0, p.rail_ink))
        .padding([5, 10])
        .style(floating(p.rail, mix(p.rail, WIRE, 0.35)));
    tooltip(what, tip, at).gap(6).into()
}

/// An arrow of the header with its name beside it, where there is room for one.
fn arrow<'a>(p: P, glyph: char, name: &'static str, tip: &'static str, roomy: bool, say: Message) -> El<'a> {
    let mut cells = vec![icon(glyph, 16.0, p.rail_dim)];
    if roomy {
        cells.push(label(name, 13.5, p.rail_dim).into());
    }
    let go = button(flow(cells).spacing(7))
        .padding([7.0, 9.0])
        .style(press(None, p.rail_hover, p.rail_ink, 8.0))
        .on_press(say);
    explained(p, go, tip.into(), tooltip::Position::Bottom)
}

/// The places to look at, and whether the numbers are running.
fn bar(app: &App) -> El<'_> {
    let p = app.p;
    let roomy = app.size.width >= 1130.0;
    let (light, state) = match (cfg!(windows), app.numbers, &app.ready) {
        (_, _, Some(_)) => (WIRE, t("وصل إصدار جديد", "A new version is here")),
        (true, true, _) => (WIRE, t("شغّالة في الخلفية", "On in the background")),
        (true, false, _) => (p.rail_dim, t("متوقفة في الخلفية", "Off in the background")),
        _ => (WIRE, t("الخيارات", "Options")),
    };
    let wordy = wordy(app, roomy, state);
    // A place is a sign and its name; where the name has no room, a tip tells it.
    let place = |mark: char, full: Option<&Drive>, name: String, tip: Option<String>, path: &Path| -> El<'_> {
        let here = app.path.as_deref() == Some(path);
        let ink = if here { WIRE } else { p.rail_dim };
        let mark: El = match full.and_then(|drive| drive.room) {
            // A ring that shows how full the drive is.
            Some((free, all)) => {
                let used = 1.0 - free as f32 / all as f32;
                Donut {
                    slices: vec![(if used > 0.9 { p.warn } else { ink }, used.clamp(0.02, 1.0))],
                    track: mix(p.rail, p.rail_ink, 0.16),
                }
                .view(16.0)
            }
            None => icon(mark, 15.0, ink),
        };
        let mut cells = vec![mark];
        if tip.is_none() || full.is_some() {
            cells.push(label(name, 14.0, ink).into());
        }
        let go = button(flow(cells).spacing(7))
            .padding([6.0, inside_of(wordy)])
            .style(press(here.then_some(p.rail_hover), p.rail_hover, ink, 8.0))
            .on_press(Message::Go(path.into()));
        match tip {
            Some(tip) => explained(p, go, tip, tooltip::Position::Bottom),
            None => go.into(),
        }
    };
    let mut parts: Vec<El> = Vec::new();
    if roomy {
        parts.push(
            row![
                label("RE", 18.0, WIRE).font(BOLD),
                label("Arrange", 18.0, p.rail_ink).font(BOLD),
            ]
            .spacing(5)
            .into(),
        );
        parts.push(space().width(16).into());
    }
    for (mark, name, path) in &app.places {
        let name: String = t(name[0], name[1]).into();
        // Where you are keeps its name even in a narrow window.
        let tip = (!wordy && app.path.as_deref() != Some(path)).then(|| name.clone());
        parts.push(place(*mark, None, name, tip, path));
    }
    for drive in &app.drives {
        let name = drive.path.display().to_string();
        let name = name.trim_end_matches(['\\', ':']);
        let name = if name.is_empty() { "/" } else { name };
        let mark = if drive.removable { '\u{e356}' } else { '\u{e0ed}' };
        let tip = drive.room.map(|(free, all)| {
            words::led(format!(
                "{} {} {}",
                words::weight(free),
                t("فاضية من", "free of"),
                words::weight(all)
            ))
        });
        parts.push(place(mark, Some(drive), name.into(), tip, &drive.path));
    }
    parts.push(
        button(
            flow(vec![
                icon('\u{e247}', 15.0, p.rail_ink),
                label(t("مجلد ثاني", "Other folder"), 14.0, p.rail_ink).into(),
            ])
            .spacing(8),
        )
        .padding([6.0, OUT])
        .style(press(None, p.rail_hover, p.rail_ink, 8.0))
        .on_press(Message::Pick)
        .into(),
    );
    parts.push(gap());

    parts.push(
        button(flow(vec![dot(light, 7.0), label(state, 13.5, p.rail_ink).into()]).spacing(8))
            .padding([6.0, OUT])
            .style(press(
                Some(p.rail_hover),
                mix(p.rail_hover, p.rail_ink, 0.12),
                p.rail_ink,
                14.0,
            ))
            .on_press(Message::Options(!app.options))
            .into(),
    );
    // Without the name in front, the words of the first button are on the line.
    let first = if roomy { EDGE } else { EDGE - inside_of(wordy) };
    let (left, right) = if words::english() { (first, EDGE) } else { (EDGE, first) };
    container(flow(parts).spacing(2))
        .padding(Padding::ZERO.left(left).right(right))
        .center_y(BAR)
        .into()
}

/// The folder's name, the way back up, and the list beside it.
fn hero(app: &App) -> El<'_> {
    let p = app.p;
    let Some(path) = &app.path else {
        return space().height(HERO).into();
    };
    let up = path.parent().map(|above| {
        let name = work::title(above);
        let name = words::short(name.trim_end_matches('\\'), 26);
        let go = button(
            flow(vec![
                icon('\u{e04a}', 13.0, p.rail_dim),
                label(t("المجلد الأعلى:", "Up to"), 13.0, p.rail_dim).into(),
                label(name, 13.0, p.rail_ink).into(),
            ])
            .spacing(5),
        )
        .padding([2, 8])
        .style(press(None, p.rail_hover, p.rail_dim, 6.0))
        .on_press(Message::Up);
        explained(
            p,
            go,
            t(
                "المجلد الي يحتوي هذا · Alt + ↑",
                "The folder that holds this one · Alt + ↑",
            )
            .into(),
            tooltip::Position::Right,
        )
    });
    let name = work::title(path);
    let stage = app.size.width - if listed(app) { list_width(app) } else { 0.0 };
    let room = ((stage - 280.0) / 14.0).clamp(12.0, 40.0) as usize;
    let title = label(words::short(name.trim_end_matches('\\'), room), 26.0, p.rail_ink).font(BOLD);
    let note: El = match app.status {
        Status::Scanning => label(t("يعدّ الملفات…", "Counting…"), 14.0, WIRE).into(),
        Status::Done(_) if app.files == 0 => label(t("المجلد فاضي", "Nothing here"), 14.0, p.rail_dim).into(),
        _ => space().into(),
    };
    let open = app.list;
    let list = button(
        flow(vec![
            icon(if open { '\u{e1b2}' } else { '\u{e106}' }, 15.0, p.rail_ink),
            label(
                if open {
                    t("إخفاء القائمة", "Hide the list")
                } else {
                    t("قائمة الملفات", "List of files")
                },
                14.0,
                p.rail_ink,
            )
            .into(),
        ])
        .spacing(8),
    )
    .padding([7.0, OUT])
    .style(press(
        Some(p.rail_hover),
        mix(p.rail_hover, p.rail_ink, 0.12),
        p.rail_ink,
        14.0,
    ))
    .on_press(Message::List(!open));
    let roomy = stage >= 720.0;
    let again = arrow(
        p,
        '\u{e145}',
        t("تحديث", "Refresh"),
        t("يعدّ الملفات من جديد", "Count the files again"),
        roomy,
        Message::Reload,
    );
    let back = (!app.past.is_empty()).then(|| {
        let glyph = if words::english() { '\u{e048}' } else { '\u{e049}' };
        arrow(
            p,
            glyph,
            t("رجوع", "Back"),
            t("المجلد السابق · Alt + ←", "The folder you were in · Alt + ←"),
            roomy,
            Message::Previous,
        )
    });
    // The button's ground is what is seen, so that is what ends on the line; the name
    // keeps 8 around itself, so its side steps out by that much.
    let (left, right) = if words::english() {
        (EDGE - 8.0, EDGE)
    } else {
        (EDGE, EDGE - 8.0)
    };
    container(
        flow(vec![
            column![
                up.map(|up| cell(up, Fill)),
                cell(container(title).padding([0, 8]), Fill)
            ]
            .spacing(0)
            .width(Fill)
            .clip(true)
            .into(),
            note,
            back.unwrap_or_else(|| space().into()),
            again,
            list.into(),
        ])
        .spacing(12),
    )
    .padding(Padding::ZERO.left(left).right(right))
    .center_y(HERO)
    .into()
}

fn age_name(age: usize) -> &'static str {
    [
        t("هالأسبوع", "This week"),
        t("هالشهر", "This month"),
        t("3 شهور", "3 months"),
        t("6 شهور", "6 months"),
        t("سنة", "A year"),
        t("سنتين", "2 years"),
        t("أقدم", "Older"),
    ][age]
}

/// Under the halo: the heaviest folders, and the ages to ask for.
fn under(app: &App) -> El<'_> {
    let p = app.p;
    let mut all = Column::new().spacing(10).align_x(Center).width(Fill);
    // A small window keeps its height for the halo.
    if app.size.height >= 660.0 && !app.folders.is_empty() {
        let wide = app.size.width - if listed(app) { list_width(app) } else { 0.0 };
        let shown = (((wide - 110.0) / 234.0) as usize)
            .clamp(1, PILLS)
            .min(app.folders.len());
        let title = label(t("المجلدات بالداخل", "Folders inside"), 12.5, p.rail_dim);
        let mut pills: Vec<El> = vec![container(title).padding([0, 4]).center_y(46).into()];
        pills.extend(app.folders[..shown].iter().map(|f| pill(app, f)));
        if app.folders.len() > shown {
            pills.push(
                button(label(
                    words::led(format!(
                        "+{} {}",
                        words::number((app.folders.len() - shown) as u64),
                        t("غيرها", "more")
                    )),
                    14.0,
                    p.rail_dim,
                ))
                .padding([13.0, OUT])
                .style(press(None, p.rail_hover, p.rail_ink, 22.0))
                .on_press(Message::Tab(Tab::Folders))
                .into(),
            );
        }
        all = all.push(flow(pills).spacing(8));
    }
    let size = app.sum(|_| true, None).1;
    let old = app.sum(|age| OLD & (1 << age) != 0, None).1;
    let on = app.picked == OLD;
    let mut asked: Vec<El> = Vec::new();
    let wide = app.size.width - if listed(app) { list_width(app) } else { 0.0 };
    if wide >= 660.0 && app.picked == 0 && size > 0 {
        let hint = match app.kind {
            None => t("اضغط على أي نوع في الدائرة", "Press a kind on the ring"),
            Some(_) => t("اضغط على أي نقطة لتشوف مكان الملف", "Press an ember to find its file"),
        };
        asked.push(label(hint, 12.5, p.rail_dim).into());
    }
    if old > 0 {
        let words = words::led(format!(
            "{} {}",
            words::weight(old),
            t("ما تعدّلت من أكثر من سنة", "not changed for over a year")
        ));
        asked.push(
            button(flow(vec![icon('\u{e087}', 14.0, WIRE), label(words, 14.0, WIRE).into()]).spacing(8))
                .padding([6.0, OUT])
                .style(press(
                    Some(mix(p.rail, WIRE, if on { 0.26 } else { 0.10 })),
                    mix(p.rail, WIRE, 0.20),
                    WIRE,
                    14.0,
                ))
                .on_press(Message::Old)
                .into(),
        );
    }
    if app.picked != 0 || app.kind.is_some() {
        asked.push(chip(app));
    }
    all = all.push(flow(asked).spacing(12));
    if size > 0 {
        if app.size.height >= 660.0 {
            all = all.push(label(
                t(
                    "آخر تعديل على الملفات · اضغط على فترة لعرضها",
                    "When files were last changed · press a period to see them",
                ),
                12.5,
                p.rail_dim,
            ));
        }
        let ages = (0..AGES).map(|age| foot(app, age)).collect();
        all = all.push(container(flow(ages).spacing(4)).max_width(660).padding([0.0, OUT]));
    }
    container(all).padding(Padding::ZERO.top(4).bottom(10)).into()
}

/// What is asked for, and the way back to everything.
fn chip(app: &App) -> El<'_> {
    let p = app.p;
    let mut what: Vec<&str> = app.kind.map(|k| words::kind(KINDS[k])).into_iter().collect();
    if app.picked == OLD {
        what.push(t("أقدم من سنة", "Over a year"));
    } else {
        what.extend((0..AGES).filter(|a| app.picked & (1 << a) != 0).map(age_name));
    }
    button(
        flow(vec![
            label(what.join(t("، ", ", ")), 13.5, p.accent).into(),
            icon('\u{e1b2}', 13.0, p.accent),
        ])
        .spacing(8),
    )
    .padding([6.0, OUT])
    .style(press(Some(p.tint), mix(p.tint, p.accent, 0.12), p.accent, 14.0))
    .on_press(Message::All)
    .into()
}

/// A folder under the halo, with what is inside it as a ring.
fn pill<'a>(app: &'a App, folder: &'a Entry) -> El<'a> {
    let p = app.p;
    let known = app.totals.get(&folder.path);
    let detail = known.map_or_else(
        || t("يعدّ…", "Counting…").into(),
        |c| format!("{} · {}", words::brief(c.files), words::size(c.size)),
    );
    let words = column![
        cell(label(named(&folder.name, 19), 13.5, p.rail_ink).font(BOLD), 138),
        cell(label(detail, 12.0, p.rail_dim), 138),
    ]
    .clip(true);
    button(flow(vec![donut(p, known.map(|c| &c.print), 34.0), words.into()]).spacing(10))
        .padding([6.0, OUT])
        .style(press(Some(p.panel), p.rail_hover, p.rail_ink, 24.0))
        .on_press(Message::Go(folder.path.clone()))
        .into()
}

fn donut<'a>(p: P, print: Option<&Print>, side: f32) -> El<'a> {
    let papers: Vec<usize> = print
        .into_iter()
        .flatten()
        .filter_map(|paper| paper.map(|(kind, _)| kind as usize))
        .collect();
    let slices = papers
        .chunk_by(|a, b| a == b)
        .map(|run| (p.kinds[run[0]], run.len() as f32 / papers.len() as f32))
        .collect();
    Donut { slices, track: p.track }.view(side)
}

/// An age, what of the folder was last changed then, and its ember.
fn foot(app: &App, age: usize) -> El<'_> {
    let p = app.p;
    let (files, size_of) = app.sum(|a| a == age, app.kind);
    let on = app.picked != 0 && app.has(age);
    let ink = match (files, app.has(age)) {
        (0, _) | (_, false) => p.rail_dim,
        _ => p.rail_ink,
    };
    let size = if files == 0 { "-".into() } else { words::size(size_of) };
    let name = if on { WIRE } else { mix(p.rail_dim, p.rail_ink, 0.45) };
    let heat = if files == 0 {
        p.track
    } else {
        warmth(age).scale_alpha(if app.has(age) { 1.0 } else { 0.3 })
    };
    // A thread of embers, as long as this age is beside the heaviest one.
    let most = (0..AGES).map(|a| app.sum(|x| x == a, app.kind).1).max().unwrap_or(0);
    let line = |heat| container(space().width(Fill).height(2)).style(rounded(heat, 1.0));
    let thread: El = if files == 0 {
        container(line(heat)).center_y(8).into()
    } else {
        let part = (size_of * 1000 / most.max(1)).clamp(60, 999) as u16;
        flow(vec![
            line(heat).width(FillPortion(part)).into(),
            dot(heat, 7.0),
            space().width(FillPortion(1000 - part)).into(),
        ])
        .height(8)
        .into()
    };
    let words = column![
        thread,
        label(age_name(age), 12.5, name),
        label(size, 13.5, ink).font(BOLD)
    ]
    .spacing(2)
    .align_x(Center);
    button(container(words).center_x(Fill))
        .width(Fill)
        .padding([5, 6])
        .style(press(on.then_some(p.rail_hover), p.rail_hover, ink, 8.0))
        .on_press_maybe((files > 0).then_some(Message::Age(age)))
        .into()
}

// ------------------------------------------------------------------- options

/// The things that go on without this window, the language and the version.
fn options(app: &App) -> El<'_> {
    let p = app.p;
    let option = |mark: char, name: &'static str, on: bool, say: fn(bool) -> Message, about: &'static str| {
        column![
            flow(vec![
                icon(mark, 16.0, if on { WIRE } else { p.rail_dim }),
                cell(label(name, 14.5, p.rail_ink), Fill),
                toggler(on)
                    .size(20)
                    .on_toggle(say)
                    .style(move |_, _| toggler::Style {
                        background: if on { ENAMEL } else { p.rail_hover }.into(),
                        background_border_width: 1.0,
                        background_border_color: if on { ENAMEL } else { p.rail_dim },
                        foreground: if on { WIRE } else { p.rail_ink }.into(),
                        foreground_border_width: 0.0,
                        foreground_border_color: Color::TRANSPARENT,
                        text_color: None,
                        border_radius: None,
                        padding_ratio: 0.16,
                    })
                    .into(),
            ])
            .spacing(8),
            cell(text(about).size(12.5).color(p.rail_dim), Fill),
        ]
        .spacing(4)
    };
    let mut all = Column::new().spacing(20);
    if cfg!(windows) {
        all = all
            .push(option(
                '\u{e0d7}',
                t("الأرقام على المجلدات", "Numbers on folders"),
                app.numbers,
                Message::Numbers,
                t(
                    "تطلع وأنت تتصفح، حتى لو قفلت هالنافذة",
                    "Shown while you browse, even with this window closed",
                ),
            ))
            .push(option(
                '\u{e11d}',
                t("التشغيل مع ويندوز", "Start with Windows"),
                app.starts,
                Message::Start,
                t("ترجع لحالها كل ما فتحت الجهاز", "Back whenever the computer starts"),
            ));
    }
    all = all.push(option(
        '\u{e120}',
        t("خيار الزر الأيمن", "Right-click menu"),
        app.menu,
        Message::Menu,
        t(
            "«اكشف المجلد» في قائمة أي مجلد",
            "Adds “Look inside” to the menu of any folder",
        ),
    ));
    if let Some(on) = app.updates {
        all = all.push(option(
            '\u{e145}',
            t("التحديث التلقائي", "Automatic updates"),
            on,
            Message::Updates,
            if cfg!(windows) {
                t(
                    "الإصدار الجديد ينزل ويتركّب وأنت بعيد عن الجهاز",
                    "New versions are put in place while you are away",
                )
            } else {
                t(
                    "الإصدار الجديد ينزل ويتركّب لحاله",
                    "New versions are put in place by themselves",
                )
            },
        ));
    }
    let wide = |words: String, look: (Color, Color, Color), say: Option<Message>| {
        button(container(label(words, 14.0, look.2)).center_x(Fill))
            .width(Fill)
            .padding([8.0, OUT])
            .style(press(Some(look.0), look.1, look.2, 8.0))
            .on_press_maybe(say)
    };
    let calm = (p.rail_hover, mix(p.rail_hover, p.rail_ink, 0.12), p.rail_ink);
    let language = wide(t("English", "العربية").into(), calm, Some(Message::Language));
    let mut pair: Vec<El> = vec![language.into()];
    if !system::SUPPORT.is_empty() {
        let words = flow(vec![
            Cup.view(19.0),
            label(t("ادعم الأداة", "Support"), 14.0, WIRE).into(),
        ])
        .spacing(8);
        pair.push(
            button(container(words).center_x(Fill))
                .width(Fill)
                .padding([8.0, OUT])
                .style(press(None, p.rail_hover, WIRE, 8.0))
                .on_press(Message::Support)
                .into(),
        );
    }

    let mut version = Column::new().spacing(8);
    if let Some(new) = &app.ready {
        let gold = (WIRE, mix(WIRE, Color::WHITE, 0.3), DARK.on_accent);
        let open = format!("{} {new}", t("افتح Version", "Open Version"));
        version = version.push(wide(open, gold, Some(Message::Renew)));
    } else if app.updates.is_some() {
        let (words, say) = match app.asked {
            None | Some(Asked::New) => (t("ابحث عن إصدار جديد", "Look for a new version"), true),
            Some(Asked::Looking) => (t("أبحث...", "Looking..."), false),
            Some(Asked::Latest) => (t("عندك آخر إصدار", "You have the latest version"), true),
            Some(Asked::Shut) => (
                t(
                    "فيه إصدار جديد، بس المجلد مقفول",
                    "There is one, but this folder is locked",
                ),
                false,
            ),
            Some(Asked::Failed) => (
                t("ما قدرت أتصل، اضغط للمحاولة", "Could not connect, press to try again"),
                true,
            ),
        };
        version = version.push(wide(words.into(), calm, say.then_some(Message::Ask)));
    }
    if let Some([arabic, english_text]) = &app.news {
        let news = if words::english() { english_text } else { arabic };
        version = version.push(cell(text(news).size(12.5).color(p.rail_ink), Fill));
    }
    let own = concat!("Version ", env!("CARGO_PKG_VERSION"));
    version = version.push(container(label(own, 12.5, p.rail_dim)).center_x(Fill));
    container(all.push(column![flow(pair).spacing(8), version].spacing(8)))
        .width(300)
        .padding(20)
        .style(floating(p.rail, mix(p.rail, WIRE, 0.45)))
        .into()
}

fn thin() -> scrollable::Direction {
    scrollable::Direction::Vertical(scrollable::Scrollbar::new().width(6).scroller_width(6).margin(2))
}

// ---------------------------------------------------------------------- list

fn list(app: &App) -> El<'_> {
    let p = app.p;
    let tab = |mark: char, name: String, tab: Tab| -> El<'_> {
        let on = app.tab == tab;
        let ink = if on { p.ink } else { p.ink2 };
        let words = label(name, 15.0, ink).font(if on { BOLD } else { FONT });
        button(flow(vec![icon(mark, 15.0, if on { p.accent } else { ink }), words.into()]).spacing(7))
            .padding([6.0, OUT])
            .style(press(on.then_some(p.tint), p.hover, ink, 8.0))
            .on_press(Message::Tab(tab))
            .into()
    };
    let twins = app.found.as_ref().map_or(0, |found| found.twins.len()) as u64;
    let with = |name: &str, n: u64| {
        if n == 0 {
            name.to_owned()
        } else {
            format!("{name} {}", words::brief(n))
        }
    };
    let mut head = vec![
        tab('\u{e530}', t("الأثقل", "Heaviest").into(), Tab::Files),
        tab('\u{e09e}', with(t("يمكن مكررة", "Possible copies"), twins), Tab::Twins),
        tab(
            '\u{e33f}',
            with(t("المجلدات", "Folders"), app.folders.len() as u64),
            Tab::Folders,
        ),
        gap(),
    ];
    head.push(
        button(icon('\u{e1b2}', 15.0, p.ink2))
            .padding([6.0, OUT])
            .style(press(None, p.hover, p.ink2, 8.0))
            .on_press(Message::List(false))
            .into(),
    );
    // The tabs and the ✕ start and end where the rows under them do.
    let mut out = column![container(flow(head).spacing(4))
        .padding(Padding::ZERO.right(STRIP))
        .center_y(TABS)]
    .width(Fill);
    if let Some(why) = &app.notice {
        out = out.push(
            container(
                container(cell(text(why).size(13).color(p.warn), Fill))
                    .padding([8.0, OUT])
                    .style(rounded(p.tint, 8.0)),
            )
            .padding(Padding::ZERO.right(STRIP)),
        );
    }

    let rows = app.rows();
    if rows == 0 {
        let (title, body) = match (&app.status, app.tab) {
            (Status::Scanning, _) => (
                t("لحظة، يعدّ الملفات", "One moment, still counting"),
                t("القائمة تطلع أول ما يخلص", "The list comes when it is done"),
            ),
            (_, Tab::Twins) => (
                t("ما فيه ملفات مكررة", "No copies here"),
                t(
                    "ما لقينا ملفين كبيرين بنفس الاسم والحجم",
                    "No two larger files share a name and a size",
                ),
            ),
            (_, Tab::Folders) => (
                t("ما فيه مجلدات داخلية", "No folders inside"),
                t("كل الملفات في المجلد نفسه", "Every file is in this folder itself"),
            ),
            _ if app.picked != 0 || app.kind.is_some() => (
                t("ما فيه شي بهالاختيار", "Nothing with this choice"),
                t("اضغط ✕ فوق وترجع كل الملفات", "Press ✕ above to see every file again"),
            ),
            _ => (
                t("المجلد فاضي", "Nothing here"),
                t(
                    "ما فيه ولا ملف، لا هنا ولا داخله",
                    "Not one file, neither here nor further inside",
                ),
            ),
        };
        return out.push(quiet(p, '\u{e0d7}', title, body)).into();
    }
    let visible = app.visible();
    let mut column = Column::new().push(space().height(visible.start as f32 * ROW));
    for i in visible.clone() {
        column = column.push(match app.tab {
            Tab::Folders => folder(app, &app.folders[i], i),
            _ => file(app, app.lines[i], i),
        });
    }
    column = column.push(space().height((rows - visible.end) as f32 * ROW + 12.0));
    // It rises a little into its place.
    let rise = app.feel.away() * RISE;
    let column = container(column).padding(Padding::ZERO.right(STRIP).top(rise));
    // One watcher for the whole list: where the pointer is in it names the row.
    let pointed = mouse_area(column)
        .on_scroll(Message::Wheel)
        .on_move(|at| Message::Point(Some((at.y / ROW) as usize)))
        .on_exit(Message::Point(None));
    let rows = scrollable(pointed)
        .id(LIST)
        .height(Fill)
        .direction(thin())
        .style(scroll(p))
        .on_scroll(Message::Scrolled);
    // The renderer repaints a moved list line by line, going through every line
    // again for each: hundreds of milliseconds a frame. A frame whose box differs,
    // here by less than a tenth of a pixel, it repaints once, as a whole.
    let moved = (app.scroll + app.feel.away() * 1000.0) % 97.0;
    out.push(container(rows).padding(Padding::ZERO.bottom(moved / 1000.0)))
        .into()
}

/// How many characters of a name fit in a row.
fn room(app: &App) -> usize {
    ((list_width(app) - 215.0) / 8.0).max(16.0) as usize
}

/// Where a file is, seen from the folder being looked at.
pub fn place(app: &App, file: &Heavy) -> String {
    let root = app.path.as_deref().unwrap_or(Path::new(""));
    let inside = file.folder.strip_prefix(root).unwrap_or(&file.folder);
    let steps: Vec<_> = inside.iter().map(|s| s.to_string_lossy()).collect();
    match steps.len() {
        0 => t("في المجلد نفسه", "In this folder itself").into(),
        1..=3 => steps.join(" › "),
        n => format!("{} › … › {} › {}", steps[0], steps[n - 2], steps[n - 1]),
    }
}

fn file(app: &App, line: Line, at: usize) -> El<'_> {
    let p = app.p;
    let Some(file) = app.found.as_ref().and_then(|found| found.files.get(line.file as usize)) else {
        return space().height(ROW).into();
    };
    let color = p.kinds[file.kind as usize];
    let tile = container(icon(sign(file.kind as usize), 19.0, p.on_accent))
        .center(38)
        .style(rounded(color, 9.0));
    let room = room(app);

    let mut first = vec![label(named(&file.name, room), 14.5, p.ink).into()];
    if line.copies > 1 {
        first.push(tag(p, words::copies(line.copies as u64), p.accent));
    }
    let root = app.path.as_deref().unwrap_or(Path::new(""));
    if belongs_to_a_program(root, &file.folder) {
        first.push(tag(p, t("تبع برنامج", "Kept by a program").into(), p.ink2));
    }
    if signs::poses(&file.name) {
        first.push(tag(p, t("متنكّر", "In disguise").into(), p.warn));
    }
    let age = deep::age(deep::now(), file.modified);
    let cells = vec![
        tile.into(),
        column![
            cell(flow(first).spacing(8), Fill),
            cell(
                flow(vec![
                    label(
                        words::short(&place(app, file), room.saturating_sub(10).max(22)),
                        12.5,
                        p.ink2
                    )
                    .into(),
                    dot(warmth(age), 6.0),
                    label(words::ago(deep::now(), file.modified), 12.5, p.ink2).into(),
                ])
                .spacing(6),
                Fill
            ),
        ]
        .width(Fill)
        .clip(true)
        .into(),
        weight(words::size(file.size), p),
        icon('\u{e0b9}', 15.0, p.ink2),
    ];
    entry(app, at, cells, Message::Reveal(file.path(), false))
}

fn tag<'a>(p: P, words: String, ink: Color) -> El<'a> {
    container(label(words, 11.5, ink))
        .padding([1, 8])
        .style(rounded(mix(p.surface, ink, 0.12), 8.0))
        .into()
}

fn folder<'a>(app: &'a App, folder: &'a Entry, at: usize) -> El<'a> {
    let p = app.p;
    let known = app.totals.get(&folder.path);
    let room = room(app);
    let mark = donut(p, known.map(|c| &c.print), 38.0);
    let detail = match known {
        None => t("يعدّ…", "Counting…").into(),
        Some(c) if c.files + c.folders == 0 => t("فاضي", "Empty").into(),
        Some(c) if c.folders == 0 => files_line(c.files),
        Some(c) => format!("{} {} {}", files_line(c.files), t("في", "in"), folders_line(c.folders)),
    };
    let size = known.map_or(String::new(), |c| words::size(c.size));
    let cells = vec![
        mark,
        column![
            cell(label(named(&folder.name, room), 14.5, p.ink), Fill),
            cell(label(detail, 12.5, p.ink2), Fill),
        ]
        .width(Fill)
        .clip(true)
        .into(),
        weight(size, p),
        icon(if words::english() { '\u{e06f}' } else { '\u{e06e}' }, 16.0, p.ink2),
    ];
    entry(app, at, cells, Message::Go(folder.path.clone()))
}

/// A size stands next to the mark at the end of its row.
fn weight<'a>(size: String, p: P) -> El<'a> {
    container(label(size, 14.5, p.ink).font(BOLD))
        .width(78)
        .align_x(end())
        .into()
}

/// One row of the list. The light under the pointer comes and goes softly; a
/// press answers at once.
fn entry<'a>(app: &App, at: usize, cells: Vec<El<'a>>, on_press: Message) -> El<'a> {
    let p = app.p;
    let card = button(container(flow(cells).spacing(16)).center_y(Fill))
        .width(Fill)
        .height(ROW - 4.0)
        .padding([0.0, OUT])
        .style(pressed(mix(p.hover, p.ink, 0.12), p.ink, 10.0))
        .on_press(on_press);
    let light = Color {
        a: app.feel.glow(at),
        ..p.hover
    };
    let card = container(card).style(rounded(light, 10.0));
    container(card).padding(Padding::ZERO.vertical(2)).height(ROW).into()
}

fn quiet<'a>(p: P, glyph: char, title: &'a str, body: &'a str) -> El<'a> {
    container(
        column![
            icon(glyph, 34.0, p.ink2),
            text(title).size(18).font(BOLD).color(p.ink),
            text(body).size(14).color(p.ink2),
        ]
        .spacing(8)
        .align_x(Center),
    )
    .center(Fill)
    .padding(24)
    .into()
}

/// "3,204 files", and from a million the short way, so a row is not cut.
fn files_line(n: u64) -> String {
    if n < 1_000_000 {
        words::files(n)
    } else {
        format!("{} {}", words::short_number(n), words::noun_files(n))
    }
}

fn folders_line(n: u64) -> String {
    if n < 1_000_000 {
        words::folders(n)
    } else {
        format!("{} {}", words::short_number(n), t("مجلد", "folders"))
    }
}
