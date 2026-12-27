//! Drives the real window contents without a window: clicks what a reader
//! would click, and can save a picture of the result.
//!
//! `RE_ARRANGE_SHOTS=<folder> cargo test -p re-arrange` writes the pictures.

use super::*;
use iced::advanced::widget::Tree;
use iced::futures::StreamExt;
use iced_test::simulator::Simulator;
use std::fs;
use words::TURN;

struct Window {
    app: App,
}

impl Window {
    fn open(english: bool, folder: Option<PathBuf>) -> Self {
        let (mut app, _) = App::new();
        words::set_english(english);
        app.motion = false;
        app.aim();
        let mut window = Window { app };
        if let Some(folder) = folder {
            window.send(Message::Go(folder));
        }
        window
    }

    /// Applies a message, then whatever background work it would have started.
    fn send(&mut self, message: Message) {
        let _ = self.app.update(message.clone());
        if let Message::Go(path) = message {
            let (_job, events) = work::scan(path, self.app.scanner.clone());
            let events: Vec<_> = iced::futures::executor::block_on(events.collect());
            for event in events {
                let id = self.app.scan;
                let _ = self.app.update(Message::Scanned(id, event));
            }
        }
    }

    fn ui(&self) -> Simulator<'_, Message> {
        let settings = iced::Settings {
            fonts: vec![
                include_bytes!("../assets/plex-400.ttf").as_slice().into(),
                include_bytes!("../assets/plex-600.ttf").as_slice().into(),
                include_bytes!("../assets/icons.ttf").as_slice().into(),
            ],
            default_font: style::FONT,
            ..Default::default()
        };
        Simulator::with_size(settings, self.app.size, view::window(&self.app))
    }

    fn click(&mut self, what: &str) {
        let mut ui = self.ui();
        ui.click(what)
            .unwrap_or_else(|e| panic!("cannot click {what:?}: {e:?}"));
        let messages: Vec<_> = ui.into_messages().collect();
        assert!(!messages.is_empty(), "nothing happens on {what:?}");
        for message in messages {
            self.send(message);
        }
    }

    fn sees(&self, what: &str) -> bool {
        self.ui().find(what).is_ok()
    }

    fn shoot(&mut self, name: &str) {
        let Some(folder) = std::env::var_os("RE_ARRANGE_SHOTS").map(PathBuf::from) else {
            return;
        };
        let p = self.app.p;
        let picture = self.ui().snapshot(&style::theme(p)).unwrap();
        picture.matches_image(folder.join(name)).unwrap();
    }
}

struct Temp(PathBuf);

