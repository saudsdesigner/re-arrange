//! Numbers, sizes, dates and names as the reader sees them.

use re_arrange_core::Kind;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

/// The whole window is always in one language, so it is kept in one place.
static ENGLISH: AtomicBool = AtomicBool::new(false);

pub fn english() -> bool {
    ENGLISH.load(Relaxed)
}

pub fn set_english(on: bool) {
    ENGLISH.store(on, Relaxed);
}

pub fn t(arabic: &'static str, english_text: &'static str) -> &'static str {
    if english() {
        english_text
    } else {
        arabic
    }
}

pub fn number(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// A count beside other things: in full up to a million, short from there.
pub fn brief(n: u64) -> String {
    if n < 1_000_000 {
        number(n)
    } else {
        short_number(n)
    }
}

/// A count where there is no room for all of it: "20M", "1.2 مليار". Cut, never
/// rounded up, so it does not say more than there is.
pub fn short_number(n: u64) -> String {
    let (unit, english_one, arabic_one) = match n {
        1_000_000_000.. => (1_000_000_000, "B", " مليار"),
        1_000_000.. => (1_000_000, "M", " مليون"),
        10_000.. => (1_000, "K", " ألف"),
        _ => return number(n),
    };
    let tenths = n / (unit / 10);
    let (whole, part) = (tenths / 10, tenths % 10);
    let mut out = number(whole);
    if part > 0 && whole < 100 {
        out = format!("{out}.{part}");
    }
    out + if english() { english_one } else { arabic_one }
}

/// Arabic counts change the noun: one, two, a few, many.
fn counted(n: u64, none: &str, one: &str, two: &str, few: &str, many: &str) -> String {
    match (n, n % 100) {
        (0, _) => none.into(),
        (1, _) => one.into(),
        (2, _) => two.into(),
        (_, 3..=10) => format!("{} {few}", number(n)),
        _ => format!("{} {many}", number(n)),
    }
}

fn plural(n: u64, one: &str, many: &str) -> String {
    match n {
        0 => format!("No {many}"),
        1 => format!("1 {one}"),
        _ => format!("{} {many}", number(n)),
    }
}

pub fn files(n: u64) -> String {
    if english() {
        return plural(n, "file", "files");
    }
    counted(n, "بدون ملفات", "ملف واحد", "ملفين", "ملفات", "ملف")
}

/// The noun alone, to stand under its number.
pub fn noun_files(n: u64) -> &'static str {
    if english() {
        return if n == 1 { "file" } else { "files" };
    }
    match (n, n % 100) {
        (2, _) => "ملفين",
        (0, _) | (_, 3..=10) => "ملفات",
        _ => "ملف",
    }
}

pub fn folders(n: u64) -> String {
    if english() {
        return plural(n, "folder", "folders");
    }
    counted(n, "بدون مجلدات", "مجلد واحد", "مجلدين", "مجلدات", "مجلد")
}

/// Same units as the system's own file manager.
pub fn size(bytes: u64) -> String {
    let base = if cfg!(target_os = "macos") { 1000.0 } else { 1024.0 };
    let mut value = bytes as f64;
    if value < base {
        return format!("{bytes} B");
    }
    for unit in ["KB", "MB", "GB", "TB"] {
        value /= base;
        if value < base || unit == "TB" {
            return if value < 10.0 {
                format!("{value:.1} {unit}")
            } else {
                format!("{value:.0} {unit}")
            };
        }
    }
    unreachable!()
}

/// A size within a sentence: the unit stays behind its number.
pub fn weight(bytes: u64) -> String {
    format!("{}{}", t("\u{200e}", ""), size(bytes))
}

/// A sentence that runs in the window's own direction, whatever it begins with.
pub fn led(sentence: String) -> String {
    format!("{}{sentence}", t("\u{200f}", ""))
}

/// How long ago something was changed, in the largest unit that fits.
pub fn ago(now: u64, then: u64) -> String {
    if then == 0 {
        return t("غير معروف", "Unknown").into();
    }
    let days = now.saturating_sub(then) / 86_400_000;
    let (n, one, two, few, many, single, plural) = match days {
        0 => return t("اليوم", "Today").into(),
        1 => return t("أمس", "Yesterday").into(),
        2..=6 => (days, "يوم", "يومين", "أيام", "يوم", "day", "days"),
        7..=30 => (days / 7, "أسبوع", "أسبوعين", "أسابيع", "أسبوع", "week", "weeks"),
        31..=364 => (days / 30, "شهر", "شهرين", "شهور", "شهر", "month", "months"),
        _ => (days / 365, "سنة", "سنتين", "سنوات", "سنة", "year", "years"),
    };
    if english() {
        return format!("{} ago", self::plural(n, single, plural));
    }
    match n {
        1 => format!("قبل {one}"),
        2 => format!("قبل {two}"),
        3..=10 => format!("قبل {n} {few}"),
        _ => format!("قبل {n} {many}"),
    }
}

