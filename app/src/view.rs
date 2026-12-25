//! Everything on screen, from the top: the hearth with a folder's files as a bed
//! of coals, and below it what the chosen coals are made of.
//! Arabic runs from the right and English from the left; `flow` and `start` decide.

use std::path::Path;

use iced::{
    alignment::{Horizontal, Vertical},
    gradient,
    widget::{
        button, column, container, mouse_area, opaque, row, scrollable, space, stack, text, text::Wrapping, toggler,
        Column, Row,
    },
    Background, Center, Color, Element, Fill, Padding, Radians,
};
use re_arrange_core::{
    deep::{self, belongs_to_a_program, Heavy, AGES},
    scan::Print,
    signs, Entry, KINDS, PAPERS,
};

use crate::{
    bed::{warmth, Bed, COALS},
    kofi::Cup,
    papers::Papers,
    style::*,
    system,
    updates::Asked,
    words::{self, t},
    work, App, Line, Message, Status, Tab, LIST, ROW,
};

type El<'a> = Element<'a, Message>;

const BAR: f32 = 56.0;
const HERO: f32 = 88.0;
const FOOT: f32 = 58.0;
const TABS: f32 = 56.0;
/// The one line that everything in the window starts and ends on.
const EDGE: f32 = 32.0;
/// How far the ground of a button reaches past its words. A button on the edge
/// steps out by this much, so that its words are on the line and not its ground.
const OUT: f32 = 12.0;
/// The scroll bar has this strip to itself, whether it is there or not.
const STRIP: f32 = 12.0;
const HEAPS: f32 = 16.0;
const SIDE: f32 = 284.0;
/// The heaps of files nobody has changed for over a year.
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

/// The coals get what the window can spare, and the list always keeps some rows.
fn bed_height(app: &App) -> f32 {
    (app.size.height * 0.25).clamp(120.0, 300.0).round()
}

pub fn window(app: &App) -> El<'_> {
    let p = app.p;
    let below: El = match (&app.path, &app.status) {
        (None, _) => quiet(
            p,
            '\u{e247}',
            t("اختر مجلد من فوق", "Choose a folder above"),
            t("أو اسحبه وأفلته هنا", "or drag one into this window"),
        ),
        (_, Status::Failed(why)) => quiet(
            p,
            '\u{e193}',
            t("ما قدرنا نفتح هذا المجلد", "This folder could not be opened"),
            why,
        ),
        // Each column has the strip of its scroll bar on its right, in both languages.
        _ => container(flow(vec![side(app), list(app)]).align_y(Vertical::Top).spacing(OUT))
            .padding(Padding::ZERO.left(EDGE - OUT).right(EDGE - OUT - STRIP))
            .into(),
    };
    let mut layers = vec![column![
        hearth(app),
        container(below).width(Fill).height(Fill).style(fill(p.surface))
    ]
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

// -------------------------------------------------------------------- hearth

fn hearth(app: &App) -> El<'_> {
    let p = app.p;
    let night = gradient::Linear::new(Radians(std::f32::consts::PI))
        .add_stop(0.0, p.rail)
        .add_stop(0.45, p.rail)
        .add_stop(1.0, p.hearth);
    let shown = app.shown;
    let bed = Bed {
        cache: &app.bed,
        coals: shown.coals,
        strong: shown.strong,
        lit: shown.lit,
        ground: mix(p.rail, p.hearth, 0.6),
        from_right: !words::english(),
        pad: EDGE,
        gap: HEAPS,
        foot: FOOT,
        press: Message::Age,
    }
    .view(bed_height(app) + FOOT);
    let ages = (0..AGES).map(|age| foot(app, age)).collect();
    container(column![
        bar(app),
        hero(app),
        stack![
            bed,
            column![
                space().height(bed_height(app)),
                container(flow(ages).spacing(HEAPS).height(FOOT)).padding([0.0, EDGE]),
            ]
        ],
    ])
    .style(move |_| container::Style {
        background: Some(Background::Gradient(night.into())),
        ..Default::default()
    })
    .into()
}

