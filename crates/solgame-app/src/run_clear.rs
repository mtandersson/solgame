//! A completed run or set leaving the tableau: the cards fan out one after
//! another and glide to the completed-runs counter. Presentation only; the
//! engine has already moved the cards, so this works from the rects they
//! occupied just before the sweep and never needs card identity. A sweep is
//! stamped when queued, so one left over from a game that was since replaced
//! expires by the clock instead of replaying later.
use crate::appearance::Appearance;
use crate::art::{face_themed, labelled_face, needs_label};
use macroquad::prelude::*;
use solgame_core::Card;
use std::cell::RefCell;

/// Seconds between one card leaving and the next.
const STAGGER: f64 = 0.025;
const FLIGHT: f64 = 0.32;

struct Sweep {
    cards: Vec<(Card, Rect)>,
    dest: Rect,
    start: Option<f64>,
}

impl Sweep {
    fn end(&self) -> f64 {
        STAGGER * self.cards.len() as f64 + FLIGHT
    }

    /// The height of the label that card `index` keeps while it waits under the
    /// next one, if it needs one.
    fn label(&self, index: usize, age: f64) -> Option<f32> {
        let (_, rect) = self.cards[index];
        let strip = self.cards.get(index + 1)?.1.y - rect.y;
        (age <= STAGGER * index as f64 && strip > 0. && needs_label(rect, strip)).then_some(strip)
    }

    /// Where card `index` is drawn `age` seconds after the sweep began.
    fn place(&self, index: usize, age: f64) -> Option<Rect> {
        let (_, from) = self.cards[index];
        let t = cardkit::animation_progress(age - STAGGER * index as f64, FLIGHT);
        if t >= 1.0 {
            return None;
        }
        let e = (t * t) as f32;
        let lerp = |a: f32, b: f32| a + (b - a) * e;
        // Lift slightly first so the fan reads before it flies.
        let lift = (1.0 - e) * (t as f32 * 14.0);
        Some(Rect::new(
            lerp(from.x, self.dest.x),
            lerp(from.y, self.dest.y) - lift,
            lerp(from.w, self.dest.w),
            lerp(from.h, self.dest.h),
        ))
    }
}

#[derive(Default)]
struct State {
    allowed: bool,
    sweeps: Vec<Sweep>,
}

thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State { allowed: true, sweeps: Vec::new() }) };
}

/// Motion is off (reduced motion or a deal in progress): drop what is
/// waiting and show nothing.
/// Forget any sweep in progress (undo, redo).
pub fn clear() {
    STATE.with(|s| s.borrow_mut().sweeps.clear());
}

pub fn allow(allowed: bool) {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.allowed = allowed;
        if !allowed {
            s.sweeps.clear();
        }
    });
}

/// Start sweeping `cards` (each with the rect it was drawn at, in pile order)
/// towards `dest`.
pub fn queue(cards: Vec<(Card, Rect)>, dest: Rect, now: f64) {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        if s.allowed && !cards.is_empty() {
            s.sweeps.push(Sweep {
                cards,
                dest,
                start: Some(now),
            });
        }
    });
}

pub fn active() -> bool {
    STATE.with(|s| !s.borrow().sweeps.is_empty())
}

/// Draw every sweeping card above the board. Call once per frame.
pub fn draw(now: f64, look: Appearance) {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        if !s.allowed {
            s.sweeps.clear();
            return;
        }
        for sweep in &mut s.sweeps {
            let start = *sweep.start.get_or_insert(now);
            for index in 0..sweep.cards.len() {
                let (card, theme) = (sweep.cards[index].0, look.visual.face);
                if let Some(strip) = sweep.label(index, now - start) {
                    labelled_face(sweep.cards[index].1, strip, card, theme);
                } else if let Some(rect) = sweep.place(index, now - start) {
                    face_themed(rect, card, theme);
                }
            }
        }
        s.sweeps
            .retain(|sweep| sweep.start.is_none_or(|start| now - start < sweep.end()));
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_core::{Rank, Suit};

    fn sweep(n: usize) -> Sweep {
        let card = Card {
            suit: Suit::Spades,
            rank: Rank::Ace,
        };
        Sweep {
            cards: (0..n)
                .map(|i| (card, Rect::new(10., 200. + 25. * i as f32, 100., 140.)))
                .collect(),
            dest: Rect::new(500., 100., 40., 56.),
            start: None,
        }
    }

    #[test]
    fn cards_leave_in_order_and_each_ends_at_the_counter() {
        let s = sweep(13);
        let first = s.place(0, 0.1).unwrap();
        assert!(first.x > 10. && first.x < 500.);
        assert!(
            s.place(12, 0.0).unwrap().x == 10.0,
            "the last card has not left yet"
        );
        assert!(s.place(0, STAGGER * 12.0 + FLIGHT).is_none());
        assert!(s.place(12, s.end()).is_none());
        let near = s.place(0, FLIGHT - 0.01).unwrap();
        assert!((near.x - 500.).abs() < 40. && near.w < 50.);
    }

    #[test]
    fn disallowed_motion_queues_nothing_and_drops_what_waits() {
        let card = Card {
            suit: Suit::Spades,
            rank: Rank::Ace,
        };
        allow(true);
        queue(
            vec![(card, Rect::new(0., 0., 10., 10.))],
            Rect::new(5., 5., 1., 1.),
            0.0,
        );
        assert!(active());
        allow(false);
        assert!(!active());
        queue(
            vec![(card, Rect::new(0., 0., 10., 10.))],
            Rect::new(5., 5., 1., 1.),
            0.0,
        );
        assert!(!active());
        allow(true);
    }
}
