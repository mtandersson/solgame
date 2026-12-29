use super::*;

#[test]
fn forced_reveal_option_preview_keeps_safe_auto_separate() {
    let mut look = Appearance::default();
    preview_choice(&mut look, appearance_panel::FORCED_REVEALS, false);
    assert!(look.forced_reveals && !look.auto_move);
    preview_choice(&mut look, 7, false);
    assert!(look.forced_reveals && look.auto_move);
    preview_choice(&mut look, appearance_panel::FORCED_REVEALS, false);
    assert!(!look.forced_reveals && look.auto_move);
    preview_choice(&mut look, 11, false);
    assert!(!look.forced_reveals && !look.auto_move);
}

#[test]
fn free_cells_that_start_filled_are_dealt_after_the_columns() {
    let active = GenericTable::new("eight-off", 33).unwrap();
    let board = GenericBoard::new(&active.game, generic_layout(&active));
    let (zones, _) = generic_deal_piles(&active.game, &board);
    let cells = active.game.spec().zones_of(ZoneRole::Cell);
    let filled = cells
        .iter()
        .filter(|&&zone| !active.game.zone(zone).is_empty())
        .count();
    assert_eq!(filled, 4);
    assert!(zones[zones.len() - filled..]
        .iter()
        .all(|zone| cells.contains(zone)));
}

#[test]
fn even_a_face_up_destination_keeps_its_face_out_of_the_opening_overlay() {
    let mut motion = DealMotion::default();
    motion.begin(false);
    motion.advance(0.005, false);
    let origin = Rect::new(0., 0., 30., 40.);
    use solgame_core::Suit;
    let target = Rect::new(100., 100., 30., 40.);
    let face = solgame_core::Card {
        suit: Suit::Clubs,
        rank: solgame_core::Rank::Ace,
    };
    assert!(!paint_dealt(
        motion,
        origin,
        (0, 1),
        (target, 0.),
        face,
        true
    ));
    let flights = DEALING.with(|d| std::mem::take(&mut *d.borrow_mut()));
    assert_eq!(flights.len(), 1);
    assert_eq!(flights[0].2, None);
    motion.advance(0.0, true);
    assert!(paint_dealt(
        motion,
        origin,
        (0, 1),
        (target, 0.),
        face,
        true
    ));
}

#[cfg(test)]
#[test]
fn trefoil_f7_sends_safe_cards_home_and_never_redeals() {
    assert_eq!(chrome::Tool::Auto.code(), KeyCode::F7);
    let pressed = |key| key == KeyCode::F7;
    assert!(!shared_auto_key(pressed, 1, true));
    assert!(!shared_auto_key(pressed, 2, false));
    let mut table = GenericTable::new("trefoil", 0).unwrap();
    table
        .execute(EngineAction::Move {
            from: ZoneId(10),
            to: ZoneId(2),
            count: 1,
        })
        .unwrap();
    if shared_auto_key(pressed, 1, false) {
        table.toggle_autoplay();
    }
    table.advance_autoplay(1., false);
    assert!(table.autoplay_enabled());
    assert_eq!(table.game.move_count(), 2, "a safe card went home");
    for second in 2..54 {
        table.advance_autoplay(f64::from(second), false);
    }
    assert!(table.game.move_count() < 52);
    assert_eq!(table.game.redeals_used(), 0);
    assert_eq!(
        table.message,
        "No safe foundation moves. Redeals are manual."
    );
}

#[test]
fn question_help_uses_the_layout_character_and_discards_each_frame() {
    use macroquad::miniquad::{EventHandler, KeyMods};
    let mut window = WindowInput {
        focused: true,
        question: false,
        #[cfg(not(target_arch = "wasm32"))]
        pointer_edges: crate::table_input::PointerEdges::default(),
    };
    let shift = KeyMods {
        shift: true,
        ..KeyMods::default()
    };
    // These physical key events stand in for different layouts; the text
    // events are the same, just as they are at Miniquad's Unicode boundary.
    for physical in [KeyCode::Slash, KeyCode::Equal] {
        window.key_down_event(physical, shift, false);
        assert!(!window.question, "physical key is not the shortcut");
        window.char_event('?', shift, false);
        assert!(std::mem::take(&mut window.question));
        assert!(!std::mem::take(&mut window.question));
    }
    window.char_event('/', KeyMods::default(), false);
    window.char_event('?', shift, true);
    assert!(!window.question, "slash and autorepeat do not open Help");
    window.char_event('?', shift, false);
    window.window_minimized_event();
    window.char_event('?', shift, false);
    assert!(!window.question, "unfocused text cannot leak on restore");
}

