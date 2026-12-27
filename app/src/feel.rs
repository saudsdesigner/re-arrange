//! How the list beside the halo answers: it glides with the wheel, comes in
//! softly and leaves quickly, and the row under the pointer lights up. All of it
//! goes by the clock, so it is the same on a screen of any rate, and nothing
//! here asks for another frame once everything has arrived.

use std::time::Instant;

/// How hard the list is drawn to where it is going. It gathers speed and lets it
/// go again, so a turn of the wheel has no edge at either end: nine tenths of the
/// way in an eighth of a second.
const PULL: f32 = 30.0;
/// Turns that come fast go further: this much way still to go counts one double,
/// up to two and a half times.
const RUSH: f32 = 300.0;
/// Seconds for the list to come in, and to go: leaving is never waited for.
const COME: f32 = 0.18;
const GO: f32 = 0.09;
/// Seconds for a row to light up, and for the light to leave it.
const LIGHT: f32 = 0.06;
const DARK: f32 = 0.15;

#[derive(Default)]
pub struct Feel {
    /// Scroll still to travel, and how fast it is being travelled.
    left: f32,
    speed: f32,
    /// How much of the list is not there yet: from 1 as it starts to 0.
    away: f32,
    leaving: bool,
    hovered: Option<usize>,
    /// The rows that hold some light, and how much of it.
    lit: Vec<(usize, f32)>,
    then: Option<Instant>,
}

/// What a moment of it asks of the list.
pub struct Step {
    /// How far to scroll it.
    pub scroll: f32,
    /// It has finished leaving.
    pub gone: bool,
}

impl Feel {
    /// A turn of the wheel by `by`, on top of what is still on its way.
    pub fn wheel(&mut self, by: f32) {
        // Turning back does not first finish the old way.
        if self.left * by < 0.0 {
            self.hold();
        }
        self.left += by * (1.0 + (self.left.abs() / RUSH).min(1.5));
    }

    /// Stops the list where it is.
    pub fn hold(&mut self) {
        (self.left, self.speed) = (0.0, 0.0);
    }

    /// A list, or a new one in its place, starts to come in from its top.
    pub fn come(&mut self) {
        (self.away, self.leaving) = (1.0, false);
        self.hold();
        self.forget();
    }

    /// The list starts to leave.
    pub fn go(&mut self) {
        self.leaving = true;
        self.hold();
    }

    /// The pointer is on `row`, or on none. True when that is news.
    pub fn point(&mut self, row: Option<usize>) -> bool {
        if self.hovered == row {
            return false;
        }
        self.hovered = row;
        if let Some(row) = row {
            if !self.lit.iter().any(|(lit, _)| *lit == row) {
                self.lit.push((row, 0.0));
            }
        }
        true
    }

    fn forget(&mut self) {
        self.hovered = None;
        self.lit.clear();
    }

    /// How much light `row` holds, from 0 to 1.
    pub fn glow(&self, row: usize) -> f32 {
        self.lit
            .iter()
            .find(|(lit, _)| *lit == row)
            .map_or(0.0, |(_, light)| *light)
    }

    /// How much of the list is hidden, from 1 to 0: it comes in fast and settles
    /// gently, and leaves at an even pace.
    pub fn away(&self) -> f32 {
        if self.leaving {
            self.away
        } else {
            self.away * self.away * self.away
        }
    }

    /// Whether another frame has something to show.
    pub fn moving(&self) -> bool {
        let coming = if self.leaving { self.away < 1.0 } else { self.away > 0.0 };
        coming || self.left != 0.0 || self.lit.iter().any(|(row, light)| *light != self.wanted(*row))
    }

    pub fn gliding(&self) -> bool {
        self.left != 0.0
    }

    fn wanted(&self, row: usize) -> f32 {
        if self.hovered == Some(row) {
            1.0
        } else {
            0.0
        }
    }

    /// Moves everything on to `now`.
    pub fn step(&mut self, now: Instant) -> Step {
        // What starts from rest counts one frame as passed, so it answers at once.
        let passed = self
            .then
            .map_or(0.008, |then| now.saturating_duration_since(then).as_secs_f32());
        self.then = Some(self.then.map_or(now, |then| then.max(now)));
        let step = self.pass(passed.min(0.05));
        if !self.moving() {
            self.then = None;
        }
        step
    }

