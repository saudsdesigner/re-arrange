//! The brazier: a folder's files as a bed of coals. Every coal is an equal share
//! of the space. They lie in heaps by how long ago the files were changed, the
//! fresh ones glowing and the old ones gone to ash.

use iced::{
    mouse,
    widget::canvas::{self, Action, Cache, Event, Frame, Geometry, Path, Stroke},
    Color, Element, Point, Rectangle, Renderer, Theme, Vector,
};
use re_arrange_core::deep::AGES;

use crate::style::{hex, mix, WIRE};

/// One coal is one part in this many of everything.
pub const COALS: f64 = 200.0;

/// The heart and the crust of a coal, from this week to long ago.
const HEAT: [[Color; 2]; AGES] = [
    [hex(0xffedb8), hex(0xff9a45)],
    [hex(0xffd083), hex(0xf5733a)],
    [hex(0xffa75c), hex(0xdc4c3a)],
    [hex(0xf47a4b), hex(0xb0333f)],
    [hex(0xb94a47), hex(0x74273a)],
    [hex(0x7a5058), hex(0x4b313b)],
    [hex(0x6d6469), hex(0x45404a)],
];

pub fn warmth(age: usize) -> Color {
    mix(HEAT[age][0], HEAT[age][1], 0.45)
}

pub struct Bed<'a, Message> {
    pub cache: &'a Cache,
    /// How many coals lie in each heap.
    pub coals: [f64; AGES],
    /// How present each heap is, from 0 to 1.
    pub strong: [f64; AGES],
    /// The share of each heap that belongs to the chosen kind.
    pub lit: [f64; AGES],
    pub ground: Color,
    pub from_right: bool,
    /// Free ground at both ends, which only the glow reaches.
    pub pad: f32,
    /// Free ground between two heaps.
    pub gap: f32,
    /// Room under the floor, which only the glow reaches as well.
    pub foot: f32,
    pub press: fn(usize) -> Message,
}

/// The same number for the same coal every time, from 0 to 1.
fn chance(a: usize, b: usize, c: usize) -> f32 {
    let part = |n: usize, by: u32| (n as u32).wrapping_mul(by);
    let mut x = part(a, 73_856_093) ^ part(b, 19_349_663) ^ part(c, 83_492_791) ^ 0x9e37_79b9;
    x = (x ^ (x >> 15)).wrapping_mul(0x2c1b_3c6d);
    x = (x ^ (x >> 12)).wrapping_mul(0x297a_2d39);
    ((x ^ (x >> 15)) & 0xffff) as f32 / 65_535.0
}