impl Temp {
    fn new(name: &str) -> Self {
        let folder = std::env::temp_dir().join(format!("re-arrange-ui-{name}-{}", std::process::id()));
        // The days say how long ago each was changed.
        let file = |path: &str, size: u64, days: u64| {
            let path = folder.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            let file = fs::File::create(path).unwrap();
            file.set_len(size).unwrap();
            let then = std::time::SystemTime::now() - Duration::from_secs(days * 86_400 + 60);
            file.set_modified(then).unwrap();
        };
        for i in 1..=34 {
            file(
                &format!("معسكر التصميم/شعارات/شعار {i}.ai"),
                2_400_000 + i * 90_000,
                i / 4,
            );
        }
        for i in 1..=60 {
            file(
                &format!("معسكر التصميم/شعارات/تصدير {i}.png"),
                200_000 + i * 9_000,
                10 + i / 4,
            );
        }
        for i in 1..=22 {
            file(
                &format!("معسكر التصميم/دروس/درس {i}.mp4"),
                1_400_000 + i * 70_000,
                40 + i * 4,
            );
        }
        for i in 1..=14 {
            file(
                &format!("معسكر التصميم/دروس/ملزمة {i}.pdf"),
                900_000 + i * 50_000,
                120 + i,
            );
        }
        for i in 1..=120 {
            file(&format!("website/src/components/Card{i}.tsx"), 1_000 + i * 60, i);
        }
        for i in 1..=45 {
            file(&format!("website/public/image {i}.webp"), 60_000 + i * 3_000, 200 + i);
        }
        for i in 1..=80 {
            file(&format!("صور المنتجات/منتج {i}.jpg"), 700_000 + i * 11_000, 380 + i * 3);
        }
        for i in 1..=9 {
            file(
                &format!("نسخ احتياطية/backup {i}.zip"),
                5_000_000 + i * 100_000,
                900 + i,
            );
        }
        fs::create_dir_all(folder.join("فاضي")).unwrap();
        file("setup.exe", 6_300_000, 2);
        file("غلاف.psd", 8_800_000, 5);
        file("معسكر التصميم/غلاف.psd", 8_800_000, 900);
        file("نسخ احتياطية/غلاف.psd", 8_800_000, 420);
        file("website/node_modules/kit/engine.wasm", 7_700_000, 300);
        file(
            "Brand Guidelines final version approved by client (2).pdf",
            2_200_000,
            700,
        );
        Temp(folder)
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn the_halo_tells_what_lies_there() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let temp = Temp::new("halo");
    let mut w = Window::open(false, Some(temp.0.clone()));
    w.shoot("ar-halo");
    assert_eq!(w.app.files, 390);
    assert_eq!(w.app.halo.scene.files, 390);
    assert_eq!(w.app.halo.scene.arcs.len(), 7);
    assert!(!w.sees("غلاف.psd"), "the list waits to be asked for");

    // A kind closes the ring, and its heaviest files lie on it.
    w.send(Message::Over(Some(halo::Spot::Kind(3))));
    w.shoot("ar-over");
    w.send(Message::Over(None));
    w.send(Message::Kind(3));
    assert_eq!(w.app.beads.len(), 8);
    w.shoot("ar-beads");
    w.send(Message::Key(Named::Escape));
    assert_eq!((w.app.kind, w.app.beads.len()), (None, 0));

    w.click("قائمة الملفات");
    assert!(w.sees("غلاف.psd") && w.sees("تبع برنامج"));
    w.shoot("ar-list");

    // An age, then a kind within it.
    w.click("أقدم");
    assert_eq!(w.app.picked, 1 << 6);
    assert_eq!(w.app.lines.len(), 10, "nine backups and a cover");
    assert!(w.sees("قبل سنتين") && !w.sees("setup.exe"));
    w.shoot("ar-age");
    w.send(Message::Kind(6));
    assert_eq!(w.app.lines.len(), 9);
    w.send(Message::Key(Named::Escape));
    assert_eq!((w.app.picked, w.app.kind), (0, None));

    let old = words::size(w.app.sum(|age| view::OLD & (1 << age) != 0, None).1);
    w.click(&words::led(format!(
        "{}{old} ما تعدّلت من أكثر من سنة",
        words::t("\u{200e}", "")
    )));
    assert_eq!(w.app.lines.len(), 92, "80 pictures, 9 backups, 2 covers and a guide");
    assert!(w.app.halo.scene.old);
    w.shoot("ar-old");
    w.send(Message::Kind(0));
    assert_eq!(w.app.lines.len(), 80);
    w.send(Message::Key(Named::Escape));
    w.send(Message::Key(Named::Escape));
    assert!(!w.app.list);
}

#[test]
fn copies_and_folders_have_lists_of_their_own() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let temp = Temp::new("lists");
    let mut w = Window::open(false, Some(temp.0.clone()));
    w.send(Message::List(true));
    w.click("يمكن مكررة 1");
    assert_eq!(w.app.lines.len(), 3);
    assert!(w.sees("3 نسخ") && w.sees("نسخ احتياطية"));
    w.shoot("ar-copies");

