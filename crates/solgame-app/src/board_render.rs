//! Draws the cards of any shared-engine table from its zones alone: the stock
//! back, the waste top card and fanned tableau piles, with the deal animation
//! and keyboard focus frame. Chrome, labels and game-specific piles stay with
//! the caller, so a family moves over one piece at a time.

use crate::{
    card_back_themed, empty, face_band, face_themed, focus_frame, paint_dealt, rgb, Appearance,
    DealMotion,
};
use macroquad::prelude::Rect;
use solgame_app::generic_board::GenericBoard;
use solgame_core::engine::{RuleGame, ZoneId, ZoneRole};

/// What the caller decides about one drawing of the table.
pub struct Paint<'a> {
    pub look: Appearance,
    pub motion: DealMotion,
    /// Show the keyboard focus frame.
    pub keys: bool,
    /// The focused pile, if any.
    pub focus: Option<ZoneId>,
    /// Where dealt cards fly from.
    pub deal_from: Rect,
    /// Position of a card in the opening deal, and the deal's length.
    pub deal_order: &'a dyn Fn(ZoneId, usize) -> usize,
    pub deal_total: usize,
}

const FOCUS: u32 = 0xa6e7dc;

/// Stock, waste top and tableau piles, in the order the legacy renderers drew them.
pub fn draw_cards(game: &RuleGame, board: &GenericBoard, paint: &Paint) {
    let spec = game.spec();
    let total = paint.deal_total;
    if let Some(stock) = spec.first_of(ZoneRole::Stock) {
        let slot = board.slot(stock).expect("stock has a slot");
        if game.zone(stock).is_empty() {
            empty(slot, Some("Empty"));
        } else {
            card_back_themed(slot, paint.look.back);
        }
        if paint.keys && paint.focus == Some(stock) {
            focus_frame(slot, rgb(FOCUS));
        }
    }
    if let Some(waste) = spec.first_of(ZoneRole::Waste) {
        let slot = board.slot(waste).expect("waste has a slot");
        if let Some(top) = game.zone(waste).last() {
            let ordinal = (paint.deal_order)(waste, game.zone(waste).len() - 1);
            if paint_dealt(
                paint.motion,
                paint.deal_from,
                (ordinal, total),
                slot,
                top.card,
                true,
            ) {
                face_themed(slot, top.card, paint.look.face);
            }
        }
    }
    for column in spec.zones_of(ZoneRole::Tableau) {
        let cards = game.zone(column);
        let rects = board.card_rects(game, column);
        if rects.is_empty() {
            let placeholder = board.slot(column).expect("tableau pile has a slot");
            empty(placeholder, None);
            if paint.keys && paint.focus == Some(column) {
                focus_frame(placeholder, rgb(FOCUS));
            }
        }
        for (index, (state, &rect)) in cards.iter().zip(&rects).enumerate() {
            let card = state.card;
            let ordinal = (paint.deal_order)(column, index);
            if !paint_dealt(
                paint.motion,
                paint.deal_from,
                (ordinal, total),
                rect,
                card,
                true,
            ) {
                continue;
            }
            if let Some(next) = rects
                .get(index + 1)
                .filter(|_| paint.motion.landed(ordinal + 1, total))
            {
                face_band(
                    Rect::new(rect.x, rect.y, rect.w, next.y - rect.y),
                    card,
                    paint.look.face,
                );
            } else {
                face_themed(rect, card, paint.look.face);
            }
            if index + 1 == cards.len() && paint.keys && paint.focus == Some(column) {
                focus_frame(rect, rgb(FOCUS));
            }
        }
    }
}
