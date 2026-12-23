//! Miss Milligan's pocket at the table: closed while the stock lasts, then a
//! place that a whole run goes into and comes out of.
use solgame_app::generic_table::{GenericTable, Spot};
use solgame_core::engine::{Action, Game as _, ZoneId, ZoneRole};

fn end_of(table: &GenericTable, zone: ZoneId) -> Spot {
    let index = table.game.zone(zone).len().saturating_sub(1);
    Spot { zone, index }
}

/// Deal the stock out, and find a run that the pocket and then another column take.
fn with_a_run(seed: u64) -> Option<(GenericTable, Spot, Spot)> {
    let mut table = GenericTable::new("imperial-guards", seed).unwrap();
    while table.game.apply(Action::DealRow).is_ok() {}
    let pocket = table.game.spec().first_of(ZoneRole::Cell).unwrap();
    let columns = table.game.spec().zones_of(ZoneRole::Tableau);
    for &from in &columns {
        let first = table.game.zone(from).len() - 2;
        let run = Spot {
            zone: from,
            index: first,
        };
        for &to in &columns {
            let onto = Action::Move { from, count: 2, to };
            let aside = Action::Move {
                from,
                count: 2,
                to: pocket,
            };
            if table.game.can_apply(onto) && table.game.can_apply(aside) {
                let to = end_of(&table, to);
                return Some((table, run, to));
            }
        }
    }
    None
}

#[test]
fn the_pocket_takes_nothing_while_the_stock_lasts() {
    let mut table = GenericTable::new("miss-milligan", 1).unwrap();
    let pocket = table.game.spec().first_of(ZoneRole::Cell).unwrap();
    let column = table.game.spec().zones_of(ZoneRole::Tableau)[0];
    let (card, empty) = (end_of(&table, column), end_of(&table, pocket));
    table.transfer(card, empty);
    assert!(table.game.zone(pocket).is_empty());
    while table.game.apply(Action::DealRow).is_ok() {}
    table.transfer(end_of(&table, column), empty);
    assert_eq!(table.game.zone(pocket).len(), 1);
}

#[test]
fn any_card_of_the_pocket_picks_up_the_whole_run() {
    let (mut table, run, to) = (0..200).find_map(with_a_run).unwrap();
    let pocket = table.game.spec().first_of(ZoneRole::Cell).unwrap();
    let cards = table.game.zone(run.zone)[run.index..].to_vec();
    table.transfer(run, end_of(&table, pocket));
    assert_eq!(table.game.zone(pocket), cards);
    for index in 0..2 {
        let spot = Spot {
            zone: pocket,
            index,
        };
        assert_eq!(table.lift(spot), Some((pocket, 0)));
    }
    table.transfer(end_of(&table, pocket), to);
    assert!(table.game.zone(pocket).is_empty());
    assert!(table.game.zone(to.zone).ends_with(&cards));
}
