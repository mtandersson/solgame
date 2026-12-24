//! Memory games (#885) as the player sees them.

use solgame_app::generic_board::GenericBoard;
use solgame_app::generic_table::{GenericTable, Spot};
use solgame_core::engine::{Game as _, ZoneId, ZoneRole};

fn press(table: &mut GenericTable, zone: u16) {
    table.activate(Spot {
        zone: ZoneId(zone),
        index: 0,
    });
}

/// Two cards that go together and one that goes with neither.
fn trio(table: &GenericTable) -> (u16, u16, u16) {
    let game = &table.game;
    let card = |zone: u16| game.zone(ZoneId(zone))[0].card;
    let partner = |zone: &u16| game.is_pair(card(0), card(*zone));
    let pair = (1..52).find(partner).unwrap();
    let other = (1..52).find(|zone| !partner(zone)).unwrap();
    (0, pair, other)
}

#[test]
fn turning_cards_is_told_and_cannot_be_undone() {
    let mut table = GenericTable::new("concentration", 4).unwrap();
    let (first, pair, other) = trio(&table);
    press(&mut table, first);
    assert!(table.announcement().starts_with("Turned up "));
    assert!(table.announcement().ends_with("row 1, card 1, face up"));
    press(&mut table, first);
    assert_eq!(table.game.move_count(), 1);
    assert!(table.message.contains("already open"));
    assert!(!table.announcement().starts_with("Turned up"));
    let spot = |zone| Spot {
        zone: ZoneId(zone),
        index: 0,
    };
    let message = table.message;
    table.transfer(spot(other), spot(pair));
    assert_eq!((table.game.move_count(), table.message), (1, message));
    press(&mut table, other);
    assert!(table.announcement().starts_with("Not a pair: "));
    let before = table.game.clone();
    table.undo();
    assert!(table.game == before);
    assert!(table.message.contains("No undo"));
    assert!(!table.announcement().starts_with("Not a pair"));
    press(&mut table, pair);
    press(&mut table, first);
    assert!(table.announcement().starts_with("A pair: "));
    assert_eq!(table.game.cards_home(), 2);
    let spot = Spot {
        zone: ZoneId(first),
        index: 0,
    };
    assert!(!table.needs_drag(spot));
}

#[test]
fn every_card_has_its_own_place_on_the_table() {
    for id in [
        "concentration",
        "concentration-any-colour",
        "zebra",
        "double-concentration",
        "little-concentration",
    ] {
        let table = GenericTable::new(id, 1).unwrap();
        let game = &table.game;
        let board = GenericBoard::new(game, GenericBoard::layout_for_game(game));
        let zones = game.spec().zones_of(ZoneRole::Tableau);
        let slots: Vec<_> = zones.iter().map(|&z| board.slot(z).unwrap()).collect();
        for (i, a) in slots.iter().enumerate() {
            assert!(a.x >= 0. && a.right() <= 1000. && a.y >= 76., "{id}: {a:?}");
            assert!(a.bottom() <= solgame_app::board::TABLEAU_BOTTOM, "{id}");
            assert!(slots[i + 1..].iter().all(|b| !a.overlaps(b)), "{id}");
        }
    }
}
