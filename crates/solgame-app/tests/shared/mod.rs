//! What the tests of several games have in common.
use solgame_app::{
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
};
use solgame_core::engine::ZoneId;

/// The top card of a pile, or its empty place, found with the pointer.
pub fn top(table: &GenericTable, board: &GenericBoard, zone: ZoneId) -> Spot {
    let area = board
        .card_rects(&table.game, zone)
        .last()
        .copied()
        .unwrap_or_else(|| board.slot(zone).unwrap());
    let hit = board.hit(&table.game, area.center()).unwrap();
    assert_eq!(hit.zone, zone);
    Spot {
        zone,
        index: hit.index,
    }
}
