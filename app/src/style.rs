//! Colours and shapes. Porcelain and ink, with the garnet enamel and the fine
//! line of fire that are in the icon. The other strong colours all say what a
//! file is: tones of fired enamel, deep, and calm next to each other.

use iced::{
    border,
    widget::{button, container, scrollable},
    Background, Border, Color, Font, Theme,
};

pub const fn hex(c: u32) -> Color {
    Color {
        r: ((c >> 16) & 255) as f32 / 255.0,
        g: ((c >> 8) & 255) as f32 / 255.0,
        b: (c & 255) as f32 / 255.0,
        a: 1.0,
    }
}

pub struct Palette {
    pub rail: Color,
    pub rail_ink: Color,
    pub rail_dim: Color,
    pub rail_hover: Color,
    /// Where the coals lie, at the bottom of the dark part.
    pub hearth: Color,
    pub surface: Color,
    pub panel: Color,
    pub line: Color,
    pub ink: Color,
    pub ink2: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub accent_hover: Color,
    pub tint: Color,
    pub hover: Color,
    pub track: Color,
    pub warn: Color,
    /// The front of every folder, and what is written on it.
    pub front: Color,
    pub on_front: Color,
    /// In the order of `re_arrange_core::KINDS`. Checked for colour blindness in this order.
    pub kinds: [Color; 9],
}

/// The file manager has its light look; the window of the program is always dark.
#[cfg_attr(not(windows), allow(dead_code))]
pub static LIGHT: Palette = Palette {
    rail: hex(0x1a1215),
    rail_ink: hex(0xf4f2ed),
    rail_dim: hex(0xa2a4ab),
    rail_hover: hex(0x2f2127),
    hearth: hex(0x331320),
    surface: hex(0xfcfcfd),
    panel: hex(0xf3f4f6),
    line: hex(0xe1e3e8),
    ink: hex(0x17181c),
    ink2: hex(0x5a5d66),
    accent: hex(0x8f2340),
    on_accent: hex(0xffffff),
    accent_hover: hex(0x731a32),
    tint: hex(0xf8eae7),
    hover: hex(0xeef0f3),
    track: hex(0xe4e6ea),
    warn: hex(0x9a4a00),
    front: hex(0x4c1629),
    on_front: hex(0xf7f5f0),
    kinds: [
        hex(0xd4601c),
        hex(0xb3224f),
        hex(0x6a45b0),
        hex(0xb57d0c),
        hex(0x83307a),
        hex(0xb4714c),
        hex(0xc23122),
        hex(0x8a5c6a),
        hex(0x7c7479),
    ],
};

pub static DARK: Palette = Palette {
    rail: hex(0x10080b),
    rail_ink: hex(0xfff1e4),
    rail_dim: hex(0xa98d95),
    rail_hover: hex(0x2c1720),
    hearth: hex(0x1b0e13),
    surface: hex(0x160c11),
    panel: hex(0x1b0e13),
    line: hex(0x33202a),
    ink: hex(0xf6e9e2),
    ink2: hex(0xb7959c),
    accent: hex(0xffc46b),
    on_accent: hex(0x2a0a16),
    accent_hover: hex(0xffd690),
    tint: hex(0x34202a),
    hover: hex(0x251419),
    track: hex(0x33202a),
    warn: hex(0xffb27d),
    front: hex(0x5e1d35),
    on_front: hex(0xf7f5f0),
    // The embers of the halo.
    kinds: [
        hex(0xff8f55),
        hex(0xd43f69),
        hex(0x9b6fd8),
        hex(0xffc46b),
        hex(0xa9489a),
        hex(0xf0b394),
        hex(0xef5a46),
        hex(0xb08794),
        hex(0x7d6e74),
    ],
};

/// The enamel the dial is made of, and the gold wire around it. Both are in the icon.
#[cfg_attr(not(windows), allow(dead_code))]
pub const ENAMEL: Color = hex(0x9a2444);
#[cfg_attr(not(windows), allow(dead_code))]
pub const WIRE: Color = hex(0xffcf94);

/// The same colours fired deep, for enamel that pale words are written on.
#[cfg_attr(not(windows), allow(dead_code))]
pub const GEMS: [Color; 9] = [
    hex(0x8e3c10),
    hex(0x7c1637),
    hex(0x46297e),
    hex(0x74500a),
    hex(0x5a1f54),
    hex(0x7a4a30),
    hex(0x83190f),
    hex(0x5c3a45),
    hex(0x4c464a),
];

pub type P = &'static Palette;

pub const FONT: Font = Font::with_name("IBM Plex Sans Arabic");
pub const BOLD: Font = Font {
    weight: iced::font::Weight::Semibold,
    ..Font::with_name("IBM Plex Sans Arabic")
};
pub const ICONS: Font = Font::with_name("lucide");

/// How long ago, as the colour of an ember that goes to ash.
pub fn warmth(age: usize) -> Color {
    const HEAT: [u32; 7] = [0xffc46b, 0xffa15a, 0xf0774c, 0xd25049, 0x9c4050, 0x76525c, 0x655c63];
    hex(HEAT[age])
}

pub fn theme(p: P) -> Theme {
    Theme::custom(
        "RE Arrange",
        iced::theme::Palette {
            background: p.rail,
            text: p.ink,
            primary: p.accent,
            success: p.accent,
            warning: p.warn,
            danger: p.warn,
        },
    )
}

pub fn fill(color: Color) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(color)),
        ..Default::default()
    }
}

pub fn rounded(color: Color, radius: f32) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(color)),
        border: border::rounded(radius),
        ..Default::default()
    }
}

pub fn floating(back: Color, line: Color) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(back)),
        border: Border {
            color: line,
            width: 2.0,
            radius: 14.0.into(),
        },
        ..Default::default()
    }
}

/// `back` at rest, `over` under the pointer, a touch of ink while pressed.
pub fn press(
    back: Option<Color>,
    over: Color,
    ink: Color,
    radius: f32,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| button::Style {
        background: match status {
            button::Status::Active => back,
            button::Status::Hovered => Some(over),
            button::Status::Pressed => Some(mix(over, ink, 0.12)),
            button::Status::Disabled => back,
        }
        .map(Background::Color),
        text_color: if status == button::Status::Disabled {
            Color { a: 0.4, ..ink }
        } else {
            ink
        },
        border: border::rounded(radius),
        ..Default::default()
    }
}

/// A button that only shows while it is held down; its hover is drawn under it.
pub fn pressed(down: Color, ink: Color, radius: f32) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| button::Style {
        background: (status == button::Status::Pressed).then_some(Background::Color(down)),
        text_color: ink,
        border: border::rounded(radius),
        ..Default::default()
    }
}

pub fn scroll(p: P) -> impl Fn(&Theme, scrollable::Status) -> scrollable::Style {
    move |theme, status| {
        let active = !matches!(status, scrollable::Status::Active { .. });
        let mut style = scrollable::default(theme, status);
        style.vertical_rail = scrollable::Rail {
            background: None,
            border: Border::default(),
            scroller: scrollable::Scroller {
                background: Background::Color(if active { p.ink2 } else { mix(p.line, p.ink2, 0.35) }),
                border: border::rounded(4.0),
            },
        };
        style
    }
}

pub fn mix(a: Color, b: Color, t: f32) -> Color {
    Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}
