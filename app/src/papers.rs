//! RE Arrange's own mark: a folder seen from the front, with the edges of its
//! papers showing. Every paper stands for an equal share of the files (up to 28
//! files, one paper is one file). Its colour is the kind of file, its height
//! how heavy such files are. Two folders rarely look alike.

use iced::{
    mouse,
    widget::canvas::{self, Frame, Geometry, Path},
    Color, Element, Point, Rectangle, Renderer, Size, Theme,
};
use re_arrange_core::PAPERS;

pub struct Papers {
    /// Height from 0 to 1, and colour.
    pub papers: [(f32, Color); PAPERS],
    /// The folder's front, covering the feet of the papers.
    pub front: f32,
    pub front_color: Color,
    /// Extra room between one kind and the next.
    pub split: f32,
    pub from_right: bool,
}

impl Papers {
    pub fn view<'a, Message: 'a>(self, width: f32, height: f32) -> Element<'a, Message> {
        canvas::Canvas::new(self).width(width).height(height).into()
    }
}

impl<Message> canvas::Program<Message> for Papers {
    type State = ();

    fn draw(&self, _: &(), renderer: &Renderer, _: &Theme, bounds: Rectangle, _: mouse::Cursor) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let inset = if self.front > 0.0 {
            (bounds.width * 0.03).max(2.0)
        } else {
            0.0
        };
        let room = bounds.width - 2.0 * inset;
        let splits = self
            .papers
            .windows(2)
            .filter(|w| w[0].1 != w[1].1 && w[1].0 > 0.0)
            .count();
        let step = (room - splits as f32 * self.split) / PAPERS as f32;
        // Whole pixels, so narrow papers stay crisp instead of blurring together.
        let thick = (step * 0.7).round().max(1.0);
        let floor = bounds.height - self.front * 0.6;

        let mut shift = 0.0;
        for (i, (height, color)) in self.papers.iter().enumerate() {
            if i > 0 && self.papers[i - 1].1 != *color && *height > 0.0 {
                shift += self.split;
            }
            if *height <= 0.004 {
                continue;
            }
            let x = (i as f32 * step + shift).round();
            let x = inset + if self.from_right { room - x - thick } else { x };
            let tall = (floor * height).max(2.0).round();
            let radius = (thick / 2.0).min(4.0);
            frame.fill(
                &Path::rounded_rectangle(
                    Point::new(x.round(), floor - tall),
                    Size::new(thick, tall + radius),
                    radius.into(),
                ),
                *color,
            );
        }
        if self.front > 0.0 {
            let top = bounds.height - self.front;
            frame.fill(
                &Path::rounded_rectangle(
                    Point::new(0.0, top),
                    Size::new(bounds.width, self.front),
                    (self.front * 0.34).min(14.0).into(),
                ),
                self.front_color,
            );
        }
        vec![frame.into_geometry()]
    }
}
