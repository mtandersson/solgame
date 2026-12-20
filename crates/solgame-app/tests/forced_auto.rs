use solgame_app::{
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::engine::{
    clock::CLOCK, trusty_twelve::TRUSTY_TWELVE, Action, Game as _, Outcome, ZoneId, ZoneRole,
};

fn exposed(table: &GenericTable) -> usize {
    table
        .game
        .view()
        .zones
        .iter()
        .flat_map(|zone| zone.cards)
        .filter(|card| card.face_up)
        .count()
}

#[test]
fn forced_clock_turn_is_opt_in_paced_and_identical_to_the_manual_turn() -> std::io::Result<()> {
    let mut table = GenericTable::new(CLOCK, 4)?;
    table.set_forced_reveals(true);
    table.advance_autoplay(1., false);
    assert!(!table.autoplay_enabled());
    assert_eq!(exposed(&table), 0);

    table.toggle_autoplay();
    table.advance_autoplay(10., true); // A held gesture, modal, or Pause.
    table.advance_autoplay(10.21, false);
    assert_eq!(table.game.move_count(), 0);
    table.advance_autoplay(10.23, false);
    assert_eq!(table.game.move_count(), 1);
    assert_eq!(exposed(&table), 1);
    table.advance_autoplay(10.23, false);
    assert_eq!(table.game.move_count(), 1);

    // Check action identity only after both turns actually resolved. Do not
    // request the next legal move (its target reveals the hidden rank).
    let mut manual = GenericTable::new(CLOCK, 4)?;
    manual.activate(manual.focus);
    assert_eq!(table.save()?.actions, manual.save()?.actions);

    table.set_forced_reveals(false);
    table.advance_autoplay(11., false);
    table.advance_autoplay(12., false);
    assert!(table.autoplay_enabled() && table.autoplay);
    assert_eq!(table.game.move_count(), 1);
    assert_eq!(exposed(&table), 1);

    // Switching the preference while waiting clears the no-proof result
    // without forcing the user to toggle Auto again.
    table.set_forced_reveals(true);
    table.advance_autoplay(13., false);
    assert_eq!(table.game.move_count(), 2);
    assert_eq!(exposed(&table), 2);

    let checkpoint = table.save()?;
    table.undo();
    assert_eq!(exposed(&table), 1);
    assert!(table.autoplay_enabled() && !table.autoplay);
    table.advance_autoplay(100., false);
    assert_eq!(table.game.move_count(), 1);
    table.redo();
    assert_eq!(table.save()?.actions, checkpoint.actions);
    table.advance_autoplay(101., false);
    assert_eq!(table.game.move_count(), 2);

    let history = History::new(std::env::temp_dir().join("solgame-forced-clock-test"));
    let mut resumed = GenericTable::from_save(checkpoint, &history)?;
    resumed.inherit_autoplay(true, false);
    resumed.set_forced_reveals(true);
    resumed.advance_autoplay(200., false);
    assert!(resumed.autoplay_enabled() && !resumed.autoplay);
    assert_eq!(resumed.game.move_count(), 2);
    resumed.toggle_autoplay();
    resumed.toggle_autoplay();
    for time in 201..260 {
        resumed.advance_autoplay(f64::from(time), false);
    }
    assert!(resumed.autoplay_enabled() && !resumed.autoplay);
    assert!(!resumed.game.clock_can_turn());
    assert_ne!(resumed.game.outcome(), Outcome::Playing);
    let at_end = resumed.game.move_count();
    resumed.advance_autoplay(1000., false);
    assert_eq!(resumed.game.move_count(), at_end);
    Ok(())
}

fn spot(zone: ZoneId) -> Spot {
    Spot { zone, index: 0 }
}

#[test]
fn forced_trusty_refill_plays_the_only_move_then_waits_when_moves_are_ambiguous(
) -> std::io::Result<()> {
    // At 5459 only the visible Three on 10 fits the Four on 7; refilling
    // that source exposes a Five that has two different Six destinations.
    let mut table = GenericTable::new(TRUSTY_TWELVE, 5459)?;
    let columns = table.game.spec().zones_of(ZoneRole::Tableau);
    let stock = table.game.spec().first_of(ZoneRole::Stock).unwrap();
    let action = Action::Move {
        from: columns[9],
        to: columns[6],
        count: 1,
    };
    assert_eq!(table.game.legal_actions(), [action]);
    assert_eq!(table.game.zone(stock).len(), 40);

    table.set_forced_reveals(true);
    table.advance_autoplay(1., false);
    assert!(!table.autoplay_enabled());
    assert_eq!(table.game.move_count(), 0);
    table.toggle_autoplay();
    table.advance_autoplay(10., true);
    table.advance_autoplay(10.21, false);
    assert_eq!(table.game.zone(stock).len(), 40);
    table.advance_autoplay(10.23, false);
    assert_eq!(table.game.move_count(), 1);
    assert_eq!(table.game.zone(stock).len(), 39);
    assert_eq!(table.save()?.actions, [action]);
    assert!(table.game.zone(columns[9])[0].face_up);
    assert_eq!(table.game.legal_actions().len(), 2);

    for now in [10.23, 11., 12., 50.] {
        table.advance_autoplay(now, false);
        assert!(table.autoplay_enabled() && table.autoplay);
        assert_eq!(table.game.move_count(), 1);
        assert_eq!(table.game.zone(stock).len(), 39);
    }
    table.undo();
    assert_eq!(table.game.zone(stock).len(), 40);
    assert!(table.autoplay_enabled() && !table.autoplay);
    table.advance_autoplay(100., false);
    assert_eq!(table.game.move_count(), 0);
    Ok(())
}

#[test]
fn forced_trusty_auto_refuses_a_sole_move_that_would_not_refill() -> std::io::Result<()> {
    let mut table = GenericTable::new(TRUSTY_TWELVE, 1537)?;
    let columns = table.game.spec().zones_of(ZoneRole::Tableau);
    let stock = table.game.spec().first_of(ZoneRole::Stock).unwrap();
    table.transfer(spot(columns[11]), spot(columns[0]));
    assert_eq!(table.game.move_count(), 1);
    assert_eq!(table.game.zone(columns[0]).len(), 2);
    assert_eq!(
        table.game.legal_actions(),
        [Action::Move {
            from: columns[0],
            to: columns[1],
            count: 1
        }]
    );
    let remaining_stock = table.game.zone(stock).len();
    table.set_forced_reveals(true);
    table.toggle_autoplay();
    for time in [1., 2., 4.] {
        table.advance_autoplay(time, false);
        assert!(table.autoplay_enabled() && table.autoplay);
        assert_eq!(table.game.move_count(), 1);
        assert_eq!(table.game.zone(stock).len(), remaining_stock);
    }
    Ok(())
}