/// The places to look at, and whether the numbers are running.
fn bar(app: &App) -> El<'_> {
    let p = app.p;
    let roomy = app.size.width >= 1130.0;
    let place = |name: String, path: &Path| -> El<'_> {
        let here = app.path.as_deref() == Some(path);
        let ink = if here { WIRE } else { p.rail_dim };
        button(label(name, 14.0, ink))
            .padding([6.0, OUT])
            .style(press(here.then_some(p.rail_hover), p.rail_hover, ink, 8.0))
            .on_press(Message::Go(path.into()))
            .into()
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
    for (name, path) in &app.places {
        parts.push(place(t(name[0], name[1]).into(), path));
    }
    for path in &app.drives {
        let name = path.display().to_string();
        let name = name.trim_end_matches(['\\', ':']);
        parts.push(place(if name.is_empty() { "/" } else { name }.into(), path));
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

    let (light, state) = match (cfg!(windows), app.numbers, &app.ready) {
        (_, _, Some(_)) => (WIRE, t("وصل إصدار جديد", "A new version is here")),
        (true, true, _) => (WIRE, t("شغّالة في الخلفية", "On in the background")),
        (true, false, _) => (p.rail_dim, t("متوقفة في الخلفية", "Off in the background")),
        _ => (WIRE, t("الخيارات", "Options")),
    };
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
    let first = if roomy { EDGE } else { EDGE - OUT };
    let (left, right) = if words::english() { (first, EDGE) } else { (EDGE, first) };
    container(flow(parts).spacing(2))
        .padding(Padding::ZERO.left(left).right(right))
        .center_y(BAR)
        .into()
}

/// The folder in a few words, and the one thing worth knowing about it.
fn hero(app: &App) -> El<'_> {
    let p = app.p;
    let Some(path) = &app.path else {
        return space().height(HERO).into();
    };
    let up = path.parent().map(|above| {
        let name = work::title(above);
        button(
            flow(vec![
                icon('\u{e04a}', 13.0, p.rail_dim),
                label(words::short(name.trim_end_matches('\\'), 26), 13.0, p.rail_dim).into(),
            ])
            .spacing(4),
        )
        .padding([2, 8])
        .style(press(None, p.rail_hover, p.rail_dim, 6.0))
        .on_press(Message::Up)
    });
    let name = work::title(path);
    let title = label(words::short(name.trim_end_matches('\\'), 34), 30.0, p.rail_ink).font(BOLD);

    let (files, size) = (app.shown.files.round() as u64, app.shown.size as u64);
    let count = match app.status {
        Status::Failed(_) => String::new(),
        Status::Done(_) if files == 0 => t("المجلد فاضي", "Nothing here").into(),
        _ => words::led(format!(
            "{} {} {}",
            words::weight(size),
            t("في", "in"),
            words::files(files)
        )),
    };
    let old = app.sum(|age| OLD & (1 << age) != 0, None);
    let note: El = match &app.status {
        Status::Scanning => label(t("يعدّ الملفات…", "Counting…"), 14.0, WIRE).into(),
        Status::Done(_) if old.1 > 0 => {
            let on = app.picked == OLD;
            let old = button(label(
                words::led(format!(
                    "{} {}",
                    words::weight(old.1),
                    t("ما تعدّلت من أكثر من سنة", "not changed for over a year")
                )),
                14.0,
                WIRE,
            ))
            .padding([5.0, OUT])
            .style(press(
                Some(mix(p.rail, WIRE, if on { 0.26 } else { 0.10 })),
                mix(p.rail, WIRE, 0.20),
                WIRE,
                8.0,
            ))
            .on_press(Message::Old);
            let each = words::weight((size as f64 / COALS) as u64);
            let scale: El = if app.size.width < 1130.0 {
                space().into()
            } else {
                let heaped = t("الأكوام حسب آخر تعديل، وكل جمرة", "Heaped by last change, each coal is");
                label(format!("{heaped} {each}"), 13.0, p.rail_dim).into()
            };
            flow(vec![scale, old.into()]).spacing(16).into()
        }
        _ => space().into(),
    };
    // Its mark is 13 wide in a ground of 32, so 9 of that ground is past the line.
    let (left, right) = if words::english() { (8.0, 9.0) } else { (9.0, 8.0) };
    let again = button(container(icon('\u{e145}', 16.0, p.rail_dim)).center(Fill))
        .width(32)
        .height(32)
        .padding(0)
        .style(press(None, p.rail_hover, p.rail_ink, 8.0))
        .on_press(Message::Reload);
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
            column![
                container(label(count, 19.0, p.rail_ink).font(BOLD))
                    .width(Fill)
                    .align_x(end()),
                container(note).width(Fill).align_x(end()),
            ]
            .spacing(8)
            .width(Fill)
            .into(),
            again.into(),
        ])
        .spacing(8),
    )
    .padding(Padding::ZERO.left(EDGE - left).right(EDGE - right))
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

