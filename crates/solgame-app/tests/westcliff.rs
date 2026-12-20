use macroquad::math::vec2;
use solgame_app::{
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::{
    engine::{
        forty_thieves::{EMPEROR, RANK_AND_FILE, WESTCLIFF},
        klondike::KLONDIKE_DRAW1,
        save::SaveGame,
        Action, Game as _, ZoneId, ZoneRole,
    },
    Rank, Suit,
};

fn spot(table: &GenericTable, board: &GenericBoard, zone: ZoneId, index: usize) -> Spot {
    let rects = board.card_rects(&table.game, zone);
    let point = match (rects.get(index), rects.get(index + 1)) {
        (Some(area), Some(next)) if next.y > area.y => {
            vec2(area.center().x, (area.y + next.y) / 2.)
        }
        (Some(area), _) => area.center(),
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
fn westcliff_deals_ten_short_columns_and_reveals_covered_cards_atomically() -> std::io::Result<()> {
    let mut table = GenericTable::new(WESTCLIFF, 0)?;
    let spec = table.game.spec();
    let cols = spec.zones_of(ZoneRole::Tableau);
    let bases = spec.zones_of(ZoneRole::Foundation);
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let waste = spec.first_of(ZoneRole::Waste).unwrap();
    let geometry = GenericBoard::for_game(&table.game);
    assert_eq!(table.game.deal_id().game.as_str(), WESTCLIFF);
    assert_eq!(
        (cols.len(), bases.len(), table.game.zone(stock).len()),
        (10, 4, 22)
    );
    assert!(!geometry.places_own_zones());
    assert!(table.game.check(Action::DealRow).is_err());
    for id in [EMPEROR, RANK_AND_FILE, KLONDIKE_DRAW1] {
        let other = GenericTable::new(id, 0)?;
        assert_ne!(other.game.deal_id().game, table.game.deal_id().game);
        let other_spec = other.game.spec();
        let other_cols = other_spec.zones_of(ZoneRole::Tableau);
        assert!(other_cols.len() != cols.len() || other.game.zone(other_cols[0]).len() != 3);
    }
    for &zone in &cols {
        let pile = table.game.zone(zone);
        assert_eq!(pile.len(), 3);
        assert_eq!(
            pile.iter().map(|card| card.face_up).collect::<Vec<_>>(),
            [false, false, true]
        );
        assert_eq!(top(&table, &geometry, zone).index, 2);
    }
    for (suit, &zone) in Suit::ALL.iter().zip(&bases) {
        assert_eq!(spec.zones[zone.index()].fixed_suit, Some(*suit));
        assert_eq!(top(&table, &geometry, zone).zone, zone);
    }
    let jack = table.game.zone(cols[0])[2];
    let queen = table.game.zone(cols[1])[2];
    assert_eq!(
        (jack.card.rank, jack.card.suit),
        (Rank::Jack, Suit::Diamonds)
    );
    assert_eq!(
        (queen.card.rank, queen.card.suit),
        (Rank::Queen, Suit::Clubs)
    );
    let before = table.game.clone();
    assert!(table
        .lift(Spot {
            zone: cols[0],
            index: 1
        })
        .is_none());
    table.transfer(
        top(&table, &geometry, cols[0]),
        top(&table, &geometry, cols[1]),
    );
    assert_eq!(table.game.zone(cols[1])[2..], [queen, jack]);
    let seven = table.game.zone(cols[0])[1];
    assert_eq!(
        (seven.card.rank, seven.card.suit),
        (Rank::Seven, Suit::Diamonds)
    );
    assert!(seven.face_up);
    assert!(table.lift(spot(&table, &geometry, cols[1], 2)).is_some());
    let after_play = table.game.clone();
    let history = History::new(std::env::temp_dir().join("solgame-westcliff-history"));
    let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
    let mut restored = GenericTable::from_save(saved, &history)?;
    assert_eq!(restored.game, after_play);
    restored.undo();
    assert_eq!(restored.game, before);
    assert!(!restored.game.zone(cols[0])[1].face_up);
    restored.redo();
    assert_eq!(restored.game, after_play);

    for n in 1..=22 {
        table.activate(top(&table, &geometry, stock));
        assert_eq!(table.game.zone(stock).len(), 22 - n);
        assert_eq!(table.game.zone(waste).len(), n);
    }
    assert!(table.game.check(Action::Draw).is_err());
    let exhausted = table.game.clone();
    table.draw();
    assert_eq!(table.game, exhausted);
    Ok(())
}

#[test]
fn westcliff_seed_5_wins_with_non_king_runs_into_vacancies() -> std::io::Result<()> {
    const WIN: &[(usize, usize, usize)] = &[
        (2, 9, 1),
        (15, 10, 1),
        (15, 10, 1),
        (15, 10, 1),
        (15, 10, 1),
        (10, 4, 1),
        (15, 10, 1),
        (10, 0, 1),
        (15, 10, 1),
        (10, 11, 1),
        (15, 10, 1),
        (15, 10, 1),
        (15, 10, 1),
        (10, 3, 1),
        (4, 3, 2),
        (4, 8, 1),
        (15, 10, 1),
        (10, 11, 1),
        (15, 10, 1),
        (15, 10, 1),
        (10, 3, 1),
        (1, 3, 1),
        (2, 1, 1),
        (2, 12, 1),
        (3, 2, 6),
        (3, 13, 1),
        (3, 11, 1),
        (1, 11, 1),
        (0, 3, 2),
        (0, 14, 1),
        (6, 14, 1),
        (7, 0, 1),
        (7, 2, 1),
        (2, 0, 6),
        (0, 4, 8),
        (8, 0, 2),
        (8, 13, 1),
        (8, 11, 1),
        (9, 8, 2),
        (9, 13, 1),
        (9, 13, 1),
        (1, 13, 1),
        (5, 9, 1),
        (5, 9, 1),
        (6, 5, 1),
        (10, 6, 1),
        (4, 8, 8),
        (8, 1, 7),
        (1, 4, 8),
        (4, 8, 7),
        (8, 2, 6),
        (2, 4, 7),
        (4, 8, 6),
        (10, 1, 1),
        (10, 12, 1),
        (7, 12, 1),
        (8, 12, 1),
        (10, 1, 1),
        (10, 14, 1),
        (10, 0, 1),
        (8, 4, 5),
        (15, 10, 1),
        (4, 8, 5),
        (10, 2, 1),
        (8, 4, 5),
        (15, 10, 1),
        (10, 3, 1),
        (4, 8, 5),
        (15, 10, 1),
        (10, 4, 1),
        (15, 10, 1),
        (10, 12, 1),
        (15, 10, 1),
        (10, 12, 1),
        (15, 10, 1),
        (10, 11, 1),
        (9, 11, 1),
        (15, 10, 1),
        (10, 6, 1),
        (15, 10, 1),
        (10, 14, 1),
        (8, 14, 1),
        (0, 14, 1),
        (0, 12, 1),
        (0, 11, 1),
        (8, 13, 1),
        (2, 13, 1),
        (8, 14, 1),
        (8, 13, 1),
        (6, 13, 1),
        (8, 11, 1),
        (8, 13, 1),
        (3, 13, 1),
        (9, 12, 1),
        (1, 12, 1),
        (1, 11, 1),
        (8, 11, 1),
        (5, 11, 1),
        (15, 10, 1),
        (10, 0, 1),
        (15, 10, 1),
        (10, 14, 1),
        (4, 14, 1),
        (4, 12, 1),
        (6, 14, 1),
        (4, 14, 1),
        (3, 14, 1),
        (0, 14, 1),
        (4, 13, 1),
        (5, 13, 1),
        (6, 12, 1),
        (8, 12, 1),
        (3, 12, 1),
        (8, 11, 1),
    ];
    let mut table = GenericTable::new(WESTCLIFF, 5)?;
    let spec = table.game.spec();
    let mut piles = spec.zones_of(ZoneRole::Tableau);
    piles.extend(spec.zones_of(ZoneRole::Waste));
    piles.extend(spec.zones_of(ZoneRole::Foundation));
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let geometry = GenericBoard::for_game(&table.game);
    let history = History::new(std::env::temp_dir().join("solgame-westcliff-win"));
    let mut moved_a_non_king_run_into_gap = false;
    for (turn, &(from, to, count)) in WIN.iter().enumerate() {
        assert!(!table.game.is_won(), "won before turn {turn}");
        if turn == WIN.len() - 1 {
            let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
            let recovered = GenericTable::from_save(saved, &history)?;
            assert_eq!(recovered.game, table.game);
            table = recovered;
        }
        if from == 15 {
            table.activate(top(&table, &geometry, stock));
        } else {
            let cards = table.game.zone(piles[from]);
            let index = cards.len() - count;
            if to < 10 && table.game.zone(piles[to]).is_empty() && count > 1 {
                moved_a_non_king_run_into_gap |= cards[index].card.rank != Rank::King;
            }
            table.transfer(
                spot(&table, &geometry, piles[from], index),
                top(&table, &geometry, piles[to]),
            );
        }
        assert_eq!(table.game.move_count(), turn + 1);
    }
    assert!(moved_a_non_king_run_into_gap);
    assert!(table.game.is_won());
    assert!(piles[..11]
        .iter()
        .all(|&zone| table.game.zone(zone).is_empty()));
    assert!(piles[11..]
        .iter()
        .all(|&zone| table.game.zone(zone).len() == 13));
    Ok(())
}
