use macroquad::math::vec2;
use solgame_app::{
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::{
    engine::{
        flower_garden::{FLOWER_GARDEN, WILDFLOWER},
        save::SaveGame,
        Action, Game as _, ZoneId, ZoneRole,
    },
    Rank, Suit,
};

fn spot(table: &GenericTable, board: &GenericBoard, zone: ZoneId, index: usize) -> Spot {
    let rects = board.card_rects(&table.game, zone);
    let point = match (rects.get(index), rects.get(index + 1)) {
        (Some(rect), Some(next)) => vec2(rect.center().x, (rect.y + next.y) / 2.),
        (Some(rect), None) => rect.center(),
        (None, _) => board.slot(zone).unwrap().center(),
    };
    let hit = board.hit(&table.game, point).unwrap();
    assert_eq!((hit.zone, hit.index), (zone, index));
    Spot { zone, index }
}

fn top(table: &GenericTable, board: &GenericBoard, zone: ZoneId) -> Spot {
    spot(
        table,
        board,
        zone,
        table.game.zone(zone).len().saturating_sub(1),
    )
}

#[test]
fn wildflower_changes_only_tableau_runs_and_preserves_every_card() -> std::io::Result<()> {
    let mut wild = GenericTable::new(WILDFLOWER, 0)?;
    let mut plain = GenericTable::new(FLOWER_GARDEN, 0)?;
    let spec = wild.game.spec();
    let cols = spec.zones_of(ZoneRole::Tableau);
    let bases = spec.zones_of(ZoneRole::Foundation);
    let bouquet = spec.zones_of(ZoneRole::Reserve);
    let board = GenericBoard::for_game(&wild.game);
    let plain_board = GenericBoard::for_game(&plain.game);
    assert_eq!((cols.len(), bases.len(), bouquet.len()), (6, 4, 16));
    assert_ne!(wild.game.deal_id().game, plain.game.deal_id().game);
    assert!(!wild.has_stock());
    assert!(wild.game.check(Action::Draw).is_err());
    let zones = cols.iter().chain(&bases).chain(&bouquet);
    for &zone in zones.clone() {
        assert_eq!(wild.game.zone(zone), plain.game.zone(zone));
        assert_eq!(board.slot(zone), plain_board.slot(zone));
        assert_eq!(top(&wild, &board, zone).zone, zone);
    }
    let ids = |table: &GenericTable| {
        zones
            .clone()
            .flat_map(|&zone| table.game.zone(zone))
            .map(|card| card.instance.0)
            .collect::<std::collections::BTreeSet<_>>()
    };
    let initial_ids = ids(&wild);
    assert_eq!(initial_ids.len(), 52);
    wild.transfer(top(&wild, &board, cols[2]), top(&wild, &board, cols[0]));
    plain.transfer(
        top(&plain, &plain_board, cols[2]),
        top(&plain, &plain_board, cols[0]),
    );
    let run_head = spot(&wild, &board, cols[0], 5);
    assert_eq!(wild.lift(run_head), Some((cols[0], 5)));
    assert!(plain.lift(spot(&plain, &plain_board, cols[0], 5)).is_none());
    assert_eq!(
        wild.game.zone(cols[0])[5..]
            .iter()
            .map(|state| (state.card.suit, state.card.rank))
            .collect::<Vec<_>>(),
        [(Suit::Clubs, Rank::Six), (Suit::Clubs, Rank::Five)]
    );
    assert!(wild
        .game
        .check(Action::Move {
            from: cols[0],
            to: bases[0],
            count: 2
        })
        .is_err());

    let before_mixed = wild.game.clone();
    let two = *wild.game.zone(bouquet[11]).last().unwrap();
    wild.transfer(top(&wild, &board, bouquet[11]), top(&wild, &board, cols[3]));
    assert_eq!(wild.game.zone(cols[3]).last(), Some(&two));
    assert!(wild.game.zone(bouquet[11]).is_empty());
    assert!(wild.lift(spot(&wild, &board, cols[3], 5)).is_none());
    assert!(wild
        .game
        .check(Action::Move {
            from: cols[3],
            to: bouquet[11],
            count: 1
        })
        .is_err());
    assert_eq!(ids(&wild), initial_ids);

    let history = History::new(std::env::temp_dir().join("solgame-wildflower-history"));
    let saved = SaveGame::decode(&wild.save()?.encode().unwrap()).unwrap();
    let mut restored = GenericTable::from_save(saved, &history)?;
    assert_eq!(restored.game, wild.game);
    restored.undo();
    assert_eq!(restored.game, before_mixed);
    restored.redo();
    assert_eq!(restored.game, wild.game);
    Ok(())
}

#[test]
fn wildflower_seed_7_wins_with_runs_into_mixed_destinations_and_vacancies() -> std::io::Result<()> {
    const WIN: &[(usize, usize, usize)] = &[
        (0, 1, 1),
        (0, 22, 1),
        (10, 22, 1),
        (5, 0, 1),
        (5, 22, 1),
        (4, 22, 1),
        (20, 22, 1),
        (8, 4, 1),
        (1, 4, 2),
        (1, 0, 1),
        (0, 3, 1),
        (2, 1, 1),
        (0, 2, 1),
        (0, 4, 1),
        (3, 4, 2),
        (0, 4, 1),
        (5, 0, 1),
        (5, 24, 1),
        (6, 24, 1),
        (13, 4, 1),
        (18, 4, 1),
        (1, 4, 1),
        (3, 1, 1),
        (3, 2, 1),
        (3, 22, 1),
        (19, 3, 1),
        (7, 3, 1),
        (0, 3, 1),
        (5, 0, 1),
        (5, 0, 1),
        (1, 5, 1),
        (1, 24, 1),
        (17, 24, 1),
        (2, 1, 1),
        (2, 22, 1),
        (0, 22, 1),
        (3, 22, 1),
        (3, 22, 1),
        (2, 0, 1),
        (5, 2, 1),
        (4, 5, 3),
        (4, 1, 1),
        (5, 1, 3),
        (2, 5, 2),
        (2, 25, 1),
        (1, 25, 1),
        (1, 25, 1),
        (1, 25, 1),
        (1, 24, 1),
        (1, 24, 1),
        (2, 23, 1),
        (5, 23, 1),
        (5, 23, 1),
        (12, 24, 1),
        (21, 23, 1),
        (4, 0, 2),
        (4, 24, 1),
        (2, 4, 1),
        (4, 3, 3),
        (0, 3, 2),
        (0, 2, 1),
        (0, 24, 1),
        (16, 24, 1),
        (3, 4, 5),
        (3, 24, 1),
        (4, 3, 6),
        (4, 24, 1),
        (3, 5, 7),
        (3, 23, 1),
        (14, 23, 1),
        (1, 23, 1),
        (2, 23, 1),
        (11, 23, 1),
        (0, 23, 1),
        (4, 23, 1),
        (4, 24, 1),
        (4, 25, 1),
        (4, 22, 1),
        (0, 22, 1),
        (1, 22, 1),
        (1, 23, 1),
        (5, 25, 1),
        (5, 25, 1),
        (5, 25, 1),
        (5, 25, 1),
        (5, 25, 1),
        (5, 25, 1),
        (5, 25, 1),
        (9, 23, 1),
        (15, 25, 1),
    ];
    let mut table = GenericTable::new(WILDFLOWER, 7)?;
    let spec = table.game.spec();
    let mut piles = spec.zones_of(ZoneRole::Tableau);
    piles.extend(spec.zones_of(ZoneRole::Reserve));
    piles.extend(spec.zones_of(ZoneRole::Foundation));
    let board = GenericBoard::for_game(&table.game);
    let history = History::new(std::env::temp_dir().join("solgame-wildflower-win-history"));
    let mut mixed_run_landing = false;
    let mut run_into_vacancy = false;
    for (turn, &(from, to, count)) in WIN.iter().enumerate() {
        assert!(!table.game.is_won(), "won before turn {turn}");
        if turn == WIN.len() - 1 {
            let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
            let restored = GenericTable::from_save(saved, &history)?;
            assert_eq!(restored.game, table.game);
            table = restored;
        }
        let source = table.game.zone(piles[from]);
        let index = source.len() - count;
        if count > 1 {
            assert!(from < 6 && to < 6);
            match table.game.zone(piles[to]).last() {
                Some(landing) => mixed_run_landing |= landing.card.suit != source[index].card.suit,
                None => run_into_vacancy = true,
            }
        }
        table.transfer(
            spot(&table, &board, piles[from], index),
            top(&table, &board, piles[to]),
        );
        assert_eq!(table.game.move_count(), turn + 1);
    }
    assert!(mixed_run_landing && run_into_vacancy);
    assert!(table.game.is_won());
    assert!(piles[..22]
        .iter()
        .all(|&zone| table.game.zone(zone).is_empty()));
    assert!(piles[22..]
        .iter()
        .all(|&zone| table.game.zone(zone).len() == 13));
    Ok(())
}
