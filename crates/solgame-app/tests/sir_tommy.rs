use macroquad::math::vec2;
use solgame_app::{
    board,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::engine::{
    assist, save::SaveGame, sir_tommy::SIR_TOMMY, Action, Game as _, IllegalMove, Outcome, ZoneId,
    ZoneRole,
};

fn top(table: &GenericTable, board: &GenericBoard, id: u16) -> Spot {
    let zone = ZoneId(id);
    let area = board
        .card_rects(&table.game, zone)
        .last()
        .copied()
        .unwrap_or_else(|| board.slot(zone).unwrap());
    let found = board.hit(&table.game, area.center()).unwrap();
    assert_eq!(found.zone, zone);
    Spot {
        zone,
        index: found.index,
    }
}

fn action(from: u16, count: u8, to: u16) -> Action {
    Action::Move {
        from: ZoneId(from),
        count,
        to: ZoneId(to),
    }
}

fn play(table: &mut GenericTable, geometry: &GenericBoard, from: u16, to: u16) {
    let before = table.game.move_count();
    assert!(table.game.can_apply(action(from, 1, to)), "{from}->{to}");
    table.transfer(top(table, geometry, from), top(table, geometry, to));
    assert_eq!(table.game.move_count(), before + 1);
}

fn restore(table: &GenericTable) -> GenericTable {
    let history = History::new(std::env::temp_dir().join("solgame-sir-tommy-test"));
    let data = table.save().unwrap().encode().unwrap();
    GenericTable::from_save(SaveGame::decode(&data).unwrap(), &history).unwrap()
}

fn card_count(table: &GenericTable) {
    let mut ids = std::collections::BTreeSet::new();
    for pile in table.game.view().zones {
        for card in pile.cards {
            assert_eq!(card.face_up, pile.role != ZoneRole::Stock);
            assert!(ids.insert(card.instance.0));
        }
    }
    assert_eq!(ids, (0..52).collect());
}

#[test]
fn sir_tommy_feed_cannot_skip_and_refills_atomically() -> std::io::Result<()> {
    let mut table = GenericTable::new(SIR_TOMMY, 0)?;
    let spec = table.game.spec();
    assert_eq!(spec.zones_of(ZoneRole::Tableau).len(), 4);
    assert_eq!(spec.zones_of(ZoneRole::Foundation).len(), 4);
    assert_eq!(spec.first_of(ZoneRole::Reserve), Some(ZoneId(8)));
    assert_eq!(spec.first_of(ZoneRole::Stock), Some(ZoneId(9)));
    assert!(!spec.has_manual_stock());
    assert_eq!(table.game.zone(ZoneId(9)).len(), 51);
    assert_eq!(table.game.zone(ZoneId(8))[0].instance.0, 35);
    card_count(&table);
    let geometry = GenericBoard::for_game(&table.game);
    let stock_rect = geometry.slot(ZoneId(9)).unwrap();
    assert!(geometry.hit(&table.game, stock_rect.center()).is_none());
    assert_eq!(table.game.check(Action::Draw), Err(IllegalMove::NoStock));
    assert!(table.game.check(Action::Fill).is_err());
    assert!(table.game.check(Action::Redeal).is_err());
    assert!(!table.game.can_lift(ZoneId(9), 1));
    table.draw();
    assert_eq!(table.game.move_count(), 0);
    for to in 0..4 {
        assert!(table.game.can_apply(action(8, 1, to)));
    }
    assert!(table.game.check(action(8, 1, 4)).is_err());
    let previous = table.game.clone();
    let from = top(&table, &geometry, 8);
    let to = top(&table, &geometry, 0);
    table.change_pile(table.ordinal(from) as i32 - table.ordinal(table.focus) as i32);
    assert_eq!(table.focus, from);
    table.activate(table.focus);
    table.change_pile(table.ordinal(to) as i32 - table.ordinal(table.focus) as i32);
    table.activate(table.focus);
    assert_eq!(table.game.zone(ZoneId(0))[0].instance.0, 35);
    assert_eq!(table.game.zone(ZoneId(8))[0].instance.0, 12);
    assert_eq!(table.game.zone(ZoneId(9)).len(), 50);
    assert!(table.game.check(action(8, 1, 4)).is_err());
    assert!(table.game.check(action(0, 1, 1)).is_err());
    assert!(table.game.check(action(0, 1, 8)).is_err());
    let after = table.game.clone();
    table.undo();
    assert_eq!(table.game.view(), previous.view());
    table.redo();
    assert_eq!(table.game.view(), after.view());
    assert_eq!(restore(&table).game.view(), table.game.view());
    for _ in 1..13 {
        play(&mut table, &geometry, 8, 0);
    }
    assert_eq!(table.game.zone(ZoneId(8))[0].instance.0, 39);
    assert!(!table
        .game
        .can_lift(ZoneId(0), table.game.zone(ZoneId(0)).len()));
    assert!(assist::hints(&table.game).contains(&action(8, 1, 4)));
    assert_eq!(
        assist::safe_foundation_action(&table.game),
        Some(action(8, 1, 4))
    );
    play(&mut table, &geometry, 8, 4);
    for _ in 14..17 {
        play(&mut table, &geometry, 8, 0);
    }
    assert_eq!(table.game.zone(ZoneId(8))[0].instance.0, 27);
    play(&mut table, &geometry, 8, 4); // Spade Ace, Heart Two.
    assert_eq!(
        table
            .game
            .zone(ZoneId(4))
            .iter()
            .map(|c| c.instance.0)
            .collect::<Vec<_>>(),
        [39, 27]
    );
    assert!(table.game.check(action(4, 1, 0)).is_err());
    card_count(&table);
    Ok(())
}

#[test]
fn sir_tommy_shared_layout_separates_playable_feed_and_passive_stock() -> std::io::Result<()> {
    let table = GenericTable::new(SIR_TOMMY, 0)?;
    let geometry = GenericBoard::for_game(&table.game);
    assert_eq!(geometry.draw_order(&table.game).len(), 10);
    for (width, height) in [(620_f32, 980_f32), (1000., 685.), (2560., 1080.)] {
        let scale = (width / 1000.).min(height / 685.);
        let logical = width / scale;
        let left = (1000. - logical) / 2.;
        board::set_visible_span(left, logical);
        board::set_extra_height((height / scale - 685.).max(0.));
        for id in 0..10 {
            let zone = ZoneId(id);
            let area = geometry.slot(zone).unwrap();
            let point = vec2((area.center().x - left) * scale, area.center().y * scale);
            assert!(point.x > 0. && point.x < width && point.y > 0. && point.y < height);
            for prev in 0..id {
                assert!(!area.overlaps(&geometry.slot(ZoneId(prev)).unwrap()));
            }
            if id == 9 {
                assert!(geometry.hit(&table.game, area.center()).is_none());
            } else {
                assert_eq!(top(&table, &geometry, id).zone, zone);
            }
        }
    }
    board::set_visible_span(0., 1000.);
    board::set_extra_height(0.);
    Ok(())
}

#[test]
fn sir_tommy_seed_two_wins_through_the_shared_controller_and_resumes() -> std::io::Result<()> {
    const WIN: &[(u16, u16)] = &[
        (8, 0),
        (8, 0),
        (8, 1),
        (8, 1),
        (8, 2),
        (8, 0),
        (8, 2),
        (8, 2),
        (8, 2),
        (8, 0),
        (8, 2),
        (8, 2),
        (8, 2),
        (8, 0),
        (8, 0),
        (8, 3),
        (8, 4),
        (0, 4),
        (1, 4),
        (2, 4),
        (8, 3),
        (8, 4),
        (8, 5),
        (1, 5),
        (8, 1),
        (8, 4),
        (0, 4),
        (8, 1),
        (8, 5),
        (8, 4),
        (2, 4),
        (2, 4),
        (3, 4),
        (8, 1),
        (8, 4),
        (3, 4),
        (8, 6),
        (8, 5),
        (8, 6),
        (8, 5),
        (1, 5),
        (8, 0),
        (8, 1),
        (8, 2),
        (8, 2),
        (8, 2),
        (8, 3),
        (8, 3),
        (8, 5),
        (1, 5),
        (1, 5),
        (2, 5),
        (1, 5),
        (8, 5),
        (8, 6),
        (0, 6),
        (0, 6),
        (3, 6),
        (8, 6),
        (0, 6),
        (2, 6),
        (8, 3),
        (8, 7),
        (8, 6),
        (2, 6),
        (8, 5),
        (8, 7),
        (8, 0),
        (8, 3),
        (8, 2),
        (8, 7),
        (2, 7),
        (3, 7),
        (3, 7),
        (0, 7),
        (0, 7),
        (0, 7),
        (2, 7),
        (3, 7),
        (8, 6),
        (2, 7),
        (2, 6),
        (2, 7),
    ];
    let mut table = GenericTable::new(SIR_TOMMY, 2)?;
    let geometry = GenericBoard::for_game(&table.game);
    for &(from, to) in &WIN[..WIN.len() - 1] {
        let stock = table.game.zone(ZoneId(9)).len();
        play(&mut table, &geometry, from, to);
        assert_eq!(
            table.game.zone(ZoneId(9)).len(),
            stock.saturating_sub(usize::from(from == 8))
        );
    }
    let mut restored = restore(&table);
    let &(from, to) = WIN.last().unwrap();
    play(&mut restored, &geometry, from, to);
    assert_eq!(restored.game.outcome(), Outcome::Won);
    assert_eq!(restored.observe_win().unwrap().moves, WIN.len() as u64);
    card_count(&restored);
    restored.undo();
    assert!(!restored.game.is_won());
    restored.redo();
    assert!(restored.game.is_won());
    Ok(())
}
