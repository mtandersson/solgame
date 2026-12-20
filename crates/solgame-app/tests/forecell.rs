use macroquad::math::vec2;
use solgame_app::{
    board::BoardLayout,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::{
    engine::{
        freecell::FORECELL, save::SaveGame, Action, Game as _, IllegalMove, ZoneId, ZoneRole,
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

fn one(from: ZoneId, to: ZoneId) -> Action {
    Action::Move { from, to, count: 1 }
}

#[test]
fn forecell_fills_all_cells_and_opens_them_with_shared_input() -> std::io::Result<()> {
    let mut table = GenericTable::new(FORECELL, 0)?;
    let spec = table.game.spec();
    let cols = spec.zones_of(ZoneRole::Tableau);
    let cells = spec.zones_of(ZoneRole::Cell);
    let bases = spec.zones_of(ZoneRole::Foundation);
    let board = GenericBoard::for_game(&table.game);
    let layout = GenericBoard::new(&table.game, BoardLayout::FREECELL);
    assert_eq!((cols.len(), cells.len(), bases.len()), (8, 4, 4));
    assert_eq!(table.game.deal_id().game.as_str(), FORECELL);
    assert!(!table.has_stock());
    assert!(table.game.check(Action::Draw).is_err());
    let mut unique = std::collections::BTreeSet::new();
    for (&zone, id) in cells.iter().zip([40, 8, 36, 46]) {
        let pile = table.game.zone(zone);
        assert_eq!(pile.len(), 1);
        assert_eq!(pile[0].instance.0, id);
        assert!(pile[0].face_up && unique.insert(id));
    }
    for (&zone, id) in cols.iter().zip([6, 10, 0, 15, 9, 44, 24, 14]) {
        let pile = table.game.zone(zone);
        assert_eq!(pile.len(), 6);
        assert_eq!(pile[5].instance.0, id);
        assert!(pile
            .iter()
            .all(|card| card.face_up && unique.insert(card.instance.0)));
    }
    assert_eq!(unique.len(), 52);
    for id in (0..16).map(ZoneId) {
        assert_eq!(board.slot(id), layout.slot(id));
        assert_eq!(top(&table, &board, id).zone, id);
    }
    let initial = table.game.clone();
    assert!(table.game.check(one(cols[7], cells[0])).is_err());
    let source = top(&table, &board, cells[0]);
    let offset = table.ordinal(source) as i32 - table.ordinal(table.focus) as i32;
    table.change_pile(offset);
    assert_eq!(table.focus, source);
    table.activate(table.focus);
    table.activate(top(&table, &board, cols[3]));
    assert!(table.game.zone(cells[0]).is_empty());
    assert_eq!(
        table.game.zone(cols[3]).last().unwrap().card.suit,
        Suit::Spades
    );
    let before_park = table.game.clone();
    table.transfer(top(&table, &board, cells[1]), top(&table, &board, cells[0]));
    assert!(table.game.zone(cells[1]).is_empty());
    table.undo();
    assert_eq!(table.game, before_park);
    table.transfer(top(&table, &board, cols[7]), top(&table, &board, cells[0]));
    assert_eq!(table.game.zone(cells[0])[0].card.rank, Rank::Two);
    assert_eq!(table.game.zone(cells[0])[0].card.suit, Suit::Diamonds);
    assert!(table.game.check(one(cols[2], bases[1])).is_err());
    let history = History::new(std::env::temp_dir().join("solgame-forecell-history"));
    let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
    let mut restored = GenericTable::from_save(saved, &history)?;
    assert_eq!(restored.game, table.game);
    restored.undo();
    assert_eq!(restored.game, before_park);
    restored.undo();
    assert_eq!(restored.game, initial);
    Ok(())
}

#[test]
fn forecell_seed_3_wins_and_empty_columns_never_add_run_capacity() -> std::io::Result<()> {
    const WIN: &[(usize, usize, usize)] = &[
        (4, 14, 1),
        (11, 13, 1),
        (4, 11, 1),
        (4, 14, 1),
        (3, 14, 1),
        (8, 3, 1),
        (0, 1, 1),
        (10, 0, 1),
        (2, 1, 1),
        (11, 2, 1),
        (5, 4, 1),
        (6, 0, 1),
        (0, 8, 1),
        (0, 10, 1),
        (1, 11, 1),
        (10, 0, 1),
        (8, 0, 1),
        (1, 8, 1),
        (1, 10, 1),
        (1, 2, 1),
        (9, 1, 1),
        (1, 7, 2),
        (4, 7, 2),
        (8, 4, 1),
        (11, 4, 1),
        (0, 1, 3),
        (1, 6, 4),
        (1, 4, 1),
        (1, 3, 1),
        (10, 1, 1),
        (7, 4, 5),
        (7, 8, 1),
        (7, 12, 1),
        (6, 12, 1),
        (4, 7, 4),
        (4, 1, 4),
        (7, 1, 4),
        (0, 9, 1),
        (0, 10, 1),
        (0, 12, 1),
        (10, 0, 1),
        (9, 0, 1),
        (0, 2, 3),
        (5, 9, 1),
        (5, 12, 1),
        (9, 12, 1),
        (8, 12, 1),
        (4, 0, 1),
        (4, 12, 1),
        (3, 4, 3),
        (3, 12, 1),
        (7, 12, 1),
        (3, 2, 1),
        (3, 15, 1),
        (3, 13, 1),
        (6, 13, 1),
        (5, 8, 1),
        (5, 13, 1),
        (7, 5, 1),
        (7, 15, 1),
        (5, 0, 2),
        (6, 9, 1),
        (6, 13, 1),
        (1, 10, 1),
        (1, 13, 1),
        (2, 13, 1),
        (1, 11, 1),
        (1, 13, 1),
        (8, 13, 1),
        (1, 0, 2),
        (6, 8, 1),
        (6, 0, 1),
        (6, 15, 1),
        (6, 13, 1),
        (9, 15, 1),
        (10, 15, 1),
        (8, 15, 1),
        (11, 15, 1),
        (2, 15, 1),
        (2, 4, 2),
        (2, 13, 1),
        (4, 6, 1),
        (4, 12, 1),
        (1, 12, 1),
        (2, 12, 1),
        (0, 1, 4),
        (0, 13, 1),
        (0, 12, 1),
        (2, 13, 1),
        (1, 8, 1),
        (1, 15, 1),
        (6, 9, 1),
        (6, 4, 1),
        (9, 4, 1),
        (1, 9, 1),
        (4, 10, 1),
        (2, 11, 1),
        (9, 1, 1),
        (10, 4, 1),
        (2, 9, 1),
        (2, 10, 1),
        (2, 14, 1),
        (10, 14, 1),
        (11, 14, 1),
        (9, 14, 1),
        (8, 14, 1),
        (4, 14, 1),
        (1, 14, 1),
        (4, 15, 1),
        (1, 15, 1),
        (4, 14, 1),
        (1, 14, 1),
        (4, 15, 1),
        (1, 15, 1),
        (4, 14, 1),
    ];
    let mut table = GenericTable::new(FORECELL, 3)?;
    let spec = table.game.spec();
    let mut piles = spec.zones_of(ZoneRole::Tableau);
    piles.extend(spec.zones_of(ZoneRole::Cell));
    piles.extend(spec.zones_of(ZoneRole::Foundation));
    let board = GenericBoard::for_game(&table.game);
    let history = History::new(std::env::temp_dir().join("solgame-forecell-win"));
    for (turn, &(from, to, count)) in WIN.iter().enumerate() {
        assert!(!table.game.is_won(), "won before turn {turn}");
        if turn == WIN.len() - 1 {
            let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
            let recovered = GenericTable::from_save(saved, &history)?;
            assert_eq!(recovered.game, table.game);
            table = recovered;
        }
        if turn == 49 {
            assert!(table.game.zone(piles[to]).is_empty());
            assert_eq!(count, 3);
            let cards = table.game.zone(piles[from]);
            assert_eq!(cards[cards.len() - count].card.rank, Rank::King);
        }
        if turn == 75 {
            assert_eq!(
                piles[8..12]
                    .iter()
                    .filter(|&&z| table.game.zone(z).is_empty())
                    .count(),
                1
            );
            assert!(
                piles[..8]
                    .iter()
                    .filter(|&&z| table.game.zone(z).is_empty())
                    .count()
                    >= 1
            );
            let from = piles[2];
            let to = piles[4];
            let len = table.game.zone(from).len();
            assert!(table.lift(spot(&table, &board, from, len - 3)).is_none());
            assert_eq!(
                table.game.check(Action::Move { from, to, count: 3 }),
                Err(IllegalMove::RunTooLong)
            );
            assert_eq!(
                table.game.check(one(from, piles[3])),
                Err(IllegalMove::DoesNotFit)
            );
            let before = table.game.clone();
            assert_eq!(
                table.lift(spot(&table, &board, from, len - 2)),
                Some((from, len - 2))
            );
            table.transfer(
                spot(&table, &board, from, len - 2),
                top(&table, &board, piles[6]),
            );
            assert_eq!(table.game.zone(piles[6]).len(), 3);
            table.undo();
            assert_eq!(table.game, before);
        }
        let index = table.game.zone(piles[from]).len() - count;
        table.transfer(
            spot(&table, &board, piles[from], index),
            top(&table, &board, piles[to]),
        );
        assert_eq!(table.game.move_count(), turn + 1);
    }
    assert!(table.game.is_won());
    assert!(piles[..12]
        .iter()
        .all(|&zone| table.game.zone(zone).is_empty()));
    assert!(piles[12..]
        .iter()
        .all(|&zone| table.game.zone(zone).len() == 13));
    Ok(())
}