#[test]
fn question_help_opens_shortcuts_without_changing_the_deal_or_f1_escape() {
    use rules_help::Tab;
    let mut table = GenericTable::new("klondike-draw1", 33).unwrap();
    table.draw();
    let snapshot = table.game.clone();
    let checkpoint = table.save().unwrap();
    let focus = table.focus;

    let (help, requested) = help_panel_route(None, false, false, false, true, true);
    assert!(help == Some(Panel::Help) && requested == Some(Tab::Shortcuts));
    table.set_clock_paused(help.is_some());
    assert!(
        help_panel_route(help, false, false, false, true, true) == (help, Some(Tab::Shortcuts))
    );
    assert!(help_panel_route(help, false, false, true, true, true) == (None, None));
    table.set_clock_paused(false);

    // A competing F1 or Close (the same flag) keeps its old toggle behavior.
    assert!(help_panel_route(None, true, false, false, true, true) == (Some(Panel::Help), None));
    assert!(help_panel_route(help, true, false, false, true, true) == (None, None));
    assert!(Tab::default() == Tab::Rules);
    let options = Some(Panel::Appearance);
    assert!(help_panel_route(options, false, false, false, true, true) == (options, None));
    // Catalog, text inputs, and other ineligible modal routes retain ownership.
    assert!(help_panel_route(None, false, false, false, false, true) == (None, None));

    assert_eq!(table.focus, focus);
    assert_eq!(table.game, snapshot);
    let after = table.save().unwrap();
    assert_eq!(after.attempt, checkpoint.attempt);
    assert_eq!(after.actions, checkpoint.actions);
}

#[test]
fn ranked_hints_cycle_without_playing_and_reset_on_changes() {
    use solgame_core::engine::{assist, klondike::KLONDIKE_DRAW1};
    let mut t = GenericTable::new(KLONDIKE_DRAW1, 5).unwrap();
    let before = t.game.clone();
    let mut hints = Hints::default();
    let ranked = assist::hints(&before);
    assert!(ranked.len() > 1);
    for &expected in ranked.iter().chain(ranked.first()) {
        hints.update(Some(HintRequest::Next), &t.game);
        assert_eq!(hints.actions[hints.index], expected);
        assert!(!hint_rects(&t.game, generic_layout(&t), None, expected).is_empty());
    }
    assert_eq!(before, t.game);
    hints.clear();
    assert!(hints.position.is_none());
    hints.update(Some(HintRequest::Next), &t.game);
    t.draw();
    hints.update(None, &t.game);
    assert!(hints.position.is_none());
    hints.update(Some(HintRequest::Next), &t.game);
    t.undo();
    hints.update(None, &t.game);
    assert!(hints.position.is_none());
}

#[test]
fn super_hint_shows_every_hint_until_the_position_changes() {
    let mut t = GenericTable::new("klondike-draw1", 5).unwrap();
    let mut hints = Hints::default();
    let ask = |hints: &mut Hints, t: &GenericTable, request| hints.update(request, &t.game);
    ask(&mut hints, &t, Some(HintRequest::All));
    assert!(hints.all && hints.actions.len() > 1);
    // Again hides them, and Hint goes on with one at a time.
    ask(&mut hints, &t, Some(HintRequest::All));
    assert!(!hints.all && hints.position.is_none());
    ask(&mut hints, &t, Some(HintRequest::All));
    ask(&mut hints, &t, Some(HintRequest::Next));
    assert!(!hints.all && hints.index == 0 && hints.position.is_some());
    ask(&mut hints, &t, Some(HintRequest::All));
    t.draw();
    ask(&mut hints, &t, None);
    assert!(!hints.all && hints.position.is_none());
}

#[test]
fn terminal_russian_deal_skips_only_the_new_deal_prompt() {
    let mut table = GenericTable::new("russian", 513).unwrap();
    assert_eq!(table.game.outcome(), GenericOutcome::Stuck);
    let mut confirm = None;
    assert!(!command(&mut table, Action::Restart, &mut confirm));
    assert!(confirm == Some(Action::Restart));
    confirm = None;
    let numbers = deal_number::ScriptedDealNumbers::new([513]);
    assert!(command_with(
        &numbers,
        &mut table,
        Action::New,
        &mut confirm
    ));
    assert!(confirm.is_none());
    assert_eq!(table.game.seed(), 514);
    assert_eq!(table.game.spec().id.as_str(), "russian");
}

