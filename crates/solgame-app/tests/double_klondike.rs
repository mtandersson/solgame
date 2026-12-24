use std::collections::{BTreeSet, HashMap};

use solgame_app::{
    board::BoardLayout,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::engine::{
    double_klondike::DOUBLE_KLONDIKE, save::SaveGame, Action, Game as _, IllegalMove, ZoneId,
    ZoneRole,
};

const OPENING: [&[usize]; 9] = [
    &[87],
    &[52, 74],
    &[41, 93, 91],
    &[9, 26, 82, 22],
    &[81, 29, 78, 79, 39],
    &[53, 31, 10, 48, 90, 1],
    &[36, 37, 13, 3, 97, 84, 58],
    &[28, 6, 69, 88, 94, 62, 99, 92],
    &[30, 8, 65, 0, 59, 76, 63, 75, 14],
];
const STOCK_ORDER: [usize; 59] = [
    55, 54, 72, 46, 67, 2, 32, 33, 60, 57, 16, 44, 18, 25, 61, 89, 83, 20, 56, 27, 19, 77, 64, 100,
    4, 68, 15, 5, 86, 24, 51, 71, 34, 80, 43, 102, 98, 17, 73, 21, 11, 35, 47, 49, 23, 70, 45, 95,
    96, 42, 66, 103, 40, 12, 50, 85, 38, 101, 7,
];

fn stock_top(table: &GenericTable, board: &GenericBoard, zone: ZoneId) -> Spot {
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

fn one(from: ZoneId, to: ZoneId) -> Action {
    Action::Move { from, to, count: 1 }
}

#[test]
fn double_klondike_routes_duplicate_aces_to_separate_foundations_and_resumes() -> std::io::Result<()>
{
    let dir = std::env::temp_dir().join(format!("solgame-double-klondike-{}", std::process::id()));
    let history = History::new(dir.join("history"));
    let mut table = GenericTable::new(DOUBLE_KLONDIKE, 21)?;
    let stock = table.game.spec().first_of(ZoneRole::Stock).unwrap();
    let waste = table.game.spec().first_of(ZoneRole::Waste).unwrap();
    let columns = table.game.spec().zones_of(ZoneRole::Tableau);
    let bases = table.game.spec().zones_of(ZoneRole::Foundation);
    assert_eq!(table.game.deal_id().game.as_str(), DOUBLE_KLONDIKE);
    assert_eq!(
        (
            table.game.deal_id().rules_revision,
            table.game.deal_id().shuffle_revision
        ),
        (1, 1)
    );
    assert_eq!((columns.len(), bases.len()), (9, 8));
    let game_board = GenericBoard::for_game(&table.game);
    assert!(!game_board.places_own_zones());
    assert_eq!(
        game_board.layout().card_width,
        BoardLayout::DOUBLE_KLONDIKE.card_width
    );

    let mut ids = BTreeSet::new();
    let mut faces = HashMap::new();
    for pile in table.game.view().zones {
        for card in pile.cards {
            assert!(ids.insert(card.instance.0));
            *faces.entry(card.card).or_insert(0) += 1;
        }
    }
    assert_eq!(ids, (0..104).collect());
    assert_eq!(faces.len(), 52);
    assert!(faces.values().all(|&count| count == 2));
    for (&pile, expected) in columns.iter().zip(OPENING) {
        let dealt = table.game.zone(pile);
        assert_eq!(
            dealt.iter().map(|card| card.instance.0).collect::<Vec<_>>(),
            expected
        );
        assert!(dealt
            .iter()
            .enumerate()
            .all(|(i, card)| card.face_up == (i + 1 == dealt.len())));
    }
    assert!(table.game.zone(stock).iter().all(|card| !card.face_up));
    assert_eq!(
        table
            .game
            .zone(stock)
            .iter()
            .rev()
            .map(|card| card.instance.0)
            .collect::<Vec<_>>(),
        STOCK_ORDER
    );
    assert!(table.game.zone(waste).is_empty());
    assert!(bases.iter().all(|&pile| table.game.zone(pile).is_empty()));

    let first = *table.game.zone(columns[2]).last().unwrap();
    let second = *table.game.zone(columns[4]).last().unwrap();
    assert_eq!(first.card, second.card);
    assert_ne!(first.instance, second.instance);
    table.transfer(
        stock_top(&table, &game_board, columns[2]),
        stock_top(&table, &game_board, bases[2]),
    );
    assert_eq!(table.game.zone(bases[2]), &[first]);
    assert!(table.game.zone(columns[2]).last().unwrap().face_up);
    assert_eq!(
        table.game.check(one(columns[4], bases[2])),
        Err(IllegalMove::DoesNotFit)
    );
    table.transfer(
        stock_top(&table, &game_board, columns[4]),
        stock_top(&table, &game_board, bases[7]),
    );
    assert_eq!(table.game.zone(bases[7]), &[second]);
    assert!(table.game.zone(columns[4]).last().unwrap().face_up);
    // The second move exposes a Two of a different suit.
    assert_eq!(
        table.game.check(one(columns[4], bases[2])),
        Err(IllegalMove::DoesNotFit)
    );

    let saved = table.save()?;
    let round_trip = SaveGame::decode(&saved.encode().unwrap()).unwrap();
    let mut resumed = GenericTable::from_save(round_trip, &history)?;
    assert_eq!(resumed.game, table.game);
    assert_eq!(resumed.save()?.attempt, saved.attempt);
    assert_eq!(
        resumed.progress().deal.variant,
        table.progress().deal.variant
    );
    resumed.undo();
    assert!(resumed.game.zone(bases[7]).is_empty());
    assert_eq!(resumed.game.zone(columns[4]).last(), Some(&second));
    resumed.redo();
    assert_eq!(resumed.game, table.game);
    Ok(())
}

#[test]
fn double_klondike_recycles_the_one_card_stock_exactly_once() -> std::io::Result<()> {
    let mut table = GenericTable::new(DOUBLE_KLONDIKE, 21)?;
    let stock = table.game.spec().first_of(ZoneRole::Stock).unwrap();
    let waste = table.game.spec().first_of(ZoneRole::Waste).unwrap();
    let board = GenericBoard::for_game(&table.game);
    for expected in STOCK_ORDER {
        table.activate(stock_top(&table, &board, stock));
        assert_eq!(table.game.zone(waste).last().unwrap().instance.0, expected);
    }
    assert!(table.game.zone(stock).is_empty());
    assert_eq!(table.game.zone(waste).len(), 59);
    assert_eq!(table.game.redeals_used(), 0);

    table.activate(stock_top(&table, &board, stock));
    assert_eq!(table.game.redeals_used(), 1);
    assert_eq!(table.game.zone(stock).len(), 59);
    assert!(table.game.zone(waste).is_empty());
    let recycled = table.game.clone();
    table.undo();
    assert_eq!(table.game.redeals_used(), 0);
    assert_eq!(table.game.zone(waste).len(), 59);
    table.redo();
    assert_eq!(table.game, recycled);

    for expected in STOCK_ORDER {
        table.activate(stock_top(&table, &board, stock));
        assert_eq!(table.game.zone(waste).last().unwrap().instance.0, expected);
    }
    assert_eq!(table.game.check(Action::Draw), Err(IllegalMove::NoRedeals));
    let done = table.game.clone();
    table.activate(stock_top(&table, &board, stock));
    assert_eq!(table.game, done);
    assert_eq!(table.game.move_count(), 119);
    Ok(())
}

#[test]
fn steps_deals_seven_columns_and_allows_exactly_one_redeal() -> std::io::Result<()> {
    use solgame_core::engine::double_klondike::STEPS;
    let mut table = GenericTable::new(STEPS, 0)?;
    let spec = table.game.spec();
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let waste = spec.first_of(ZoneRole::Waste).unwrap();
    let columns = spec.zones_of(ZoneRole::Tableau);
    let bases = spec.zones_of(ZoneRole::Foundation);
    assert_eq!((columns.len(), bases.len()), (7, 8));
    for (i, &z) in columns.iter().enumerate() {
        let pile = table.game.zone(z);
        assert_eq!(pile.len(), i + 1);
        assert!(pile.iter().enumerate().all(|(j, c)| c.face_up == (j == i)));
    }
    assert!(table.game.zone(stock).iter().all(|c| !c.face_up));
    assert_eq!(table.game.zone(stock).len(), 76);
    assert!(table.game.zone(waste).is_empty());
    let board = GenericBoard::for_game(&table.game);
    for z in [stock, waste].into_iter().chain(columns).chain(bases) {
        stock_top(&table, &board, z);
    }
    for _ in 0..76 {
        table.draw();
    }
    assert_eq!(
        (table.game.zone(stock).len(), table.game.zone(waste).len()),
        (0, 76)
    );
    table.draw();
    assert_eq!(
        (table.game.zone(stock).len(), table.game.zone(waste).len()),
        (76, 0)
    );
    table.undo();
    assert_eq!(table.game.zone(waste).len(), 76);
    table.redo();
    assert_eq!(table.game.zone(stock).len(), 76);
    assert_eq!(
        SaveGame::decode(&table.save()?.encode().unwrap())
            .unwrap()
            .replay()
            .unwrap(),
        table.game
    );
    for _ in 0..76 {
        table.draw();
    }
    assert_eq!(table.game.zone(stock).len(), 0);
    assert_eq!(table.game.zone(waste).len(), 76);
    assert!(!table.game.can_apply(Action::Redeal));
    Ok(())
}

#[test]
fn steps_accepts_a_non_king_in_a_reachable_vacancy() -> std::io::Result<()> {
    use solgame_core::engine::double_klondike::STEPS;
    for seed in 0..64 {
        let mut table = GenericTable::new(STEPS, seed)?;
        let columns = table.game.spec().zones_of(ZoneRole::Tableau);
        let first = columns[0];
        let Some(mv) = table
            .game
            .legal_actions()
            .into_iter()
            .find(|m| matches!(*m, Action::Move { from, count: 1, .. } if from == first))
        else {
            continue;
        };
        table.execute(mv).unwrap();
        assert!(table.game.zone(first).is_empty());
        let Some(&source) = columns[1..].iter().find(|&&z| {
            table
                .game
                .zone(z)
                .last()
                .is_some_and(|c| c.card.rank != solgame_core::Rank::King)
        }) else {
            continue;
        };
        table.execute(one(source, first)).unwrap();
        assert_eq!(table.game.zone(first).len(), 1);
        return Ok(());
    }
    panic!("expected a seeded legal vacancy and non-king placement");
}