    w.click("المجلدات 5");
    assert_eq!(w.app.folders[0].name, "معسكر التصميم", "the heaviest comes first");
    assert!(w.sees("166 ملف في 5 مجلدات"));
    w.shoot("ar-folders");
    w.click("فاضي");
    assert_eq!(w.app.path, Some(temp.0.join("فاضي")));
    assert!(w.sees("ما فيه مجلدات داخلية"));
    w.send(Message::Tab(Tab::Files));
    assert!(w.sees("المجلد فاضي"));
    w.shoot("ar-empty");
    w.send(Message::Key(Named::Backspace));
    assert_eq!(w.app.path, Some(temp.0.clone()));
}

#[test]
fn a_press_on_the_ring_chooses_a_kind() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let temp = Temp::new("press");
    for english in [false, true] {
        let w = Window::open(english, Some(temp.0.clone()));
        // Down the middle of the window from under the folder's name, the first
        // thing to take a press is the ring or the name of one of its kinds.
        let found = (140..420).step_by(6).find_map(|y| {
            let mut ui = w.ui();
            ui.point_at(iced::Point::new(610.0, y as f32));
            ui.simulate(iced_test::simulator::click());
            let asked: Vec<_> = ui.into_messages().collect();
            asked.into_iter().find(|m| matches!(m, Message::Kind(_)))
        });
        assert!(found.is_some(), "nothing on the ring takes a press");
    }
    words::set_english(false);
}

#[test]
fn english_reads_the_other_way() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let temp = Temp::new("english");
    let mut w = Window::open(true, Some(temp.0.clone()));
    // Finder counts in thousands, the others in 1024s, and so does the program.
    let all = ["401 MB", "420 MB"][cfg!(target_os = "macos") as usize];
    assert_eq!(words::size(w.app.halo.scene.size), all);
    w.shoot("en-halo");
    w.click("List of files");
    assert!(w.sees("Heaviest"));
    w.shoot("en-list");
    w.send(Message::Options(true));
    assert!(w.sees("Start with Windows") || !cfg!(windows));
    w.shoot("en-options");
    w.send(Message::Options(false));
    w.app.size = Size::new(960.0, 560.0);
    w.shoot("en-small");
    w.send(Message::List(false));
    w.shoot("en-small-halo");
    words::set_english(false);
}

#[test]
fn whole_screen_states() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let temp = Temp::new("states");
    let mut w = Window::open(false, None);
    assert!(w.sees("اختر مجلد من فوق"));
    w.shoot("ar-welcome");
    w.send(Message::Go(temp.0.join("not here")));
    assert!(w.sees("ما قدرنا نفتح هذا المجلد"));
    w.shoot("ar-failed");
    w.send(Message::Go(temp.0.clone()));
    w.send(Message::Options(true));
    w.shoot("ar-options");
    w.send(Message::Options(false));
    w.send(Message::Dragging(true));
    w.shoot("ar-drop");
}

/// Only what the switches ask for: carrying it out would start or stop the
/// numbers on the computer that runs the tests.
#[cfg(windows)]
#[test]
fn everything_has_a_switch() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    for on in [true, false] {
        let mut window = Window::open(true, None);
        (window.app.numbers, window.app.starts, window.app.menu) = (on, on, on);
        window.app.updates = Some(on);
        window.app.options = true;
        for (name, right) in [
            (
                "Numbers on folders",
                (|m| matches!(m, Message::Numbers(_))) as fn(&Message) -> bool,
            ),
            ("Start with Windows", |m| matches!(m, Message::Start(_))),
            ("Right-click menu", |m| matches!(m, Message::Menu(_))),
            ("Automatic updates", |m| matches!(m, Message::Updates(_))),
        ] {
            let mut ui = window.ui();
            let label = ui.find(name).unwrap().bounds();
            // The switch is at the far end of the line its name is on.
            ui.point_at(iced::Point::new(1160.0, label.center_y()));
            ui.simulate(iced_test::simulator::click());
            let asked: Vec<_> = ui.into_messages().collect();
            assert!(asked.len() == 1 && right(&asked[0]), "{name}: {asked:?}");
            let (Message::Numbers(wish) | Message::Start(wish) | Message::Menu(wish) | Message::Updates(wish)) =
                asked[0]
            else {
                unreachable!()
            };
            assert_ne!(wish, on, "{name}");
        }
    }
}

