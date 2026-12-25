//! Presses on boards where the stock lies open or a pyramid feeds the waste.
use solgame_app::generic_table::{GenericTable, Spot};
use solgame_core::engine::{Action, Game as _, ZoneId, ZoneRole};

fn top(table: &GenericTable, zone: ZoneId) -> Spot {
    Spot {
        zone,
        index: table.game.zone(zone).len() - 1,
    }
}

#[test]
fn an_open_stock_pairs_with_a_picked_card_and_turns_otherwise() {
    // Where a press lands on the stock, and where the keyboard focus stops.
    press_the_stock(|table, zone| top(table, zone));
    press_the_stock(|table, zone| {
        while table.focus.zone != zone {
            table.change_pile(1);
        }
        table.focus
    });
}

fn press_the_stock(spot: impl Fn(&mut GenericTable, ZoneId) -> Spot) {
    let (mut paired, mut single, mut turned) = (0, 0, 0);
    for seed in 0..40 {
        let mut table = GenericTable::new("double-pyramid", seed).unwrap();
        let stock = table.game.spec().first_of(ZoneRole::Stock).unwrap();
        let waste = table.game.spec().first_of(ZoneRole::Waste).unwrap();
        let king = table.game.can_apply(Action::Remove(stock));
        let partner = table
            .game
            .legal_actions()
            .into_iter()
            .find_map(|action| match action {
                Action::Pair(a, b) if a == stock => Some(b),
                _ => None,
            });
        if let Some(partner) = partner {
            table.activate(top(&table, partner));
            assert!(table.selected.is_some());
        }
        let stop = spot(&mut table, stock);
        table.activate(stop);
        let left = table.game.zone(stock).len();
        assert_eq!(left, 58);
        assert_eq!(
            table.game.zone(waste).len(),
            usize::from(partner.is_none() && !king)
        );
        paired += usize::from(partner.is_some());
        single += usize::from(king);
        turned += usize::from(partner.is_none() && !king);
    }
    assert!(paired > 0 && single > 0 && turned > 0);
}

#[test]
fn one_press_plays_an_uncovered_escalator_card() {
    let mut played = 0;
    for seed in 0..10 {
        let mut table = GenericTable::new("escalator", seed).unwrap();
        for cell in table.game.spec().zones_of(ZoneRole::Pyramid) {
            let playable = table
                .game
                .legal_actions()
                .iter()
                .any(|action| matches!(action, Action::Move { from, .. } if *from == cell));
            table.activate(top(&table, cell));
            assert_eq!(table.game.zone(cell).is_empty(), playable);
            played += usize::from(playable);
        }
    }
    assert!(played > 0);
}
