use macroquad::math::vec2;
use solgame_app::{
    board,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::{
    engine::{
        corner_suite::CORNER_SUITE, save::SaveGame, Action, Game as _, IllegalMove, ZoneId,
        ZoneRole,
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
fn corner_suite_only_waste_fills_gaps_and_draws_exactly_one_pass() -> std::io::Result<()> {
    let mut table = GenericTable::new(CORNER_SUITE, 0)?;
    let spec = table.game.spec();
    let columns = spec.zones_of(ZoneRole::Tableau);
    let bases = spec.zones_of(ZoneRole::Foundation);
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let waste = spec.first_of(ZoneRole::Waste).unwrap();
    let board = GenericBoard::for_game(&table.game);
    assert_eq!(table.game.deal_id().game.as_str(), CORNER_SUITE);
    assert_eq!(
        (columns.len(), bases.len(), table.game.zone(stock).len()),
        (9, 4, 52)
    );
    assert!(table.game.zone(stock).iter().all(|card| !card.face_up));
    assert!(columns
        .iter()
        .chain(&bases)
        .chain(&[waste])
        .all(|&z| table.game.zone(z).is_empty()));
    assert_eq!(table.game.legal_actions(), vec![Action::Draw]);

    table.activate(top(&table, &board, stock));
    let ten = table.game.zone(waste)[0];
    assert_eq!((ten.card.suit, ten.card.rank), (Suit::Hearts, Rank::Ten));
    assert!(table.game.check(one(waste, bases[0])).is_err());
    table.transfer(top(&table, &board, waste), top(&table, &board, columns[0]));
    assert_eq!(table.game.zone(columns[0]), &[ten]);
    assert!(table.game.check(one(columns[0], columns[2])).is_err());
    let before = table.game.clone();
    table.transfer(
        top(&table, &board, columns[0]),
        top(&table, &board, columns[2]),
    );
    assert_eq!(table.game, before);

    for _ in 1..4 {
        table.activate(top(&table, &board, stock));
    }
    let six = *table.game.zone(waste).last().unwrap();
    assert_eq!((six.card.suit, six.card.rank), (Suit::Diamonds, Rank::Six));
    table.transfer(top(&table, &board, waste), top(&table, &board, columns[1]));
    table.activate(top(&table, &board, stock));
    let five = *table.game.zone(waste).last().unwrap();
    assert_eq!((five.card.suit, five.card.rank), (Suit::Spades, Rank::Five));
    table.transfer(top(&table, &board, waste), top(&table, &board, columns[1]));
    assert_eq!(table.game.zone(columns[1]), &[six, five]);
    assert!(table
        .lift(Spot {
            zone: columns[1],
            index: 0
        })
        .is_none());

    let history = History::new(std::env::temp_dir().join("solgame-corner-suite-history"));
    let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
    let mut resumed = GenericTable::from_save(saved, &history)?;
    assert_eq!(resumed.game, table.game);
    assert_eq!(resumed.variant(), table.variant());
    resumed.undo();
    assert_eq!(resumed.game.zone(waste).last(), Some(&five));
    assert_eq!(resumed.game.zone(columns[1]), &[six]);
    resumed.redo();
    assert_eq!(resumed.game, table.game);

    for drawn in 5..52 {
        resumed.draw();
        assert_eq!(resumed.game.zone(stock).len(), 51 - drawn);
        if drawn == 13 {
            let ace = *resumed.game.zone(waste).last().unwrap();
            assert_eq!((ace.card.suit, ace.card.rank), (Suit::Spades, Rank::Ace));
            resumed.transfer(
                top(&resumed, &board, waste),
                top(&resumed, &board, bases[3]),
            );
            assert_eq!(resumed.game.zone(bases[3]), &[ace]);
        }
    }
    assert_eq!(
        resumed.game.check(Action::Draw),
        Err(IllegalMove::NoRedeals)
    );
    let end = resumed.game.clone();
    resumed.activate(top(&resumed, &board, stock));
    assert_eq!(resumed.game, end);
    Ok(())
}

#[test]
fn corner_suite_shared_layout_hits_all_fifteen_zones() -> std::io::Result<()> {
    let table = GenericTable::new(CORNER_SUITE, 0)?;
    let geometry = GenericBoard::for_game(&table.game);
    let spec = table.game.spec();
    assert!(!geometry.places_own_zones());
    assert_eq!(spec.zones.len(), 15);
    for (width, height) in [(720_f32, 980_f32), (1000., 685.), (2560., 1080.)] {
        let scale = (width / 1000.).min(height / 685.);
        let logical_width = width / scale;
        let left = (1000. - logical_width) / 2.;
        board::set_visible_span(left, logical_width);
        board::set_extra_height((height / scale - 685.).max(0.));
        for n in 0..15 {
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