/// The way to support the program is quiet, and it only opens a page.
#[test]
fn support_and_disguise_are_shown() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    assert!(system::SUPPORT.is_empty() || system::SUPPORT.starts_with("https://"));
    assert!(!system::SUPPORT.contains(char::is_whitespace));
    for english in [false, true] {
        let temp = Temp::new(if english { "posing-en" } else { "posing-ar" });
        let posing = fs::File::create(temp.0.join("Invoice.pdf.exe")).unwrap();
        posing.set_len(300_000_000).unwrap();
        let mut w = Window::open(english, Some(temp.0.clone()));
        w.send(Message::List(true));
        assert!(!w.sees(["ادعم الأداة", "Support"][english as usize]));
        assert!(w.sees(["متنكّر", "In disguise"][english as usize]));
        w.shoot(["ar-posing", "en-posing"][english as usize]);
        w.app.options = true;
        if system::SUPPORT.is_empty() {
            continue;
        }
        let mut ui = w.ui();
        ui.click(["ادعم الأداة", "Support"][english as usize]).unwrap();
        assert!(matches!(ui.into_messages().collect::<Vec<_>>()[..], [Message::Support]));
    }
    words::set_english(false);
}

/// The one button about new versions says how it stands, and does the next thing.
#[test]
fn a_new_version_is_told_of_and_opened() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    for english in [false, true] {
        let temp = Temp::new(if english { "news-en" } else { "news-ar" });
        let name = |what: &str| format!("{}-{what}", if english { "en" } else { "ar" });
        let mut w = Window::open(english, Some(temp.0.clone()));
        w.app.options = true;
        w.app.updates = None;
        assert!(
            !w.sees(["ابحث عن إصدار جديد", "Look for a new version"][english as usize]),
            "no place to look in"
        );
        w.app.updates = Some(true);
        let mut says = |asked, words: [&str; 2], next: Option<fn(&Message) -> bool>| {
            w.app.asked = asked;
            let mut ui = w.ui();
            ui.click(words[english as usize]).unwrap();
            let messages: Vec<_> = ui.into_messages().collect();
            match next {
                Some(right) => assert!(matches!(&messages[..], [one] if right(one)), "{words:?}: {messages:?}"),
                None => assert!(messages.is_empty(), "{words:?}: {messages:?}"),
            }
        };
        let ask: Option<fn(&Message) -> bool> = Some(|m| matches!(m, Message::Ask));
        says(None, ["ابحث عن إصدار جديد", "Look for a new version"], ask);
        says(Some(updates::Asked::Looking), ["أبحث...", "Looking..."], None);
        says(
            Some(updates::Asked::Latest),
            ["عندك آخر إصدار", "You have the latest version"],
            ask,
        );
        says(
            Some(updates::Asked::Failed),
            ["ما قدرت أتصل، اضغط للمحاولة", "Could not connect, press to try again"],
            ask,
        );
        says(
            Some(updates::Asked::Shut),
            [
                "فيه إصدار جديد، بس المجلد مقفول",
                "There is one, but this folder is locked",
            ],
            None,
        );
        w.app.asked = None;
        w.shoot(&name("updates"));
        w.app.ready = Some("1.1.0".into());
        w.shoot(&name("ready"));
        assert!(w.sees(["وصل إصدار جديد", "A new version is here"][english as usize]));
        let mut ui = w.ui();
        ui.click(["افتح Version 1.1.0", "Open Version 1.1.0"][english as usize])
            .unwrap();
        assert!(matches!(ui.into_messages().collect::<Vec<_>>()[..], [Message::Renew]));
        w.app.ready = None;
        w.app.news = Some(["الهالة صارت أسرع، والنقر أدق.".into(), "The halo is faster.".into()]);
        w.app.size = Size::new(960.0, 560.0);
        assert!(
            w.sees(concat!("Version ", env!("CARGO_PKG_VERSION"))),
            "it fits into the smallest window"
        );
        w.shoot(&name("news"));
    }
    words::set_english(false);
}

