use solgame_app::{
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    spec_game::SpecGame,
};
use solgame_core::engine::{
    freecell::{SEVEN_BY_FIVE, SEVEN_BY_FOUR},
    save::SaveGame,
    Action, Game as _, ZoneRole,
};

#[test]
fn seven_column_profiles_launch_and_round_trip_a_move() -> std::io::Result<()> {
    for (id, count) in [(SEVEN_BY_FOUR, 4), (SEVEN_BY_FIVE, 5)] {
        assert!(SpecGame::from_id(id).is_some());
        let mut table = GenericTable::new(id, 0)?;
        let game = &table.game;
        assert_eq!(game.deal_id().game.as_str(), id);
        let spec = game.spec();
        let columns = spec.zones_of(ZoneRole::Tableau);
        let cells = spec.zones_of(ZoneRole::Cell);
        let heights: Vec<_> = columns.iter().map(|&z| game.zone(z).len()).collect();
        assert_eq!(heights, [8, 8, 8, 7, 7, 7, 7]);
        assert!(columns
            .iter()
            .all(|&z| game.zone(z).iter().all(|c| c.face_up)));
        assert_eq!(cells.len(), count);
        assert!(cells.iter().all(|&z| game.zone(z).is_empty()));
        assert!(spec.zones_of(ZoneRole::Stock).is_empty());
        assert_eq!(spec.zones_of(ZoneRole::Foundation).len(), 4);
        let from = columns[0];
        let to = cells[count - 1];
        let action = Action::Move { from, to, count: 1 };
        assert!(game.can_apply(action));
        for (left, width) in [(0., 1000.), (-280., 1560.)] {
            solgame_app::board::set_visible_span(left, width);
            let board = GenericBoard::for_game(game);
            for (i, _) in spec.zones.iter().enumerate() {
                let zone = solgame_core::engine::ZoneId(i as u16);
                let slot = board.slot(zone).expect("every pile has a slot");
                assert!(slot.x >= left && slot.right() <= left + width);
                let rect = board.card_rects(game, zone).last().copied().unwrap_or(slot);
                assert_eq!(board.hit(game, rect.center()).unwrap().zone, zone);
            }
        }
        solgame_app::board::set_visible_span(0., 1000.);
        let board = GenericBoard::for_game(game);
        let from_rect = board.card_rects(game, from).last().copied().unwrap();
        let to_rect = board.slot(to).unwrap();
        let hit = board.hit(game, from_rect.center()).unwrap();
        assert_eq!(hit.zone, from);
        assert_eq!(board.hit(game, to_rect.center()).unwrap().zone, to);
        let before = game.clone();
        table.transfer(
            Spot {
                zone: from,
                index: hit.index,
            },
            Spot { zone: to, index: 0 },
        );
        assert_eq!(table.save()?.actions, [action]);
        let moved = table.game.clone();
        assert_eq!(
            SaveGame::decode(&table.save()?.encode().unwrap())
                .unwrap()
                .replay()
                .unwrap(),
            moved
        );
        table.undo();
        assert_eq!(table.game.view(), before.view());
        table.redo();
        assert_eq!(table.game.view(), moved.view());
    }
    Ok(())
}
