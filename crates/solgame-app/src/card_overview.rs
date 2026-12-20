//! Optional rank-by-suit overview of the cards that are face up (#497).
//!
//! It only reads the board. A cell counts the visible copies of a card (two or
//! more in multi-deck games) and, when focused, the board outlines them and a
//! line says which piles they are in. Face-down and stock cards appear only as
//! one aggregate count: this never says where an unseen card is, or what it is.
use crate::{
    art::{centered, pip, plate, rgb, words},
    palette::palette,
};
use macroquad::prelude::*;
use solgame_app::announcer::{card_name, zone_phrase};
use solgame_core::engine::{RuleGame, ZoneId};
use solgame_core::{Card, Rank, Suit};
use std::cell::Cell;

const CELL_W: f32 = 30.;
const CELL_H: f32 = 19.;
const LABEL_W: f32 = 84.;
const PANEL: Rect = Rect::new(
    500. - (LABEL_W + 13. * CELL_W + 16.) / 2.,
    500.,
    LABEL_W + 13. * CELL_W + 16.,
    140.,
);

/// Rows top to bottom, in the order the engine lists suits.
const SUITS: [Suit; 4] = [Suit::Spades, Suit::Hearts, Suit::Diamonds, Suit::Clubs];

thread_local! {
    static LOCATE: Cell<Option<Card>> = const { Cell::new(None) };
}

/// The card whose visible copies the board outlines this frame, if any.
pub fn locating() -> Option<Card> {
    LOCATE.get()
}

#[derive(Default)]
pub struct Overview {
    open: bool,
    rank: usize,
    suit: usize,
}

/// Face-up cards by rank and suit, with where each copy lies.
pub struct Census {
    pub spots: [[Vec<ZoneId>; 4]; 13],
    /// Cards that are face down or still in the stock: counted, never placed.
    pub hidden: usize,
}

pub fn census(game: &RuleGame) -> Census {
    let mut census = Census {
        spots: Default::default(),
        hidden: 0,
    };
    for index in 0..game.spec().zones.len() {
        let zone = ZoneId(index as u16);
        for state in game.zone(zone) {
            if state.face_up {
                let (rank, suit) = (state.card.rank as usize - 1, row(state.card.suit));
                census.spots[rank][suit].push(zone);
            } else {
                census.hidden += 1;
            }
        }
    }
    census
}

fn row(suit: Suit) -> usize {
    SUITS.iter().position(|&s| s == suit).unwrap_or(0)
}

fn card_at(rank: usize, suit: usize) -> Card {
    Card {
        suit: SUITS[suit.min(3)],
        rank: Rank::ALL[rank.min(12)],
    }
}

fn cell(rank: usize, suit: usize) -> Rect {
    Rect::new(
        PANEL.x + 8. + LABEL_W + rank as f32 * CELL_W,
        PANEL.y + 38. + suit as f32 * CELL_H,
        CELL_W,
        CELL_H,
    )
}

/// The line under the grid for the focused cell.
pub fn describe(game: &RuleGame, census: &Census, rank: usize, suit: usize) -> String {
    let card = card_at(rank, suit);
    let zones = &census.spots[rank.min(12)][suit.min(3)];
    let mut places: Vec<String> = Vec::new();
    for &zone in zones {
        let phrase = zone_phrase(game, zone);
        if !places.contains(&phrase) {
            places.push(phrase);
        }
    }
    let said = if zones.is_empty() {
        format!("{}: not visible", card_name(card))
    } else {
        let copies = if zones.len() > 1 {
            format!(" ({} copies)", zones.len())
        } else {
            String::new()
        };
        format!("{}{copies}: {}", card_name(card), places.join(", "))
    };
    let hidden = census.hidden;
    format!(
        "{said} · {hidden} {} face down or in the stock",
        if hidden == 1 { "card" } else { "cards" }
    )
}

impl Overview {
    pub fn open(&self) -> bool {
        self.open
    }

    /// Open when `allowed` (no modal, deal animation or victory).
    pub fn request(&mut self, allowed: bool) -> bool {
        self.open |= allowed;
        self.open
    }

    pub fn close(&mut self) {
        self.open = false;
        LOCATE.set(None);
    }

    pub fn key_pressed() -> bool {
        let down = |a, b| is_key_down(a) || is_key_down(b);
        is_key_pressed(KeyCode::O)
            && !down(KeyCode::LeftControl, KeyCode::RightControl)
            && !down(KeyCode::LeftAlt, KeyCode::RightAlt)
    }

    /// One frame of input while open; true when it should close.
    pub fn input(&mut self, mouse: Vec2) -> bool {
        use KeyCode::*;
        if is_key_pressed(Escape) || Self::key_pressed() {
            return true;
        }
        let step = |key| is_key_pressed(key) as isize;
        self.rank = self
            .rank
            .saturating_add_signed(step(Right) - step(Left))
            .min(12);
        self.suit = self
            .suit
            .saturating_add_signed(step(Down) - step(Up))
            .min(3);
        for rank in 0..13 {
            for suit in 0..4 {
                if cell(rank, suit).contains(mouse) {
                    (self.rank, self.suit) = (rank, suit);
                }
            }
        }
        false
    }

    /// Mark the card to outline on the board for this frame, then the panel.
    pub fn locate(&self) {
        LOCATE.set(self.open.then(|| card_at(self.rank, self.suit)));
    }