pub fn copies(n: u64) -> String {
    if english() {
        return plural(n, "copy", "copies");
    }
    counted(n, "بدون نسخ", "نسخة وحدة", "نسختين", "نسخ", "نسخة")
}

#[allow(dead_code)] // Only the panel over the file manager says this.
pub fn percent(part: u64, whole: u64) -> String {
    if whole == 0 || part == 0 {
        return "0%".into();
    }
    match part as f64 * 100.0 / whole as f64 {
        p if p < 1.0 => "<1%".into(),
        p => format!("{p:.0}%"),
    }
}

pub fn kind(kind: Kind) -> &'static str {
    match kind {
        Kind::Image => t("صور", "Images"),
        Kind::Video => t("فيديو", "Video"),
        Kind::Audio => t("صوت", "Audio"),
        Kind::Design => t("تصميم وخطوط", "Design & fonts"),
        Kind::Document => t("مستندات", "Documents"),
        Kind::Code => t("كود", "Code"),
        Kind::Archive => t("ملفات مضغوطة", "Archives"),
        Kind::Program => t("برامج", "Programs"),
        Kind::Other => t("أخرى", "Other"),
    }
}

/// Shortens in the middle, so the start and the extension both survive.
pub fn short(name: &str, max: usize) -> String {
    let count = name.chars().count();
    if count <= max || max < 8 {
        return name.into();
    }
    let tail = (max / 3).min(10);
    let head: String = name.chars().take(max - tail - 1).collect();
    let end: String = name.chars().skip(count - tail).collect();
    format!("{}…{}", head.trim_end(), end.trim_start())
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    Number(u64),
    Text(String),
}

/// Sort key that puts "file 2" before "file 10".
pub fn natural(name: &str) -> Vec<Part> {
    let mut parts = Vec::new();
    for c in name.chars().flat_map(char::to_lowercase) {
        match (c.to_digit(10), parts.last_mut()) {
            (Some(d), Some(Part::Number(n))) => *n = n.saturating_mul(10).saturating_add(d as u64),
            (Some(d), _) => parts.push(Part::Number(d as u64)),
            (None, Some(Part::Text(t))) => t.push(c),
            (None, _) => parts.push(Part::Text(c.into())),
        }
    }
    parts
}

/// The language is shared by the whole program, so tests that change it take turns.
#[cfg(test)]
pub static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_in_both_languages() {
        let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
        set_english(false);
        let all: Vec<_> = [0, 1, 2, 3, 10, 11, 100, 103, 1204].map(files).into();
        assert_eq!(
            all,
            [
                "بدون ملفات",
                "ملف واحد",
                "ملفين",
                "3 ملفات",
                "10 ملفات",
                "11 ملف",
                "100 ملف",
                "103 ملفات",
                "1,204 ملفات"
            ]
        );
        let now = 1_000 * 86_400_000;
        let of = |days: u64| ago(now, now - days * 86_400_000);
        assert_eq!(
            [0, 1, 2, 5, 8, 15, 28, 40, 95, 340, 400, 800].map(of),
            [
                "اليوم",
                "أمس",
                "قبل يومين",
                "قبل 5 أيام",
                "قبل أسبوع",
                "قبل أسبوعين",
                "قبل 4 أسابيع",
                "قبل شهر",
                "قبل 3 شهور",
                "قبل 11 شهر",
                "قبل سنة",
                "قبل سنتين"
            ]
        );
        set_english(true);
        assert_eq!(ago(now, now - 40 * 86_400_000), "1 month ago");
        assert_eq!([0, 1, 1204].map(files), ["No files", "1 file", "1,204 files"]);
        set_english(false);
    }

    #[test]
    fn natural_order_and_short_names() {
        let mut names = vec!["ملف 10", "ملف 2", "A1", "a0"];
        names.sort_by_key(|n| natural(n));
        assert_eq!(names, ["a0", "A1", "ملف 2", "ملف 10"]);
        assert_eq!(
            short("a very long file name indeed.psd", 20),
            "a very long f…ed.psd".to_string()
        );
        assert_eq!(short("قصير.psd", 20), "قصير.psd");
    }
}
