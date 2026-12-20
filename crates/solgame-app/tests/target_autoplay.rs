use solgame_app::generic_table::GenericTable;
use solgame_core::engine::{
    assist, golf::GOLF_RUSH, tripeaks::TRIPEAKS_NON_WRAPPING, Action, Game as _, ZoneId, ZoneRole,
};

fn move_to(from: i32, to: ZoneId) -> Action {
    if from == -1 {
        Action::Draw
    } else {
        Action::Move {
            from: ZoneId(from as u16),
            to,
            count: 1,
        }
    }
}

fn play_prefix(table: &mut GenericTable, prefix: &[i32]) -> ZoneId {
    let waste = table.game.spec().first_of(ZoneRole::Waste).unwrap();
    for &from in prefix {
        table.execute(move_to(from, waste)).unwrap();
    }
    waste
}

#[test]
fn golf_rush_auto_plays_a_proven_visible_finish_one_move_at_a_time() -> std::io::Result<()> {
    const PREFIX: &[i32] = &[
        5, 3, 3, 4, -1, 8, 2, -1, 7, -1, 7, 5, -1, 6, 4, -1, 4, -1, -1, 7, 7, -1, 6, 8, 5, 5, -1,
        -1, -1, -1, -1, -1, 7, 8, -1, -1, -1, 8, 7, 8, -1, -1, -1, -1, 6, 8, -1, -1,
    ];
    let mut table = GenericTable::new(GOLF_RUSH, 74)?;
    let stock = table.game.spec().first_of(ZoneRole::Stock).unwrap();
    let waste = play_prefix(&mut table, &PREFIX[..PREFIX.len() - 1]);
    assert_eq!(table.game.zone(stock).len(), 1);
    table.toggle_autoplay();
    table.advance_autoplay(0., false);
    assert_eq!(table.game.move_count(), PREFIX.len() - 1);
    assert!(table.autoplay_enabled() && table.autoplay);
    table.execute(Action::Draw).unwrap();
    assert!(table.game.zone(stock).is_empty());

    let mut expected = table.game.clone();
    let expected_moves = [6, 8, 6].map(|from| move_to(from, waste));
    assert_eq!(
        assist::target_finish_plan(&table.game),
        Some(expected_moves.to_vec())
    );
    assert_eq!(table.game.view(), expected.view());
    for (i, action) in expected_moves.into_iter().enumerate() {
        expected.apply(action).unwrap();
        table.advance_autoplay(1. + 10. * i as f64, false);
        assert_eq!(table.game.move_count(), PREFIX.len() + i + 1);
        assert_eq!(table.game.view(), expected.view());
    }
    assert!(table.game.is_won());
    assert_eq!(table.game.zone(waste).len(), 52);
    table.undo();
    assert!(!table.game.is_won());
    assert!(table.autoplay_enabled() && !table.autoplay);
    Ok(())
}

#[test]
fn golf_rush_auto_does_not_play_the_prefix_of_a_losing_line() -> std::io::Result<()> {
    const PREFIX: &[i32] = &[
        5, 7, 4, -1, 7, 5, 8, -1, -1, 5, -1, 2, 4, 6, -1, 3, 7, 8, -1, 3, -1, -1, -1, -1, 8, -1,
        -1, 4, 5, -1, 8, -1, -1, -1, 8, -1, -1, 6, -1, -1, 8, -1, -1, -1,
    ];
    let mut table = GenericTable::new(GOLF_RUSH, 2)?;
    play_prefix(&mut table, PREFIX);
    let initial = table.game.clone();
    assert!(initial.view().zones.iter().all(|zone| {
        (zone.role != ZoneRole::Stock || zone.cards.is_empty())
            && zone.cards.iter().all(|card| card.face_up)
    }));
    assert!(initial
        .legal_actions()
        .iter()
        .any(|action| matches!(action, Action::Move { .. })));
    assert!(assist::target_finish_plan(&initial).is_none());
    table.toggle_autoplay();
    for time in [0., 1., 5.] {
        table.advance_autoplay(time, false);
        assert_eq!(table.game.view(), initial.view());
        assert!(table.autoplay_enabled() && table.autoplay);
    }
    Ok(())
}

#[test]
fn tripeaks_auto_cannot_use_covered_hidden_cards_to_prove_the_finish() -> std::io::Result<()> {
    let mut table = (0..32)
        .find_map(|seed| {
            let mut candidate = GenericTable::new(TRIPEAKS_NON_WRAPPING, seed).unwrap();
            while candidate.execute(Action::Draw).is_ok() {}
            candidate
                .game
                .legal_actions()
                .iter()
                .any(|action| matches!(action, Action::Move { .. }))
                .then_some(candidate)
        })
        .expect("seed with a legal move after manually exhausting stock");
    let initial = table.game.clone();
    assert!(initial
        .zone(initial.spec().first_of(ZoneRole::Stock).unwrap())
        .is_empty());
    assert!(initial.view().zones.iter().any(|zone| {
        zone.role == ZoneRole::Pyramid && zone.cards.iter().any(|card| !card.face_up)
    }));
    assert!(assist::target_finish_plan(&initial).is_none());
    table.toggle_autoplay();
    table.advance_autoplay(0., false);
    assert_eq!(table.game.view(), initial.view());
    assert!(table.autoplay_enabled() && table.autoplay);
    Ok(())
}

#[test]
fn tripeaks_auto_clears_two_visible_peak_tops_after_stock_exhaustion() -> std::io::Result<()> {
    const PREFIX: &[i32] = &[
        28, 25, -1, -1, 24, 22, -1, 26, 16, -1, 27, 18, 29, -1, 19, 15, 20, 17, 21, 8, -1, 9, 12,
        -1, -1, -1, -1, 23, -1, 10, -1, 13, 4, 14, 6, 7, -1, -1, -1, -1, -1, -1, -1, 11, -1, -1,
        -1, 5, -1,
    ];
    let mut table = GenericTable::new(TRIPEAKS_NON_WRAPPING, 972)?;
    let waste = play_prefix(&mut table, PREFIX);
    let initial = table.game.clone();
    let stock = initial.spec().first_of(ZoneRole::Stock).unwrap();
    assert!(initial.zone(stock).is_empty());
    assert!(initial
        .view()
        .zones
        .iter()
        .all(|zone| zone.cards.iter().all(|card| card.face_up)));
    let plan = [move_to(2, waste), move_to(3, waste)];
    assert_eq!(assist::target_finish_plan(&initial), Some(plan.to_vec()));
    let mut expected = initial;
    table.toggle_autoplay();
    for (i, action) in plan.into_iter().enumerate() {
        expected.apply(action).unwrap();
        table.advance_autoplay(i as f64, false);
        assert_eq!(table.game.view(), expected.view());
    }
    assert!(table.game.is_won());
    assert_eq!(table.game.zone(waste).len(), 52);
    Ok(())
}
