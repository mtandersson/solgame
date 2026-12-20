use solgame_app::{
    board::BoardLayout,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::{
    engine::{
        australian_patience::AUSTRALIAN_PATIENCE, save::SaveGame, Action, Game as _, IllegalMove,
        ZoneId, ZoneRole,
    },
    Suit,
};

const OPENING: [[usize; 4]; 7] = [
    [35, 51, 25, 11],
    [12, 31, 2, 48],
    [29, 49, 21, 37],
    [18, 19, 27, 13],
    [43, 47, 16, 20],
    [32, 45, 41, 33],
    [3, 39, 23, 17],
];
const STOCK_ORDER: [usize; 24] = [
    22, 42, 5, 26, 4, 28, 1, 30, 38, 50, 7, 34, 6, 10, 0, 15, 9, 44, 24, 14, 40, 8, 36, 46,
];

fn transfer(from: ZoneId, to: ZoneId, count: u8) -> Action {
    Action::Move { from, to, count }
}

fn top_spot(table: &GenericTable, board: &GenericBoard, zone: ZoneId) -> Spot {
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

fn play(table: &mut GenericTable, board: &GenericBoard, from: ZoneId, to: ZoneId, count: u8) {
    assert!(table.game.can_apply(transfer(from, to, count)));
    let index = table.game.zone(from).len() - usize::from(count);
    let rect = board.card_rects(&table.game, from)[index];
    let hit = board
        .hit(&table.game, rect.point() + macroquad::math::vec2(4., 4.))
        .unwrap();
    assert_eq!((hit.zone, hit.index), (from, index));
    let before = table.game.move_count();
    table.transfer(Spot { zone: from, index }, top_spot(table, board, to));
    assert_eq!(table.game.move_count(), before + 1);
}

#[test]
fn australian_patience_uses_shared_klondike_geometry_and_saves_an_unordered_packet(
) -> std::io::Result<()> {
    let dir = std::env::temp_dir().join(format!("solgame-australian-{}", std::process::id()));
    let history = History::new(dir.join("history"));
    let mut table = GenericTable::new(AUSTRALIAN_PATIENCE, 0)?;
    let columns = table.game.spec().zones_of(ZoneRole::Tableau);
    let foundations = table.game.spec().zones_of(ZoneRole::Foundation);
    let stock = table.game.spec().first_of(ZoneRole::Stock).unwrap();
    let waste = table.game.spec().first_of(ZoneRole::Waste).unwrap();
    let board = GenericBoard::for_game(&table.game);
    assert!(!board.places_own_zones());
    assert_eq!(board.layout().card_width, BoardLayout::KLONDIKE.card_width);
    assert_eq!((columns.len(), foundations.len()), (7, 4));
    for (&pile, expected) in columns.iter().zip(OPENING) {
        let dealt = table.game.zone(pile);
        assert!(dealt.iter().all(|card| card.face_up));
        assert_eq!(
            dealt.iter().map(|card| card.instance.0).collect::<Vec<_>>(),
            expected
        );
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
    assert!(table.has_stock());
    assert!(!table.game.can_apply(Action::DealRow));
    for (i, &pile) in foundations.iter().enumerate() {
        assert_eq!(
            table.game.spec().zones[pile.index()].fixed_suit,
            Some(Suit::ALL[i])
        );
        assert!(table.game.zone(pile).is_empty());
        top_spot(&table, &board, pile);
    }
    let packet = table.game.zone(columns[3])[1..].to_vec();
    assert_eq!(
        packet
            .iter()
            .map(|card| card.instance.0)
            .collect::<Vec<_>>(),
        [19, 27, 13]
    );
    assert!(packet[0].card.suit != packet[1].card.suit);
    assert!(packet[0].card.rank.value() != packet[1].card.rank.value() + 1);

    let wrong_suit = GenericTable::new(AUSTRALIAN_PATIENCE, 1)?;
    let source = wrong_suit.game.zone(columns[4]).last().unwrap().card;
    let target = wrong_suit.game.zone(columns[5]).last().unwrap().card;
    assert_eq!(source.rank.value() + 1, target.rank.value());
    assert_ne!(source.suit, target.suit);
    assert_eq!(
        wrong_suit.game.check(transfer(columns[4], columns[5], 1)),
        Err(IllegalMove::DoesNotFit)
    );
    play(&mut table, &board, columns[3], columns[4], 3);
    assert_eq!(&table.game.zone(columns[4])[4..], &packet);
    assert_eq!(table.game.zone(columns[3]).len(), 1);
    // The moved Ace is playable only in its own foundation.
    assert!(!table
        .game
        .can_apply(transfer(columns[4], foundations[0], 1)));
    assert!(!table
        .game
        .can_apply(transfer(columns[4], foundations[1], 3)));
    play(&mut table, &board, columns[4], foundations[1], 1);
    assert_eq!(
        table.game.check(transfer(foundations[1], columns[4], 1)),
        Err(IllegalMove::NoRule)
    );

    for &expected in &STOCK_ORDER[..4] {
        table.activate(top_spot(&table, &board, stock));
        assert_eq!(table.game.zone(waste).last().unwrap().instance.0, expected);
    }
    play(&mut table, &board, waste, foundations[2], 1);
    assert_eq!(
        table.game.zone(waste).last().unwrap().instance.0,
        STOCK_ORDER[2]
    );
    assert_eq!(
        table.game.zone(foundations[2]).last().unwrap().instance.0,
        STOCK_ORDER[3]
    );
    let saved = table.save()?;
    let encoded = saved.encode().unwrap();
    let round_trip = SaveGame::decode(&encoded).unwrap();
    let mut resumed = GenericTable::from_save(round_trip, &history)?;
    assert_eq!(resumed.game, table.game);
    assert_eq!(resumed.save()?.attempt, saved.attempt);
    assert_eq!(
        resumed.progress().deal.variant,
        table.progress().deal.variant
    );
    resumed.undo();
    assert_eq!(
        resumed.game.zone(waste).last().unwrap().instance.0,
        STOCK_ORDER[3]
    );
    assert!(resumed.game.zone(foundations[2]).is_empty());
    resumed.redo();
    assert_eq!(resumed.game, table.game);
    Ok(())
}

#[test]
fn australian_patience_has_king_led_gaps_and_a_single_waste_pass() -> std::io::Result<()> {
    let mut table = GenericTable::new(AUSTRALIAN_PATIENCE, 2)?;
    let columns = table.game.spec().zones_of(ZoneRole::Tableau);
    let foundations = table.game.spec().zones_of(ZoneRole::Foundation);
    let board = GenericBoard::for_game(&table.game);
    play(&mut table, &board, columns[6], foundations[1], 1);
    play(&mut table, &board, columns[1], columns[6], 3);
    play(&mut table, &board, columns[1], columns[6], 1);
    let gap = columns[1];
    let king_packet = columns[6];
    assert!(table.game.zone(gap).is_empty());
    assert!(!table.game.can_apply(transfer(columns[0], gap, 1)));
    play(&mut table, &board, king_packet, gap, 7);
    assert_eq!(table.game.zone(gap).len(), 7);

    let mut table = GenericTable::new(AUSTRALIAN_PATIENCE, 0)?;
    let stock = table.game.spec().first_of(ZoneRole::Stock).unwrap();
    let waste = table.game.spec().first_of(ZoneRole::Waste).unwrap();
    for (i, expected) in STOCK_ORDER.iter().enumerate() {
        table.activate(top_spot(&table, &board, stock));
        assert_eq!(table.game.zone(waste).len(), i + 1);
        assert_eq!(table.game.zone(waste).last().unwrap().instance.0, *expected);
        assert_eq!(top_spot(&table, &board, waste).index, i);
    }
    assert!(table.game.zone(stock).is_empty());
    assert!(!table.game.can_lift(waste, 2));
    assert_eq!(table.game.check(Action::Draw), Err(IllegalMove::NoRedeals));
    table.activate(top_spot(&table, &board, stock));
    assert_eq!(table.game.move_count(), 24);
    assert_eq!(table.game.redeals_used(), 0);
    Ok(())
}
