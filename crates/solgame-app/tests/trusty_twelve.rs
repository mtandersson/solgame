use macroquad::math::vec2;
use solgame_app::stock_display::StockDisplay;
use solgame_app::{
    board,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::{
    engine::{
        save::SaveGame, trusty_twelve::TRUSTY_TWELVE, Action, Event, Game as _, Outcome, ZoneId,
        ZoneRole,
    },
    Rank, Suit,
};

fn top(table: &GenericTable, geometry: &GenericBoard, zone: ZoneId) -> Spot {
    let area = geometry
        .card_rects(&table.game, zone)
        .last()
        .copied()
        .unwrap_or_else(|| geometry.slot(zone).unwrap());
    let hit = geometry.hit(&table.game, area.center()).unwrap();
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
fn trusty_twelve_stock_is_read_only_and_refills_the_source_atomically() -> std::io::Result<()> {
    let mut table = GenericTable::new(TRUSTY_TWELVE, 0)?;
    let spec = table.game.spec();
    let cols = spec.zones_of(ZoneRole::Tableau);
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let geometry = GenericBoard::for_game(&table.game);
    assert_eq!(table.game.deal_id().game.as_str(), TRUSTY_TWELVE);
    assert_eq!((cols.len(), table.game.zone(stock).len()), (12, 40));
    assert!(table.has_stock() && !spec.has_manual_stock());
    assert!(spec.first_of(ZoneRole::Foundation).is_none());
    assert!(spec.first_of(ZoneRole::Discard).is_none());
    assert!(cols.iter().all(|&zone| {
        let pile = table.game.zone(zone);
        pile.len() == 1 && pile[0].face_up
    }));
    assert!(table.game.zone(stock).iter().all(|card| !card.face_up));
    assert!(geometry
        .hit(&table.game, geometry.slot(stock).unwrap().center())
        .is_none());
    assert!(table
        .lift(Spot {
            zone: stock,
            index: 0
        })
        .is_none());
    assert!(table.game.check(Action::Draw).is_err());
    assert!(table.game.check(Action::DealRow).is_err());
    assert!(table.game.check(Action::Fill).is_err());
    for i in 0..24 {
        assert!(cols.contains(&table.at(i).zone));
    }

    let before = table.game.clone();
    let focus = table.focus;
    table.draw();
    table.activate(Spot {
        zone: stock,
        index: 0,
    });
    assert_eq!(table.focus, focus);
    assert_eq!(table.game, before);
    let four = table.game.zone(cols[2])[0];
    let five = table.game.zone(cols[4])[0];
    assert_eq!((four.card.rank, four.card.suit), (Rank::Four, Suit::Hearts));
    assert_eq!((five.card.rank, five.card.suit), (Rank::Five, Suit::Spades));
    assert!(table.game.check(one(cols[4], cols[2])).is_err());
    let mut reference = before.clone();
    assert_eq!(
        reference.apply(one(cols[2], cols[4])).unwrap(),
        [
            Event::CardsMoved {
                from: cols[2],
                to: cols[4],
                count: 1
            },
            Event::CardsMoved {
                from: stock,
                to: cols[2],
                count: 1
            },
        ]
    );
    table.transfer(
        top(&table, &geometry, cols[2]),
        top(&table, &geometry, cols[4]),
    );
    assert_eq!(table.game, reference);
    assert_eq!(table.game.zone(cols[4]), &[five, four]);
    let seven = table.game.zone(cols[2])[0];
    assert_eq!(
        (seven.card.rank, seven.card.suit),
        (Rank::Seven, Suit::Spades)
    );
    assert!(seven.face_up);
    assert_eq!(table.game.zone(stock).len(), 39);
    assert!(table
        .lift(Spot {
            zone: cols[4],
            index: 0
        })
        .is_none());
    assert!(table
        .game
        .check(Action::Move {
            from: cols[4],
            to: cols[0],
            count: 2
        })
        .is_err());

    let history = History::new(std::env::temp_dir().join("solgame-trusty-twelve-history"));
    let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
    assert_eq!(saved.actions, [one(cols[2], cols[4])]);
    let mut restored = GenericTable::from_save(saved, &history)?;
    restored.undo();
    assert_eq!(restored.game, before);
    restored.redo();
    assert_eq!(restored.game, table.game);
    Ok(())
}

#[test]
fn trusty_twelve_narrow_and_wide_boards_keep_all_columns_hittable() -> std::io::Result<()> {
    let table = GenericTable::new(TRUSTY_TWELVE, 0)?;
    let geometry = GenericBoard::for_game(&table.game);
    let stock = table.game.spec().first_of(ZoneRole::Stock).unwrap();
    for (width, height) in [(620_f32, 980_f32), (1000., 685.), (2560., 1080.)] {
        let scale = (width / 1000.).min(height / 685.);
        let logical_width = width / scale;
        let left = (1000. - logical_width) / 2.;
        board::set_visible_span(left, logical_width);
        board::set_extra_height((height / scale - 685.).max(0.));
        for n in 0..13 {
            let zone = ZoneId(n);
            let area = geometry.slot(zone).unwrap();
            let physical = vec2((area.center().x - left) * scale, area.center().y * scale);
            assert!(
                physical.x > 0. && physical.x < width && physical.y > 0. && physical.y < height
            );
            if zone == stock {
                assert!(geometry.hit(&table.game, area.center()).is_none());
            } else {
                assert_eq!(top(&table, &geometry, zone).zone, zone);
            }
        }
    }
    board::set_visible_span(0., 1000.);
    board::set_extra_height(0.);
    Ok(())
}

#[test]
fn trusty_twelve_seed_0_wins_on_last_replacement_and_undo_restores_it() -> std::io::Result<()> {
    const WIN: &[(usize, usize)] = &[
        (0, 9),
        (11, 9),
        (3, 0),
        (8, 5),
        (4, 0),
        (2, 0),
        (8, 0),
        (2, 0),
        (2, 6),
        (11, 0),
        (11, 1),
        (2, 1),
        (2, 3),
        (11, 1),
        (4, 1),
        (4, 1),
        (11, 9),
        (10, 1),
        (4, 5),
        (4, 1),
        (8, 5),
        (8, 1),
        (10, 1),
        (8, 1),
        (10, 1),
        (2, 1),
        (2, 7),
        (5, 8),
        (6, 8),
        (6, 5),
        (6, 11),
        (2, 11),
        (2, 3),
        (6, 9),
        (6, 5),
        (6, 3),
        (6, 9),
        (6, 10),
        (6, 5),
        (6, 8),
        (6, 3),
        (6, 7),
    ];
    let mut table = GenericTable::new(TRUSTY_TWELVE, 0)?;
    let spec = table.game.spec();
    let cols = spec.zones_of(ZoneRole::Tableau);
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let geometry = GenericBoard::for_game(&table.game);
    let history = History::new(std::env::temp_dir().join("solgame-trusty-twelve-win"));
    let mut before_last = None;
    for (turn, &(from, to)) in WIN.iter().enumerate() {
        assert_eq!(table.game.outcome(), Outcome::Playing);
        if turn == WIN.len() - 1 {
            assert_eq!(table.game.zone(stock).len(), 1);
            let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
            let restored = GenericTable::from_save(saved, &history)?;
            assert_eq!(restored.game, table.game);
            table = restored;
            before_last = Some(table.game.clone());
        }
        let stock_before = table.game.zone(stock).len();
        let empties_source = table.game.zone(cols[from]).len() == 1;
        table.transfer(
            top(&table, &geometry, cols[from]),
            top(&table, &geometry, cols[to]),
        );
        assert_eq!(table.game.move_count(), turn + 1);
        assert_eq!(
            table.game.zone(stock).len(),
            stock_before - usize::from(empties_source)
        );
        assert!(cols.iter().all(|&zone| !table.game.zone(zone).is_empty()));
    }
    assert_eq!(table.game.outcome(), Outcome::Won);
    assert!(table.game.zone(stock).is_empty());
    assert_eq!(
        StockDisplay::for_game(&table.game),
        Some(StockDisplay::PassiveEmpty)
    );
    let cards: Vec<_> = cols
        .iter()
        .flat_map(|&zone| table.game.zone(zone))
        .collect();
    assert_eq!(cards.len(), 52);
    assert!(cards.iter().all(|card| card.face_up));
    assert_eq!(
        cards
            .iter()
            .map(|card| card.instance.0)
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        52
    );
    let win = table.game.clone();
    table.undo();
    assert_eq!(table.game, before_last.unwrap());
    assert_eq!(table.game.zone(stock).len(), 1);
    assert_eq!(table.game.outcome(), Outcome::Playing);
    table.redo();
    assert_eq!(table.game, win);
    Ok(())
}
