//! Only mark destinations the live controller can accept for the held suffix.
use crate::{
    column_layout, frame,
    held::{self, Source},
    slot, Spot, Table,
};
use macroquad::prelude::*;
use solgame_app::{generic_board::GenericBoard, generic_table::GenericTable};
use solgame_core::engine::{Action, Game as _, ZoneId};
use solgame_core::{Destination, Move};

pub fn mark(r: Rect) {
    frame(r, BLACK);
    frame(Rect::new(r.x + 3., r.y + 3., r.w - 6., r.h - 6.), YELLOW);
}

/// Four corner brackets mark a possible landing during a drag.
fn landing(r: Rect) {
    for (x, dx) in [(r.x, 1.), (r.right(), -1.)] {
        for (y, dy) in [(r.y, 1.), (r.bottom(), -1.)] {
            for (width, colour) in [(8., BLACK), (4., YELLOW)] {
                draw_line(x, y, x + dx * 18., y, width, colour);
                draw_line(x, y, x, y + dy * 18., width, colour);
            }
        }
    }
}

pub fn klondike_targets(table: &Table, source: Source) -> Vec<Spot> {
    let from = match source {
        Source::Column(column, index) => solgame_core::Source::Tableau { column, index },
        Source::Waste => solgame_core::Source::Waste,
        _ => return vec![],
    };
    let game = &table.game;
    let mut targets = Vec::new();
    for i in 0..solgame_app::klondike_game::KlondikeGame::COLUMN_COUNT {
        if game.can_transfer_explicitly(from, Destination::Tableau(i)) {
            targets.push(Spot::Column(i, game.column(i).len().saturating_sub(1)));
        }
    }
    if let Some(Move::Transfer {
        to: Destination::Foundation(s),
        ..
    }) = game.foundation_move(from)
    {
        targets.push(Spot::Base(s));
    }
    targets
}

pub fn klondike(table: &Table) {
    let Some(src) = held::current() else { return };
    for spot in klondike_targets(table, src.source()) {
        let r = match spot {
            Spot::Column(i, _) => column_layout(&table.game, i)
                .last()
                .copied()
                .unwrap_or_else(|| slot(spot)),
            _ => slot(spot),
        };
        landing(r);
    }
}

/// The piles the shared table accepts the cards from `index` of `from` on.
pub fn shared_targets(active: &GenericTable, from: ZoneId, index: usize) -> Vec<ZoneId> {
    let game = &active.game;
    let Ok(count) = u8::try_from(game.zone(from).len().saturating_sub(index)) else {
        return Vec::new();
    };
    let compound = game.can_lift_compound(from, count.into());
    (0..game.spec().zones.len())
        .map(|zone| ZoneId(zone as u16))
        .filter(|&to| {
            game.can_apply(Action::Move { from, count, to })
                || (compound && game.can_apply(Action::CompoundMove { from, count, to }))
        })
        .collect()
}

pub fn shared(active: &GenericTable, board: &GenericBoard) {
    let Some(Source::Zone(from, index)) = held::current().map(|h| h.source()) else {
        return;
    };
    for zone in shared_targets(active, from, index) {
        // A pile the board only counts has nowhere to be marked.
        if let Some(rect) = board
            .card_rects(&active.game, zone)
            .last()
            .copied()
            .or_else(|| board.slot(zone))
        {
            landing(rect);
        }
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
        assert!(klondike_targets(&Table::new(5), Source::Waste).is_empty());
    }
}
