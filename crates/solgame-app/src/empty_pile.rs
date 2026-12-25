//! The dimmed picture of the card an empty pile takes.
//!
//! One muted ink on the sunken slot, with no card face, shadow or suit colours,
//! so it cannot be mistaken for a card in play.
use crate::{
    art::{index, index_width, pip, rank_label},
    view_options,
};
use macroquad::prelude::{Color, Rect, WHITE};
use solgame_core::{
    engine::{CardColour, Vacancy},
    Rank, Suit,
};

/// Whether there is anything to picture; a pile open to any card stays plain.
pub fn is_specific(vacancy: Vacancy) -> bool {
    vacancy.rank.is_some() || vacancy.suit.is_some()
}

pub fn draw(slot: Rect, vacancy: Vacancy) {
    let ink = if view_options::current().contrast {
        WHITE
    } else {
        crate::table_theme::ghost()
    };
    // The same 96 x 134 reference card as the real faces.
    let (u, v) = (slot.w / 96., slot.h / 134.);
    let (cx, cy) = (slot.x + slot.w / 2., slot.y + slot.h / 2.);
    if vacancy.rank == Some(Rank::Joker) {
        return crate::art::joker_mark(slot, ink);
    }
    if let Some(rank) = vacancy.rank {
        let mut label = rank_label(rank.value()).to_owned();
        let size = 20. * u;
        let mut x = slot.x + 13. * u - index_width(&label, size) / 2.;
        if let Some(other) = vacancy.or {
            // The first of the two stays where a single one would be.
            label = format!("{label}/{}", rank_label(other.value()));
            x = x.max(slot.x + 6. * u);
        }
        index(&label, x, slot.y + 22. * v, size, ink);
    }
    match vacancy.suit {
        Some(suit) => {
            if vacancy.rank.is_some() {
                pip(suit, slot.x + 13. * u, slot.y + 33. * v, 6. * u, ink);
            }
            pip(suit, cx, cy, 22. * u, ink);
        }
        None => match vacancy.colour {
            Some(colour) => either_suit(colour, cx, cy, u, ink),
            None => any_suit(cx, cy, u, ink),
        },
    }
}

fn either_suit(colour: CardColour, cx: f32, cy: f32, u: f32, ink: Color) {
    let suits = match colour {
        CardColour::Red => [Suit::Hearts, Suit::Diamonds],
        CardColour::Black => [Suit::Spades, Suit::Clubs],
    };
    for (suit, x) in suits.into_iter().zip([-19., 19.]) {
        pip(suit, cx + x * u, cy, 15. * u, ink);
    }
}

/// The four suits as one emblem. Not in two rows of two: that is a real four.
fn any_suit(cx: f32, cy: f32, u: f32, ink: Color) {
    for (suit, x, y) in [
        (Suit::Spades, 0., -21.),
        (Suit::Hearts, -19., 0.),
        (Suit::Diamonds, 19., 0.),
        (Suit::Clubs, 0., 21.),
    ] {
        pip(suit, cx + x * u, cy + y * u, 12. * u, ink);
    }
}
