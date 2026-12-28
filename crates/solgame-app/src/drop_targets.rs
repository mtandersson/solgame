//! Only mark destinations the live controller can accept for the held suffix.
use crate::{
    frame,
    held::{self, Held, Source},
};
use macroquad::prelude::*;
use solgame_app::{
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
};
use solgame_core::engine::{Action, Game as _, ZoneId};

pub fn mark(r: Rect) {
    frame(r, BLACK);
    frame(Rect::new(r.x + 3., r.y + 3., r.w - 6., r.h - 6.), YELLOW);
}

/// Four corner brackets mark a possible landing during a drag.
fn landing(r: Rect) {
    if crate::shared_card_paint::surface(
        r,
        solgame_app::card_scene::Surface::Mark(solgame_app::card_scene::Mark::Hint),
    ) {
        return;
    }
    for (x, dx) in [(r.x, 1.), (r.right(), -1.)] {
        for (y, dy) in [(r.y, 1.), (r.bottom(), -1.)] {
            for (width, colour) in [(8., BLACK), (4., YELLOW)] {
                draw_line(x, y, x + dx * 18., y, width, colour);
                draw_line(x, y, x, y + dy * 18., width, colour);
            }
        }
    }
}

/// The piles the shared table accepts the cards from `index` of `from` on.
pub fn shared_targets(active: &GenericTable, from: ZoneId, index: usize) -> Vec<ZoneId> {
    let game = &active.game;
    let Ok(count) = u8::try_from(game.zone(from).len().saturating_sub(index)) else {
        return Vec::new();
    };
    let compound = game.can_lift_compound(from, count.into());
    let alone = active.lifts_alone(Spot { zone: from, index });
    (0..game.spec().zones.len())
        .map(|zone| ZoneId(zone as u16))
        .filter(|&to| {
            if alone {
                let index = index as u16;
                return game.can_apply(Action::ExtractBuried { from, index, to });
            }
            game.can_apply(Action::Move { from, count, to })
                || (compound && game.can_apply(Action::CompoundMove { from, count, to }))
        })
        .collect()
}

/// The same piles with the place where the cards land.
fn shared_landings(
    active: &GenericTable,
    board: &GenericBoard,
    held: &Held,
) -> Vec<(ZoneId, Rect)> {
    let Source::Zone(from, index) = held.source();
    shared_targets(active, from, index)
        .into_iter()
        .filter_map(|zone| {
            // A pile the board only counts has nowhere to be marked.
            let cards = board.card_rects(&active.game, zone);
            let rect = cards.last().copied().or_else(|| board.slot(zone))?;
            Some((zone, rect))
        })
        .collect()
}

/// A pile at `point` that takes the held cards. Finds also those that a press
/// passes by, such as the waste in Golf.
pub fn shared_at(
    active: &GenericTable,
    board: &GenericBoard,
    held: &Held,
    point: Vec2,
) -> Option<ZoneId> {
    let mut landings = shared_landings(active, board, held).into_iter();
    landings.find_map(|(zone, rect)| rect.contains(point).then_some(zone))
}

pub fn shared(active: &GenericTable, board: &GenericBoard) {
    let Some(held) = held::current() else {
        return;
    };
    for (_, rect) in shared_landings(active, board, &held) {
        landing(rect);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shared_targets_follow_the_dragged_suffix_and_occupied_cells() {
        use solgame_core::engine::ZoneRole::{Cell, Tableau};
        let mut active = GenericTable::new("freecell", 5).unwrap();
        let columns = active.game.spec().zones_of(Tableau);
        let cells = active.game.spec().zones_of(Cell);
        assert!(shared_targets(&active, columns[3], 6).contains(&columns[0]));
        assert!(!shared_targets(&active, columns[3], 5).contains(&cells[0]));
        active
            .execute(Action::Move {
                from: columns[3],
                count: 1,
                to: cells[0],
            })
            .unwrap();
        assert!(!shared_targets(&active, columns[3], 5).contains(&cells[0]));
        assert!(shared_targets(&active, cells[0], 0).contains(&columns[0]));
    }
    #[test]
    fn shared_targets_are_the_columns_a_held_run_can_join() {
        let active = GenericTable::new("spider-4suit", 42).unwrap();
        let columns = active
            .game
            .spec()
            .zones_of(solgame_core::engine::ZoneRole::Tableau);
        let targets = shared_targets(&active, columns[1], 5);
        assert!(targets.contains(&columns[3]));
        for &zone in &columns {
            let offered = active.game.can_apply(Action::Move {
                from: columns[1],
                count: 1,
                to: zone,
            });
            assert_eq!(targets.contains(&zone), offered);
        }
    }
    #[test]
    fn no_targets_for_empty_waste() {
        let active = GenericTable::new("klondike-draw1", 5).unwrap();
        let waste = active
            .game
            .spec()
            .first_of(solgame_core::engine::ZoneRole::Waste)
            .unwrap();
        assert!(shared_targets(&active, waste, 0).is_empty());
    }
}
