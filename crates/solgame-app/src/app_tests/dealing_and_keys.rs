use super::*;

#[test]
fn spider_stock_row_uses_authoritative_cards_and_shared_endpoints() {
    for id in ["spider-1suit", "spider-2suit"] {
        let mut active = GenericTable::new(id, 42).unwrap();
        let mut motion = DealMotion::default();
        active.draw();
        animate_table(&mut active, &mut motion, false);
        assert!(motion.is_spider_stock_row());
        let columns = active.game.spec().zones_of(ZoneRole::Tableau);
        let board = GenericBoard::new(&active.game, generic_layout(&active));
        let stock = active.game.spec().first_of(ZoneRole::Stock).unwrap();
        assert_eq!(active.game.zone(stock).len(), 40);

        let deck = board.slot(stock).unwrap();
        let count = columns.len();
        let mut projected = Vec::new();
        for (col, &zone) in columns.iter().enumerate() {
            let target = *board.card_rects(&active.game, zone).last().unwrap();
            assert_ne!(deck, target);
            let tail = *active.game.zone(zone).last().unwrap();
            assert!(tail.face_up);
            assert_eq!(motion.place(deck, col, count, target), Dealt::Waiting);
            projected.push((target, tail));
        }
        motion.advance(0.005, false);
        for (col, (target, tail)) in projected.iter().enumerate().take(2) {
            assert!(!paint_dealt(
                motion,
                deck,
                (col, count),
                (*target, 0.),
                tail.card,
                tail.face_up,
            ));
        }
        let flights = DEALING.with(|d| std::mem::take(&mut *d.borrow_mut()));
        assert_eq!(flights.len(), 1);
        let (origin, _, face) = flights[0];
        assert!((origin.x - deck.x).abs() < 5.);
        assert_eq!(face, Some(projected[0].1.card));

        for _ in 0..30 {
            motion.advance(0.05, false);
        }
        assert!(!motion.is_spider_stock_row());
        for (col, (target, _)) in projected.into_iter().enumerate() {
            assert_eq!(motion.place(deck, col, count, target), Dealt::Landed);
        }
    }
}

#[test]
fn spider_stock_invalid_reduced_undo_and_resume_do_not_start_animation() {
    let mut active = GenericTable::new("spider-1suit", 42).unwrap();
    let mut motion = DealMotion::default();
    for _ in 0..5 {
        active.draw();
        animate_table(&mut active, &mut motion, true);
        assert!(!motion.active());
    }
    let history = History::new(
        std::env::temp_dir().join(format!("solgame-spider-row-{}", std::process::id())),
    );
    let save = active.save().unwrap();
    let mut resumed = GenericTable::from_save(save, &history).unwrap();
    animate_table(&mut resumed, &mut motion, false);
    assert!(!motion.active(), "resuming replays no animation");
    resumed.undo();
    animate_table(&mut resumed, &mut motion, false);
    assert!(!motion.active());
    // Redoing a full row deals it again on screen.
    resumed.redo();
    animate_table(&mut resumed, &mut motion, false);
    assert!(motion.is_spider_stock_row());
}

#[test]
fn foundation_pulse_uses_committed_quick_move_and_autoplay_results() {
    for quick in [true, false] {
        let mut table = GenericTable::new("klondike-draw1", 5).unwrap();
        let mut pulse = FoundationMotion::default();
        let before = FoundationMotion::lengths(&table.game);
        if quick {
            table.activate(column_spot(&table, 2, 2)); // Exposed heart ace.
            table.quick_move();
        } else {
            table.toggle_autoplay();
            pulse.observe(before, FoundationMotion::lengths(&table.game), 1.0);
            assert_eq!(pulse.active(1.0).count(), 0); // Toggle alone is not a placement.
            table.tick_autoplay();
        }
        pulse.observe(before, FoundationMotion::lengths(&table.game), 1.1);
        let after = table.game.clone();
        assert_eq!(pulse.active(1.1).count(), 1);
        assert_eq!(after, table.game);
        table.undo();
        pulse.clear();
        assert_eq!(pulse.active(1.1).count(), 0);
        assert_eq!(before, FoundationMotion::lengths(&table.game));
    }
}

#[test]
fn rules_require_confirmation_and_replay_keeps_profile() {
    let mut table = GenericTable::new("klondike-draw1", 42).unwrap();
    let mut confirm = None;
    table.draw();
    let original = table.game.clone();
    let numbers = deal_number::ScriptedDealNumbers::new([42]);
    assert!(!command_with(
        &numbers,
        &mut table,
        Action::Rules,
        &mut confirm
    ));
    assert_eq!(numbers.remaining(), 1);
    assert!(confirm == Some(Action::Rules));
    assert_eq!(table.game, original);
    assert!(command_with(
        &numbers,
        &mut table,
        Action::Rules,
        &mut confirm
    ));
    assert!(confirm.is_none());
    assert_eq!(table.klondike_draw(), Some(DrawProfile::Three));
    assert_eq!(table.game.seed(), 43);
    let waste = table.game.spec().first_of(ZoneRole::Waste).unwrap();
    table.draw();
    assert_eq!(table.game.zone(waste).len(), 3);
    command_with(&numbers, &mut table, Action::Restart, &mut confirm);
    command_with(&numbers, &mut table, Action::Restart, &mut confirm);
    assert_eq!(table.klondike_draw(), Some(DrawProfile::Three));
    assert_eq!(
        table.attempt_state().1,
        None,
        "a restarted deal is untouched"
    );
    assert_eq!(table.progress().deal.variant, SpecGame::DRAW_THREE);
    assert_eq!(table.progress().deal.seed, 43);
    assert!(table.game.zone(waste).is_empty());
}

#[test]
fn only_waste_top_is_interactive() {
    let mut table = GenericTable::new("klondike-draw3", 42).unwrap();
    table.draw();
    table.draw();
    let waste = table.game.spec().first_of(ZoneRole::Waste).unwrap();
    assert_eq!(table.game.zone(waste).len(), 6);
    assert_eq!(table.game.waste_fan(), 3);
    let rects =
        GenericBoard::new(&table.game, generic_layout(&table)).card_rects(&table.game, waste);
    for r in &rects[3..5] {
        assert_eq!(generic_hit(&table, vec2(r.x + 10., r.y + 10.)), None);
    }
    let r = rects[5];
    assert_eq!(
        generic_hit(&table, vec2(r.x + 10., r.y + 10.)).map(|spot| spot.zone),
        Some(waste)
    );
}