#[test]
fn the_way_back_and_forward_again() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let temp = Temp::new("back");
    let mut w = Window::open(false, Some(temp.0.clone()));
    assert!(w.app.past.is_empty(), "nothing lies behind the first folder");
    let inside = temp.0.join("website");
    w.send(Message::Go(inside.clone()));
    assert_eq!(w.app.past, std::slice::from_ref(&temp.0));
    let _ = w.app.update(Message::Previous);
    assert_eq!(w.app.path.as_ref(), Some(&temp.0));
    // What was counted before is there at once, with nothing to wait for.
    assert!(matches!(w.app.status, Status::Done(_)));
    assert!(w.app.files > 0 && !w.app.folders.is_empty() && !w.app.totals.is_empty());
    let _ = w.app.update(Message::Next);
    assert_eq!(w.app.path.as_ref(), Some(&inside));
    // With nothing ahead, forward stays where it is.
    let _ = w.app.update(Message::Next);
    assert_eq!(w.app.path.as_ref(), Some(&inside));
    // Going somewhere new forgets what lay ahead.
    let _ = w.app.update(Message::Previous);
    w.send(Message::Go(temp.0.join("فاضي")));
    let _ = w.app.update(Message::Next);
    assert_eq!(w.app.path.as_ref(), Some(&temp.0.join("فاضي")));
}

#[test]
fn a_remembered_folder_is_counted_again_without_a_blink() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let temp = Temp::new("again");
    let mut w = Window::open(false, Some(temp.0.clone()));
    let before = w.app.files;
    w.send(Message::Go(temp.0.join("website")));
    fs::write(temp.0.join("new.txt"), "x").unwrap();
    // Sent like this, the screen is filled from memory and the count comes after.
    w.send(Message::Go(temp.0.clone()));
    assert_eq!(w.app.files, before + 1, "the new file is counted");
    // Counting again when asked forgets what was remembered.
    let _ = w.app.update(Message::Reload);
    assert!(matches!(w.app.status, Status::Scanning));
    assert_eq!(w.app.files, 0);
}

