//! One animation queue for card moves and undo, shared by every variant.
//!
//! The model never waits for motion. The renderer reports where each face-up
//! card is drawn; when a card's resting place differs from the previous frame
//! it glides from the old place (or its current glide position) to the new one.
//! Gliding cards are held back from the board pass and drawn on top at the end.
use crate::art::BackTheme;
use crate::audio::{self, Tally};
use macroquad::prelude::Rect;
use solgame_core::Card;
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
};

const DURATION: f64 = 0.18;
/// A turned card narrows to an edge and widens again over this long.
pub const FLIP: f64 = 0.2;
type Key = (i32, i32);

/// Face-down and face-up cards share no identity in every variant (Spider has
/// two decks), so a turn is recognised by the slot: a back drawn at a place
/// last frame, a face drawn at the same place now.
fn key(rect: Rect) -> Key {
    (rect.x.round() as i32, rect.y.round() as i32)
}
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
    overlay: Vec<(Card, Rect, Option<f32>)>,
    aspect: f32,
    enabled: bool,
    down_last: HashSet<Key>,
    down_seen: HashSet<Key>,
    flips: HashMap<Key, f64>,
    spawn: Option<Rect>,
    back: BackTheme,
    /// Sound bookkeeping. It ignores `enabled`: reduced motion is not mute.
    rest: HashMap<Card, Rect>,
    backs: HashSet<Key>,
    backs_seen: HashSet<Key>,
    homes: HashMap<Card, Rect>,
    tally: Tally,
    fresh: bool,
    cue: Option<audio::Cue>,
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
        self.enabled = enabled;
        self.now = now;
        self.overlay.clear();
        self.spawn = None;
        self.last = std::mem::take(&mut self.seen);
        self.backs = std::mem::take(&mut self.backs_seen);
        self.tally = Tally::default();
        self.down_last = std::mem::take(&mut self.down_seen);
        self.flips.retain(|_, start| enabled && now - *start < FLIP);
        if !enabled {
            self.down_last.clear();
        }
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
        self.down_last.clear();
        self.down_seen.clear();
        self.flips.clear();
        self.rest.clear();
        self.backs.clear();
        self.backs_seen.clear();
        self.homes.clear();
        self.fresh = true;
    }

    /// A card released at `rect` (dragged, then dropped or refused): the next
    /// pass glides it from there to wherever the board puts it.
    pub fn launch(&mut self, card: Card, rect: Rect) {
        if let Some(&home) = self.rest.get(&card) {
            self.homes.insert(card, home);
        }
        self.seen.insert(card, rect);
    }

    /// The theme shown on the back half of a turning card.
    pub fn set_back(&mut self, back: BackTheme) {
        self.back = back;
    }

    pub fn back(&self) -> BackTheme {
        self.back
    }

    /// Cards first seen while this is set glide in from `origin` (the stock)
    /// and turn over on the way. Cleared by `begin` and by `None`.
    pub fn spawn_from(&mut self, origin: Option<Rect>) {
        self.spawn = origin;
    }

    /// Report a face-down card drawn at `rect`.
    pub fn note_down(&mut self, rect: Rect) {
        if self.capturing {
            self.backs_seen.insert(key(rect));
        }
        if self.capturing && self.enabled {
            self.down_seen.insert(key(rect));
        }
    }

    /// Progress (0..1) of the turn of the face-up card drawn at `rect`. A turn
    /// begins when a back was drawn at that slot on the previous frame.
    pub fn flip_phase(&mut self, rect: Rect) -> Option<f32> {
        if !self.capturing || !self.enabled {
            return None;
        }
        let slot = key(rect);
        if self.down_last.contains(&slot) {
            self.flips.entry(slot).or_insert(self.now);
        }
        let start = *self.flips.get(&slot)?;
        let t = (self.now - start) / FLIP;
        (0.0..1.0).contains(&t).then_some(t as f32)
    }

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
        self.hear(card, rect);
        let visual = |f: &Flight, now: f64| {
            let t = ((now - f.start) / DURATION).clamp(0.0, 1.0);
            lerp(f.from, f.to, ease(t))
        };
        if let Some(origin) = self.spawn {
            if self.enabled
                && !self.last.is_empty()
                && !self.last.contains_key(&card)
                && !self.flying.contains_key(&card)
            {
                self.flying.insert(
                    card,
                    Flight {
                        from: Rect::new(origin.x, origin.y, rect.w, rect.h),
                        to: rect,
                        start: self.now,
                    },
                );
                self.flips.insert(key(rect), self.now);
            }
        }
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
            let flip = self.flip_phase(rect);
            self.overlay.push((card, current, flip));
            return true;
        }
        false
    }

    /// Count what this card's resting place says happened, for sound.
    fn hear(&mut self, card: Card, rect: Rect) {
        let near = |a: Rect, b: Rect| (a.x - b.x).abs().max((a.y - b.y).abs()) <= MIN_TRAVEL;
        if self.fresh {
            self.tally.dealt += 1;
        } else if let Some(home) = self.homes.remove(&card) {
            if near(home, rect) {
                self.tally.refused += 1;
            } else {
                self.tally.dropped += 1;
            }
        } else if self.rest.get(&card).is_some_and(|&prev| !near(prev, rect)) {
            self.tally.moved += 1;
        }
        if self.backs.contains(&key(rect)) {
            self.tally.flipped += 1;
        }
        self.rest.insert(card, rect);
    }

    /// The sound the last finished pass called for, if any.
    #[cfg(test)]
    pub fn cue(&self) -> Option<audio::Cue> {
        self.cue
    }

    /// Cards gliding this frame, to be drawn above the board.
    pub fn finish(&mut self) -> Vec<(Card, Rect, Option<f32>)> {
        if self.capturing {
            self.cue = audio::plan(self.tally);
            if let Some(cue) = self.cue {
                audio::play(cue, self.now);
            }
            if self.tally.dealt > 0 {
                self.fresh = false;
            }
        }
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

    #[test]
    fn a_back_replaced_by_a_face_in_the_same_slot_turns_once() {
        let mut f = Flights::default();
        let slot = Rect::new(40., 60., 10., 14.);
        f.begin(0.0, true);
        f.note_down(slot);
        assert_eq!(f.flip_phase(slot), None);
        f.finish();
        f.begin(0.1, true);
        assert_eq!(f.flip_phase(slot), Some(0.0));
        f.finish();
        f.begin(0.1 + FLIP / 2.0, true);
        let mid = f.flip_phase(slot).unwrap();
        assert!((mid - 0.5).abs() < 1e-4);
        f.finish();
        f.begin(0.1 + FLIP + 0.01, true);
        assert_eq!(
            f.flip_phase(slot),
            None,
            "the turn ends and does not repeat"
        );
    }

    #[test]
    fn reduced_motion_and_resets_never_turn_cards() {
        let slot = Rect::new(40., 60., 10., 14.);
        let mut f = Flights::default();
        f.begin(0.0, false);
        f.note_down(slot);
        f.finish();
        f.begin(0.1, false);
        assert_eq!(f.flip_phase(slot), None);
        f.finish();

        let mut g = Flights::default();
        g.begin(0.0, true);
        g.note_down(slot);
        g.finish();
        g.reset();
        g.begin(0.1, true);
        assert_eq!(g.flip_phase(slot), None);
    }

    #[test]
    fn a_drawn_card_glides_in_from_the_stock_while_turning() {
        let mut f = Flights::default();
        let stock = Rect::new(0., 0., 10., 14.);
        let (other, waste) = (Rect::new(30., 0., 10., 14.), Rect::new(60., 0., 10., 14.));
        let other_card = Card {
            suit: Suit::Spades,
            rank: Rank::Two,
        };
        f.begin(0.0, true);
        f.spawn_from(Some(stock));
        f.observe(other_card, other, false);
        f.finish();
        f.begin(0.1, true);
        f.spawn_from(Some(stock));
        f.observe(other_card, other, false);
        assert!(
            f.observe(card(), waste, false),
            "new waste card is in flight"
        );
        let drawn = f.finish();
        assert_eq!(drawn.len(), 1);
        assert_eq!(drawn[0].2, Some(0.0));
        assert!(drawn[0].1.x < waste.x);

        // The first frame after a reset shows the whole board without motion.
        let mut g = Flights::default();
        g.begin(0.0, true);
        g.spawn_from(Some(stock));
        assert!(!g.observe(card(), waste, false));
    }

    #[test]
    fn a_released_card_glides_from_the_pointer_to_where_it_rests() {
        let mut f = Flights::default();
        let (dropped, home) = (Rect::new(300., 300., 10., 14.), Rect::new(0., 0., 10., 14.));
        f.begin(0.0, true);
        f.launch(card(), dropped);
        f.finish();
        f.begin(0.1, true);
        assert!(
            f.observe(card(), home, false),
            "glides back instead of snapping"
        );
        let frame = f.finish();
        assert_eq!(frame.len(), 1);
        assert!(frame[0].1.x > home.x);
    }

    fn pass(
        f: &mut Flights,
        now: f64,
        enabled: bool,
        cards: &[(Card, Rect)],
    ) -> Option<audio::Cue> {
        f.begin(now, enabled);
        for &(card, rect) in cards {
            f.observe(card, rect, false);
        }
        f.finish();
        f.cue()
    }

    fn many(n: u8, x: f32) -> Vec<(Card, Rect)> {
        use solgame_core::Rank;
        (1..=n)
            .map(|v| {
                let c = Card {
                    suit: Suit::Spades,
                    rank: Rank::ALL[v as usize - 1],
                };
                (c, Rect::new(x + v as f32 * 20., 0., 10., 14.))
            })
            .collect()
    }

    #[test]
    fn sound_cues_follow_the_board_even_with_reduced_motion() {
        use crate::audio::Cue;
        for enabled in [true, false] {
            let mut f = Flights::default();
            f.reset();
            let board = many(10, 0.);
            assert_eq!(pass(&mut f, 0.0, enabled, &board), Some(Cue::Deal));
            assert_eq!(pass(&mut f, 0.1, enabled, &board), None);
            let mut moved = board.clone();
            moved[0].1.y += 100.;
            assert_eq!(pass(&mut f, 0.2, enabled, &moved), Some(Cue::Place));
            assert_eq!(pass(&mut f, 0.3, enabled, &moved), None);
        }
    }

    #[test]
    fn a_refused_drag_is_invalid_and_an_accepted_drag_is_a_placement() {
        use crate::audio::Cue;
        let mut f = Flights::default();
        f.reset();
        let board = many(10, 0.);
        pass(&mut f, 0.0, true, &board);
        let (held, home) = board[0];
        // Lift: the card is not drawn on the board while dragged.
        pass(&mut f, 0.1, true, &board[1..]);
        f.launch(held, Rect::new(500., 500., 10., 14.));
        let mut back = board.clone();
        back[0] = (held, home);
        assert_eq!(pass(&mut f, 0.2, true, &back), Some(Cue::Invalid));

        pass(&mut f, 0.3, true, &board[1..]);
        f.launch(held, Rect::new(500., 500., 10., 14.));
        let mut elsewhere = board.clone();
        elsewhere[0].1 = Rect::new(400., 300., 10., 14.);
        assert_eq!(pass(&mut f, 0.4, true, &elsewhere), Some(Cue::Place));
    }

    #[test]
    fn turning_a_card_over_makes_a_flip_cue() {
        use crate::audio::Cue;
        let mut f = Flights::default();
        let (slot, c) = (Rect::new(40., 40., 10., 14.), card());
        f.begin(0.0, false);
        f.note_down(slot);
        f.finish();
        assert_eq!(pass(&mut f, 0.1, false, &[(c, slot)]), Some(Cue::Flip));
    }
}
