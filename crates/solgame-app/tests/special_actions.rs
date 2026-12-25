//! Actions that only some games have, as the table shows and plays them: filling a
//! grid, dealing fans again, and pressing cards that leave in pairs or groups.
mod shared;

use shared::top;
use solgame_app::{
    generic_board::GenericBoard,
    generic_table::GenericTable,
    stock_display::StockDisplay::{self, Cards, Exhausted, Ready, Waiting},
};
use solgame_core::engine::{assist, Action, Game as _, ZoneId, ZoneRole};

fn table(id: &str, seed: u64) -> GenericTable {
    GenericTable::new(id, seed).unwrap()
}

fn press(table: &mut GenericTable, zone: ZoneId) {
    let board = GenericBoard::for_game(&table.game);
    table.activate(top(table, &board, zone));
}

fn place(table: &GenericTable, role: ZoneRole) -> ZoneId {
    table.game.spec().first_of(role).unwrap()
}

/// Two places whose cards do or do not make a pair.
fn two(table: &GenericTable, pair: bool) -> (ZoneId, ZoneId) {
    let grid = table.game.spec().zones_of(ZoneRole::Tableau);
    let alone = |zone| table.game.can_apply(Action::Remove(zone));
    grid.iter()
        .flat_map(|&a| grid.iter().map(move |&b| (a, b)))
        .find(|&(a, b)| {
            a < b && !alone(a) && !alone(b) && table.game.can_apply(Action::Pair(a, b)) == pair
        })
        .unwrap()
}

/// The move that Auto plays because the fans will not be dealt again.
fn safe(table: &GenericTable) -> Option<Action> {
    assist::final_fan_home_action(&table.game)
}

/// Play any move that is not from the stock.
fn play(table: &mut GenericTable) {
    let actions = table.game.legal_actions();
    let played = |action: &&Action| matches!(action, Action::Move { .. } | Action::Pair(..));
    let action = *actions.iter().find(played).unwrap();
    table.execute(action).unwrap();
}

#[test]
fn the_stock_of_a_grid_fills_its_gaps() {
    let mut table = table("monte-carlo", 1);
    assert!(StockDisplay::shows_fill_shortcut(&table.game));
    table.draw();
    assert_eq!(table.message, "Nothing to fill.");
    assert_eq!(table.game.move_count(), 0);
    play(&mut table);
    let stock = place(&table, ZoneRole::Stock);
    press(&mut table, stock);
    assert_eq!(table.game.zone(stock).len(), 25);
    assert_eq!(StockDisplay::for_game(&table.game), Some(Cards));
    while !table.game.zone(stock).is_empty() {
        play(&mut table);
        table.draw();
    }
    assert_eq!(
        StockDisplay::for_game(&table.game),
        Some(Waiting("No fill"))
    );
    play(&mut table);
    let fill = Some(Ready("Fill (D)"));
    assert_eq!(StockDisplay::for_game(&table.game), fill);
}

#[test]
fn fans_are_dealt_again_as_often_as_the_game_allows() {
    let mut cruel = table("cruel", 3);
    let label = |table: &GenericTable| StockDisplay::for_game(&table.game);
    assert_eq!(label(&cruel), Some(Waiting("No change")));
    cruel.draw();
    assert_eq!(cruel.message, "Redeal would leave the fans unchanged.");
    play(&mut cruel);
    assert_eq!(label(&cruel), Some(Ready("Redeal (D)")));

    let mut trefoil = table("trefoil", 3);
    for used in 1..=2 {
        assert_eq!(label(&trefoil), Some(Ready("Redeal (D)")));
        assert_eq!(safe(&trefoil), None);
        trefoil.draw();
        assert_eq!(trefoil.game.redeals_used(), used);
    }
    assert_eq!(label(&trefoil), Some(Exhausted("No redeals")));
    trefoil.draw();
    assert_eq!(trefoil.message, "No redeals left.");
    assert_eq!(trefoil.game.redeals_used(), 2);
    assert!(safe(&trefoil).is_some());
}

#[test]
fn pairs_leave_when_both_cards_are_pressed() {
    let mut table = table("thirteens", 4);
    let (first, wrong) = two(&table, false);
    press(&mut table, first);
    press(&mut table, wrong);
    assert_eq!(
        table.message,
        "Those cards do not make a pair. Choose another card or press Esc."
    );
    press(&mut table, first);
    assert!(table.selected.is_none());
    assert_eq!(table.game.move_count(), 0);
    let (first, second) = two(&table, true);
    press(&mut table, first);
    press(&mut table, second);
    assert_eq!(table.save().unwrap().actions, [Action::Pair(first, second)]);
    // A King leaves as soon as it is pressed.
    let grid = table.game.spec().zones_of(ZoneRole::Tableau);
    let king = grid
        .into_iter()
        .find(|&zone| table.game.can_apply(Action::Remove(zone)));
    press(&mut table, king.unwrap());
    assert_eq!(table.message, "Single card removed.");
}

#[test]
fn a_group_leaves_when_the_discard_pile_is_pressed() {
    let mut table = table("fifteens", 3);
    let discard = place(&table, ZoneRole::Discard);
    let actions = table.game.legal_actions();
    let group = actions.iter().find_map(|action| match action {
        Action::RemoveGroup(group) if group.as_slice().len() > 2 => Some(group.as_slice().to_vec()),
        _ => None,
    });
    let group = group.unwrap();
    press(&mut table, group[0]);
    press(&mut table, discard);
    let refused = "That group is not legal. Change the selection or press Esc.";
    assert_eq!(table.message, refused);
    // The second press lets go of the card.
    press(&mut table, group[0]);
    assert!(table.group_selection().is_empty());
    for &zone in &group {
        press(&mut table, zone);
    }
    assert!(table.group_ready());
    press(&mut table, discard);
    assert_eq!(table.game.zone(discard).len(), group.len());
    assert_eq!(table.message, "Group removed.");
}
