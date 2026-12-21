use solgame_app::{
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    spec_game::SpecGame,
};
use solgame_core::engine::{
    canfield::{ACME, CHAMELEON},
    save::SaveGame,
    Action, Game as _, ZoneId, ZoneRole,
};

#[test]
fn shared_canfield_recipes_have_distinct_deals_and_stock() -> std::io::Result<()> {
    for (id, reserve_len, tops, stock_len, first) in [
        (ACME, 13, &[25, 2, 21, 27][..], 31, 16),
        (CHAMELEON, 12, &[39, 25, 2][..], 36, 21),
    ] {
        let mut table = GenericTable::new(id, 0)?;
        let spec = table.game.spec();
        let columns = spec.zones_of(ZoneRole::Tableau);
        let homes = spec.zones_of(ZoneRole::Foundation);
        let reserve = spec.first_of(ZoneRole::Reserve).unwrap();
        let stock = spec.first_of(ZoneRole::Stock).unwrap();
        let waste = spec.first_of(ZoneRole::Waste).unwrap();
        assert!(SpecGame::from_id(id).is_some());
        assert_eq!(table.game.deal_id().game.as_str(), id);
        assert_eq!(
            columns
                .iter()
                .map(|&z| table.game.zone(z)[0].instance.0)
                .collect::<Vec<_>>(),
            tops
        );
        let before_homes: Vec<_> = homes
            .iter()
            .flat_map(|&z| table.game.zone(z).iter().map(|c| c.instance.0))
            .collect();
        assert_eq!(
            before_homes,
            if id == ACME {
                vec![0, 13, 26, 39]
            } else {
                vec![45]
            }
        );
        assert_eq!(table.game.zone(reserve).len(), reserve_len);
        assert!(table.game.zone(reserve)[..reserve_len - 1]
            .iter()
            .all(|c| !c.face_up));
        assert!(table.game.zone(reserve).last().unwrap().face_up);
        assert_eq!(table.game.zone(stock).len(), stock_len);
        assert!(table.game.zone(waste).is_empty());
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
        table.draw();
        assert_eq!(table.game.zone(waste).last().unwrap().instance.0, first);
        for _ in 1..stock_len {
            table.draw();
        }
        assert!(table.game.zone(stock).is_empty());
        if id == ACME {
            table.draw();
            assert_eq!(table.game.zone(stock).len(), stock_len);
            assert!(table.game.zone(waste).is_empty());
            for _ in 0..stock_len {
                table.draw();
            }
        }
        assert!(!table.game.can_apply(Action::Draw));
        assert!(!table.game.can_apply(Action::Redeal));
    }
    Ok(())
}

#[test]
fn shared_reserve_refill_is_atomic_across_both_recipes() -> std::io::Result<()> {
    for (id, seed, a, b, refill, next) in [(ACME, 10, 2, 1, 4, 36), (CHAMELEON, 6, 0, 1, 20, 46)] {
        let mut table = GenericTable::new(id, seed)?;
        let cols = table.game.spec().zones_of(ZoneRole::Tableau);
        let reserve = table.game.spec().first_of(ZoneRole::Reserve).unwrap();
        let before = table.game.clone();
        table.transfer(
            Spot {
                zone: cols[a],
                index: 0,
            },
            Spot {
                zone: cols[b],
                index: 0,
            },
        );
        assert_eq!(table.game.move_count(), 1);
        assert_eq!(table.game.zone(cols[a])[0].instance.0, refill);
        let revealed = table.game.zone(reserve).last().unwrap();
        assert_eq!(revealed.instance.0, next);
        assert!(revealed.face_up);
        let after = table.game.clone();
        assert_eq!(
            SaveGame::decode(&table.save()?.encode().unwrap())
                .unwrap()
                .replay()
                .unwrap(),
            after
        );
        table.undo();
        assert_eq!(table.game.view(), before.view());
        table.redo();
        assert_eq!(table.game.view(), after.view());
    }
    Ok(())
}
