//! What the scene asks to be drawn, free of any graphics library.

use std::sync::Arc;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

pub const fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}

impl Rect {
    pub fn right(&self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
    pub fn cx(&self) -> f32 {
        self.x + self.w / 2.0
    }
    pub fn cy(&self) -> f32 {
        self.y + self.h / 2.0
    }
    pub fn has(&self, x: f32, y: f32) -> bool {
        x >= self.x && y >= self.y && x < self.right() && y < self.bottom()
    }
    pub fn grow(&self, by: f32) -> Rect {
        rect(self.x - by, self.y - by, self.w + 2.0 * by, self.h + 2.0 * by)
    }
    pub fn mix(&self, to: &Rect, t: f32) -> Rect {
        let m = |a: f32, b: f32| a + (b - a) * t;
        rect(m(self.x, to.x), m(self.y, to.y), m(self.w, to.w), m(self.h, to.h))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ink {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Ink {
    pub fn fade(self, by: f32) -> Ink {
        Ink {
            a: self.a * by.clamp(0.0, 1.0),
            ..self
        }
    }
    pub fn mix(self, to: Ink, t: f32) -> Ink {
        let m = |a: f32, b: f32| a + (b - a) * t.clamp(0.0, 1.0);
        Ink {
            r: m(self.r, to.r),
            g: m(self.g, to.g),
            b: m(self.b, to.b),
            a: m(self.a, to.a),
        }
    }
}

/// The colours of one theme, taken from the main program's palette.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub dark: bool,
    pub surface: Ink,
    pub line: Ink,
    pub ink: Ink,
    pub ink2: Ink,
    pub accent: Ink,
    pub tint: Ink,
    pub hover: Ink,
    pub warn: Ink,
    /// The fine metal line around the dial.
    pub rim: Ink,
    pub front: Ink,
    pub on_front: Ink,
    pub kinds: [Ink; 9],
    /// The same in both themes: what lies on enamel, and the enamels themselves.
    pub gold: Ink,
    pub ivory: Ink,
    pub enamel: Ink,
    pub gems: [Ink; 9],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Side {
    Left,
    Right,
    Center,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Face {
    Plain,
    Bold,
    Icon,
    /// The font file managers use. Only measured, never drawn.
    System,
    /// Lines of a text file, as they are.
    Code,
}

/// A small picture of a file. Its pixels are blue, green, red, alpha.
pub struct Pic {
    pub id: u64,
    pub w: u32,
    pub h: u32,
    pub bits: Vec<u8>,
    /// A program's icon: shown whole and not cut to the circle.
    pub icon: bool,
}

impl std::fmt::Debug for Pic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Pic {} {}x{}", self.id, self.w, self.h)
    }
}

#[derive(Clone, Debug)]
pub enum Op {
    Fill {
        at: Rect,
        round: f32,
        ink: Ink,
    },
    Line {
        at: Rect,
        round: f32,
        ink: Ink,
        width: f32,
    },
    Text {
        text: String,
        at: Rect,
        size: f32,
        face: Face,
        ink: Ink,
        side: Side,
    },
    /// Part of a circle. Angles start at twelve o'clock and run clockwise.
    Arc {
        x: f32,
        y: f32,
        r: f32,
        from: f32,
        sweep: f32,
        width: f32,
        ink: Ink,
    },
    /// A line with round ends.
    Stroke {
        from: (f32, f32),
        to: (f32, f32),
        width: f32,
        ink: Ink,
    },
    /// A disc that darkens or lightens towards its edge, like fired enamel.
    Glaze {
        x: f32,
        y: f32,
        r: f32,
        inner: Ink,
        outer: Ink,
    },
    /// A petal that stands on a circle around `x, y` and comes to a point.
    Petal {
        x: f32,
        y: f32,
        r: f32,
        tall: f32,
        from: f32,
        sweep: f32,
        foot: Ink,
        tip: Ink,
        rim: Ink,
        alpha: f32,
    },
    /// Fine waves cut into the metal under the enamel. They shine where the light falls.
    Engraving {
        x: f32,
        y: f32,
        r: f32,
        light: f32,
        ink: Ink,
    },
    /// A plate that changes its colour from its upper edge to its foot.
    Plate {
        at: Rect,
        round: f32,
        top: Ink,
        foot: Ink,
    },
    /// Fills the place and cuts off what is too much.
    Image {
        pic: Arc<Pic>,
        at: Rect,
        round: f32,
        alpha: f32,
    },
    /// Everything until the matching `Restore` is scaled around a point.
    Scale {
        by: f32,
        x: f32,
        y: f32,
    },
    Restore,
    Clip(Rect),
    Unclip,
}

/// A weight on a spring. It keeps its speed when it is sent somewhere else,
/// which is what makes an interrupted movement look natural.
#[derive(Clone, Copy, Debug, Default)]
pub struct Spring {
    pub x: f32,
    pub v: f32,
    pub to: f32,
}

impl Spring {
    pub const fn at(x: f32) -> Self {
        Spring { x, v: 0.0, to: x }
    }

    /// `pace` is how fast it answers, `damp` 1 never overshoots and 0.7 does a little.
    pub fn step(&mut self, dt: f32, pace: f32, damp: f32) {
        let steps = (dt * 480.0).ceil().max(1.0);
        let h = dt / steps;
        for _ in 0..steps as u32 {
            self.v += (pace * pace * (self.to - self.x) - 2.0 * damp * pace * self.v) * h;
            self.x += self.v * h;
        }
        // Far from zero the last little steps are too small to be told apart, and
        // it would stop just short of the end and count as moving for ever.
        let near = self.to.abs() * 1e-5;
        if (self.to - self.x).abs() < near.max(0.002) && self.v.abs() < (6.0 * near).max(0.02) {
            *self = Spring::at(self.to);
        }
    }

    pub fn moving(&self) -> bool {
        self.x != self.to || self.v != 0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spring_always_comes_to_rest() {
        for to in [0.3, 1.0, 32.0, 682.0, 683.7, 1999.9, 24_000.0, 60_000.0, -4_321.5] {
            for hz in [24.0, 30.0, 60.0, 75.0, 120.0, 144.0, 165.0, 200.0, 240.0, 360.0, 479.0] {
                for (pace, damp) in [
                    (7.0, 1.0),
                    (11.0, 0.9),
                    (13.5, 0.8),
                    (15.0, 0.9),
                    (22.0, 1.0),
                    (30.0, 0.82),
                ] {
                    let mut spring = Spring::at(to * 0.4);
                    spring.to = to;
                    let mut left = (4.0 * hz) as u32;
                    while spring.moving() && left > 0 {
                        spring.step(1.0 / hz, pace, damp);
                        left -= 1;
                    }
                    assert!(!spring.moving(), "{to} at {hz} Hz, pace {pace}: stuck at {}", spring.x);
                }
            }
        }
    }
}
