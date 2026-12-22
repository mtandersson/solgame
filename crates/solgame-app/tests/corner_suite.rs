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

#[test]
fn corner_suite_auto_never_draws_but_plays_a_safe_ace_and_can_finish() -> std::io::Result<()> {
    use solgame_core::engine::assist;
    let mut table = GenericTable::new(CORNER_SUITE, 0)?;
    let spec = table.game.spec();
    let mut slots = spec.zones_of(ZoneRole::Tableau);
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let waste = spec.first_of(ZoneRole::Waste).unwrap();
    slots.push(waste);
    slots.extend(spec.zones_of(ZoneRole::Foundation));
    table.toggle_autoplay();
    table.advance_autoplay(0., false);
    assert_eq!(
        table.game.move_count(),
        0,
        "Auto cannot draw the first hidden card"
    );
    // No proven move: Auto keeps waiting (On) rather than pausing itself.
    assert!(table.autoplay_enabled() && table.autoplay);
    for _ in 0..14 {
        table.draw();
    }
    assert!(assist::foundation_action(&table.game, waste).is_some());
    let mut expected = table.game.clone();
    let ace = assist::foundation_action(&expected, waste).unwrap();
    expected.apply(ace).unwrap();
    table.inherit_autoplay(true, true);
    table.advance_autoplay(1., false);
    assert_eq!(table.game, expected, "nothing can lie on an Ace here");
    table.advance_autoplay(2., false);
    assert_eq!(table.game, expected, "Auto still cannot draw");
    assert!(table.autoplay_enabled() && table.autoplay);

    // Independent seed-0 line to the last draw. Only foundation moves remain.
    const PREFIX: &str = concat!(
        "d d d 9-0 9-1 d 9-2 d d 9-3 d d 9-4 ",
        "9-5 d 9-3 9-3 d 9-6 9-6 d d 9-7 9-8 2-8 d ",
        "9-2 d 9-13 3-8 3-2 8-2 d d d 9-6 2-8 2-3 d ",
        "d d 3-2 8-2 8-3 d 2-3 d 9-1 9-1 d 9-1 7-1 ",
        "d 9-4 9-7 3-2 3-8 2-8 2-3 8-3 d 9-11 d 9-6 3-8 ",
        "3-2 8-2 8-3 8-6 9-8 3-6 d 9-1 6-3 6-1 3-1 3-6 9-3 ",
        "1-6 2-6 2-1 6-1 6-2 9-5 7-0 9-7 2-6 1-6 1-2 6-2 4-7 ",
        "6-1 5-8 0-5 0-2 8-2 1-6 7-4 d 9-0 5-8 2-5 2-0 6-1 ",
        "2-1 2-6 1-6 0-6 4-7 d 0-1 9-0 5-6 8-5 6-8 7-4 d ",
        "d 9-2 d 9-12 3-12 1-2 6-2 6-1 9-3 5-3 8-5 4-7 d ",
        "d 9-12 2-12 d d 9-12 6-12 6-12 5-8 3-5 7-4 d d ",
        "9-7 5-3 8-5 3-8 d d 9-0 3-2 9-3 d 9-3 d 9-4 ",
        "d 9-10 3-6 3-0 9-3 9-10 5-10 5-10 9-10 d d d 9-5 ",
        "1-5 d d 9-11 d 9-13 8-13 2-13 5-13 5-13 9-5 9-4 9-11 ",
        "8-11 2-11 1-11 2-10 6-10 1-11 1-12 6-11 0-10 0-12 6-11 6-12 2-13 ",
        "0-11 d 9-10 4-10 4-10 d 9-12 4-12 3-12 d ",
    );
    let mut table = GenericTable::new(CORNER_SUITE, 0)?;
    for token in PREFIX.split_whitespace() {
        let action = if token == "d" {
            Action::Draw
        } else {
            let (a, b) = token.split_once('-').unwrap();
            one(
                slots[a.parse::<usize>().unwrap()],
                slots[b.parse::<usize>().unwrap()],
            )
        };
        table.execute(action).unwrap();
    }
    assert!(table.game.zone(stock).is_empty());
    assert_eq!(assist::finish_plan(&table.game).unwrap().len(), 11);
    let count = table.game.move_count();
    table.inherit_autoplay(true, true);
    table.advance_autoplay(100., true); // overlay/menu dismissal, keyboard or held pointer
    table.advance_autoplay(100.21, false);
    assert_eq!(table.game.move_count(), count);
    table.advance_autoplay(100.23, false);
    assert_eq!(table.game.move_count(), count + 1);
    table.advance_autoplay(1000., false);
    table.advance_autoplay(1000., false);
    assert_eq!(
        table.game.move_count(),
        count + 2,
        "one move across overdue time"
    );
    table.undo();
    table.advance_autoplay(1001., false);
    assert_eq!(table.game.move_count(), count + 1, "Undo stays paused");
    assert!(table.autoplay_enabled() && !table.autoplay);

    let history = History::new(std::env::temp_dir().join("solgame-auto-corner-suite"));
    let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
    let mut resumed = GenericTable::from_save(saved, &history)?;
    resumed.inherit_autoplay(true, false);
    resumed.advance_autoplay(1002., false);
    assert_eq!(
        resumed.game, table.game,
        "resume inherits preference but never arms Auto"
    );
    resumed.toggle_autoplay();
    assert!(!resumed.autoplay_enabled());
    resumed.toggle_autoplay();
    for time in 1003..1020 {
        resumed.advance_autoplay(f64::from(time), false);
    }
    assert!(resumed.game.is_won());
    assert!(resumed.autoplay_enabled() && !resumed.autoplay);
    Ok(())
}
