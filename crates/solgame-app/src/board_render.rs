//! Draws the cards of any shared-engine table from its zones alone: every
//! pile in the board's drawing order, fanned bands, face-down backs, empty
//! outlines, the deal animation, and the selection and keyboard focus frames.
//! Chrome and labels outside the piles stay with the caller.

use crate::{
    art, card_back_themed, empty, face_band, face_themed, focus_frame, paint_dealt, rgb,
    Appearance, DealMotion,
};
use macroquad::prelude::Rect;
use solgame_app::generic_board::GenericBoard;
use solgame_core::engine::{RuleGame, ZoneId};

/// What the caller decides about one drawing of the table.
pub struct Paint<'a> {
    pub look: Appearance,
    pub motion: DealMotion,
    /// Show the keyboard focus frame.
    pub keys: bool,
    /// The focused card (zone and index; the index is ignored on stacked piles).
    pub focus: Option<(ZoneId, usize)>,
    /// The picked-up card, framed whether or not the keyboard is in use.
    pub selected: Option<(ZoneId, usize)>,
    /// Where dealt cards fly from.
    pub deal_from: Rect,
    /// Position of a card in the opening deal; `None` for cards that never fly.
    pub deal_order: &'a dyn Fn(ZoneId, usize) -> Option<usize>,
    pub deal_total: usize,
    /// The outline of an empty pile: `None` draws nothing, `Some(label)` an outline.
    pub empty: &'a dyn Fn(ZoneId) -> Option<Option<&'static str>>,
}

const FOCUS: u32 = 0xa6e7dc;

/// Every pile of the table. Stacked piles show their top card only.
pub fn draw_cards(game: &RuleGame, board: &GenericBoard, paint: &Paint) {
    let total = paint.deal_total;
    for zone in board.draw_order(game) {
        let Some(slot) = board.slot(zone) else {
            continue;
        };
        let cards = game.zone(zone);
        let rects = board.card_rects(game, zone);
        let fanned = board.fanned(game, zone);
        if cards.is_empty() {
            if let Some(label) = (paint.empty)(zone) {
                empty(slot, label);
            }
        }
        let start = if fanned {
            0
        } else {
            cards.len().saturating_sub(1)
        };
        let mut landed = vec![true; cards.len()];
        for (index, (state, &rect)) in cards.iter().zip(&rects).enumerate().skip(start) {
            let ordinal = (paint.deal_order)(zone, index);
            if let Some(ordinal) = ordinal {
                if !paint_dealt(
                    paint.motion,
                    paint.deal_from,
                    (ordinal, total),
                    rect,
                    state.card,
                    state.face_up,
                ) {
                    landed[index] = false;
                    continue;
                }
            }
            let next_landed = ordinal.is_none_or(|o| paint.motion.landed(o + 1, total));
            if !state.face_up {
                card_back_themed(rect, paint.look.back);
            } else if let Some(next) = rects.get(index + 1).filter(|_| fanned && next_landed) {
                face_band(
                    Rect::new(rect.x, rect.y, rect.w, next.y - rect.y),
                    state.card,
                    paint.look.face,
                );
            } else {
                face_themed(rect, state.card, paint.look.face);
            }
        }
        let frames = [
            (paint.selected, true),
            (paint.focus.filter(|_| paint.keys), false),
        ];
        for (spot, selected) in frames {
            let Some((_, index)) = spot.filter(|(z, _)| *z == zone) else {
                continue;
            };
            let at = if fanned {
                index
            } else {
                cards.len().saturating_sub(1)
            };
            if !landed.get(at).copied().unwrap_or(true) {
                continue;
            }
            let rect = if fanned {
                rects.get(index).copied().unwrap_or(slot)
            } else {
                slot
            };
            if selected {
                art::selection_frame(rect);
            } else {
                focus_frame(rect, rgb(FOCUS));
            }
        }
    }
}