    /// Everything where it was going, at once: for a screen that keeps still.
    pub fn land(&mut self) -> Step {
        self.then = None;
        self.pass(10.0)
    }

    fn pass(&mut self, seconds: f32) -> Step {
        // A spring that does not swing back, worked out exactly for the time that
        // passed, so that uneven frames do not show.
        let pull = self.speed - PULL * self.left;
        let fade = (-PULL * seconds).exp();
        let off = (pull * seconds - self.left) * fade;
        let speed = (self.speed - PULL * pull * seconds) * fade;
        let mut scroll = off + self.left;
        if off.abs() < 0.5 && speed.abs() < 30.0 {
            scroll = self.left;
            self.hold();
        } else {
            (self.left, self.speed) = (-off, speed);
        }

        let mut gone = false;
        if self.leaving {
            self.away = (self.away + seconds / GO).min(1.0);
            if self.away >= 1.0 {
                (self.away, self.leaving, gone) = (0.0, false, true);
                self.forget();
            }
        } else {
            self.away = (self.away - seconds / COME).max(0.0);
        }

        let hovered = self.hovered;
        for (row, light) in &mut self.lit {
            *light = if hovered == Some(*row) {
                (*light + seconds / LIGHT).min(1.0)
            } else {
                (*light - seconds / DARK).max(0.0)
            };
        }
        self.lit.retain(|(row, light)| *light > 0.0 || hovered == Some(*row));
        Step { scroll, gone }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    /// Frames at 120 a second until it is still: what was scrolled, frame by frame.
    fn walk(feel: &mut Feel) -> Vec<f32> {
        let mut now = Instant::now();
        let mut steps = Vec::new();
        while feel.moving() {
            steps.push(feel.step(now).scroll);
            now += Duration::from_micros(8_333);
            assert!(steps.len() < 200, "a list that never arrives");
        }
        steps
    }

    #[test]
    fn a_notch_arrives_whole_and_without_a_jump() {
        let mut feel = Feel::default();
        feel.wheel(112.0);
        let steps = walk(&mut feel);
        assert!((steps.iter().sum::<f32>() - 112.0).abs() < 0.01);
        assert!(steps.len() > 10, "over many frames, not one");
        assert!(steps.iter().all(|by| *by >= 0.0 && *by < 30.0));
        // It gathers speed and lets it go again.
        assert!(steps[0] < steps[3] && steps[steps.len() - 2] < steps[3]);
    }

    #[test]
    fn turns_that_come_fast_go_further() {
        let mut feel = Feel::default();
        for _ in 0..3 {
            feel.wheel(112.0);
        }
        assert!(walk(&mut feel).iter().sum::<f32>() > 3.0 * 112.0 * 1.3);
    }

    #[test]
    fn turning_back_answers_at_once() {
        let mut feel = Feel::default();
        feel.wheel(112.0);
        feel.wheel(-112.0);
        assert!((walk(&mut feel).iter().sum::<f32>() + 112.0).abs() < 0.01);
    }

    #[test]
    fn the_list_comes_in_and_leaves_and_then_rests() {
        let mut feel = Feel::default();
        feel.come();
        assert_eq!(feel.away(), 1.0);
        walk(&mut feel);
        assert_eq!(feel.away(), 0.0);
        feel.go();
        assert!(feel.land().gone);
        assert!(!feel.moving() && feel.away() == 0.0);
    }

    #[test]
    fn only_the_row_under_the_pointer_stays_lit() {
        let mut feel = Feel::default();
        assert!(feel.point(Some(3)));
        walk(&mut feel);
        assert!(feel.point(Some(4)) && !feel.point(Some(4)));
        walk(&mut feel);
        assert_eq!((feel.glow(3), feel.glow(4)), (0.0, 1.0));
        feel.point(None);
        walk(&mut feel);
        assert_eq!(feel.glow(4), 0.0);
    }
}