impl<'a, Message: 'a> Bed<'a, Message> {
    pub fn view(self, height: f32) -> Element<'a, Message> {
        canvas::Canvas::new(self).width(iced::Fill).height(height).into()
    }

    /// Where a heap stands, counted from the left.
    fn slot(&self, age: usize) -> usize {
        if self.from_right {
            AGES - 1 - age
        } else {
            age
        }
    }

    /// How wide the ground of one heap is.
    fn wide(&self, all: f32) -> f32 {
        (all - 2.0 * self.pad - (AGES - 1) as f32 * self.gap) / AGES as f32
    }

    /// Where the ground of a heap begins on the left.
    fn left(&self, age: usize, wide: f32) -> f32 {
        self.pad + self.slot(age) as f32 * (wide + self.gap)
    }

    fn under(&self, bounds: Rectangle, cursor: mouse::Cursor) -> Option<usize> {
        let at = cursor.position_in(bounds)?;
        if at.y > bounds.height - self.foot {
            return None;
        }
        let slot = (at.x - self.pad + self.gap / 2.0) / (self.wide(bounds.width) + self.gap);
        let slot = (slot.max(0.0) as usize).min(AGES - 1);
        Some(self.slot(slot)).filter(|age| self.coals[*age] > 0.0)
    }

    fn paint(&self, frame: &mut Frame) {
        let width = self.wide(frame.width());
        let height = frame.height() - self.foot;
        let floor = height - 7.0;
        // A heap falls off to its sides like this, so its size follows from the
        // number of coals in it, and the size of a coal from the largest heap.
        const STEEP: f32 = 1.25;
        let most = self.coals.iter().fold(0.0f64, |most, coals| most.max(*coals)) as f32;
        let tall = (most * STEEP * 0.866).sqrt() + 1.2;
        let across = (width * 0.92 * STEEP / (2.0 * tall))
            .min((height - 12.0) / tall)
            .min(17.0);

        // Where the coals of a heap come to lie, one after the other: from the
        // middle of the floor outwards and up, each resting on the two below it.
        // None ever moves for a later one.
        const SIDE: i32 = 14;
        let mut places: Vec<(f32, f32, f32)> = Vec::new();
        let mut below = [0.0f32; 2 * SIDE as usize + 2];
        for row in 0..20 {
            let odd = row % 2;
            let mut turns = [f32::MAX; 2 * SIDE as usize + 2];
            for column in -SIDE..=SIDE {
                let i = (column + SIDE) as usize;
                let x = column as f32 + 0.5 * odd as f32;
                let own = row as f32 * 0.866 + x.abs() * STEEP + chance(places.len(), 3, 9) * 1.5;
                let other = if odd == 1 { i + 1 } else { i.saturating_sub(1) };
                let turn = if row == 0 {
                    own
                } else {
                    own.max(below[i].max(below[other]) + 0.01)
                };
                turns[i] = turn;
                places.push((turn, x * across, (0.46 + row as f32 * 0.866) * across));
            }
            below = turns;
        }
        places.sort_by(|a, b| a.0.total_cmp(&b.0));

        for age in 0..AGES {
            let left = self.left(age, width);
            let middle = left + width / 2.0;
            let (coals, strong) = (self.coals[age] as f32, self.strong[age] as f32);
            let bar = Path::rounded_rectangle(Point::new(left, floor + 3.0), iced::Size::new(width, 2.0), 1.0.into());
            frame.fill(&bar, WIRE.scale_alpha(0.10 + 0.14 * strong));
            if coals <= 0.0 {
                continue;
            }
            let coals = coals.min(places.len() as f32);
            let count = coals.ceil() as usize;

            let heat = 1.0 - age as f32 / 4.6;
            if heat > 0.0 {
                let top = places[..count].iter().fold(0.0f32, |t, p| t.max(p.2));
                let side = places[..count].iter().fold(0.0f32, |t, p| t.max(p.1.abs()));
                let glow = heat * strong * (coals / 9.0).min(1.0);
                // A colour is only drawn in whole steps, so a glow is a number of
                // rings of one or three steps each, and never a fainter colour. A
                // weak one takes the small steps, or its few rings could be seen.
                let steps = 102.0 * glow;
                let small = steps < 36.0;
                let rings = (if small { steps } else { steps / 3.0 }).round();
                for ring in 0..rings as usize {
                    let far = 1.0 - ring as f32 / rings;
                    let far = far * far;
                    let halo = ellipse(
                        Point::new(middle, floor - top * 0.46),
                        side * 0.6 + width * 0.52 * far,
                        top * 0.48 + height * 0.46 * far,
                    );
                    let color = match (small, ring % 3) {
                        (false, _) => hex(0xff5500).scale_alpha(3.0 / 255.0),
                        (true, 0) => hex(0xffff00).scale_alpha(1.0 / 255.0),
                        (true, _) => hex(0xff0000).scale_alpha(1.0 / 255.0),
                    };
                    frame.fill(&halo, color);
                }
            }

            let lit = self.lit[age] as f32 * coals;
            // The upper ones first, so each heap is seen from a little above.
            let mut order: Vec<usize> = (0..count).collect();
            order.sort_by(|a, b| places[*b].2.total_cmp(&places[*a].2));
            for i in order {
                let (_, x, y) = places[i];
                let size = (coals - i as f32).clamp(0.0, 1.0);
                let here = strong * if (i as f32) < lit { 1.0 } else { 0.16 };
                let at = Point::new(middle + x, floor - y);
                coal(frame, at, across * 0.60 * size, age, i, here, self.ground);
            }
        }
    }
}

