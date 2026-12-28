//! The cards a player is dragging: drawn under the pointer with the grab
//! offset kept, above the board, and hidden from the pile they came from.
//! Presentation only; the move itself is still made by the table on release.
use crate::appearance::Appearance;
use crate::art::stacked_faces;
use macroquad::prelude::*;
use solgame_core::engine::ZoneId;
use solgame_core::Card;
use std::cell::RefCell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// A shared-engine zone, from this card index up.
    Zone(ZoneId, usize),
}

#[derive(Clone, Debug)]
pub struct Held {
    source: Source,
    /// Each card with its offset from the first card's top-left corner.
    cards: Vec<(Card, Vec2)>,
    size: Vec2,
    /// Pointer position relative to the first card's top-left at pick-up.
    grab: Vec2,
    pointer: Vec2,
}

impl Held {
    /// Lift `cards` (their resting rects, first = the card that was grabbed)
    /// with the pointer at `grab_point` when the press happened.
    pub fn lift(source: Source, grab_point: Vec2, cards: &[(Card, Rect)]) -> Option<Self> {
        let first = cards.first()?.1;
        Some(Self {
            source,
            cards: cards
                .iter()
                .map(|&(card, rect)| (card, vec2(rect.x - first.x, rect.y - first.y)))
                .collect(),
            size: vec2(first.w, first.h),
            grab: grab_point - vec2(first.x, first.y),
            pointer: grab_point,
        })
    }

    pub fn follow(&mut self, pointer: Vec2) {
        self.pointer = pointer;
    }

    pub fn source(&self) -> Source {
        self.source
    }

    /// The held card's place in `zone` (holding `len`), if cards lie on it that
    /// stay on the board.
    pub fn taken_from_under(&self, zone: ZoneId, len: usize) -> Option<usize> {
        let Source::Zone(from, index) = self.source;
        (from == zone && index + self.cards.len() < len).then_some(index)
    }

    /// Where each held card is drawn now.
    pub fn rects(&self) -> Vec<(Card, Rect)> {
        let origin = self.pointer - self.grab;
        self.cards
            .iter()
            .map(|&(card, offset)| {
                (
                    card,
                    Rect::new(
                        origin.x + offset.x,
                        origin.y + offset.y,
                        self.size.x,
                        self.size.y,
                    ),
                )
            })
            .collect()
    }

    /// Where a card would be dropped: the pointer, or failing that the centre
    /// of the first held card, so a drop is judged by overlap and not only by
    /// the exact pixel under the cursor.
    pub fn probes(&self) -> [Vec2; 2] {
        let first = self.rects()[0].1;
        [self.pointer, first.center()]
    }
}

thread_local! {
    static HELD: RefCell<Option<Held>> = const { RefCell::new(None) };
}

pub fn set(held: Option<Held>) {
    HELD.with(|h| *h.borrow_mut() = held);
}

pub fn take() -> Option<Held> {
    HELD.with(|h| h.borrow_mut().take())
}

pub fn current() -> Option<Held> {
    HELD.with(|h| h.borrow().clone())
}

/// How many cards of `zone` (holding `len`) stay on the board while the ones
/// above them are held.
pub fn zone_shown(zone: ZoneId, len: usize) -> usize {
    HELD.with(|h| match h.borrow().as_ref() {
        Some(held) if held.taken_from_under(zone, len).is_some() => len,
        Some(Held {
            source: Source::Zone(z, from),
            ..
        }) if *z == zone => (*from).min(len),
        _ => len,
    })
}

/// Draw the held cards on top of the board.
pub fn draw(look: Appearance) {
    if let Some(held) = current() {
        stacked_faces(&held.rects(), look.visual.face);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_core::{Rank, Suit};

    fn card(rank: Rank) -> Card {
        Card {
            suit: Suit::Hearts,
            rank,
        }
    }

    fn stack() -> Held {
        Held::lift(
            Source::Zone(ZoneId(2), 3),
            vec2(110., 230.),
            &[
                (card(Rank::Six), Rect::new(100., 200., 80., 100.)),
                (card(Rank::Five), Rect::new(100., 225., 80., 100.)),
            ],
        )
        .unwrap()
    }

    #[test]
    fn the_grab_offset_stays_under_the_pointer_and_the_stack_keeps_its_spacing() {
        let mut held = stack();
        held.follow(vec2(310., 430.));
        let rects = held.rects();
        assert_eq!((rects[0].1.x, rects[0].1.y), (300., 400.));
        assert_eq!(rects[1].1.y - rects[0].1.y, 25.);
        assert_eq!(rects[0].1.w, 80.);
    }

    #[test]
    fn a_held_run_hides_itself_from_its_source_pile_only() {
        set(Some(stack()));
        assert_eq!(zone_shown(ZoneId(2), 5), 3);
        assert_eq!(zone_shown(ZoneId(1), 5), 5);
        // With more cards on top of the held ones, those stay.
        assert_eq!(zone_shown(ZoneId(2), 9), 9);
        set(None);
        assert_eq!(zone_shown(ZoneId(2), 5), 5);
    }

    #[test]
    fn dropping_is_probed_at_the_pointer_and_at_the_card_centre() {
        let held = stack();
        let [pointer, centre] = held.probes();
        assert_eq!(pointer, vec2(110., 230.));
        assert_eq!(centre, vec2(140., 250.));
    }
}
