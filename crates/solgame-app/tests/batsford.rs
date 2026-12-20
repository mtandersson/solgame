use macroquad::math::vec2;
use solgame_app::{
    board,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::{
    engine::{
        batsford::BATSFORD, save::SaveGame, Action, Game as _, IllegalMove, ZoneId, ZoneRole,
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

fn one(from: ZoneId, to: ZoneId) -> Action {
    Action::Move { from, to, count: 1 }
}

#[test]
fn batsford_reserve_only_takes_three_kings_from_tableau_or_waste() -> std::io::Result<()> {
    let mut table = GenericTable::new(BATSFORD, 2)?;
    let spec = table.game.spec();
    let columns = spec.zones_of(ZoneRole::Tableau);
    let bases = spec.zones_of(ZoneRole::Foundation);
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let waste = spec.first_of(ZoneRole::Waste).unwrap();
    let reserve = spec.first_of(ZoneRole::Reserve).unwrap();
    let board = GenericBoard::for_game(&table.game);
    assert_eq!(table.game.deal_id().game.as_str(), BATSFORD);
    assert_eq!(
        (columns.len(), bases.len(), table.game.zone(stock).len()),
        (10, 8, 49)
    );
    for (i, &column) in columns.iter().enumerate() {
        let pile = table.game.zone(column);
        assert_eq!(pile.len(), i + 1);
        assert!(pile[..i].iter().all(|card| !card.face_up));
        assert!(pile[i].face_up);
    }
    assert!(table.game.zone(reserve).is_empty());
    assert!(table.game.check(one(columns[0], reserve)).is_err());
    let a = *table.game.zone(columns[1]).last().unwrap();
    assert_eq!((a.card.suit, a.card.rank), (Suit::Diamonds, Rank::King));
    table.transfer(
        top(&table, &board, columns[1]),
        top(&table, &board, reserve),
    );
    assert_eq!(table.game.zone(reserve), &[a]);
    assert!(table.game.zone(columns[1]).last().unwrap().face_up);
    for draw in 1..=49 {
        table.activate(top(&table, &board, stock));
        assert_eq!(table.game.zone(stock).len(), 49 - draw);
        if draw == 1 {
            assert!(table.game.check(one(waste, reserve)).is_err());
        } else if matches!(draw, 21 | 22) {
            let king = *table.game.zone(waste).last().unwrap();
            assert_eq!(king.card.rank, Rank::King);
            table.transfer(top(&table, &board, waste), top(&table, &board, reserve));
            assert_eq!(table.game.zone(reserve).last(), Some(&king));
            assert_eq!(table.focus.zone, reserve);
            assert_eq!(table.focus.index, table.game.zone(reserve).len() - 1);
        } else if draw == 28 {
            assert_eq!(table.game.zone(waste).last().unwrap().card.rank, Rank::King);
            assert!(table.game.check(one(waste, reserve)).is_err());
            let before = table.game.clone();
            table.transfer(top(&table, &board, waste), top(&table, &board, reserve));
            assert_eq!(table.game, before);
            assert_eq!(table.game.zone(reserve).len(), 3);
            assert!(table
                .lift(Spot {
                    zone: reserve,
                    index: 0
                })
                .is_none());
        }
    }
    assert_eq!(table.game.check(Action::Draw), Err(IllegalMove::NoRedeals));
    let before = table.game.clone();
    table.activate(top(&table, &board, stock));
    assert_eq!(table.game, before);
    Ok(())
}

#[test]
fn batsford_reserve_exits_in_lifo_order_and_round_trips() -> std::io::Result<()> {
    let mut table = GenericTable::new(BATSFORD, 20)?;
    let spec = table.game.spec();
    let columns = spec.zones_of(ZoneRole::Tableau);
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let waste = spec.first_of(ZoneRole::Waste).unwrap();
    let reserve = spec.first_of(ZoneRole::Reserve).unwrap();
    let board = GenericBoard::for_game(&table.game);
    let first = table.game.zone(columns[0])[0];
    table.transfer(
        top(&table, &board, columns[0]),
        top(&table, &board, reserve),
    );
    assert!(table.game.zone(columns[0]).is_empty());
    for _ in 0..33 {
        table.activate(top(&table, &board, stock));
    }
    let second = *table.game.zone(waste).last().unwrap();
    assert_ne!(first.instance, second.instance);
    table.transfer(top(&table, &board, waste), top(&table, &board, reserve));
    assert_eq!(table.game.zone(reserve), &[first, second]);

    let history = History::new(std::env::temp_dir().join("solgame-batsford-history"));
    let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
    let mut restored = GenericTable::from_save(saved, &history)?;
    assert_eq!(restored.game, table.game);
    assert!(restored
        .game
        .check(Action::Move {
            from: reserve,
            to: columns[0],
            count: 2
        })
        .is_err());
    let king = top(&restored, &board, reserve);
    assert_eq!(king.index, 1);
    let ordinal = restored.ordinal(king);
    restored.change_pile(ordinal as i32);
    assert_eq!(restored.focus, king);
    restored.activate(restored.focus);
    restored.activate(top(&restored, &board, columns[0]));
    assert_eq!(restored.game.zone(columns[0]), &[second]);
    assert_eq!(restored.game.zone(reserve), &[first]);
    let after = restored.game.clone();
    restored.undo();
    assert_eq!(restored.game, table.game);
    restored.redo();
    assert_eq!(restored.game, after);
    Ok(())
}

#[test]
fn batsford_hits_reserve_and_all_other_zones_in_three_aspect_ratios() -> std::io::Result<()> {
    let table = GenericTable::new(BATSFORD, 2)?;
    let geometry = GenericBoard::for_game(&table.game);
    let spec = table.game.spec();
    assert_eq!(spec.zones.len(), 21);
    assert!(!geometry.places_own_zones());
    for (width, height) in [(720_f32, 980_f32), (1000., 685.), (2560., 1080.)] {
        let scale = (width / 1000.).min(height / 685.);
        let logical_width = width / scale;
        let left = (1000. - logical_width) / 2.;
        board::set_visible_span(left, logical_width);
        board::set_extra_height((height / scale - 685.).max(0.));
        for n in 0..21 {
            let zone = ZoneId(n);
            let area = geometry.slot(zone).unwrap();
            let physical = vec2((area.center().x - left) * scale, area.center().y * scale);
            assert!(
                physical.x > 0. && physical.x < width && physical.y > 0. && physical.y < height
            );
            assert_eq!(top(&table, &geometry, zone).zone, zone);
        }
    }
    board::set_visible_span(0., 1000.);
    board::set_extra_height(0.);
    Ok(())
}
