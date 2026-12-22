use super::klondike_profiles::{column, len, round_trip, start};
use super::*;
use solgame_core::engine::{Game as _, ZoneRole};

#[test]
fn yukon_moves_any_face_up_group_without_stock_or_waste() -> io::Result<()> {
    let mut table = start("yukon", 7);
    assert_eq!(table.focus, column(&table, 0, 0));
    assert_eq!(table.game.spec().first_of(ZoneRole::Stock), None);
    assert_eq!(table.game.spec().first_of(ZoneRole::Waste), None);
    let (from, to) = (column(&table, 2, 2), column(&table, 5, 9));
    table.activate(from);
    table.activate(to);
    assert_eq!(table.game.zone(to.zone).len(), 15);
    assert_eq!(table.game.zone(from.zone).len(), 2);
    assert!(table.game.zone(from.zone)[1].face_up);
    assert_eq!(len(&table.game, ZoneRole::Tableau), 52);
    round_trip(&mut table, "yukon")
}

#[test]
fn russian_builds_in_suit_and_its_save_does_not_alias_yukon() -> io::Result<()> {
    let mut table = start("russian", 7);
    // The opposite-colour Yukon transfer fails, while the same-suit group lands.
    let (from, to) = (column(&table, 2, 2), column(&table, 5, 9));
    table.activate(from);
    table.activate(to);
    assert_eq!(table.game.move_count(), 0);
    table.cancel();
    let (from, to) = (column(&table, 2, 5), column(&table, 6, 10));
    table.activate(from);
    table.activate(to);
    assert_eq!(table.game.move_count(), 1);
    assert_eq!(table.game.zone(to.zone).len(), 13);
    let mut wrong_profile = table.save()?;
    wrong_profile.deal.game = solgame_core::engine::GameId::new("yukon");
    assert!(wrong_profile.replay().is_err());
    round_trip(&mut table, "russian")
}
