use solgame_app::{generic_board::GenericBoard, generic_table::GenericTable, history::History};
use solgame_core::engine::{
    fan::{BEAR_RIVER, LA_BELLE_LUCIE, SCOTCH_PATIENCE, SUPER_FLOWER_GARDEN},
    save::SaveGame,
    Action, Game as _, ZoneId, ZoneRole,
};

fn move_one(from: ZoneId, to: ZoneId) -> Action {
    Action::Move { from, count: 1, to }
}

#[test]
fn shared_fan_profiles_open_their_own_table_and_expose_every_pile() -> std::io::Result<()> {
    for id in [
        LA_BELLE_LUCIE,
        SCOTCH_PATIENCE,
        SUPER_FLOWER_GARDEN,
        BEAR_RIVER,
    ] {
        let table = GenericTable::new(id, 0)?;
        let game = &table.game;
        let spec = game.spec();
        let fans = spec.zones_of(ZoneRole::Tableau);
        let homes = spec.zones_of(ZoneRole::Foundation);
        assert_eq!(game.deal_id().game.as_str(), id);
        assert_eq!(fans.len(), 18);
        let heights: Vec<_> = fans.iter().map(|&fan| game.zone(fan).len()).collect();
        let expected = if id == BEAR_RIVER {
            [vec![3; 15], vec![2; 3]].concat()
        } else {
            [vec![3; 17], vec![1]].concat()
        };
        assert_eq!(heights, expected);
        assert_eq!(homes.len(), 4);
        assert_eq!(
            homes
                .iter()
                .map(|&home| game.zone(home).len())
                .sum::<usize>(),
            usize::from(id == BEAR_RIVER)
        );
        assert_eq!(
            spec.manual_redeal_limit(),
            matches!(id, LA_BELLE_LUCIE | SUPER_FLOWER_GARDEN).then_some(2)
        );
        let board = GenericBoard::for_game(game);
        for &zone in fans.iter().chain(&homes) {
            assert!(game.zone(zone).iter().all(|card| card.face_up));
            let hit_rect = board
                .card_rects(game, zone)
                .last()
                .copied()
                .unwrap_or_else(|| board.slot(zone).expect("desktop pile has a slot"));
            assert_eq!(
                board.hit(game, hit_rect.center()).map(|hit| hit.zone),
                Some(zone)
            );
        }
    }
    Ok(())
}

#[test]
fn full_deck_fans_distinguish_suited_and_rank_only_moves() -> std::io::Result<()> {
    // All four variants share the engine but their links must not collapse into aliases.
    let mut witnesses = [false; 3];
    for seed in 0..64 {
        for (index, id) in [LA_BELLE_LUCIE, SCOTCH_PATIENCE, SUPER_FLOWER_GARDEN]
            .into_iter()
            .enumerate()
        {
            let table = GenericTable::new(id, seed)?;
            let game = &table.game;
            let fans = game.spec().zones_of(ZoneRole::Tableau);
            for &from in &fans {
                for &to in &fans {
                    if from == to {
                        continue;
                    }
                    let card = game.zone(from).last().unwrap().card;
                    let top = game.zone(to).last().unwrap().card;
                    let descends = card.rank.value() + 1 == top.rank.value();
                    let suited = card.suit == top.suit;
                    assert_eq!(
                        game.can_apply(move_one(from, to)),
                        descends && (index != 0 || suited),
                        "{id} seed {seed}: {from:?} to {to:?}"
                    );
                    witnesses[index] |= descends && !suited;
                }
            }
        }
    }
    assert!(witnesses.into_iter().all(|witness| witness));
    Ok(())
}

#[test]
fn bear_river_checks_shared_rank_and_destination_capacity_then_replays() -> std::io::Result<()> {
    for seed in 0..32 {
        let mut table = GenericTable::new(BEAR_RIVER, seed)?;
        let game = &table.game;
        let fans = game.spec().zones_of(ZoneRole::Tableau);
        let homes = game.spec().zones_of(ZoneRole::Foundation);
        let anchor = homes
            .iter()
            .find_map(|&home| game.zone(home).first())
            .expect("dealt foundation base")
            .card;
        for &from in &fans {
            let card = game.zone(from).last().unwrap().card;
            for &to in &homes {
                let spec = &game.spec().zones[to.index()];
                let expected = spec.fixed_suit == Some(card.suit)
                    && if game.zone(to).is_empty() {
                        card.rank == anchor.rank
                    } else {
                        card.rank.value() == anchor.rank.value() % 13 + 1
                    };
                assert_eq!(game.can_apply(move_one(from, to)), expected);
            }
            for &to in &fans {
                let pile = game.zone(to);
                let top = pile.last().unwrap().card;
                let expected = from != to
                    && pile.len() < 3
                    && card.suit == top.suit
                    && matches!(card.rank.value().abs_diff(top.rank.value()), 1 | 12);
                assert_eq!(game.can_apply(move_one(from, to)), expected);
            }
        }
        let Some(Action::Move { from, to, .. }) = game.legal_actions().into_iter().next() else {
            continue;
        };
        let board = GenericBoard::for_game(game);
        let top = |zone| {
            let index = game.zone(zone).len().saturating_sub(1);
            let area = board
                .card_rects(game, zone)
                .get(index)
                .copied()
                .unwrap_or_else(|| board.slot(zone).unwrap());
            let hit = board.hit(game, area.center()).unwrap();
            assert_eq!(hit.zone, zone);
            solgame_app::generic_table::Spot {
                zone,
                index: hit.index,
            }
        };
        let from = top(from);
        let to = top(to);
        let opening: Vec<_> = table
            .game
            .view()
            .zones
            .iter()
            .map(|z| z.cards.to_vec())
            .collect();
        table.transfer(from, to);
        assert_eq!(table.game.move_count(), 1);
        let played: Vec<_> = table
            .game
            .view()
            .zones
            .iter()
            .map(|z| z.cards.to_vec())
            .collect();
        assert!(table.game.undo());
        assert_eq!(
            table
                .game
                .view()
                .zones
                .iter()
                .map(|z| z.cards.to_vec())
                .collect::<Vec<_>>(),
            opening
        );
        assert!(table.game.redo());
        let history = History::new(std::env::temp_dir().join("solgame-bear-river-test"));
        let save = table.save().unwrap().encode().unwrap();
        let restored = GenericTable::from_save(SaveGame::decode(&save).unwrap(), &history)?;
        assert_eq!(
            restored
                .game
                .view()
                .zones
                .iter()
                .map(|z| z.cards.to_vec())
                .collect::<Vec<_>>(),
            played
        );
        return Ok(());
    }
    panic!("expected a seeded Bear River opening move");
}

