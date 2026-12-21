use solgame_app::{
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    spec_game::SpecGame,
};
use solgame_core::engine::{
    nestor::{DOUBLETS, PATIENT_PAIRS, VERTICAL},
    save::SaveGame,
    Action, Game as _, ZoneId, ZoneRole,
};

#[test]
fn shared_pair_profiles_cover_each_rule_and_pile() -> std::io::Result<()> {
    for (id, heights, open, reserves, supply) in [
        (VERTICAL, &[6, 6, 6, 7, 6, 6, 6][..], 7, 9, 0),
        (PATIENT_PAIRS, &[4; 13][..], 4, 0, 0),
        (DOUBLETS, &[4; 12][..], 1, 0, 4),
    ] {
        let mut table = GenericTable::new(id, 0)?;
        assert!(SpecGame::from_id(id).is_some());
        let spec = table.game.spec();
        let columns = spec.zones_of(ZoneRole::Tableau);
        let reserve = spec.zones_of(ZoneRole::Reserve);
        assert_eq!(columns.len(), heights.len());
        assert_eq!(reserve.len(), reserves);
        assert!(reserve
            .iter()
            .all(|&z| table.game.zone(z).len() == 1 && table.game.zone(z)[0].face_up));
        let stock = spec.first_of(ZoneRole::Stock);
        assert_eq!(stock.map_or(0, |z| table.game.zone(z).len()), supply);
        if let Some(z) = stock {
            assert!(table.game.zone(z).iter().all(|c| !c.face_up));
            assert!(!table.game.can_apply(Action::Pair(z, columns[0])));
        }
        assert!(!table.game.can_apply(Action::Draw));
        for (&z, &len) in columns.iter().zip(heights) {
            let cards = table.game.zone(z);
            assert_eq!(cards.len(), len);
            assert!(cards
                .iter()
                .enumerate()
                .all(|(i, c)| c.face_up == (i >= len.saturating_sub(open))));
        }
        for (left, width) in [(0., 1000.), (-280., 1560.)] {
            solgame_app::board::set_visible_span(left, width);
            let board = GenericBoard::for_game(&table.game);
            for (i, zone) in spec.zones.iter().enumerate() {
                let z = ZoneId(i as u16);
                let slot = board.slot(z).expect("all piles have a slot");
                assert!(slot.x >= left && slot.right() <= left + width, "{id} {z:?}");
                let rect = board
                    .card_rects(&table.game, z)
                    .last()
                    .copied()
                    .unwrap_or(slot);
                // The discard and automatic supply are display piles, not
                // pair targets; only verify input on playable piles.
                if matches!(zone.role, ZoneRole::Reserve | ZoneRole::Tableau) {
                    assert_eq!(
                        board.hit(&table.game, rect.center()).map(|hit| hit.zone),
                        Some(z),
                        "{id} {z:?}"
                    );
                }
            }
            assert!(columns
                .windows(2)
                .all(|p| board.slot(p[0]).unwrap().right() <= board.slot(p[1]).unwrap().x));
        }
        solgame_app::board::set_visible_span(0., 1000.);
        let Action::Pair(a,b)=table.game.legal_actions().into_iter()
            .find(|act| matches!(act, Action::Pair(a,b) if reserve.is_empty() || reserve.contains(a) || reserve.contains(b)))
            .expect("seed has a suitable top pair") else { unreachable!() };
        let before = table.game.clone();
        let spot = |zone| Spot {
            zone,
            index: before.zone(zone).len() - 1,
        };
        table.transfer(spot(a), spot(b));
        assert_eq!(table.save()?.actions, [Action::Pair(a, b)]);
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
    }
    Ok(())
}

#[test]
fn doublets_refills_atomically_without_exposing_the_next_supply_card() -> std::io::Result<()> {
    let mut table = GenericTable::new(DOUBLETS, 0)?;
    let columns = table.game.spec().zones_of(ZoneRole::Tableau);
    let stock = table.game.spec().first_of(ZoneRole::Stock).unwrap();
    for (a, b) in [(1, 10), (1, 2), (1, 6)] {
        let source = columns[a];
        let old = table.game.zone(source).len();
        assert!(table.game.zone(source).last().unwrap().face_up);
        table.execute(Action::Pair(source, columns[b])).unwrap();
        assert_eq!(table.game.zone(source).len(), old - 1);
        assert!(table.game.zone(source).last().unwrap().face_up);
    }
    let before = table.game.clone();
    let next = *before.zone(stock).last().unwrap();
    table.execute(Action::Pair(columns[0], columns[1])).unwrap();
    assert_eq!(table.game.zone(columns[1]).len(), 1);
    assert_eq!(table.game.zone(columns[1])[0].instance, next.instance);
    assert!(table.game.zone(columns[1])[0].face_up);
    assert_eq!(table.game.zone(stock).len(), 3);
    assert!(table.game.zone(stock).iter().all(|c| !c.face_up));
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
    Ok(())
}
