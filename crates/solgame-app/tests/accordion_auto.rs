use solgame_app::generic_table::GenericTable;
use solgame_core::engine::{accordion::ACCORDION, assist, Action, Game as _, ZoneId, ZoneRole};

#[test]
fn accordion_auto_proves_and_replays_the_entire_visible_merge() -> std::io::Result<()> {
    let mut table = GenericTable::new(ACCORDION, 5514)?;
    let tableau = table.game.spec().zones_of(ZoneRole::Tableau);
    let initial = table.game.clone();
    let mut simulation = initial.clone();
    let plan = assist::pile_merge_finish_plan(&initial).expect("known greedy win");
    assert_eq!(plan.len(), 51);
    assert_eq!(
        plan[0],
        Action::Move {
            from: ZoneId(3),
            to: ZoneId(0),
            count: 1
        }
    );
    let snapshot = table.save()?;
    table.toggle_autoplay();
    // Block a tick, then allow one move. A second tick at the same time
    // must not move again, even when a complete proof is ready.
    table.advance_autoplay(0., true);
    assert_eq!(table.game, initial);
    for (i, action) in plan.into_iter().enumerate() {
        let t = 20. + 10. * i as f64;
        assert_eq!(Some(&action), simulation.legal_actions().first());
        simulation.apply(action).unwrap();
        table.advance_autoplay(t, false);
        assert_eq!(table.game, simulation);
        table.advance_autoplay(t, false);
        assert_eq!(table.game.move_count(), i + 1);
        assert_eq!(table.game.view(), simulation.view());
        assert_eq!(table.message, "Safe piles merged.");
        assert_eq!(
            tableau
                .iter()
                .filter(|&&id| !table.game.zone(id).is_empty())
                .count(),
            51 - i
        );
        let mut cards: Vec<_> = tableau
            .iter()
            .flat_map(|&id| table.game.zone(id))
            .map(|card| card.instance.0)
            .collect();
        cards.sort_unstable();
        assert_eq!(cards, (0..52).collect::<Vec<_>>());
    }
    assert!(table.game.is_won());
    table.undo();
    assert!(!table.game.is_won());
    assert!(table.autoplay_enabled() && !table.autoplay);
    table.advance_autoplay(900., false);
    assert_eq!(table.game.move_count(), 50);
    let saved = table.save()?;
    assert_eq!(snapshot.attempt, saved.attempt);
    table.redo();
    assert_eq!(table.game, simulation);
    assert!(table.game.is_won());
    assert_eq!(table.observe_win().unwrap().moves, 51);
    assert!(table.observe_win().is_none());
    Ok(())
}

#[test]
fn accordion_auto_declines_a_legal_but_losing_merge_prefix() -> std::io::Result<()> {
    let mut table = GenericTable::new(ACCORDION, 0)?;
    let before = table.game.clone();
    let action = before.legal_actions()[0];
    let mut losing = before.clone();
    while let Some(action) = losing.legal_actions().first().copied() {
        losing.apply(action).unwrap();
    }
    assert_eq!(losing.move_count(), 39);
    assert!(!losing.is_won());
    assert!(assist::pile_merge_finish_plan(&before).is_none());
    table.toggle_autoplay();
    for now in [0., 1., 50., 100.] {
        table.advance_autoplay(now, false);
        assert!(table.autoplay_enabled());
        assert_eq!(table.game, before);
    }
    // A real user move still works while Auto is waiting.
    table.execute(action).unwrap();
    assert_eq!(table.game.move_count(), 1);
    table.advance_autoplay(101., false);
    assert_eq!(table.game.move_count(), 1);
    assert!(table.autoplay_enabled());
    Ok(())
}