fn transfer_by_slot(table: &mut GenericTable, from: u16, to: u16) {
    let board = GenericBoard::for_game(&table.game);
    let at = |zone| {
        let area = board
            .card_rects(&table.game, zone)
            .last()
            .copied()
            .unwrap_or_else(|| board.slot(zone).unwrap());
        let hit = board.hit(&table.game, area.center()).unwrap();
        assert_eq!(hit.zone, zone);
        solgame_app::generic_table::Spot {
            zone,
            index: hit.index,
        }
    };
    let (from, to) = (at(ZoneId(from)), at(ZoneId(to)));
    let count = table.game.move_count();
    table.transfer(from, to);
    assert_eq!(table.game.move_count(), count + 1);
}

#[test]
fn bear_river_only_refills_a_fan_that_started_short() -> std::io::Result<()> {
    let mut table = GenericTable::new(BEAR_RIVER, 1)?;
    // Empty fan 0 (three cards at opening) and fan 17 (two cards at opening).
    for (from, to) in [
        (0, 16),
        (3, 15),
        (0, 3),
        (0, 21),
        (11, 19),
        (17, 20),
        (17, 11),
    ] {
        transfer_by_slot(&mut table, from, to);
    }
    assert!(table.game.zone(ZoneId(0)).is_empty());
    assert!(table.game.zone(ZoneId(17)).is_empty());
    let card = *table.game.zone(ZoneId(1)).last().unwrap();
    assert!(!table.game.can_apply(move_one(ZoneId(1), ZoneId(0))));
    assert!(table.game.can_apply(move_one(ZoneId(1), ZoneId(17))));
    transfer_by_slot(&mut table, 1, 17);
    assert_eq!(table.game.zone(ZoneId(17)), &[card]);
    assert!(table.game.undo());
    assert!(table.game.zone(ZoneId(17)).is_empty());
    assert!(table.game.redo());
    assert_eq!(table.game.zone(ZoneId(17)), &[card]);
    Ok(())
}

#[test]
fn la_belle_lucie_redeal_retains_homes_and_replays_identically() -> std::io::Result<()> {
    let mut table = GenericTable::new(LA_BELLE_LUCIE, 1)?;
    assert!(!table.game.can_apply(Action::Redeal));
    for (from, to) in [
        (2, 18),
        (5, 20),
        (10, 19),
        (12, 19),
        (1, 16),
        (4, 5),
        (4, 9),
        (6, 16),
        (6, 21),
        (0, 21),
        (2, 6),
        (2, 20),
        (8, 5),
        (3, 8),
        (3, 19),
        (3, 21),
        (12, 9),
        (13, 14),
        (4, 13),
        (15, 8),
        (15, 10),
        (15, 13),
        (17, 8),
    ] {
        transfer_by_slot(&mut table, from, to);
    }
    assert_eq!(table.game.legal_actions(), vec![Action::Redeal]);
    let homes = table.game.spec().zones_of(ZoneRole::Foundation);
    let snapshot = |table: &GenericTable| {
        table
            .game
            .view()
            .zones
            .iter()
            .map(|z| z.cards.to_vec())
            .collect::<Vec<_>>()
    };
    let before = snapshot(&table);
    table.draw();
    assert_eq!(table.game.redeals_used(), 1);
    let after = snapshot(&table);
    for home in homes {
        assert_eq!(before[home.index()], after[home.index()]);
    }
    assert_ne!(before, after);
    assert!(table.game.undo());
    assert_eq!(table.game.redeals_used(), 0);
    assert_eq!(snapshot(&table), before);
    assert!(table.game.redo());
    assert_eq!(table.game.redeals_used(), 1);
    assert_eq!(snapshot(&table), after);
    let history = History::new(std::env::temp_dir().join("solgame-belle-lucie-redeal-test"));
    let save = table.save().unwrap().encode().unwrap();
    let restored = GenericTable::from_save(SaveGame::decode(&save).unwrap(), &history)?;
    assert_eq!(restored.game.redeals_used(), 1);
    assert_eq!(snapshot(&restored), after);
    Ok(())
}
