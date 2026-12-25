//! Drives the real window contents without a window: clicks what a reader
//! would click, and can save a picture of the result.
//!
//! `RE_ARRANGE_SHOTS=<folder> cargo test -p re-arrange` writes the pictures.

use super::*;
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
        for (look, p) in [("light", &style::LIGHT), ("dark", &style::DARK)] {
            self.app.p = p;
            let picture = self.ui().snapshot(&style::theme(p)).unwrap();
            picture.matches_image(folder.join(format!("{name}-{look}"))).unwrap();
        }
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
fn the_coals_tell_what_lies_there() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let temp = Temp::new("coals");
    let mut w = Window::open(false, Some(temp.0.clone()));
    w.shoot("ar-bed");
    assert_eq!(w.app.files, 390);
    let coals: f64 = w.app.target().coals.iter().sum();
    assert!((coals - bed::COALS).abs() < 4.0, "every byte is in one of the heaps");
    assert!(w.sees("غلاف.psd") && w.sees("تبع برنامج"));

    // A heap, then a kind within it.
    w.click("أقدم");
    assert_eq!(w.app.picked, 1 << 6);
    assert_eq!(w.app.lines.len(), 10, "nine backups and a cover");
    assert!(w.sees("قبل سنتين") && !w.sees("setup.exe"));
    w.shoot("ar-heap");
    w.click("ملفات مضغوطة");
    assert_eq!(w.app.lines.len(), 9);
    w.send(Message::Key(Named::Escape));
    assert_eq!((w.app.picked, w.app.kind), (0, None));

    w.send(Message::Old);
    assert_eq!(w.app.lines.len(), 92, "80 pictures, 9 backups, 2 covers and a guide");
    w.shoot("ar-old");
    w.click("صور");
    assert_eq!(w.app.lines.len(), 80);
    w.shoot("ar-kind");
}

#[test]
fn copies_and_folders_have_lists_of_their_own() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let temp = Temp::new("lists");
    let mut w = Window::open(false, Some(temp.0.clone()));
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
fn a_press_on_a_heap_chooses_it() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let temp = Temp::new("press");
    for english in [false, true] {
        let w = Window::open(english, Some(temp.0.clone()));
        let mut ui = w.ui();
        // The newest heap is where reading starts: at the right in Arabic.
        let x = if english { 100.0 } else { 1120.0 };
        ui.point_at(iced::Point::new(x, 300.0));
        ui.simulate(iced_test::simulator::click());
        let asked: Vec<_> = ui.into_messages().collect();
        assert!(matches!(asked[..], [Message::Age(0)]), "{asked:?}");
    }
    words::set_english(false);
}

#[test]
fn english_reads_the_other_way() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let temp = Temp::new("english");
    let mut w = Window::open(true, Some(temp.0.clone()));
    // Finder counts in thousands, the others in 1024s, and so does the program.
    let all = ["401 MB in 390 files", "420 MB in 390 files"][cfg!(target_os = "macos") as usize];
    assert!(w.sees("Heaviest") && w.sees(all));
    w.shoot("en-bed");
    w.send(Message::Options(true));
    assert!(w.sees("Start with Windows") || !cfg!(windows));
    w.shoot("en-options");
    w.send(Message::Options(false));
    w.app.size = Size::new(960.0, 560.0);
    w.shoot("en-small");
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
        w.app.news = Some(["المجمرة صارت أسرع، والنقر أدق.".into(), "The coals are faster.".into()]);
        w.app.size = Size::new(960.0, 560.0);
        assert!(
            w.sees(concat!("Version ", env!("CARGO_PKG_VERSION"))),
            "it fits into the smallest window"
        );
        w.shoot(&name("news"));
    }
    words::set_english(false);
}
