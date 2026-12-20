use macroquad::math::vec2;
use solgame_app::{
    board,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::engine::{
    assist, save::SaveGame, thirteens::SIMPLE_PAIRS, Action, Game as _, IllegalMove, Outcome,
    ZoneId, ZoneRole,
};

fn spot(table: &GenericTable, board: &GenericBoard, id: u16) -> Spot {
    let zone = ZoneId(id);
    let hit = board
        .hit(&table.game, board.slot(zone).unwrap().center())
        .unwrap();
    assert_eq!(hit.zone, zone);
    Spot {
        zone,
        index: hit.index,
    }
}

fn pair(from: u16, to: u16) -> Action {
    Action::Pair(ZoneId(from), ZoneId(to))
}

fn press(table: &mut GenericTable, spot: Spot) {
    table.change_pile(table.ordinal(spot) as i32 - table.ordinal(table.focus) as i32);
    assert_eq!(table.focus, spot);
    table.activate(table.focus);
}

#[test]
fn simple_pairs_matches_anywhere_refills_in_slot_order_and_undoes_atomically() -> std::io::Result<()>
{
    let mut table = GenericTable::new(SIMPLE_PAIRS, 0)?;
    let geometry = GenericBoard::for_game(&table.game);
    let spec = table.game.spec();
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let discard = spec.first_of(ZoneRole::Discard).unwrap();
    assert_eq!(spec.zones_of(ZoneRole::Tableau).len(), 9);
    assert_eq!(table.game.zone(stock).len(), 43);
    assert!(table.game.zone(stock).iter().all(|c| !c.face_up));
    assert!(table.game.zone(discard).is_empty());
    assert_eq!(table.game.check(Action::Draw), Err(IllegalMove::NoStock));
    for action in [
        Action::Fill,
        Action::DealRow,
        Action::Redeal,
        Action::Remove(ZoneId(1)),
        pair(1, 1),
        pair(1, 2),
    ] {
        assert!(table.game.check(action).is_err());
    }
    assert!(assist::hints(&table.game).contains(&pair(1, 7)));
    assert!(assist::hints(&table.game).contains(&pair(2, 6)));
    for id in [stock, discard] {
        assert!(geometry
            .hit(&table.game, geometry.slot(id).unwrap().center())
            .is_none());
    }
    table.draw();
    assert_eq!(table.game.move_count(), 0);
    let before = table.game.clone();
    // Select backwards; refill still starts at the lower-numbered slot.
    let first = spot(&table, &geometry, 7);
    let second = spot(&table, &geometry, 1);
    press(&mut table, first);
    press(&mut table, second);
    assert_eq!(table.game.move_count(), 1);
    assert_eq!(table.game.zone(stock).len(), 41);
    assert_eq!(
        table
            .game
            .zone(discard)
            .iter()
            .map(|c| c.instance.0)
            .collect::<Vec<_>>(),
        [12, 51]
    );
    assert_eq!(table.game.zone(ZoneId(1))[0].instance.0, 49);
    assert_eq!(table.game.zone(ZoneId(7))[0].instance.0, 19);
    assert!(table.game.zone(ZoneId(1))[0].face_up && table.game.zone(ZoneId(7))[0].face_up);
    let after = table.game.clone();
    table.undo();
    assert_eq!(table.game.view(), before.view());
    table.redo();
    assert_eq!(table.game.view(), after.view());
    let saved = table.save()?;
    assert_eq!(saved.actions, [pair(1, 7)]);
    let encoded = saved.encode().unwrap();
    let history = History::new(std::env::temp_dir().join("solgame-simple-pairs-test"));
    let restored = GenericTable::from_save(SaveGame::decode(&encoded).unwrap(), &history)?;
    assert_eq!(restored.game.view(), table.game.view());
    Ok(())
}

#[test]
fn simple_pairs_shares_nine_hittable_positions_at_aspect_limits() -> std::io::Result<()> {
    let table = GenericTable::new(SIMPLE_PAIRS, 0)?;
    let geometry = GenericBoard::for_game(&table.game);
    for (width, height) in [(620_f32, 980_f32), (1000., 685.), (2560., 1080.)] {
        let scale = (width / 1000.).min(height / 685.);
        let logical = width / scale;
        let left = (1000. - logical) / 2.;
        board::set_visible_span(left, logical);
        board::set_extra_height((height / scale - 685.).max(0.));
        for id in 0..11 {
            let rect = geometry.slot(ZoneId(id)).unwrap();
            let point = vec2((rect.center().x - left) * scale, rect.center().y * scale);
            assert!(point.x > 0. && point.x < width && point.y > 0. && point.y < height);
            for prev in 0..id {
                assert!(!rect.overlaps(&geometry.slot(ZoneId(prev)).unwrap()));
            }
            if id < 9 {
                assert_eq!(spot(&table, &geometry, id).zone, ZoneId(id));
            }
        }
    }
    board::set_visible_span(0., 1000.);
    board::set_extra_height(0.);
    Ok(())
}

const WIN: &[(u16, u16)] = &[
    (1, 6),
    (2, 8),
    (3, 8),
    (4, 6),
    (6, 7),
    (1, 6),
    (0, 1),
    (1, 6),
    (2, 6),
    (3, 6),
    (3, 8),
    (3, 5),
    (0, 3),
    (2, 5),
    (2, 5),
    (3, 8),
    (4, 5),
    (3, 4),
    (0, 3),
    (3, 7),
    (1, 3),
    (0, 3),
    (0, 6),
    (1, 4),
    (2, 7),
    (5, 8),
];

#[test]
fn simple_pairs_seed_4_wins_through_the_shared_controller() -> std::io::Result<()> {
    let mut table = GenericTable::new(SIMPLE_PAIRS, 4)?;
    let geometry = GenericBoard::for_game(&table.game);
    let stock = table.game.spec().first_of(ZoneRole::Stock).unwrap();
    let discard = table.game.spec().first_of(ZoneRole::Discard).unwrap();
    for (i, &(a, b)) in WIN.iter().enumerate() {
        let before = table.game.clone();
        let from = spot(&table, &geometry, a);
        let to = spot(&table, &geometry, b);
        table.transfer(from, to);
        assert_eq!(table.game.zone(discard).len(), (i + 1) * 2);
        if i == 21 {
            assert_eq!(before.zone(stock).len(), 1);
            let final_card = before.zone(stock)[0].instance;
            assert!(table.game.zone(stock).is_empty());
            assert_eq!(table.game.zone(ZoneId(a))[0].instance, final_card);
            assert!(table.game.zone(ZoneId(b)).is_empty());
            let after = table.game.clone();
            table.undo();
            assert_eq!(table.game.view(), before.view());
            table.redo();
            assert_eq!(table.game.view(), after.view());
        }
    }
    assert_eq!(table.game.outcome(), Outcome::Won);
    assert_eq!(table.observe_win().unwrap().moves, 26);
    assert_eq!(
        table
            .game
            .zone(discard)
            .iter()
            .map(|c| c.instance.0)
            .collect::<std::collections::BTreeSet<_>>(),
        (0..52).collect()
    );
    Ok(())
}

#[test]
fn simple_pairs_auto_only_uses_a_complete_visible_pairs_line() -> std::io::Result<()> {
    let mut table = GenericTable::new(SIMPLE_PAIRS, 4)?;
    assert!(table
        .game
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::Pair(..))));
    table.toggle_autoplay();
    table.advance_autoplay(0., false);
    assert_eq!(table.game.move_count(), 0);
    assert!(table.autoplay_enabled() && table.autoplay);
    let geometry = GenericBoard::for_game(&table.game);
    for &(a, b) in &WIN[..22] {
        let from = spot(&table, &geometry, a);
        let to = spot(&table, &geometry, b);
        table.transfer(from, to);
    }
    assert_eq!(table.game.move_count(), 22);
    assert!(!table.autoplay, "manual input temporarily interrupts Auto");
    let before = table.game.clone();
    let plan = assist::removal_finish_plan(&table.game).expect("winning removal-only suffix");
    assert_eq!(plan.len(), 4);
    assert_eq!(table.game.view(), before.view());
    table.advance_autoplay(1., true);
    assert_eq!(table.game.view(), before.view());
    table.advance_autoplay(2., false);
    assert!(table.autoplay_enabled() && table.autoplay);
    assert_eq!(table.game.view(), before.view());
    let mut expected = before;
    for (i, &action) in plan.iter().enumerate() {
        expected.apply(action).unwrap();
        table.advance_autoplay(3. + i as f64, false);
        assert_eq!(table.game.move_count(), 23 + i);
        assert_eq!(table.game.view(), expected.view());
    }
    assert!(table.game.is_won());
    table.undo();
    assert!(!table.game.is_won());
    assert!(table.autoplay_enabled());
    Ok(())
}
