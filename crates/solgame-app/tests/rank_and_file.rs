use solgame_app::{
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::{
    engine::{
        forty_thieves::{EMPEROR, RANK_AND_FILE},
        save::SaveGame,
        Action, Game as _, IllegalMove, ZoneId, ZoneRole,
    },
    Rank, Suit,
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

fn one(table: &mut GenericTable, board: &GenericBoard, from: ZoneId, to: ZoneId) {
    let moves = table.game.move_count();
    table.transfer(top(table, board, from), top(table, board, to));
    assert_eq!(table.game.move_count(), moves + 1);
}

#[test]
fn rank_and_file_moves_a_run_emperor_rejects_and_resumes_with_the_correct_profile(
) -> std::io::Result<()> {
    let mut ranked = GenericTable::new(RANK_AND_FILE, 0)?;
    let mut emperor = GenericTable::new(EMPEROR, 0)?;
    let columns = ranked.game.spec().zones_of(ZoneRole::Tableau);
    let bases = ranked.game.spec().zones_of(ZoneRole::Foundation);
    let stock = ranked.game.spec().first_of(ZoneRole::Stock).unwrap();
    let board = GenericBoard::for_game(&ranked.game);
    let emperor_board = GenericBoard::for_game(&emperor.game);
    assert_eq!(ranked.game.deal_id().game.as_str(), RANK_AND_FILE);
    assert_eq!(ranked.game.legal_actions(), emperor.game.legal_actions());
    assert!(!board.places_own_zones());
    assert_eq!(
        (columns.len(), bases.len(), ranked.game.zone(stock).len()),
        (10, 8, 64)
    );
    for &zone in &columns {
        let pile = ranked.game.zone(zone);
        assert_eq!(pile, emperor.game.zone(zone));
        assert_eq!(pile.len(), 4);
        assert!(pile[..3].iter().all(|card| !card.face_up));
        assert!(pile[3].face_up);
        assert_eq!(top(&ranked, &board, zone).index, 3);
    }

    one(&mut ranked, &board, columns[6], columns[9]);
    one(&mut emperor, &emperor_board, columns[6], columns[9]);
    let first = ranked.game.zone(columns[6]).last().unwrap();
    assert!(first.face_up);
    assert_eq!(
        (first.card.suit, first.card.rank),
        (Suit::Diamonds, Rank::Four)
    );
    let before = ranked.game.clone();
    let run = Spot {
        zone: columns[9],
        index: 3,
    };
    let action = Action::Move {
        from: columns[9],
        to: columns[3],
        count: 2,
    };
    let carried = ranked.game.zone(columns[9])[run.index..].to_vec();
    assert_eq!(
        (carried[0].card.suit, carried[0].card.rank),
        (Suit::Spades, Rank::Eight)
    );
    assert_eq!(
        (carried[1].card.suit, carried[1].card.rank),
        (Suit::Hearts, Rank::Seven)
    );
    assert!(ranked.game.check(action).is_ok());
    assert!(emperor.game.check(action).is_err());
    assert!(emperor.lift(run).is_none());
    assert!(ranked
        .game
        .check(Action::Move {
            from: columns[9],
            to: bases[0],
            count: 2
        })
        .is_err());

    let band = board.card_rects(&ranked.game, columns[9])[run.index];
    let hit = board
        .hit(
            &ranked.game,
            macroquad::math::vec2(band.center().x, band.top() + 1.),
        )
        .unwrap();
    assert_eq!((hit.zone, hit.index), (run.zone, run.index));
    ranked.transfer(
        Spot {
            zone: hit.zone,
            index: hit.index,
        },
        top(&ranked, &board, columns[3]),
    );
    assert_eq!(ranked.game.move_count(), 2);
    assert_eq!(&ranked.game.zone(columns[3])[4..], carried.as_slice());
    let exposed = ranked.game.zone(columns[9]).last().unwrap();
    assert!(exposed.face_up);
    assert_eq!(
        (exposed.card.suit, exposed.card.rank),
        (Suit::Spades, Rank::Three)
    );

    let history = History::new(std::env::temp_dir().join("solgame-rank-and-file-history"));
    let saved = SaveGame::decode(&ranked.save()?.encode().unwrap()).unwrap();
    let mut resumed = GenericTable::from_save(saved, &history)?;
    assert_eq!(resumed.game, ranked.game);
    assert_eq!(resumed.variant(), ranked.variant());
    resumed.undo();
    assert_eq!(resumed.game, before);
    assert!(!resumed.game.zone(columns[9])[2].face_up);
    resumed.redo();
    assert_eq!(resumed.game, ranked.game);
    Ok(())
}

#[test]
fn rank_and_file_accepts_non_kings_in_empty_columns_and_only_one_stock_pass() -> std::io::Result<()>
{
    let mut table = GenericTable::new(RANK_AND_FILE, 25)?;
    let columns = table.game.spec().zones_of(ZoneRole::Tableau);
    let stock = table.game.spec().first_of(ZoneRole::Stock).unwrap();
    let waste = table.game.spec().first_of(ZoneRole::Waste).unwrap();
    let board = GenericBoard::for_game(&table.game);
    for (from, to) in [(2, 3), (0, 3), (0, 1), (0, 4), (9, 2), (9, 8), (0, 9)] {
        one(&mut table, &board, columns[from], columns[to]);
    }
    assert!(table.game.zone(columns[0]).is_empty());
    let card = *table.game.zone(columns[1]).last().unwrap();
    assert_ne!(card.card.rank, Rank::King);
    one(&mut table, &board, columns[1], columns[0]);
    assert_eq!(table.game.zone(columns[0]), &[card]);
    for draw in 1..=64 {
        table.activate(top(&table, &board, stock));
        assert_eq!(table.game.zone(stock).len(), 64 - draw);
        assert_eq!(table.game.zone(waste).len(), draw);
    }
    let before = table.game.clone();
    assert_eq!(table.game.check(Action::Draw), Err(IllegalMove::NoRedeals));
    table.activate(top(&table, &board, stock));
    assert_eq!(table.game, before);
    Ok(())
}
