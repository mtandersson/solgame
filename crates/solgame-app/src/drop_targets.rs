//! Only mark destinations the live controller can accept for the held suffix.
use crate::{
    column_layout, frame,
    held::{self, Source},
    slot, FreeTable, SpiderTable, Spot, Table, Zone,
};
use macroquad::prelude::*;
use solgame_core::engine::ZoneRole;
use solgame_core::freecell::{Move as FreeMove, Pile};
use solgame_core::{Destination, Move, Suit};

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

pub fn free_targets(table: &FreeTable, source: Source) -> Vec<Zone> {
    let game = &table.game;
    let (from, count) = match source {
        Source::Column(i, index) => (
            Pile::Column(i),
            game.columns()
                .get(i)
                .map_or(0, |p| p.len().saturating_sub(index)),
        ),
        Source::Cell(i) => (Pile::Cell(i), 1),
        _ => return vec![],
    };
    (0..game.columns().len())
        .map(|i| (Pile::Column(i), Zone::Column(i)))
        .chain((0..game.cells().len()).map(|i| (Pile::Cell(i), Zone::Cell(i))))
        .chain(Suit::ALL.map(|s| (Pile::Foundation(s), Zone::Foundation(s))))
        .filter_map(|(to, z)| game.can_apply(FreeMove { from, to, count }).then_some(z))
        .collect()
}
pub fn free(table: &FreeTable) {
    let Some(src) = held::current() else { return };
    let layout = table.layout();
    for zone in free_targets(table, src.source()) {
        let top = match zone {
            Zone::Column(i) => layout.column(&table.game, i).last().copied(),
            _ => None,
        };
        if let Some(rect) = top.or_else(|| layout.slot(zone)) {
            landing(rect);
        }
    }
}
pub fn spider(table: &SpiderTable) {
    let Some(Source::Zone(zone, index)) = held::current().map(|h| h.source()) else {
        return;
    };
    let tableau = table.game.rules().spec().zones_of(ZoneRole::Tableau);
    let Some(from) = tableau.iter().position(|&z| z == zone) else {
        return;
    };
    let layout = table.layout();
    for to in spider_targets(table, from, index) {
        if let Some(rect) = layout
            .column(&table.game, to)
            .last()
            .copied()
            .or_else(|| layout.slot(Zone::Column(to)))
        {
            landing(rect);
        }
    }
}
pub fn spider_targets(
    table: &SpiderTable,
    from: usize,
    index: usize,
) -> impl Iterator<Item = usize> + '_ {
    let compound = table.game.can_lift_compound(from, index);
    (0..table.game.columns().len()).filter(move |&to| {
        table.game.can_transfer(from, index, to)
            || (compound && table.game.can_compound_transfer(from, index, to))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn targets_follow_the_dragged_suffix_and_occupied_cells() {
        let mut t = FreeTable::new(5);
        let src = Source::Column(3, 6);
        assert!(free_targets(&t, src).contains(&Zone::Column(0)));
        assert!(!free_targets(&t, Source::Column(3, 5)).contains(&Zone::Cell(0)));
        t.transfer(
            crate::FreeSpot(Zone::Column(3), 6),
            crate::FreeSpot(Zone::Cell(0), 0),
        );
        assert!(!free_targets(&t, Source::Column(3, 5)).contains(&Zone::Cell(0)));
        assert!(free_targets(&t, Source::Cell(0)).contains(&Zone::Column(0)));
    }
    #[test]
    fn no_targets_for_empty_waste() {
        assert!(klondike_targets(&Table::new(5), Source::Waste).is_empty());
    }
}