fn ellipse(at: Point, wide: f32, tall: f32) -> Path {
    Path::new(|p| {
        p.ellipse(canvas::path::arc::Elliptical {
            center: at,
            radii: Vector::new(wide, tall),
            rotation: iced::Radians(0.0),
            start_angle: iced::Radians(0.0),
            end_angle: iced::Radians(std::f32::consts::TAU),
        })
    })
}

/// A broken piece with a crust, and the fire showing inside it.
fn coal(frame: &mut Frame, at: Point, radius: f32, age: usize, i: usize, strong: f32, ground: Color) {
    const SIDES: usize = 7;
    let around = chance(age, i, 1) * 6.0;
    let corner = |k: usize, scale: f32| {
        let k = k % SIDES;
        let turn =
            around + (k as f32 + 0.45 * (chance(age * 31 + k, i, 2) - 0.5)) * std::f32::consts::TAU / SIDES as f32;
        let far = radius * scale * (0.86 + 0.17 * chance(age * 31 + k, i, 5));
        Point::new(at.x + turn.cos() * far, at.y + turn.sin() * far * 0.94)
    };
    let shape = |scale: f32, shift: Vector| {
        Path::new(|p| {
            p.move_to(corner(0, scale) + shift);
            for k in 1..SIDES {
                p.line_to(corner(k, scale) + shift);
            }
            p.close();
        })
    };
    let [heart, crust] = HEAT[age];
    let tone = chance(age, i, 7);
    let dim = |c: Color| mix(ground, c, strong);
    let crust = mix(
        crust,
        if tone > 0.5 { heart } else { hex(0x1c0a10) },
        (tone - 0.5).abs() * 0.44,
    );
    frame.fill(&shape(1.0, Vector::ZERO), dim(crust));
    let shift = Vector::new(-0.07 * radius, -0.10 * radius);
    frame.fill(&shape(0.62, shift), dim(mix(crust, heart, 0.42 + 0.3 * tone)));
    if age < 5 && tone > 0.3 {
        frame.fill(&shape(0.30, shift * 1.6), dim(mix(heart, Color::WHITE, 0.28 * tone)));
    }
}

impl<Message> canvas::Program<Message> for Bed<'_, Message> {
    /// The heap under the pointer.
    type State = Option<usize>;

    fn update(
        &self,
        over: &mut Option<usize>,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        let at = self.under(bounds, cursor);
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                at.map(|age| Action::publish((self.press)(age)).and_capture())
            }
            Event::Mouse(_) if *over != at => {
                *over = at;
                Some(Action::request_redraw())
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        over: &Option<usize>,
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut layers = vec![self.cache.draw(renderer, bounds.size(), |frame| self.paint(frame))];
        if let Some(age) = over {
            let mut frame = Frame::new(renderer, bounds.size());
            let width = self.wide(bounds.width);
            let left = self.left(*age, width);
            let y = bounds.height - self.foot - 3.0;
            let line = Path::line(Point::new(left, y), Point::new(left + width, y));
            frame.stroke(&line, Stroke::default().with_width(2.0).with_color(WIRE));
            layers.push(frame.into_geometry());
        }
        layers
    }

    fn mouse_interaction(&self, _: &Option<usize>, bounds: Rectangle, cursor: mouse::Cursor) -> mouse::Interaction {
        match self.under(bounds, cursor) {
            Some(_) => mouse::Interaction::Pointer,
            None => mouse::Interaction::None,
        }
    }
}