/// Folders of every awkward sort, sizes from a sliver to a wall, and hundreds of
/// presses in no order at all: every picture on the way has to be drawn.
#[test]
fn nothing_breaks_whatever_is_pressed_at_any_size() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let temp = Temp::new("rough");
    let odd = temp.0.join("odd");
    fs::create_dir_all(odd.join("one")).unwrap();
    fs::write(odd.join("one").join("a"), "").unwrap();
    fs::create_dir_all(odd.join("none")).unwrap();
    for i in 0..3 {
        fs::write(odd.join("none").join(format!("empty {i}.txt")), "").unwrap();
    }
    let long = "اسم طويل جدا ".repeat(6).trim().to_string();
    fs::create_dir_all(odd.join(&long)).unwrap();
    fs::write(odd.join(&long).join(format!("{long}.psd")), "x").unwrap();
    for i in 0..30 {
        fs::create_dir_all(odd.join(format!("folder {i}"))).unwrap();
    }
    let folders = [
        temp.0.clone(),
        odd.clone(),
        odd.join("one"),
        odd.join("none"),
        odd.join("folder 1"),
        odd.join(&long),
        temp.0.join("no such folder"),
    ];
    let sizes = [
        (960, 560),
        (980, 600),
        (1220, 760),
        (1920, 1040),
        (2560, 1400),
        (400, 300),
        (60, 40),
    ];
    let mut seed: u64 = 7;
    let mut roll = move |below: usize| {
        seed = seed * 16_807 % 2_147_483_647;
        seed as usize % below
    };
    let mut w = Window::open(false, Some(temp.0.clone()));
    // A longer beating, when asked for.
    let steps = std::env::var("RE_ARRANGE_ROUGH")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(60);
    for step in 0..steps {
        match roll(16) {
            0 => w.send(Message::Go(folders[roll(folders.len())].clone())),
            1 => {
                let (width, height) = sizes[roll(sizes.len())];
                w.send(Message::Resized(Size::new(width as f32, height as f32)));
            }
            2 => w.send(Message::Kind(roll(9))),
            3 => w.send(Message::Age(roll(7))),
            4 => w.send(Message::Old),
            5 => w.send(Message::All),
            6 => w.send(Message::Tab([Tab::Files, Tab::Twins, Tab::Folders][roll(3)])),
            7 => w.send(Message::List(roll(2) == 0)),
            8 => w.send(Message::Options(roll(2) == 0)),
            9 => w.send(Message::Over(match roll(4) {
                0 => None,
                1 => Some(halo::Spot::Centre),
                2 => Some(halo::Spot::Kind(roll(9))),
                _ => Some(halo::Spot::Bead(roll(12))),
            })),
            10 => w.send(Message::Previous),
            11 => w.send(Message::Next),
            12 => w.send(Message::Key([Named::Escape, Named::Backspace][roll(2)])),
            13 => {
                words::set_english(roll(2) == 0);
                w.send(Message::Dragging(roll(5) == 0));
            }
            14 => {
                // Part of the way, with the embers still flying.
                w.app.motion = true;
                w.send(Message::Kind(roll(9)));
                for _ in 0..roll(20) {
                    w.send(Message::Frame(w.app.now + Duration::from_millis(16)));
                }
                w.app.motion = false;
            }
            _ => w.send(Message::Dragging(false)),
        }
        let p = w.app.p;
        let mut ui = w.ui();
        ui.snapshot(&style::theme(p))
            .unwrap_or_else(|e| panic!("step {step}: {e:?}"));
    }
}

#[test]
fn a_large_window_shows_everything_larger() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let mut w = Window::open(true, None);
    w.app.fit(iced::Size::new(1220.0, 760.0));
    assert_eq!(w.app.zoom, 1.0);
    w.app.fit(iced::Size::new(2560.0, 1369.0));
    assert_eq!(w.app.zoom, 1.2);
    assert!((w.app.size.width - 2560.0 / 1.2).abs() < 0.5);
    // Told again, nothing moves.
    w.app.fit(iced::Size::new(2560.0, 1369.0));
    assert_eq!(w.app.zoom, 1.2);
    w.app.fit(iced::Size::new(1000.0, 600.0));
    assert_eq!(w.app.zoom, 1.0);
    words::set_english(false);
}

/// Whether every piece of the kept tree is of the kind a new one would have.
fn alike(kept: &Tree, new: &Tree) -> bool {
    kept.tag == new.tag
        && kept.children.len() == new.children.len()
        && kept.children.iter().zip(&new.children).all(|(k, n)| alike(k, n))
}

#[test]
fn the_list_can_be_walked_on_one_tree_of_widgets() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let temp = Temp::new("walk");
    let mut w = Window::open(false, Some(temp.0.clone()));
    w.send(Message::List(true));
    // The real window keeps one tree of widgets from frame to frame, and the
    // library stops the program if one kind of widget lands on another's state.
    let mut tree = Tree::new(view::window(&w.app).as_widget());
    for tab in [Tab::Files, Tab::Folders, Tab::Files, Tab::Twins, Tab::Files] {
        w.send(Message::Tab(tab));
        // Down the list, far past its end, and back up.
        for row in [0, 1, 3, 40, 80, 1000, 41, 12, 2, 0] {
            w.app.scroll = row as f32 * ROW;
            let view = view::window(&w.app);
            tree.diff(view.as_widget());
            assert!(
                alike(&tree, &Tree::new(view.as_widget())),
                "{} rows from {row}: a widget sits on another kind's state",
                w.app.rows()
            );
        }
    }
}
