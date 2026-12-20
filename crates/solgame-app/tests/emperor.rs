use solgame_app::{
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
    stock_display::StockAmounts,
};
use solgame_core::{
    engine::{
        forty_thieves::EMPEROR, save::SaveGame, Action, Game as _, IllegalMove, ZoneId, ZoneRole,
    },
    Rank,
};

fn top(table: &GenericTable, board: &GenericBoard, zone: ZoneId) -> Spot {
    let area = board
        .card_rects(&table.game, zone)
        .last()
        .copied()
        .unwrap_or_else(|| board.slot(zone).unwrap());
    let hit = board.hit(&table.game, area.center()).unwrap();
    assert_eq!(hit.zone, zone);
    Spot {
        zone,
        index: hit.index,
    }
}

fn play(table: &mut GenericTable, board: &GenericBoard, from: ZoneId, to: ZoneId) {
    let moves = table.game.move_count();
    table.transfer(top(table, board, from), top(table, board, to));
    assert_eq!(table.game.move_count(), moves + 1);
}

#[test]
fn emperor_reveals_on_single_card_moves_and_restores_hidden_cards() -> std::io::Result<()> {
    let mut table = GenericTable::new(EMPEROR, 25)?;
    assert_eq!(table.game.deal_id().game.as_str(), EMPEROR);
    let columns = table.game.spec().zones_of(ZoneRole::Tableau);
    let foundations = table.game.spec().zones_of(ZoneRole::Foundation);
    let stock = table.game.spec().first_of(ZoneRole::Stock).unwrap();
    let waste = table.game.spec().first_of(ZoneRole::Waste).unwrap();
    let board = GenericBoard::for_game(&table.game);
    assert_eq!(
        (
            columns.len(),
            foundations.len(),
            table.game.zone(stock).len()
        ),
        (10, 8, 64)
    );
    assert!(table.game.zone(stock).iter().all(|card| !card.face_up));
    assert!(table.game.zone(waste).is_empty());
    assert!(foundations
        .iter()
        .all(|&zone| table.game.zone(zone).is_empty()));
    for &zone in &columns {
        let pile = table.game.zone(zone);
        assert_eq!(pile.len(), 4);
        assert!(pile[..3].iter().all(|card| !card.face_up));
        assert!(pile[3].face_up);
        assert_eq!(top(&table, &board, zone).index, 3);
    }

    // Red Five on black Six is legal; the resulting two-card pack
    // would fit on the red Seven if pack moves were permitted.
    let initial = table.game.clone();
    play(&mut table, &board, columns[0], columns[2]);
    assert!(table.game.zone(columns[0])[2].face_up);
    let pack = Action::Move {
        from: columns[2],
        to: columns[3],
        count: 2,
    };
    assert!(table.game.check(pack).is_err());
    let moved = table.game.clone();
    table.transfer(
        Spot {
            zone: columns[2],
            index: 3,
        },
        top(&table, &board, columns[3]),
    );
    assert_eq!(table.game, moved);

    let history = History::new(std::env::temp_dir().join("solgame-emperor-history"));
    let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
    let mut resumed = GenericTable::from_save(saved, &history)?;
    assert_eq!(resumed.game, moved);
    resumed.undo();
    assert_eq!(resumed.game, initial);
    assert!(!resumed.game.zone(columns[0])[2].face_up);
    resumed.redo();
    assert_eq!(resumed.game, moved);
    Ok(())
}

#[test]
fn emperor_accepts_non_kings_in_gaps_and_never_redeals() -> std::io::Result<()> {
    let mut table = GenericTable::new(EMPEROR, 25)?;
    let columns = table.game.spec().zones_of(ZoneRole::Tableau);
    let stock = table.game.spec().first_of(ZoneRole::Stock).unwrap();
    let waste = table.game.spec().first_of(ZoneRole::Waste).unwrap();
    let board = GenericBoard::for_game(&table.game);
    for (from, to) in [(2, 3), (0, 3), (0, 1), (0, 4), (9, 2), (9, 8), (0, 9)] {
        play(&mut table, &board, columns[from], columns[to]);
    }
    assert!(table.game.zone(columns[0]).is_empty());
    let card = *table.game.zone(columns[1]).last().unwrap();
    assert_ne!(card.card.rank, Rank::King);
    play(&mut table, &board, columns[1], columns[0]);
    assert_eq!(table.game.zone(columns[0]), &[card]);
    for count in 1..=64 {
        table.activate(top(&table, &board, stock));
        assert_eq!(table.game.zone(waste).len(), count);
        assert_eq!(table.game.zone(stock).len(), 64 - count);
    }
    assert_eq!(table.game.check(Action::Draw), Err(IllegalMove::NoRedeals));
    let done = table.game.clone();
    table.activate(top(&table, &board, stock));
    assert_eq!(table.game, done);
    Ok(())
}

#[test]
fn emperor_labels_remaining_cards_after_a_real_stock_action() -> std::io::Result<()> {
    let mut table = GenericTable::new(EMPEROR, 25)?;
    let stock = table.game.spec().first_of(ZoneRole::Stock).unwrap();
    let board = GenericBoard::for_game(&table.game);
    let spot = top(&table, &board, stock);
    let caption = |table: &GenericTable| {
        StockAmounts::for_game(&table.game)
            .captions()
            .next()
            .unwrap()
    };
    assert_eq!(caption(&table), "64 cards left");
    table.activate(spot);
    assert_eq!(caption(&table), "63 cards left");
    table.undo();
    assert_eq!(caption(&table), "64 cards left");
    table.redo();
    assert_eq!(caption(&table), "63 cards left");
    for _ in 0..62 {
        table.activate(spot);
    }
    assert_eq!(caption(&table), "1 card left");
    table.activate(spot);
    assert_eq!(StockAmounts::for_game(&table.game).captions().next(), None);
    assert_eq!(table.game.check(Action::Draw), Err(IllegalMove::NoRedeals));
    Ok(())
}
