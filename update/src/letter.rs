//! The small text that tells about a new version. Its first line is a signature
//! over all the others, made with a key that only the maker of the program has,
//! so whoever gets hold of the server still cannot send anyone a program.

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};

/// Far more than the program weighs, and little enough not to fill a disk.
const MOST: u64 = 200 << 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(pub u32, pub u32, pub u32);

impl std::str::FromStr for Version {
    type Err = ();
    fn from_str(text: &str) -> Result<Self, ()> {
        let mut parts = text.split('.').map(|part| {
            let digits = (1..=6).contains(&part.len()) && part.bytes().all(|b| b.is_ascii_digit());
            digits.then(|| part.parse().ok()).flatten().ok_or(())
        });
        let mut next = || parts.next().unwrap_or(Err(()));
        let version = Version(next()?, next()?, next()?);
        parts.next().map_or(Ok(version), |_| Err(()))
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Letter {
    pub version: Version,
    pub size: u64,
    /// SHA-512 of the program file.
    pub hash: [u8; 64],
    /// What is new, in Arabic and in English.
    pub news: [String; 2],
}

impl Letter {
    /// `first` is its first line: a letter for one system is nothing to another.
    pub fn write(&self, key: &SigningKey, first: &str) -> String {
        let line = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
        let body = format!(
            "{first}\nversion {}\nsize {}\nsha512 {}\nar {}\nen {}\n",
            self.version,
            self.size,
            hex(&self.hash),
            line(&self.news[0]),
            line(&self.news[1])
        );
        format!("{}\n{body}", hex(&key.sign(body.as_bytes()).to_bytes()))
    }

    /// None unless every byte is as it was signed.
    pub fn read(text: &[u8], key: &[u8; 32], first: &str) -> Option<Letter> {
        let cut = text.iter().position(|b| *b == b'\n')?;
        let signature = Signature::from_bytes(&unhex(std::str::from_utf8(&text[..cut]).ok()?)?);
        let body = &text[cut + 1..];
        let key = VerifyingKey::from_bytes(key).ok()?;
        key.verify_strict(body, &signature).ok()?;

        let mut lines = std::str::from_utf8(body).ok()?.lines();
        if lines.next()? != first {
            return None;
        }
        let mut field = |name: &str| lines.next()?.strip_prefix(name)?.strip_prefix(' ');
        let letter = Letter {
            version: field("version")?.parse().ok()?,
            size: field("size")?.parse().ok()?,
            hash: unhex(field("sha512")?)?,
            news: [field("ar")?.into(), field("en")?.into()],
        };
        (1..=MOST).contains(&letter.size).then_some(letter)
    }
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn unhex<const N: usize>(text: &str) -> Option<[u8; N]> {
    let text = text.trim().as_bytes();
    let digit = |b: u8| (b as char).to_digit(16).map(|d| d as u8);
    let mut out = [0; N];
    if text.len() != 2 * N {
        return None;
    }
    for (byte, pair) in out.iter_mut().zip(text.chunks(2)) {
        *byte = digit(pair[0])? << 4 | digit(pair[1])?;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST: &str = "RE Arrange update";

    fn letter() -> (Letter, SigningKey) {
        let letter = Letter {
            version: Version(1, 2, 3),
            size: 5_000_000,
            hash: [7; 64],
            news: ["أسرع وأهدى".into(), "Faster and calmer".into()],
        };
        (letter, SigningKey::from_bytes(&[9; 32]))
    }

    #[test]
    fn only_what_was_signed_is_believed() {
        let (letter, key) = letter();
        let open = key.verifying_key().to_bytes();
        let text = letter.write(&key, FIRST).into_bytes();
        assert_eq!(Letter::read(&text, &open, FIRST), Some(letter));
        assert_eq!(Letter::read(&text, &open, "RE Arrange update for Linux"), None);
        for i in 0..text.len() {
            let mut other = text.clone();
            other[i] ^= 1;
            assert_eq!(Letter::read(&other, &open, FIRST), None, "byte {i} was changed");
            assert_eq!(Letter::read(&text[..i], &open, FIRST), None, "cut at {i}");
        }
        let stranger = SigningKey::from_bytes(&[8; 32]).verifying_key().to_bytes();
        assert_eq!(Letter::read(&text, &stranger, FIRST), None);
    }

    #[test]
    fn a_line_break_in_the_news_adds_no_line() {
        let (mut letter, key) = letter();
        letter.news[0] = "سطر\nen شي\r\nثاني".into();
        let text = letter.write(&key, FIRST);
        let read = Letter::read(text.as_bytes(), &key.verifying_key().to_bytes(), FIRST).unwrap();
        assert_eq!(read.news, ["سطر en شي ثاني", "Faster and calmer"]);
    }

    #[test]
    fn a_size_beyond_reason_is_refused() {
        let (mut letter, key) = letter();
        for size in [0, MOST + 1, u64::MAX] {
            letter.size = size;
            let open = key.verifying_key().to_bytes();
            assert_eq!(Letter::read(letter.write(&key, FIRST).as_bytes(), &open, FIRST), None);
        }
    }

    #[test]
    fn versions_are_numbers_not_words() {
        let v = |text: &str| text.parse::<Version>();
        assert!(v("1.10.0") > v("1.9.9") && v("2.0.0") > v("1.99.99"));
        for bad in [
            "",
            "1",
            "1.2",
            "1.2.3.4",
            "1.2.x",
            "1..3",
            "+1.2.3",
            "1.2.3 ",
            "1.2.9999999",
        ] {
            assert!(v(bad).is_err(), "{bad:?}");
        }
    }
}