/// What a heap is and what it weighs.
fn foot(app: &App, age: usize) -> El<'_> {
    let p = app.p;
    let (files, size) = app.sum(|a| a == age, app.kind);
    let on = app.picked != 0 && app.has(age);
    let ink = match (files, app.has(age)) {
        (0, _) | (_, false) => p.rail_dim,
        _ => p.rail_ink,
    };
    let size = if files == 0 { "-".into() } else { words::size(size) };
    // The glow reaches these, so they are brighter than quiet words elsewhere.
    let name = if on { WIRE } else { mix(p.rail_dim, p.rail_ink, 0.45) };
    let words = column![label(age_name(age), 13.0, name), label(size, 15.0, ink).font(BOLD)]
        .spacing(0)
        .align_x(Center);
    container(
        button(container(words).center_x(Fill))
            .width(Fill)
            .padding([5, 4])
            .style(press(on.then_some(p.rail_hover), p.rail_hover, ink, 8.0))
            .on_press_maybe((files > 0).then_some(Message::Age(age))),
    )
    .width(Fill)
    .padding([2, 0])
    .into()
}

// ------------------------------------------------------------------- options

/// The things that go on without this window, the language and the version.
fn options(app: &App) -> El<'_> {
    let p = app.p;
    let option = |name: &'static str, on: bool, say: fn(bool) -> Message, about: &'static str| {
        column![
            flow(vec![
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
                t("الأرقام على المجلدات", "Numbers on folders"),
                app.numbers,
                Message::Numbers,
                t(
                    "تطلع وأنت تتصفح، حتى لو قفلت هالنافذة",
                    "Shown while you browse, even with this window closed",
                ),
            ))
            .push(option(
                t("التشغيل مع ويندوز", "Start with Windows"),
                app.starts,
                Message::Start,
                t("ترجع لحالها كل ما فتحت الجهاز", "Back whenever the computer starts"),
            ));
    }
    all = all.push(option(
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

// --------------------------------------------------------------------- kinds

/// What the chosen heaps are made of. Each line narrows the list to its kind.
fn side(app: &App) -> El<'_> {
    let p = app.p;
    let mut kinds: Vec<_> = (0..KINDS.len())
        .map(|k| (k, app.sum(|age| app.has(age), Some(k))))
        .filter(|(k, (files, _))| *files > 0 || app.kind == Some(*k))
        .collect();
    kinds.sort_by_key(|(_, (files, size))| std::cmp::Reverse((*size, *files)));
    let most = kinds.first().map_or(1, |(_, (_, size))| (*size).max(1));

    let mut lines = Column::new().spacing(2);
    for (k, (files, size)) in kinds {
        let on = app.kind == Some(k);
        let faint = app.kind.is_some() && !on;
        let color = if faint {
            mix(p.kinds[k], p.surface, 0.62)
        } else {
            p.kinds[k]
        };
        let ink = if faint { p.ink2 } else { p.ink };
        let share = ((size as f64 / most as f64 * 1000.0) as u16).max(4);
        let bar = flow(vec![
            container(space().height(4))
                .width(iced::FillPortion(share))
                .style(rounded(color, 2.0))
                .into(),
            space().width(iced::FillPortion(1001 - share.min(1000))).into(),
        ]);
        let words = flow(vec![
            label(words::kind(KINDS[k]), 14.0, ink).into(),
            label(words::number(files), 12.5, p.ink2).into(),
            gap(),
            label(words::size(size), 13.5, ink).font(BOLD).into(),
        ])
        .spacing(8);
        lines = lines.push(
            button(column![words, bar].spacing(4))
                .width(Fill)
                .padding([5.0, OUT])
                .style(press(on.then_some(p.tint), p.hover, ink, 8.0))
                .on_press(Message::Kind(k)),
        );
    }
    column![
        container(label(t("الأنواع", "Kinds"), 15.0, p.ink).font(BOLD))
            .width(Fill)
            .align_x(start())
            .padding(Padding::ZERO.left(OUT).right(OUT + STRIP))
            .center_y(TABS),
        scrollable(container(lines).padding(Padding::ZERO.right(STRIP)))
            .height(Fill)
            .direction(thin())
            .style(scroll(p)),
    ]
    .width(SIDE)
    .into()
}

fn thin() -> scrollable::Direction {
    scrollable::Direction::Vertical(scrollable::Scrollbar::new().width(6).scroller_width(6).margin(2))
}

// ---------------------------------------------------------------------- list

fn list(app: &App) -> El<'_> {
    let p = app.p;
    let tab = |name: String, tab: Tab| -> El<'_> {
        let on = app.tab == tab;
        let ink = if on { p.ink } else { p.ink2 };
        button(label(name, 15.0, ink).font(if on { BOLD } else { FONT }))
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
            format!("{name} {}", words::number(n))
        }
    };
    let mut head = vec![
        tab(t("الأثقل", "Heaviest").into(), Tab::Files),
        tab(with(t("يمكن مكررة", "Possible copies"), twins), Tab::Twins),
        tab(with(t("المجلدات", "Folders"), app.folders.len() as u64), Tab::Folders),
        gap(),
    ];
    if app.picked != 0 || app.kind.is_some() {
        let mut what: Vec<&str> = app.kind.map(|k| words::kind(KINDS[k])).into_iter().collect();
        if app.picked == OLD {
            what.push(t("أقدم من سنة", "Over a year"));
        } else {
            what.extend((0..AGES).filter(|a| app.picked & (1 << a) != 0).map(age_name));
        }
        head.push(
            button(
                flow(vec![
                    label(what.join(t("، ", ", ")), 13.5, p.accent).into(),
                    label("✕", 12.0, p.accent).into(),
                ])
                .spacing(8),
            )
            .padding([5.0, OUT])
            .style(press(Some(p.tint), mix(p.tint, p.accent, 0.12), p.accent, 14.0))
            .on_press(Message::All)
            .into(),
        );
    }
    // The ground of what is chosen can be seen, so that is what ends on the line.
    let (left, right) = if words::english() {
        (0.0, STRIP + OUT)
    } else {
        (OUT, STRIP)
    };
    let mut out = column![container(flow(head).spacing(4))
        .padding(Padding::ZERO.left(left).right(right))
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
            Tab::Folders => folder(app, &app.folders[i]),
            _ => file(app, app.lines[i]),
        });
    }
    column = column.push(space().height((rows - visible.end) as f32 * ROW + 12.0));
    out.push(
        scrollable(container(column).padding(Padding::ZERO.right(STRIP)))
            .id(LIST)
            .height(Fill)
            .direction(thin())
            .style(scroll(p))
            .on_scroll(Message::Scrolled),
    )
    .into()
}

