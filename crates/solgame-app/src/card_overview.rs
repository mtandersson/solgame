//! Optional rank-by-suit overview of the cards that are face up (#497).
//!
//! It only reads the board. A cell counts the visible copies of a card (two or
//! more in multi-deck games) and, when focused, the board outlines them and a
//! line says which piles they are in. Face-down and stock cards appear only as
//! one aggregate count: this never says where an unseen card is, or what it is.
use crate::{
    art::{centered, pip, plate, rgb, words},
    dialog_style,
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
const PANEL_W: f32 = LABEL_W + 13. * CELL_W + 16.;
const PANEL_H: f32 = 140.;
/// Gap kept between the panel and the toolbar or message line, in screen pixels.
const GAP: f32 = 8.;

/// A capped frame for the panel (#578): it keeps its size in a large window,
/// shrinks in a small one, and keeps its own pointer mapping.
fn frame() -> crate::viewport::ModalFrame {
    crate::viewport::ModalFrame::for_window(vec2(PANEL_W, PANEL_H), PANEL_H, Vec2::ZERO)
}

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
    /// The panel sits at the bottom, or at the top when Tab moves it away
    /// from cards it would cover.
    top: bool,
    last_mouse: Option<Vec2>,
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
            if state.card.is_joker() && state.face_up {
                // It has no place in a table of ranks and suits.
            } else if state.face_up {
                let rank = (state.card.rank as usize).saturating_sub(1).min(12);
                let suit = row(state.card.suit);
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

/// The panel, centred across the window and docked just below the toolbar or
/// just above the message line. Both limits come from the board chrome, which
/// scales with the window, so the panel never covers them (kept inside the
/// window in very short ones, where the two docks may then overlap).
fn panel(top: bool, frame: crate::viewport::ModalFrame, client_h: f32) -> Rect {
    let b = frame.bounds();
    let v = crate::viewport::visible();
    let board_scale = client_h / v.h.max(1.);
    let local = |board_y: f32| b.y + (board_y - v.y) * board_scale / frame.scale();
    let gap = GAP / frame.scale();
    let y = if top {
        local(v.y + crate::chrome::HEADER) + gap
    } else {
        local(crate::chrome::message_top()) - PANEL_H - gap
    };
    Rect::new(
        0.,
        y.clamp(b.y, (b.bottom() - PANEL_H).max(b.y)),
        PANEL_W,
        PANEL_H,
    )
}

fn cell(panel: Rect, rank: usize, suit: usize) -> Rect {
    Rect::new(
        panel.x + 8. + LABEL_W + rank as f32 * CELL_W,
        panel.y + 38. + suit as f32 * CELL_H,
        CELL_W,
        CELL_H,
    )
}

/// The line under the grid for the focused cell.
pub fn describe(game: &RuleGame, census: &Census, rank: usize, suit: usize) -> String {
    let card = card_at(rank, suit);
    let zones = &census.spots[rank.min(12)][suit.min(3)];
    let missing = game.spec().left_out.contains(&card.rank);
    let mut places: Vec<String> = Vec::new();
    for &zone in zones {
        let phrase = zone_phrase(game, zone);
        if !places.contains(&phrase) {
            places.push(phrase);
        }
    }
    let said = if missing {
        format!("{}: not in this deck", card_name(card))
    } else if zones.is_empty() {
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

    /// One frame of input while open; true when it should close. A click
    /// outside the panel closes it, so it can never trap the pointer.
    pub fn input(&mut self, clicked: bool) -> bool {
        use KeyCode::*;
        let frame = frame();
        let mouse = frame.cursor();
        let panel = panel(self.top, frame, screen_height());
        if is_key_pressed(Escape) || Self::key_pressed() || (clicked && !panel.contains(mouse)) {
            return true;
        }
        if is_key_pressed(Tab) {
            self.top = !self.top;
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
        // The pointer picks a cell only while it moves, so the arrows still work
        // when it rests over the panel.
        let raw = Vec2::from(mouse_position());
        if self.last_mouse.replace(raw) != Some(raw) {
            for rank in 0..13 {
                for suit in 0..4 {
                    if cell(panel, rank, suit).contains(mouse) {
                        (self.rank, self.suit) = (rank, suit);
                    }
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
        let frame = frame();
        let panel = panel(self.top, frame, screen_height());
        frame.paint(|| self.paint(game, panel));
    }

    fn paint(&self, game: &RuleGame, panel: Rect) {
        let census = census(game);
        dialog_style::panel(panel);
        words(
            "Card overview",
            panel.x + 8.,
            panel.y + 16.,
            15.,
            rgb(palette().ink),
        );
        words(
            "Arrows: pick · Tab: move panel · Esc: close",
            panel.x + 150.,
            panel.y + 16.,
            13.,
            rgb(palette().muted),
        );
        for (index, &suit) in SUITS.iter().enumerate() {
            let y = panel.y + 38. + index as f32 * CELL_H;
            let ink = if matches!(suit, Suit::Hearts | Suit::Diamonds) {
                rgb(dialog_style::red(palette()))
            } else {
                rgb(palette().ink)
            };
            pip(suit, panel.x + 18., y + CELL_H / 2., 6., ink);
            words(
                suit_label(suit),
                panel.x + 26.,
                y + 14.,
                13.,
                rgb(palette().ink),
            );
        }
        for (rank, name) in Rank::ALL.iter().enumerate() {
            centered(
                rank_label(*name),
                cell(panel, rank, 0).center().x,
                panel.y + 34.,
                12.,
                rgb(palette().muted),
            );
        }
        for (rank, rank_spots) in census.spots.iter().enumerate() {
            for (suit, spots) in rank_spots.iter().enumerate() {
                let r = cell(panel, rank, suit);
                let here = spots.len();
                let focused = (rank, suit) == (self.rank, self.suit);
                let fill = if focused {
                    rgb(palette().button)
                } else if here > 0 {
                    rgb(palette().selected)
                } else if game.spec().left_out.contains(&Rank::ALL[rank]) {
                    continue;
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
            panel.x + 8.,
            panel.y + panel.h - 10.,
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
        Rank::Joker => "Joker",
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
    fn panel_and_cells_stay_inside_every_window_shape_and_clear_of_the_chrome() {
        for client in [
            vec2(1000., 685.),
            vec2(667., 457.),
            vec2(500., 343.),
            vec2(2048., 1430.),
            vec2(3440., 1440.),
            vec2(720., 1100.),
            vec2(640., 360.),
        ] {
            let frame = crate::viewport::ModalFrame::at(
                client,
                vec2(PANEL_W, PANEL_H),
                PANEL_H,
                Vec2::ZERO,
            );
            let b = frame.bounds();
            let margin = (client.min_element() / 30.).min(24.) / frame.scale();
            // Screen y of a local y, to compare with the scaled chrome.
            let screen_y = |y: f32| (y - b.y) * frame.scale();
            let board_scale = client.y / crate::viewport::visible().h;
            for top in [false, true] {
                let panel = panel(top, frame, client.y);
                assert!(
                    panel.x >= b.x + margin - 0.01 && panel.right() <= b.right() - margin + 0.01
                );
                assert!(
                    panel.y >= b.y && panel.bottom() <= b.bottom(),
                    "{client:?} {top}"
                );
                if client.y >= 500. {
                    let header = crate::chrome::HEADER * board_scale;
                    let message = crate::chrome::message_top() * board_scale;
                    assert!(
                        screen_y(panel.y) >= header - 0.01,
                        "{client:?} {top}: toolbar"
                    );
                    assert!(
                        screen_y(panel.bottom()) <= message + 0.01,
                        "{client:?} {top}: message"
                    );
                }
                for rank in 0..13 {
                    for suit in 0..4 {
                        let r = cell(panel, rank, suit);
                        assert!(r.x >= panel.x && r.right() <= panel.right());
                        assert!(r.y >= panel.y && r.bottom() <= panel.bottom());
                    }
                }
            }
            if client.y >= 500. {
                // The docks never overlap, so Tab always moves the panel.
                assert!(panel(true, frame, client.y).bottom() <= panel(false, frame, client.y).y);
            }
        }
    }
}