    pub fn draw(&self, game: &RuleGame) {
        let census = census(game);
        plate(PANEL, 8., Color::new(0.97, 0.98, 0.99, 0.96));
        words(
            "Card overview",
            PANEL.x + 8.,
            PANEL.y + 16.,
            15.,
            rgb(palette().ink),
        );
        words(
            "Arrows or pointer: pick a card · O or Esc: close",
            PANEL.x + 150.,
            PANEL.y + 16.,
            13.,
            rgb(palette().muted),
        );
        for (index, &suit) in SUITS.iter().enumerate() {
            let y = PANEL.y + 38. + index as f32 * CELL_H;
            let ink = if matches!(suit, Suit::Hearts | Suit::Diamonds) {
                rgb(0xb3261e)
            } else {
                rgb(palette().ink)
            };
            pip(suit, PANEL.x + 18., y + CELL_H / 2., 6., ink);
            words(
                suit_label(suit),
                PANEL.x + 26.,
                y + 14.,
                13.,
                rgb(palette().ink),
            );
        }
        for (rank, name) in Rank::ALL.iter().enumerate() {
            centered(
                rank_label(*name),
                cell(rank, 0).center().x,
                PANEL.y + 34.,
                12.,
                rgb(palette().muted),
            );
        }
        for rank in 0..13 {
            for suit in 0..4 {
                let r = cell(rank, suit);
                let here = census.spots[rank][suit].len();
                let focused = (rank, suit) == (self.rank, self.suit);
                let fill = if focused {
                    rgb(palette().button)
                } else if here > 0 {
                    rgb(palette().selected)
                } else {
                    rgb(palette().bar)
                };
                plate(Rect::new(r.x + 1., r.y + 1., r.w - 2., r.h - 2.), 3., fill);
                if here > 0 {
                    centered(
                        &here.to_string(),
                        r.center().x,
                        r.center().y + 5.,
                        13.,
                        if focused { WHITE } else { rgb(palette().ink) },
                    );
                }
            }
        }
        words(
            &describe(game, &census, self.rank, self.suit),
            PANEL.x + 8.,
            PANEL.y + PANEL.h - 10.,
            14.,
            rgb(palette().ink),
        );
    }
}

fn rank_label(rank: Rank) -> &'static str {
    match rank {
        Rank::Ace => "A",
        Rank::Two => "2",
        Rank::Three => "3",
        Rank::Four => "4",
        Rank::Five => "5",
        Rank::Six => "6",
        Rank::Seven => "7",
        Rank::Eight => "8",
        Rank::Nine => "9",
        Rank::Ten => "10",
        Rank::Jack => "J",
        Rank::Queen => "Q",
        Rank::King => "K",
    }
}

fn suit_label(suit: Suit) -> &'static str {
    match suit {
        Suit::Spades => "Spades",
        Suit::Hearts => "Hearts",
        Suit::Diamonds => "Diamonds",
        Suit::Clubs => "Clubs",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_core::engine::{klondike::KLONDIKE_DRAW1, registry};

    fn deal(id: &str) -> RuleGame {
        registry::lookup_str(id).unwrap().start(5).unwrap()
    }

    #[test]
    fn census_counts_every_card_once_and_never_places_a_hidden_one() {
        let game = deal(KLONDIKE_DRAW1);
        let census = census(&game);
        let visible: usize = census.spots.iter().flatten().map(Vec::len).sum();
        assert_eq!(visible, 7, "only the seven tableau tops are face up");
        assert_eq!(visible + census.hidden, 52);
        // A card that is face down is described as not visible, wherever it lies.
        let hidden_cards: Vec<Card> = (0..game.spec().zones.len())
            .flat_map(|z| game.zone(ZoneId(z as u16)).to_vec())
            .filter(|c| !c.face_up)
            .map(|c| c.card)
            .collect();
        assert_eq!(hidden_cards.len(), census.hidden);
        for card in hidden_cards {
            let (rank, suit) = (card.rank as usize - 1, row(card.suit));
            if census.spots[rank][suit].is_empty() {
                let said = describe(&game, &census, rank, suit);
                assert!(said.contains("not visible"), "{said}");
            }
        }
    }

    #[test]
    fn a_visible_card_is_located_by_pile_and_two_decks_count_copies() {
        let game = deal(KLONDIKE_DRAW1);
        let seen = census(&game);
        let (rank, suit, zone) = (0..13)
            .flat_map(|r| (0..4).map(move |s| (r, s)))
            .find_map(|(r, s)| seen.spots[r][s].first().map(|&z| (r, s, z)))
            .unwrap();
        let said = describe(&game, &seen, rank, suit);
        assert!(said.contains(&zone_phrase(&game, zone)), "{said}");
        assert!(
            said.contains("45 cards face down or in the stock"),
            "{said}"
        );

        let double = deal("double-klondike");
        let doubled = census(&double);
        let copies = doubled.spots.iter().flatten().map(Vec::len).max().unwrap();
        assert!(copies >= 1);
        let total: usize = doubled.spots.iter().flatten().map(Vec::len).sum();
        assert_eq!(total + doubled.hidden, 104);
    }

    #[test]
    fn cells_fit_the_panel_and_stay_in_the_virtual_canvas() {
        for rank in 0..13 {
            for suit in 0..4 {
                let r = cell(rank, suit);
                assert!(r.x >= PANEL.x && r.right() <= PANEL.right());
                assert!(r.y >= PANEL.y && r.bottom() <= PANEL.bottom());
            }
        }
        assert!(PANEL.x >= 0. && PANEL.right() <= 1000. && PANEL.bottom() <= 660.);
    }
}
