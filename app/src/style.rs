//! Colours and shapes. Porcelain and ink, with the garnet enamel and the fine
//! line of fire that are in the icon. The other strong colours all say what a
//! file is: tones of fired enamel, deep, and calm next to each other.

use iced::{
    border,
    widget::{button, container, scrollable},
    Background, Border, Color, Font, Shadow, Theme, Vector,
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
        hex(0x3a74b8),
        hex(0xa5501c),
        hex(0x0f8a74),
        hex(0xa97912),
        hex(0x96406a),
        hex(0x4f8f49),
        hex(0x6a4c9e),
        hex(0xc65f5b),
        hex(0x868a93),
    ],
};

pub static DARK: Palette = Palette {
    rail: hex(0x0f0a0c),
    rail_ink: hex(0xf3f1ec),
    rail_dim: hex(0x9698a0),
    rail_hover: hex(0x261b1f),
    hearth: hex(0x260d18),
    surface: hex(0x121316),
    panel: hex(0x17191d),
    line: hex(0x2a2c33),
    ink: hex(0xf3f1ec),
    ink2: hex(0xa4a6ad),
    accent: hex(0xffb27d),
    on_accent: hex(0x2a0a16),
    accent_hover: hex(0xffc9a3),
    tint: hex(0x301d21),
    hover: hex(0x1e2026),
    track: hex(0x2a2c33),
    warn: hex(0xe8a96a),
    front: hex(0x5e1d35),
    on_front: hex(0xf7f5f0),
    kinds: [
        hex(0x4d8bce),
        hex(0xae5a2a),
        hex(0x1a9883),
        hex(0xc19438),
        hex(0xb36681),
        hex(0x72b06b),
        hex(0x8368aa),
        hex(0xdb7f7a),
        hex(0x7f838c),
    ],
};

/// The enamel the dial is made of, and the gold wire around it. Both are in the icon.
#[cfg_attr(not(windows), allow(dead_code))]
pub const ENAMEL: Color = hex(0x9a2444);
#[cfg_attr(not(windows), allow(dead_code))]
pub const WIRE: Color = hex(0xffcf94);

pub type P = &'static Palette;

pub const FONT: Font = Font::with_name("IBM Plex Sans Arabic");
pub const BOLD: Font = Font {
    weight: iced::font::Weight::Semibold,
    ..Font::with_name("IBM Plex Sans Arabic")
};
pub const ICONS: Font = Font::with_name("lucide");

pub fn theme(p: P) -> Theme {
    Theme::custom(
        "RE Arrange",
        iced::theme::Palette {
            background: p.surface,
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
        shadow: Shadow {
            color: Color {
                a: 0.22,
                ..Color::BLACK
            },
            offset: Vector::new(0.0, 8.0),
            blur_radius: 28.0,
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
