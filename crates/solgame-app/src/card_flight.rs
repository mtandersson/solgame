//! One animation queue for card moves and undo, shared by every variant.
//!
//! The model never waits for motion. The renderer reports where each face-up
//! card is drawn; when a card's resting place differs from the previous frame
//! it glides from the old place (or its current glide position) to the new one.
//! Gliding cards are held back from the board pass and drawn on top at the end.
use macroquad::prelude::Rect;
use solgame_core::Card;
use std::{cell::RefCell, collections::HashMap};

const DURATION: f64 = 0.18;
const MIN_TRAVEL: f32 = 1.0;

#[derive(Clone, Copy)]
struct Flight {
    from: Rect,
    to: Rect,
    start: f64,
}

#[derive(Default)]
pub struct Flights {
    capturing: bool,
    now: f64,
    last: HashMap<Card, Rect>,
    seen: HashMap<Card, Rect>,
    flying: HashMap<Card, Flight>,
    overlay: Vec<(Card, Rect)>,
    aspect: f32,
}

fn ease(t: f64) -> f32 {
    (1.0 - (1.0 - t).powi(3)) as f32
}

fn lerp(a: Rect, b: Rect, t: f32) -> Rect {
    Rect::new(
        a.x + (b.x - a.x) * t,
        a.y + (b.y - a.y) * t,
        a.w + (b.w - a.w) * t,
        a.h + (b.h - a.h) * t,
    )
}

impl Flights {
    /// Start a board pass. When `enabled` is false all motion is dropped, so
    /// the final board is always the one shown.
    pub fn begin(&mut self, now: f64, enabled: bool) {
        self.capturing = true;
        self.now = now;
        self.overlay.clear();
        self.last = std::mem::take(&mut self.seen);
        self.flying
            .retain(|_, f| enabled && now - f.start < DURATION);
        if !enabled {
            self.last.clear();
        }
    }

    /// Forget every position: a new deal, variant or resume must not glide.
    pub fn reset(&mut self) {
        self.last.clear();
        self.seen.clear();
        self.flying.clear();
        self.overlay.clear();
    }

    #[cfg(test)]
    pub fn active(&self) -> bool {
        !self.flying.is_empty()
    }

    /// Report a card drawn at `rect`; returns true when the caller must not
    /// draw it (it is drawn later by `finish`). `band` rects are partial.
    pub fn observe(&mut self, card: Card, mut rect: Rect, band: bool) -> bool {
        if !self.capturing {
            return false;
        }
        if band {
            if self.aspect > 0.0 {
                rect.h = rect.w * self.aspect;
            }
        } else if rect.w > 0.0 {
            self.aspect = rect.h / rect.w;
        }
        let visual = |f: &Flight, now: f64| {
            let t = ((now - f.start) / DURATION).clamp(0.0, 1.0);
            lerp(f.from, f.to, ease(t))
        };
        match (
            self.flying.get(&card).copied(),
            self.last.get(&card).copied(),
        ) {
            (Some(flight), _) if flight.to != rect => {
                // Moved again mid-glide: restart from where it is drawn now.
                let from = visual(&flight, self.now);
                self.flying.insert(
                    card,
                    Flight {
                        from,
                        to: rect,
                        start: self.now,
                    },
                );
            }
            (None, Some(prev))
                if (prev.x - rect.x).abs().max((prev.y - rect.y).abs()) > MIN_TRAVEL =>
            {
                self.flying.insert(
                    card,
                    Flight {
                        from: prev,
                        to: rect,
                        start: self.now,
                    },
                );
            }
            _ => {}
        }
        let mut current = rect;
        if let Some(flight) = self.flying.get(&card) {
            if self.now - flight.start < DURATION {
                current = visual(flight, self.now);
            }
        }
        self.seen.insert(card, rect);
        if current.x != rect.x || current.y != rect.y {
            self.overlay.push((card, current));
            return true;
        }
        false
    }

    /// Cards gliding this frame, to be drawn above the board.
    pub fn finish(&mut self) -> Vec<(Card, Rect)> {
        self.capturing = false;
        std::mem::take(&mut self.overlay)
    }
}

thread_local! {
    static FLIGHTS: RefCell<Flights> = RefCell::new(Flights::default());
}

pub fn with<R>(f: impl FnOnce(&mut Flights) -> R) -> R {
    FLIGHTS.with(|flights| f(&mut flights.borrow_mut()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_core::{Rank, Suit};

    fn card() -> Card {
        Card {
            suit: Suit::Hearts,
            rank: Rank::Seven,
        }
    }

    #[test]
    fn a_moved_card_glides_then_settles_and_disabled_motion_never_glides() {
        let mut f = Flights::default();
        let (a, b) = (Rect::new(0., 0., 10., 14.), Rect::new(100., 0., 10., 14.));
        f.begin(0.0, true);
        assert!(!f.observe(card(), a, false));
        f.finish();
        f.begin(0.1, true);
        assert!(f.observe(card(), b, false), "first frame is held back");
        let mid = f.finish();
        assert_eq!(mid.len(), 1);
        assert!(mid[0].1.x < 100.);
        f.begin(0.1 + DURATION + 0.01, true);
        assert!(!f.observe(card(), b, false));
        assert!(!f.active());

        let mut g = Flights::default();
        g.begin(0.0, false);
        g.observe(card(), a, false);
        g.finish();
        g.begin(0.1, false);
        assert!(!g.observe(card(), b, false));
    }

    #[test]
    fn reset_forgets_positions_so_new_deals_do_not_glide() {
        let mut f = Flights::default();
        f.begin(0.0, true);
        f.observe(card(), Rect::new(0., 0., 10., 14.), false);
        f.finish();
        f.reset();
        f.begin(0.1, true);
        assert!(!f.observe(card(), Rect::new(50., 50., 10., 14.), false));
    }
}
