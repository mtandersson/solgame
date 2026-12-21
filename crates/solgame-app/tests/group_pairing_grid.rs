use solgame_app::{
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
};
use solgame_core::engine::{
    assist,
    pairing_grid::{ELEVENS, FIFTEENS, TENS},
    save::{SaveError, SaveGame},
    Action, Game as _, GroupSlots, Outcome, ZoneId, ZoneRole,
};

fn spot(t: &GenericTable, zone: ZoneId) -> Spot {
    let board = GenericBoard::for_game(&t.game);
    let at = board
        .hit(&t.game, board.slot(zone).unwrap().center())
        .expect("slot is visible and interactive");
    assert_eq!(at.zone, zone);
    Spot {
        zone,
        index: at.index,
    }
}

fn action(zones: &[ZoneId], indices: &[usize]) -> Action {
    let selection: Vec<_> = indices.iter().map(|&i| zones[i]).collect();
    Action::RemoveGroup(GroupSlots::new(&selection).expect("fixture contains unique slots"))
}

#[test]
fn the_three_profiles_declare_distinct_numeric_and_special_groups() -> std::io::Result<()> {
    for (id, seed, count, legal, wrong) in [
        (
            ELEVENS,
            7,
            9,
            [&[6, 8][..], &[0, 4, 7], &[1, 4, 7]],
            [&[0, 1, 7][..], &[4, 7]],
        ),
        (
            TENS,
            282,
            13,
            [&[7, 10][..], &[0, 5, 9, 12], &[7, 10]],
            [&[1, 4, 6][..], &[0, 5, 9]],
        ),
        (
            FIFTEENS,
            40,
            16,
            [&[3, 12][..], &[2, 6, 11, 13], &[0, 4, 5, 7, 9, 15]],
            [&[1, 5][..], &[1, 2, 6, 14]],
        ),
    ] {
        let t = GenericTable::new(id, seed)?;
        let zones = t.game.spec().zones_of(ZoneRole::Tableau);
        let stock = t.game.spec().first_of(ZoneRole::Stock).unwrap();
        let discard = t.game.spec().first_of(ZoneRole::Discard).unwrap();
        assert_eq!(zones.len(), count);
        assert_eq!(t.game.zone(stock).len(), 52 - count);
        assert!(t.game.zone(stock).iter().all(|card| !card.face_up));
        assert_eq!(spot(&t, discard).index, 0);
        assert!(!t.game.spec().has_manual_stock());
        assert!(!t
            .game
            .can_apply(Action::Pair(zones[legal[0][0]], zones[legal[0][1]])));
        for group in legal {
            assert!(t.game.legal_actions().contains(&action(&zones, group)));
        }
        for group in wrong {
            assert!(!t.game.can_apply(action(&zones, group)));
        }
    }
    Ok(())
}

#[test]
fn nine_card_opening_confirms_once_with_canonical_refill_and_checkout() -> std::io::Result<()> {
    let mut t = GenericTable::new(FIFTEENS, 28126)?;
    let zones = t.game.spec().zones_of(ZoneRole::Tableau);
    let stock = t.game.spec().first_of(ZoneRole::Stock).unwrap();
    let discard = t.game.spec().first_of(ZoneRole::Discard).unwrap();
    let indexes = [1, 2, 3, 5, 7, 8, 11, 12, 13];
    let expected = action(&zones, &indexes);
    let before = t.game.clone();
    let refuse = spot(&t, zones[0]);
    t.activate(refuse);
    t.activate(spot(&t, discard));
    assert_eq!(t.game, before);
    assert_eq!(t.group_selection(), &[refuse.zone]);
    t.cancel();
    assert!(t.group_selection().is_empty());
    assert_eq!(t.game, before);
    let pick = spot(&t, zones[indexes[0]]);
    t.activate(pick);
    t.activate(pick);
    assert!(t.group_selection().is_empty());
    for i in indexes.into_iter().rev() {
        t.activate(spot(&t, zones[i]));
    }
    assert!(t.group_ready());
    assert_eq!(t.game, before);
    t.activate(spot(&t, discard));
    assert!(t.group_selection().is_empty());
    assert_eq!(t.game.move_count(), 1);
    let top = before.zone(stock);
    for (order, i) in indexes.into_iter().enumerate() {
        assert_eq!(
            t.game.zone(zones[i])[0].instance,
            top[top.len() - 1 - order].instance
        );
        assert_eq!(t.game.zone(discard)[order], before.zone(zones[i])[0]);
    }
    let save = t.save()?;
    assert_eq!(save.actions, [expected]);
    let restored = SaveGame::decode(&save.encode().unwrap())
        .unwrap()
        .replay()
        .unwrap();
    assert_eq!(restored, t.game);
    t.undo();
    assert_eq!(t.game.view(), before.view());
    t.redo();
    assert_eq!(t.game, restored);
    Ok(())
}