/// How many characters of a name fit in a row.
fn room(app: &App) -> usize {
    ((app.size.width - 2.0 * EDGE - SIDE - 380.0) / 8.2).max(12.0) as usize
}

/// Where a file is, seen from the folder being looked at.
fn place(app: &App, file: &Heavy) -> String {
    let root = app.path.as_deref().unwrap_or(Path::new(""));
    let inside = file.folder.strip_prefix(root).unwrap_or(&file.folder);
    let steps: Vec<_> = inside.iter().map(|s| s.to_string_lossy()).collect();
    match steps.len() {
        0 => t("في المجلد نفسه", "In this folder itself").into(),
        1..=3 => steps.join(" › "),
        n => format!("{} › … › {} › {}", steps[0], steps[n - 2], steps[n - 1]),
    }
}

fn file(app: &App, line: Line) -> El<'_> {
    let p = app.p;
    let Some(file) = app.found.as_ref().and_then(|found| found.files.get(line.file as usize)) else {
        return space().height(ROW).into();
    };
    let color = p.kinds[file.kind as usize];
    let ext = file.name.rsplit_once('.').map_or("", |(_, ext)| ext).to_uppercase();
    let tile = container(
        label(
            if ext.chars().count() > 4 { String::new() } else { ext },
            10.5,
            p.on_front,
        )
        .font(BOLD),
    )
    .center(38)
    .style(rounded(mix(color, Color::BLACK, 0.16), 9.0));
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
            cell(label(words::short(&place(app, file), room + 8), 12.5, p.ink2), Fill),
        ]
        .width(Fill)
        .clip(true)
        .into(),
        cell(
            flow(vec![
                dot(warmth(age), 7.0),
                label(words::ago(deep::now(), file.modified), 13.0, p.ink2).into(),
            ])
            .spacing(8),
            118,
        ),
        weight(words::size(file.size), p),
        icon('\u{e0b9}', 15.0, p.ink2),
    ];
    entry(p, cells, Message::Reveal(file.path(), false))
}

