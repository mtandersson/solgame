//! The reserves of Flow give runs back, with the mouse and with the keyboard.
use solgame_app::generic_table::{GenericTable, Spot};
use solgame_core::engine::ZoneRole;

#[test]
fn the_keyboard_reaches_the_cards_inside_a_reserve_only_where_runs_leave_it() {
    for (id, depth) in [("flow", 2), ("wave-motion", 0)] {
        let mut table = GenericTable::new(id, 1).unwrap();
        let zone = table.game.spec().first_of(ZoneRole::Reserve).unwrap();
        let index = table.game.zone(zone).len() - 1;
        table.focus = Spot { zone, index };
        table.change_depth(-1);
        table.change_depth(-1);
        assert_eq!(table.focus.index, index - depth, "{id}");
    }
}
