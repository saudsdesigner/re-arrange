//! The halo of embers that the dial wears, like the one in the window of the
//! program. Where an ember stands follows from the arcs alone, so it moves with
//! them while the shares change.

use std::f32::consts::TAU;

/// Enough for a full ring, few enough to cost next to nothing.
const EMBERS: usize = 540;

pub struct Ember {
    /// Its place among all of them, which decides the arc it stands on.
    place: f32,
    start: f32,
    across: f32,
    weight: f32,
    phase: f32,
    speed: f32,
}

/// An ember where it is right now.
pub struct Lit {
    pub kind: usize,
    /// From twelve o'clock, clockwise.
    pub angle: f32,
    /// How far off the middle of the ring, from -1 to 1.
    pub across: f32,
    pub weight: f32,
    /// Faint at both ends of its arc, so that it can start over unseen.
    pub ends: f32,
}

/// The same embers every time, from a small generator of numbers.
pub fn sown() -> Vec<Ember> {
    let mut seed: u64 = 11;
    let mut chance = move || {
        seed = seed * 16_807 % 2_147_483_647;
        seed as f32 / 2_147_483_647.0
    };
    (0..EMBERS)
        .map(|i| Ember {
            place: (i as f32 + 0.5) / EMBERS as f32,
            start: chance(),
            across: (chance() + chance() + chance() - 1.5) / 1.5,
            weight: chance(),
            phase: chance() * TAU,
            speed: 0.006 + chance() * 0.012,
        })
        .collect()
}

/// Lays them on arcs of (kind, start, length), each getting as many as its
/// length is of all of them.
pub fn lay<'a>(embers: &'a [Ember], arcs: &'a [(usize, f32, f32)], time: f32) -> impl Iterator<Item = Lit> + 'a {
    let all: f32 = arcs.iter().map(|a| a.2).sum();
    // One kind alone has no ends: its ring is closed.
    let closed = matches!(arcs, [(_, _, sweep)] if *sweep > TAU - 0.01);
    let mut at = 0;
    let mut passed = 0.0;
    embers.iter().filter_map(move |ember| {
        while at + 1 < arcs.len() && ember.place * all > passed + arcs[at].2 {
            passed += arcs[at].2;
            at += 1;
        }
        let &(kind, from, sweep) = arcs.get(at)?;
        let along = (ember.start + time * ember.speed).fract();
        let breath = (time * 0.9 + ember.phase).sin() * 0.09;
        Some(Lit {
            kind,
            angle: from + along * sweep,
            across: ember.across + breath,
            weight: ember.weight,
            ends: if closed {
                1.0
            } else {
                (along.min(1.0 - along) * 9.0).min(1.0)
            },
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_arc_has_its_embers_and_they_stay_on_it() {
        let embers = sown();
        let arcs = [(3, 0.03, 4.0), (0, 4.09, 2.0), (6, 6.15, 0.1)];
        for time in [0.0, 7.5, 400.0] {
            let mut many = [0usize; 9];
            for lit in lay(&embers, &arcs, time) {
                let arc = arcs.iter().find(|a| a.0 == lit.kind).unwrap();
                assert!(lit.angle >= arc.1 && lit.angle <= arc.1 + arc.2);
                many[lit.kind] += 1;
            }
            assert_eq!(many.iter().sum::<usize>(), EMBERS);
            assert!(many[3] > many[0] && many[0] > many[6] && many[6] > 0);
        }
        assert_eq!(lay(&embers, &[], 0.0).count(), 0);
        assert!(lay(&embers, &[(1, 0.0, TAU)], 3.0).all(|l| l.ends == 1.0));
    }
}