#[test]
fn rejected_move_and_stock_only_escape_preserve_new_deal_confirmation() {
    let mut table = GenericTable::new("klondike-draw1", 1).unwrap();
    assert_eq!(table.game.legal_actions(), [EngineAction::Draw]);
    assert!(!table.quick_move_at(column_spot(&table, 0, 0), true, true));
    table.draw();
    table.undo();
    assert!(table.can_redo());
    let before = table.game.clone();
    let mut confirm = None;
    assert!(!command(&mut table, Action::New, &mut confirm));
    assert!(confirm == Some(Action::New));
    table.cancel();
    assert_eq!(before, table.game);
    assert!(table.can_redo());
    table.redo();
    assert_eq!(table.game.move_count(), 1);
    table.undo();
    assert_eq!(table.game.move_count(), 0);
}

#[test]
fn status_text_joins_the_outcome_and_focus_unless_the_focus_text_names_the_move() {
    assert_eq!(said("", "Stock, 24 cards".into()), "Stock, 24 cards");
    assert_eq!(
        said("Not a legal move.", "Stock, 24 cards".into()),
        "Not a legal move. Stock, 24 cards"
    );
    assert_eq!(
        said(
            "Stock played.",
            "Drew Six of spades. Stock, 15 cards".into()
        ),
        "Drew Six of spades. Stock, 15 cards"
    );
}

#[test]
fn shared_two_deck_deal_orders_every_tableau_slot_without_dealing_the_stock() {
    let active = GenericTable::new("forty-thieves", 33).unwrap();
    let game = &active.game;
    let board = GenericBoard::new(game, generic_layout(&active));
    let (zones, lens) = generic_deal_piles(game, &board);
    let stock = game.spec().first_of(ZoneRole::Stock).unwrap();
    assert!(!zones.contains(&stock));
    assert_eq!(game.zone(stock).len(), 64);
    let mut ordinals = Vec::new();
    for (column, &len) in lens.iter().enumerate() {
        for index in 0..len {
            ordinals.push(DealMotion::rank(&lens, column, index));
        }
    }
    ordinals.sort_unstable();
    assert_eq!(ordinals, (0..40).collect::<Vec<_>>());
}

#[test]
fn help_key_and_menu_share_modal_transition_and_leave_deal_intact() {
    let mut table = GenericTable::new("klondike-draw1", 33).unwrap();
    table.draw();
    let snapshot = table.game.clone();
    let checkpoint = table.save().unwrap();
    let keyboard = shortcut(true, false, Vec2::ZERO, HELP_RECT);
    let menu = shortcut(false, true, HELP_RECT.center(), HELP_RECT);
    assert!(keyboard && menu);
    for open in [keyboard, menu] {
        let entered = appearance_panel::route(None, open, false, false, true);
        assert!(entered == Some(Panel::Help));
        table.set_clock_paused(entered.is_some());
        let mut tab = rules_help::Tab::default();
        assert!(tab == rules_help::Tab::Rules);
        tab.switch(true, None);
        assert!(tab == rules_help::Tab::Shortcuts);
        let exited = appearance_panel::route(entered, false, false, true, true);
        assert!(exited.is_none());
        table.set_clock_paused(exited.is_some());
    }
    assert_eq!(table.game, snapshot);
    let after = table.save().unwrap();
    assert_eq!(after.attempt, checkpoint.attempt);
    assert_eq!(after.actions, checkpoint.actions);
}

#[test]
fn option_preview_and_default_draw_leave_replay_and_current_deal_intact() {
    let mut look = Appearance::default();
    let mut table = GenericTable::new("klondike-draw1", 17).unwrap();
    let mut confirm = Some(Action::Restart);
    preview_choice(&mut look, 10, false);
    preview_choice(&mut look, appearance_panel::STYLE, true);
    assert_eq!(look.visual.style, palette::Style::Classic);
    preview_choice(&mut look, appearance_panel::MODE, true);
    assert_eq!(look.visual.mode, palette::Mode::Dark);
    assert_eq!(look.draw, DrawProfile::Three);
    assert_eq!(appearance::default_draw(), DrawProfile::One);
    look.publish();
    assert!(command(&mut table, Action::Restart, &mut confirm));
    assert_eq!(table.klondike_draw(), Some(DrawProfile::One));
    confirm = Some(Action::New);
    assert!(command(&mut table, Action::New, &mut confirm));
    assert_eq!(table.klondike_draw(), Some(DrawProfile::Three));
    look.auto_move = true;
    look.drop_hints = true;
    preview_choice(&mut look, 11, false);
    assert_eq!(look, Appearance::default());
    look.publish();
}
