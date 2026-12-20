use solgame_app::{
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::{
    engine::{
        aces_up::ACES_UP, assist, save::SaveGame, Action, Game as _, Outcome, ZoneId, ZoneRole,
    },
    Rank, Suit,
};

fn top(table: &GenericTable, board: &GenericBoard, zone: ZoneId) -> Spot {
    let rect = board
        .card_rects(&table.game, zone)
        .last()
        .copied()
        .unwrap_or_else(|| board.slot(zone).unwrap());
    let hit = board.hit(&table.game, rect.center()).unwrap();
    assert_eq!(hit.zone, zone);
    Spot {
        zone,
        index: hit.index,
    }
}

#[test]
fn aces_up_requires_an_explicit_choice_between_discard_and_vacancy() -> std::io::Result<()> {
    let mut table = GenericTable::new(ACES_UP, 0)?;
    let spec = table.game.spec();
    let cols = spec.zones_of(ZoneRole::Tableau);
    let discard = spec.first_of(ZoneRole::Discard).unwrap();
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let board = GenericBoard::for_game(&table.game);
    assert_eq!(table.game.deal_id().game.as_str(), ACES_UP);
    assert_eq!((cols.len(), table.game.zone(stock).len()), (4, 48));
    assert!(!board.places_own_zones());
    assert_eq!(table.game.outcome(), Outcome::Playing);
    for (&zone, (suit, rank)) in cols.iter().zip([
        (Suit::Hearts, Rank::Ten),
        (Suit::Clubs, Rank::King),
        (Suit::Hearts, Rank::Four),
        (Suit::Diamonds, Rank::Six),
    ]) {
        let pile = table.game.zone(zone);
        assert_eq!(pile.len(), 1);
        assert_eq!((pile[0].card.suit, pile[0].card.rank), (suit, rank));
        assert!(pile[0].face_up);
    }
    assert!(table.game.check(Action::Draw).is_err());
    assert!(table.game.check(Action::DealRow).is_ok());
    assert!(table.game.check(Action::Pair(cols[0], cols[2])).is_err());
    assert!(assist::hints(&table.game).contains(&Action::Remove(cols[2])));
    for &zone in &cols {
        assert_eq!(
            table.game.check(Action::Remove(zone)).is_ok(),
            zone == cols[2]
        );
    }
    let lower = top(&table, &board, cols[2]);
    table.change_pile(table.ordinal(lower) as i32);
    assert_eq!(table.focus, lower);
    table.activate(table.focus);
    assert_eq!(table.selected, Some(lower));
    assert!(table.game.zone(discard).is_empty());
    let discard_spot = top(&table, &board, discard);
    let step = table.ordinal(discard_spot) as i32 - table.ordinal(lower) as i32;
    table.change_pile(step);
    assert_eq!(table.focus, discard_spot);
    table.activate(table.focus);
    assert_eq!(table.game.zone(discard).len(), 1);
    assert!(table.game.zone(cols[2]).is_empty());
    assert_eq!(table.game.zone(stock).len(), 48);

    // Empty columns receive the stock row, regardless of earlier movement.
    let before_row = table.game.clone();
    table.activate(top(&table, &board, stock));
    assert_eq!(table.game.zone(stock).len(), 44);
    assert_eq!(table.game.zone(cols[2]).len(), 1);
    table.undo();
    assert_eq!(table.game, before_row);
    let ten = table.game.zone(cols[0])[0];
    table.transfer(top(&table, &board, cols[0]), top(&table, &board, cols[2]));
    assert_eq!(table.game.zone(cols[2]), &[ten]);
    assert!(table.game.zone(cols[0]).is_empty());
    assert!(table
        .game
        .check(Action::Move {
            from: cols[2],
            to: cols[1],
            count: 1
        })
        .is_err());

    let history = History::new(std::env::temp_dir().join("solgame-aces-up-history"));
    let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
    let mut resumed = GenericTable::from_save(saved, &history)?;
    assert_eq!(resumed.game, table.game);
    resumed.undo();
    assert_eq!(resumed.game, before_row);
    resumed.redo();
    assert_eq!(resumed.game, table.game);
    Ok(())
}

#[test]
fn aces_up_uses_only_exposed_same_suit_witnesses_and_treats_ace_as_high() -> std::io::Result<()> {
    let mut table = GenericTable::new(ACES_UP, 0)?;
    let spec = table.game.spec();
    let cols = spec.zones_of(ZoneRole::Tableau);
    let discard = spec.first_of(ZoneRole::Discard).unwrap();
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let board = GenericBoard::for_game(&table.game);
    table.activate(top(&table, &board, stock)); // Early draw while Hearts Four could be discarded.
    for (&column, (suit, rank)) in cols.iter().zip([
        (Suit::Spades, Rank::Five),
        (Suit::Hearts, Rank::Seven),
        (Suit::Clubs, Rank::Four),
        (Suit::Spades, Rank::King),
    ]) {
        let top = table.game.zone(column).last().unwrap().card;
        assert_eq!((top.suit, top.rank), (suit, rank));
    }
    assert!(table
        .lift(Spot {
            zone: cols[1],
            index: 0
        })
        .is_none());
    assert!(table.game.check(Action::Remove(cols[0])).is_ok());
    assert!(table.game.check(Action::Remove(cols[2])).is_err()); // Clubs King is buried.
    table.transfer(top(&table, &board, cols[0]), top(&table, &board, discard));
    assert_eq!(table.game.zone(discard).len(), 1);
    assert_eq!(
        table.game.zone(cols[0]).last().unwrap().card.rank,
        Rank::Ten
    );
    assert!(table.game.check(Action::Remove(cols[1])).is_ok());
    for _ in 1..12 {
        table.draw();
    }
    assert!(table.game.zone(stock).is_empty());
    assert!(table.game.check(Action::DealRow).is_err());
    assert!(!table.game.is_won());

    let high = GenericTable::new(ACES_UP, 49)?;
    assert_eq!(high.game.zone(cols[2])[0].card.rank, Rank::Ace);
    assert_eq!(high.game.zone(cols[1])[0].card.rank, Rank::King);
    assert!(high.game.check(Action::Remove(cols[1])).is_ok());
    assert!(high.game.check(Action::Remove(cols[2])).is_err());
    Ok(())
}

// 4 → 4 deals a stock row; any other move to 4 explicitly discards.
const WIN: &[(usize, usize)] = &[
    (1, 4),
    (4, 4),
    (1, 4),
    (3, 1),
    (3, 4),
    (0, 3),
    (1, 4),
    (2, 1),
    (1, 4),
    (4, 4),
    (3, 4),
    (1, 4),
    (2, 1),
    (4, 4),
    (1, 4),
    (3, 4),
    (2, 4),
    (4, 4),
    (3, 4),
    (1, 4),
    (4, 4),
    (1, 4),
    (3, 4),
    (3, 4),
    (2, 3),
    (4, 4),
    (0, 4),
    (3, 4),
    (0, 4),
    (0, 4),
    (2, 4),
    (2, 4),
    (1, 4),
    (4, 4),
    (2, 4),
    (4, 4),
    (1, 4),
    (1, 4),
    (1, 4),
    (3, 1),
    (3, 4),
    (1, 4),
    (2, 1),
    (4, 4),
    (4, 4),
    (3, 4),
    (3, 4),
    (2, 4),
    (2, 4),
    (4, 4),
    (1, 4),
    (1, 4),
    (1, 4),
    (2, 4),
    (0, 4),
    (0, 4),
    (2, 4),
    (0, 2),
    (0, 4),
    (0, 4),
    (0, 4),
    (0, 4),
    (0, 4),
    (3, 0),
    (4, 4),
    (0, 4),
    (3, 4),
    (2, 4),
    (1, 4),
];

#[test]
fn aces_up_wins_seed_twenty_six_with_only_the_four_aces_left() -> std::io::Result<()> {
    let mut table = GenericTable::new(ACES_UP, 26)?;
    let spec = table.game.spec();
    let mut zones = spec.zones_of(ZoneRole::Tableau);
    let discard = spec.first_of(ZoneRole::Discard).unwrap();
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    zones.push(discard);
    let board = GenericBoard::for_game(&table.game);
    let before_final = WIN.len() - 1;
    for (step, &(from, to)) in WIN.iter().enumerate() {
        assert!(!table.game.is_won(), "won before step {step}");
        if from == 4 {
            table.activate(top(&table, &board, stock));
        } else {
            table.transfer(
                top(&table, &board, zones[from]),
                top(&table, &board, zones[to]),
            );
        }
        assert_eq!(table.game.move_count(), step + 1);
        if step < before_final {
            assert!(table.game.zone(discard).len() < 48);
        }
    }
    assert_eq!(table.game.outcome(), Outcome::Won);
    assert_eq!(table.game.zone(discard).len(), 48);
    assert!(table.game.zone(stock).is_empty());
    assert!(zones[..4].iter().all(|&zone| {
        let pile = table.game.zone(zone);
        pile.len() == 1 && pile[0].card.rank == Rank::Ace
    }));
    let history = History::new(
        std::env::temp_dir().join(format!("solgame-aces-up-win-{}", std::process::id())),
    );
    let win = table.observe_win().unwrap();
    assert_eq!(win.moves, WIN.len() as u64);
    assert!(history.record(win)?);
    assert_eq!(history.get(win.attempt)?, Some(win));
    Ok(())
}

#[test]
fn aces_up_auto_discards_only_with_a_proven_finish() -> std::io::Result<()> {
    let mut no_win = GenericTable::new(ACES_UP, 0)?;
    for _ in 0..12 {
        assert!(no_win.execute(Action::DealRow).is_ok());
    }
    assert!(no_win
        .game
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::Remove(_))));
    assert!(assist::removal_finish_plan(&no_win.game).is_none());
    let before = no_win.game.clone();
    no_win.toggle_autoplay();
    no_win.advance_autoplay(0., false);
    assert_eq!(no_win.game.view(), before.view());
    assert!(no_win.autoplay_enabled());

    let mut table = GenericTable::new(ACES_UP, 26)?;
    let columns = table.game.spec().zones_of(ZoneRole::Tableau);
    let after_stock = WIN.iter().rposition(|&(from, _)| from == 4).unwrap() + 1;
    for &(from, to) in &WIN[..after_stock] {
        let action = match (from, to) {
            (4, _) => Action::DealRow,
            (_, 4) => Action::Remove(columns[from]),
            (_, _) => Action::Move {
                from: columns[from],
                to: columns[to],
                count: 1,
            },
        };
        assert!(table.execute(action).is_ok());
    }
    let plan = assist::removal_finish_plan(&table.game).expect("visible discard-only win");
    assert_eq!(plan.len(), WIN.len() - after_stock);
    assert!(plan.iter().all(|a| matches!(a, Action::Remove(_))));
    table.toggle_autoplay();
    let mut expected = table.game.clone();
    for (i, action) in plan.into_iter().enumerate() {
        expected.apply(action).unwrap();
        table.advance_autoplay(i as f64, false);
        assert_eq!(table.game.move_count(), after_stock + i + 1);
        assert_eq!(table.game.view(), expected.view());
    }
    assert!(table.game.is_won());
    Ok(())
}
