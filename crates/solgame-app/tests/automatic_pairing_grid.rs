use solgame_app::{
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    stock_display::StockDisplay,
};
use solgame_core::engine::{
    pairing_grid::{ACES_SQUARE, NEIGHBOUR},
    save::{SaveError, SaveGame},
    Action, Game as _, Outcome, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::Rank;

fn stock(game: &RuleGame) -> ZoneId {
    game.spec().first_of(ZoneRole::Stock).unwrap()
}

fn hit(table: &GenericTable, zone: ZoneId) -> Spot {
    let board = GenericBoard::for_game(&table.game);
    let at = board
        .hit(&table.game, board.slot(zone).unwrap().center())
        .unwrap();
    assert_eq!((at.zone, at.index), (zone, 0));
    Spot {
        zone: at.zone,
        index: at.index,
    }
}

fn assert_passive(table: &mut GenericTable) {
    let game = &table.game;
    assert!(!game.spec().has_manual_stock());
    assert!(!game.can_apply(Action::Draw));
    assert!(!game.can_apply(Action::Fill));
    assert!(!game.can_apply(Action::Redeal));
    assert!(!StockDisplay::shows_fill_shortcut(game));
    let before = game.clone();
    let board = GenericBoard::for_game(game);
    let zone = stock(game);
    assert!(board
        .hit(game, board.slot(zone).unwrap().center())
        .is_none());
    table.draw();
    assert_eq!(table.game, before);
}

#[test]
fn aces_square_preserves_aces_and_refills_the_exact_two_spaces() -> std::io::Result<()> {
    let mut table = GenericTable::new(ACES_SQUARE, 0)?;
    let zones = table.game.spec().zones_of(ZoneRole::Tableau);
    let (a, b) = (zones[0], zones[2]);
    assert_eq!(zones.len(), 16);
    assert_eq!(table.game.zone(stock(&table.game)).len(), 36);
    assert_passive(&mut table);
    let before = table.game.clone();
    assert!(!table.game.can_apply(Action::Pair(a, zones[5])));
    assert!(!table.game.can_apply(Action::Pair(zones[12], zones[13])));
    assert!(!table.game.can_apply(Action::Remove(zones[13])));
    for pair in [(b, b), (a, zones[5])] {
        let from = hit(&table, pair.0);
        let to = hit(&table, pair.1);
        table.activate(from);
        table.activate(to);
        assert_eq!(table.game, before);
        table.cancel();
        assert_eq!(table.selected, None);
    }
    let top = before.zone(stock(&before));
    let picked_last = hit(&table, b);
    table.activate(picked_last);
    table.draw();
    assert_eq!(table.selected, Some(picked_last));
    table.cancel();
    assert!(table.selected.is_none());
    assert_eq!(table.game, before);
    table.activate(picked_last);
    table.activate(hit(&table, a));
    assert_eq!(table.game.zone(a)[0].instance, top[35].instance);
    assert_eq!(table.game.zone(b)[0].instance, top[34].instance);
    assert_eq!(table.game.zone(stock(&table.game)).len(), 34);
    assert!(table.game.zone(a)[0].face_up && table.game.zone(b)[0].face_up);
    assert_eq!(table.save()?.actions, [Action::Pair(a, b)]);
    let after = table.game.clone();
    table.undo();
    assert_eq!(table.game.view(), before.view());
    table.redo();
    assert_eq!(table.game, after);
    assert_eq!(
        SaveGame::decode(&table.save()?.encode().unwrap())
            .unwrap()
            .replay()
            .unwrap(),
        after
    );
    Ok(())
}

#[test]
fn neighbour_diagonals_refill_the_tail_and_a_king_can_go_alone() -> std::io::Result<()> {
    let mut table = GenericTable::new(NEIGHBOUR, 0)?;
    let zones = table.game.spec().zones_of(ZoneRole::Tableau);
    assert_eq!(zones.len(), 25);
    assert_eq!(table.game.zone(stock(&table.game)).len(), 27);
    assert_passive(&mut table);
    let before = table.game.clone();
    let seam = GenericTable::new(NEIGHBOUR, 3)?;
    assert_eq!(seam.game.zone(zones[19])[0].card.rank, Rank::Seven);
    assert_eq!(seam.game.zone(zones[20])[0].card.rank, Rank::Six);
    assert!(!seam.game.can_apply(Action::Pair(zones[19], zones[20])));
    assert!(!table.game.can_apply(Action::Pair(zones[8], zones[10])));

    let (a, b) = (hit(&table, zones[8]), hit(&table, zones[12]));
    table.transfer(b, a);
    let mut expected = zones
        .iter()
        .filter(|&&id| id != a.zone && id != b.zone)
        .map(|&id| before.zone(id)[0].instance)
        .collect::<Vec<_>>();
    expected.extend(
        before
            .zone(stock(&before))
            .iter()
            .rev()
            .take(2)
            .map(|c| c.instance),
    );
    assert_eq!(
        zones
            .iter()
            .map(|&id| table.game.zone(id)[0].instance)
            .collect::<Vec<_>>(),
        expected
    );
    assert_eq!(table.save()?.actions, [Action::Pair(a.zone, b.zone)]);
    table.undo();
    assert_eq!(table.game.view(), before.view());
    table.redo();
    assert_eq!(table.game.zone(stock(&table.game)).len(), 25);
    table.undo();
    let king = hit(&table, zones[1]);
    table.activate(king);
    assert_eq!(table.game.zone(stock(&table.game)).len(), 26);
    assert_eq!(table.save()?.actions, [Action::Remove(king.zone)]);
    assert_eq!(
        SaveGame::decode(&table.save()?.encode().unwrap())
            .unwrap()
            .replay()
            .unwrap(),
        table.game
    );
    Ok(())
}

#[test]
fn pairing_grids_replay_seeded_wins_and_keep_playing_after_the_stock_empties() -> std::io::Result<()>
{
    let aces = [
        (0, 4),
        (0, 1),
        (0, 2),
        (0, 1),
        (2, 3),
        (0, 2),
        (1, 2),
        (0, 1),
        (4, 5),
        (4, 6),
        (4, 5),
        (4, 5),
        (4, 7),
        (0, 4),
        (0, 2),
        (4, 6),
        (2, 6),
        (2, 6),
        (2, 3),
        (4, 5),
        (7, 15),
        (8, 12),
        (9, 10),
        (13, 14),
    ];
    let neighbours = [
        (1, 1),
        (5, 10),
        (2, 8),
        (4, 4),
        (3, 4),
        (3, 9),
        (0, 6),
        (0, 5),
        (2, 7),
        (2, 2),
        (6, 7),
        (0, 6),
        (2, 7),
        (4, 9),
        (0, 6),
        (1, 7),
        (1, 5),
        (1, 7),
        (0, 6),
        (3, 3),
        (4, 9),
        (4, 9),
        (1, 7),
        (2, 3),
        (0, 5),
        (0, 5),
        (0, 1),
        (0, 1),
    ];
    for (id, seed, route, stock_end, count) in [
        (ACES_SQUARE, 3, aces.as_slice(), 18, 48),
        (NEIGHBOUR, 0, neighbours.as_slice(), 15, 52),
    ] {
        let mut table = GenericTable::new(id, seed)?;
        let zones = table.game.spec().zones_of(ZoneRole::Tableau);
        let deck = stock(&table.game);
        let discard = table.game.spec().first_of(ZoneRole::Discard).unwrap();
        let mut terminal_save = None;
        for (i, &(from, to)) in route.iter().enumerate() {
            let action = if from == to {
                Action::Remove(zones[from])
            } else {
                Action::Pair(zones[from], zones[to])
            };
            if i + 1 == route.len() {
                let mut save = table.save()?;
                assert_eq!(
                    SaveGame::decode(&save.encode().unwrap())
                        .unwrap()
                        .replay()
                        .unwrap(),
                    table.game
                );
                save.actions.push(action);
                terminal_save = Some(save);
            }
            table
                .execute(action)
                .unwrap_or_else(|e| panic!("{id} step {}: {e:?}", i + 1));
            if i + 1 >= stock_end {
                assert!(table.game.zone(deck).is_empty());
                assert_eq!(
                    StockDisplay::for_game(&table.game),
                    Some(StockDisplay::PassiveEmpty)
                );
                if id == NEIGHBOUR {
                    // Even without new cards, no survivor remains beyond a gap.
                    let mut holes = false;
                    for &zone in &zones {
                        holes |= table.game.zone(zone).is_empty();
                        assert!(!holes || table.game.zone(zone).is_empty());
                    }
                }
            }
        }
        assert_eq!(table.game.outcome(), Outcome::Won);
        assert_eq!(table.game.zone(discard).len(), count);
        let remaining: Vec<_> = zones.iter().flat_map(|&id| table.game.zone(id)).collect();
        if id == ACES_SQUARE {
            assert_eq!(remaining.len(), 4);
            assert!(remaining.iter().all(|c| c.card.rank == Rank::Ace));
        } else {
            assert!(remaining.is_empty());
        }
        assert_eq!(
            SaveGame::decode(&terminal_save.unwrap().encode().unwrap())
                .unwrap()
                .replay(),
            Err(SaveError::AlreadyFinished)
        );
    }
    Ok(())
}
