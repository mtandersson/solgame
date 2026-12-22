use solgame_app::{
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::{
    engine::{links::LINKS, save::SaveGame, Action, Game as _, IllegalMove, ZoneId, ZoneRole},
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

#[test]
fn links_matches_open_tops_from_tableau_and_waste_and_resumes() -> std::io::Result<()> {
    let history = History::new(std::env::temp_dir().join("solgame-links-history"));
    let mut table = GenericTable::new(LINKS, 0)?;
    let spec = table.game.spec();
    assert_eq!(table.game.deal_id().game.as_str(), LINKS);
    let columns = spec.zones_of(ZoneRole::Tableau);
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let waste = spec.first_of(ZoneRole::Waste).unwrap();
    let discard = spec.first_of(ZoneRole::Discard).unwrap();
    let board = GenericBoard::for_game(&table.game);
    assert!(!board.places_own_zones());
    assert_eq!(table.game.zone(stock).len(), 19);
    assert!(table.game.zone(stock).iter().all(|card| !card.face_up));
    assert!(table.game.zone(waste).is_empty());
    assert!(table.game.zone(discard).is_empty());
    assert!(board
        .hit(&table.game, board.slot(discard).unwrap().center())
        .is_none());
    for (&pile, len) in columns.iter().zip([4, 5, 5, 5, 5, 5, 4]) {
        assert_eq!(table.game.zone(pile).len(), len);
        assert!(table.game.zone(pile).iter().all(|card| card.face_up));
        assert_eq!(top(&table, &board, pile).index, len - 1);
    }
    let queen = top(&table, &board, columns[0]);
    let ten = top(&table, &board, columns[1]);
    let ace = top(&table, &board, columns[4]);
    let wrong = Spot {
        zone: queen.zone,
        index: queen.index - 1,
    };
    assert!(table.lift(wrong).is_none());
    table.transfer(queen, queen);
    assert_eq!(table.game.move_count(), 0);
    table.activate(queen);
    table.activate(ten);
    assert_eq!(table.selected, Some(queen));
    table.cancel();
    table.transfer(queen, ace);
    assert_eq!(table.game.zone(discard).len(), 2);
    assert_eq!(table.game.zone(columns[0]).len(), 3);
    assert_eq!(table.game.zone(columns[4]).len(), 4);
    assert_eq!(table.game.zone(stock).len(), 19);

    let stock_focus = table.at(table.ordinal(top(&table, &board, stock)));
    assert_eq!(stock_focus.zone, stock);
    table.activate(stock_focus);
    let first_waste = top(&table, &board, waste);
    assert_eq!(
        table.game.zone(waste)[first_waste.index].card.rank,
        Rank::Three
    );
    assert_eq!(
        table.game.zone(waste)[first_waste.index].card.suit,
        Suit::Hearts
    );
    table.activate(ten);
    table.activate(first_waste);
    assert!(table.game.zone(waste).is_empty());
    // Focus does not stay on a pile that can no longer be pressed.
    assert_ne!(table.focus.zone, waste);
    assert!(!table.game.zone(table.focus.zone).is_empty());
    assert_eq!(table.game.zone(discard).len(), 4);
    let before = table.game.clone();
    let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
    let mut resumed = GenericTable::from_save(saved, &history)?;
    assert_eq!(resumed.game, before);
    resumed.undo();
    assert_eq!(resumed.game.zone(waste).len(), 1);
    assert_eq!(resumed.game.zone(discard).len(), 2);
    resumed.redo();
    assert_eq!(resumed.game, before);
    Ok(())
}

#[test]
fn links_keyboard_focus_reads_waste_top_and_stock_cannot_redeal() -> std::io::Result<()> {
    let mut table = GenericTable::new(LINKS, 0)?;
    let stock = table.game.spec().first_of(ZoneRole::Stock).unwrap();
    let waste = table.game.spec().first_of(ZoneRole::Waste).unwrap();
    let discard = table.game.spec().first_of(ZoneRole::Discard).unwrap();
    let board = GenericBoard::for_game(&table.game);
    for draw in 1..=3 {
        table.activate(top(&table, &board, stock));
        assert_eq!(table.game.zone(stock).len(), 19 - draw);
    }
    table.change_pile(1);
    assert_eq!(
        table.focus,
        Spot {
            zone: waste,
            index: 2
        }
    );
    table.draw(); // D keeps focus on waste, now on the newly drawn top card.
    let king = top(&table, &board, waste);
    assert_eq!(table.focus, king);
    assert_eq!(table.game.zone(waste).last().unwrap().card.rank, Rank::King);
    assert_eq!(table.at(table.ordinal(king)), king);
    assert_eq!(king.index, 3);

    let before = table.game.clone();
    table.transfer(king, king);
    assert_eq!(table.game, before);
    table.activate(table.focus); // Enter removes the focused King.
    assert_eq!(table.game.zone(discard).len(), 1);
    assert_eq!(table.game.zone(waste).last().unwrap().card.rank, Rank::Five);
    assert_eq!(
        table.focus,
        Spot {
            zone: waste,
            index: 2
        }
    );
    table.undo();
    assert_eq!(table.focus, king);
    assert_eq!(table.game, before);
    table.redo();
    for _ in 4..19 {
        table.draw();
    }
    assert!(table.game.zone(stock).is_empty());
    assert_eq!(table.game.zone(waste).len(), 18);
    assert_eq!(table.game.check(Action::Draw), Err(IllegalMove::NoRedeals));
    let end = table.game.clone();
    table.activate(top(&table, &board, stock));
    assert_eq!(table.game, end);
    Ok(())
}

#[test]
fn links_completes_seed_29_in_shared_controller_and_records_history() -> std::io::Result<()> {
    use solgame_core::engine::Outcome;
    use std::collections::BTreeSet;

    // 0–6 are tableau columns, 7 is waste, and 8 draws from stock.
    let moves: &[(usize, Option<usize>)] = &[
        (6, None),
        (8, None),
        (0, Some(7)),
        (0, Some(6)),
        (2, Some(6)),
        (8, None),
        (8, None),
        (8, None),
        (8, None),
        (8, None),
        (8, None),
        (8, None),
        (8, None),
        (0, Some(7)),
        (0, Some(7)),
        (8, None),
        (4, Some(7)),
        (4, Some(7)),
        (3, Some(7)),
        (8, None),
        (8, None),
        (4, None),
        (4, Some(7)),
        (8, None),
        (8, None),
        (1, Some(7)),
        (8, None),
        (3, Some(7)),
        (3, Some(7)),
        (3, Some(6)),
        (5, Some(7)),
        (2, Some(5)),
        (2, None),
        (4, None),
        (8, None),
        (8, None),
        (8, None),
        (8, None),
        (2, Some(7)),
        (5, Some(7)),
        (5, Some(7)),
        (1, Some(5)),
        (1, Some(7)),
        (1, Some(7)),
        (1, Some(7)),
        (2, Some(7)),
        (3, Some(7)),
    ];
    let mut table = GenericTable::new(LINKS, 29)?;
    let spec = table.game.spec();
    let mut piles = spec.zones_of(ZoneRole::Tableau);
    piles.push(spec.first_of(ZoneRole::Waste).unwrap());
    piles.push(spec.first_of(ZoneRole::Stock).unwrap());
    let discard = spec.first_of(ZoneRole::Discard).unwrap();
    let board = GenericBoard::for_game(&table.game);
    let history = History::new(
        std::env::temp_dir().join(format!("solgame-links-win-{}", std::process::id())),
    );
    for (step, &(from, to)) in moves.iter().enumerate() {
        let source = top(&table, &board, piles[from]);
        if let Some(to) = to {
            table.transfer(source, top(&table, &board, piles[to]));
        } else {
            table.activate(source);
        }
        assert_eq!(table.game.move_count(), step + 1);
    }
    assert_eq!(table.game.outcome(), Outcome::Won);
    assert_eq!(
        table
            .game
            .zone(discard)
            .iter()
            .map(|state| state.instance.0)
            .collect::<BTreeSet<_>>(),
        (0..52).collect()
    );
    let win = table.observe_win().unwrap();
    assert_eq!(win.moves, moves.len() as u64);
    assert!(history.record(win)?);
    assert_eq!(history.get(win.attempt)?, Some(win));
    Ok(())
}
