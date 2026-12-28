//! What the Pyramid board adds to the shared one: covered cards are dimmed, the
//! removed pile is a counted card back and the side piles are captioned.

use crate::{
    appearance::Appearance,
    art::{card_back_themed, centered, rgb},
};
use macroquad::prelude::Rect;
use solgame_app::{generic_board::GenericBoard, pyramid_board};
use solgame_core::engine::{RuleGame, ZoneId, ZoneRole};

pub(crate) const PYRAMID_PILE_NAME_SIZE: f32 = 15.;
pub(crate) const PYRAMID_PILE_COUNT_SIZE: f32 = 17.;

pub(crate) fn pyramid_pile_label_baselines(slot: Rect) -> (f32, f32) {
    (slot.bottom() + 21., slot.bottom() + 41.)
}

fn pile_label(slot: Rect, name: &str, count: usize) {
    let (name_y, count_y) = pyramid_pile_label_baselines(slot);
    let center = slot.center().x;
    let ink = rgb(0xf0f6ee);
    centered(name, center, name_y, PYRAMID_PILE_NAME_SIZE, ink);
    centered(
        &count.to_string(),
        center,
        count_y,
        PYRAMID_PILE_COUNT_SIZE,
        ink,
    );
}

/// Whether this game is drawn as a pyramid with captioned side piles.
pub(crate) fn is_pyramid(game: &RuleGame) -> bool {
    pyramid_board::layout(game.spec()).is_some()
}

/// A pyramid card that another still lies on.
pub(crate) fn covered(game: &RuleGame, zone: ZoneId) -> bool {
    let spec = &game.spec().zones[zone.index()];
    spec.blocked_by
        .iter()
        .any(|&cover| !game.zone(cover).is_empty())
}

/// Captions under the stock and waste, and the removed pile.
pub(crate) fn render_side_piles(game: &RuleGame, board: &GenericBoard, look: Appearance) {
    for (role, name) in [
        (ZoneRole::Stock, "Cards left"),
        (ZoneRole::Waste, "Waste"),
        (ZoneRole::Discard, "Removed"),
    ] {
        let Some(zone) = game.spec().first_of(role) else {
            continue;
        };
        let (Some(slot), count) = (board.slot(zone), game.zone(zone).len()) else {
            continue;
        };
        // An empty waste still says so; the other two vanish with their cards.
        if count == 0 && role != ZoneRole::Waste {
            continue;
        }
        if role == ZoneRole::Discard {
            card_back_themed(slot, look.visual.back);
        }
        pile_label(slot, name, count);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pyramid_pile_labels_have_room_below_each_slot() {
        let stock = pyramid_board::stock_rect();
        let waste = pyramid_board::waste_rect();
        let (name_y, count_y) = pyramid_pile_label_baselines(stock);
        assert_eq!(pyramid_pile_label_baselines(waste), (name_y, count_y));
        assert!(name_y - PYRAMID_PILE_NAME_SIZE > stock.bottom());
        assert!(count_y - PYRAMID_PILE_COUNT_SIZE > name_y);
        assert!(pyramid_board::pyramid_rects().all(|(_, card)| card.left() > waste.right()));
    }
}