fn tag<'a>(p: P, words: String, ink: Color) -> El<'a> {
    container(label(words, 11.5, ink))
        .padding([1, 8])
        .style(rounded(mix(p.surface, ink, 0.12), 8.0))
        .into()
}

fn folder<'a>(app: &'a App, folder: &'a Entry) -> El<'a> {
    let p = app.p;
    let known = app.totals.get(&folder.path);
    let room = room(app);
    let (print, grown) = known.map_or((None, 0.0), |(c, since)| (Some(&c.print), app.grown(*since)));
    let mark = Papers {
        papers: papers(p, print, |h| (0.24 + 0.6 * h) * grown),
        front: 13.0,
        front_color: p.front,
        split: 0.0,
        from_right: !words::english(),
    }
    .view(76.0, 38.0);
    let detail = match known {
        None => t("يعدّ…", "Counting…").into(),
        Some((c, _)) if c.files + c.folders == 0 => t("فاضي", "Empty").into(),
        Some((c, _)) if c.folders == 0 => words::files(c.files),
        Some((c, _)) => format!(
            "{} {} {}",
            words::files(c.files),
            t("في", "in"),
            words::folders(c.folders)
        ),
    };
    let size = known.map_or(String::new(), |(c, _)| words::size(c.size));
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
    entry(p, cells, Message::Go(folder.path.clone()))
}

/// A size stands next to the mark at the end of its row.
fn weight<'a>(size: String, p: P) -> El<'a> {
    container(label(size, 14.5, p.ink).font(BOLD))
        .width(78)
        .align_x(end())
        .into()
}

fn entry<'a>(p: P, cells: Vec<El<'a>>, on_press: Message) -> El<'a> {
    let card = button(container(flow(cells).spacing(16)).center_y(Fill))
        .width(Fill)
        .height(ROW - 4.0)
        .padding([0.0, OUT])
        .style(press(None, p.hover, p.ink, 10.0))
        .on_press(on_press);
    container(card).padding(Padding::ZERO.vertical(2)).height(ROW).into()
}

fn papers(p: P, print: Option<&Print>, height: impl Fn(f32) -> f32) -> [(f32, Color); PAPERS] {
    let mut out = [(0.0, p.track); PAPERS];
    for (slot, paper) in out.iter_mut().zip(print.into_iter().flatten()) {
        if let Some((kind, weight)) = paper {
            *slot = (height(*weight as f32 / 15.0), p.kinds[*kind as usize]);
        }
    }
    out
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