#[test]
fn full_group_patience_wins_continue_after_the_stock_exhausts() -> std::io::Result<()> {
    let elevens: &[&[usize]] = &[
        &[3, 5],
        &[1, 3],
        &[1, 3],
        &[0, 1],
        &[0, 1],
        &[0, 6],
        &[5, 8],
        &[0, 4, 8],
        &[0, 4],
        &[2, 4],
        &[6, 8],
        &[2, 6],
        &[2, 3, 6],
        &[3, 5],
        &[2, 7, 8],
        &[1, 2],
        &[1, 4],
        &[0, 1],
        &[0, 6],
        &[1, 5],
        &[1, 8],
        &[2, 6],
        &[4, 5],
        &[0, 3, 7],
    ];
    let tens: &[&[usize]] = &[
        &[0, 3],
        &[1, 8],
        &[1, 7],
        &[1, 11],
        &[2, 5],
        &[2, 5],
        &[5, 6],
        &[9, 11],
        &[4, 5, 9, 11],
        &[0, 2, 3, 12],
        &[2, 9],
        &[3, 10],
        &[7, 12],
        &[4, 5, 8, 10],
        &[1, 4],
        &[0, 1],
        &[0, 5],
        &[0, 3],
        &[1, 11],
        &[4, 9],
        &[7, 10],
        &[2, 6, 8, 12],
    ];
    let fifteens: &[&[usize]] = &[
        &[2, 3, 4],
        &[2, 3, 4],
        &[2, 5, 6, 13],
        &[6, 8, 13],
        &[6, 10],
        &[6, 8, 10],
        &[6, 8, 11],
        &[6, 10, 12, 15],
        &[10, 15],
        &[8, 12, 15],
        &[0, 2, 12, 13],
        &[13, 15],
        &[2, 8, 12, 15],
        &[3, 9, 10, 13],
        &[0, 4, 5, 6],
        &[1, 7, 11, 14],
    ];
    for (id, seed, trace, stock_end) in [
        (ELEVENS, 14, elevens, 20),
        (TENS, 1, tens, 17),
        (FIFTEENS, 0, fifteens, 12),
    ] {
        let mut t = GenericTable::new(id, seed)?;
        let zones = t.game.spec().zones_of(ZoneRole::Tableau);
        let stock = t.game.spec().first_of(ZoneRole::Stock).unwrap();
        let discard = t.game.spec().first_of(ZoneRole::Discard).unwrap();
        let mut terminal = None;
        for (i, slots) in trace.iter().enumerate() {
            let action = action(&zones, slots);
            if i + 1 == trace.len() {
                assert_eq!(
                    assist::removal_finish_plan(&t.game),
                    Some(vec![action]),
                    "{id}: exact last group is a complete visible finish"
                );
                let mut save = t.save()?;
                assert_eq!(
                    SaveGame::decode(&save.encode().unwrap())
                        .unwrap()
                        .replay()
                        .unwrap(),
                    t.game
                );
                save.actions.push(action);
                terminal = Some(save);
            }
            if i + 1 == trace.len() {
                t.inherit_autoplay(true, true);
                t.advance_autoplay(1., false);
                assert_eq!(t.message, "Safe group removed.", "{id}");
            } else {
                t.execute(action)
                    .unwrap_or_else(|e| panic!("{id} step {}: {e:?}", i + 1));
            }
            if i + 1 >= stock_end {
                assert!(t.game.zone(stock).is_empty());
            }
        }
        assert_eq!(t.game.outcome(), Outcome::Won);
        assert_eq!(t.game.zone(discard).len(), 52);
        assert_eq!(
            SaveGame::decode(&terminal.unwrap().encode().unwrap())
                .unwrap()
                .replay(),
            Err(SaveError::AlreadyFinished)
        );
    }
    Ok(())
}
