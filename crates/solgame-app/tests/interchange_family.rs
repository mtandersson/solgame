use solgame_app::{
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    spec_game::SpecGame,
};
use solgame_core::engine::{
    forty_thieves::{ALTERNATIONS, BREAKWATER, INTERCHANGE},
    save::SaveGame,
    Action, Game as _, ZoneId, ZoneRole,
};

fn mv(from: ZoneId, to: ZoneId, count: u8) -> Action {
    Action::Move { from, to, count }
}

#[test]
fn shared_opening_and_seeded_links_distinguish_the_three_variants() -> std::io::Result<()> {
    for (id, legal) in [
        (INTERCHANGE, [true, false, false]),
        (BREAKWATER, [true, true, true]),
        (ALTERNATIONS, [false, false, true]),
    ] {
        let mut table = GenericTable::new(id, 0)?;
        assert!(SpecGame::from_id(id).is_some());
        assert_eq!(table.game.deal_id().game.as_str(), id);
        let spec = table.game.spec();
        let cols = spec.zones_of(ZoneRole::Tableau);
        let stock = spec.first_of(ZoneRole::Stock).unwrap();
        let waste = spec.first_of(ZoneRole::Waste).unwrap();
        assert_eq!(cols.len(), 7);
        assert_eq!(spec.zones_of(ZoneRole::Foundation).len(), 8);
        for &z in &cols {
            let cards = table.game.zone(z);
            assert_eq!(cards.len(), 7);
            assert!(cards
                .iter()
                .enumerate()
                .all(|(i, c)| c.face_up == (i % 2 == 0)));
        }
        assert_eq!(table.game.zone(stock).len(), 55);
        assert!(table.game.zone(stock).iter().all(|c| !c.face_up));
        assert!(table.game.zone(waste).is_empty());
        for (i, (a, b)) in [(2, 1), (0, 2), (0, 3)].into_iter().enumerate() {
            assert_eq!(
                table.game.can_apply(mv(cols[a], cols[b], 1)),
                legal[i],
                "{id} {a}->{b}"
            );
        }
        for (left, width) in [(0., 1000.), (-280., 1560.)] {
            solgame_app::board::set_visible_span(left, width);
            let board = GenericBoard::for_game(&table.game);
            for (i, _) in spec.zones.iter().enumerate() {
                let z = ZoneId(i as u16);
                let slot = board.slot(z).unwrap();
                assert!(slot.x >= left && slot.right() <= left + width);
                let rect = board
                    .card_rects(&table.game, z)
                    .last()
                    .copied()
                    .unwrap_or(slot);
                assert_eq!(board.hit(&table.game, rect.center()).unwrap().zone, z);
            }
        }
        solgame_app::board::set_visible_span(0., 1000.);
        let (a, b) = if id == ALTERNATIONS { (0, 3) } else { (2, 1) };
        let before = table.game.clone();
        let board = GenericBoard::for_game(&table.game);
        let position = |z| {
            let card = board.card_rects(&table.game, z).last().copied().unwrap();
            let hit = board.hit(&table.game, card.center()).unwrap();
            Spot {
                zone: hit.zone,
                index: hit.index,
            }
        };
        table.transfer(position(cols[a]), position(cols[b]));
        assert_eq!(table.game.move_count(), 1);
        assert!(table.game.zone(cols[a])[5].face_up && !before.zone(cols[a])[5].face_up);
        table.undo();
        assert_eq!(table.game.view(), before.view());
        table.redo();
        assert!(table.game.zone(cols[a])[5].face_up);
        for _ in 0..55 {
            table.draw();
        }
        assert!(table.game.zone(stock).is_empty());
        assert_eq!(table.game.zone(waste).len(), 55);
        assert!(!table.game.can_apply(Action::Redeal));
        assert_eq!(
            SaveGame::decode(&table.save()?.encode().unwrap())
                .unwrap()
                .replay()
                .unwrap(),
            table.game
        );
    }
    Ok(())
}

#[test]
fn interchange_two_card_suited_run_reveals_its_original_predecessor() -> std::io::Result<()> {
    let mut table = GenericTable::new(INTERCHANGE, 0)?;
    let cols = table.game.spec().zones_of(ZoneRole::Tableau);
    table.execute(mv(cols[6], cols[2], 1)).unwrap();
    let before = table.game.clone();
    assert!(!before.zone(cols[2])[5].face_up);
    table.execute(mv(cols[2], cols[1], 2)).unwrap();
    assert_eq!(
        table.game.zone(cols[2]).last().unwrap().instance,
        before.zone(cols[2])[5].instance
    );
    assert!(table.game.zone(cols[2]).last().unwrap().face_up);
    table.undo();
    assert_eq!(table.game.view(), before.view());
    Ok(())
}
