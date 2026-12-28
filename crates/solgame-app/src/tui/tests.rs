use super::*;
use ratatui::{backend::TestBackend, Terminal};
use solgame_core::engine::ZoneRole;

fn app(game: &str, seed: u64) -> App {
    let folder = std::env::temp_dir().join(format!("solgame-tui-{}", std::process::id()));
    let table = GenericTable::new(game, seed).unwrap();
    App::new(table, Ok(History::new(folder)), false)
}

fn press(app: &mut App, code: KeyCode) {
    app.key(KeyEvent::new(code, KeyModifiers::NONE));
}

fn screen(app: &App, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| app.draw(frame)).unwrap();
    terminal.backend().to_string()
}

#[test]
fn every_game_shows_the_focused_pile_where_a_click_finds_it() {
    // Small enough that large tables scroll.
    let area = Rect::new(0, 1, 80, 21);
    for &game in SpecGame::all() {
        let mut table = GenericTable::new(game.id(), 1).unwrap();
        let first = table.focus;
        loop {
            let board = Board::new(&table, area);
            let mut cells = area.positions();
            let found = cells.any(|at| {
                board
                    .hit(at.x, at.y)
                    .is_some_and(|spot| spot.zone == table.focus.zone)
            });
            assert!(found, "{} hides {:?}", game.id(), table.focus);
            table.change_pile(1);
            if table.focus.zone == first.zone {
                break;
            }
        }
    }
}

#[test]
fn a_click_on_a_covered_card_finds_that_card() {
    let table = GenericTable::new("freecell", 1).unwrap();
    let area = Rect::new(0, 0, 80, 40);
    let board = Board::new(&table, area);
    let column = table.game.spec().first_of(ZoneRole::Tableau);
    let found: std::collections::BTreeSet<usize> = area
        .positions()
        .filter_map(|at| board.hit(at.x, at.y))
        .filter(|spot| Some(spot.zone) == column)
        .map(|spot| spot.index)
        .collect();
    assert_eq!(
        found.into_iter().collect::<Vec<_>>(),
        (0..7).collect::<Vec<_>>()
    );
}

#[test]
fn a_deal_is_drawn_and_played_with_the_keys() {
    let mut app = app("klondike-draw1", 5);
    assert!(screen(&app, 80, 24).contains("Klondike"));
    press(&mut app, KeyCode::Char('d'));
    assert_eq!(app.table.game.move_count(), 1);
    press(&mut app, KeyCode::Char('u'));
    assert_eq!(app.table.game.move_count(), 0);
    press(&mut app, KeyCode::Char('h'));
    assert!(screen(&app, 80, 24).contains("Hint"));
}

#[test]
fn a_deal_in_progress_is_left_only_on_the_second_press() {
    crate::appearance::Appearance::default().publish();
    let mut app = app("klondike-draw1", 5);
    app.numbers = Box::new(deal_number::ScriptedDealNumbers::new([4]));
    press(&mut app, KeyCode::Char('d'));
    press(&mut app, KeyCode::Char('n'));
    assert_eq!(app.table.game.seed(), 5);
    assert!(screen(&app, 80, 24).contains("Press N again"));
    assert_eq!(app.table.game.move_count(), 1);
    press(&mut app, KeyCode::Char('n'));
    assert_eq!(app.table.game.move_count(), 0);
    assert_eq!(app.table.game.seed(), 6);
}

#[test]
fn the_list_finds_a_game_by_its_name() {
    let mut app = app("klondike-draw1", 5);
    press(&mut app, KeyCode::Char('g'));
    for letter in "pyramid".chars() {
        press(&mut app, KeyCode::Char(letter));
    }
    assert!(screen(&app, 80, 24).contains("Pyramid"));
    let chooser = app.chooser.as_mut().unwrap();
    let choice = chooser.key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert!(matches!(choice, Choice::Play(game) if game.title().starts_with("Pyramid")));
}

#[test]
fn only_the_top_card_of_a_draw_can_be_clicked() {
    let mut app = app("klondike-draw3", 5);
    press(&mut app, KeyCode::Char('d'));
    let area = Rect::new(0, 0, 80, 24);
    let board = Board::new(&app.table, area);
    let waste = app.table.game.spec().first_of(ZoneRole::Waste);
    let mut clicked = area
        .positions()
        .filter_map(|at| board.hit(at.x, at.y))
        .filter(|spot| Some(spot.zone) == waste)
        .peekable();
    assert!(clicked.peek().is_some());
    assert!(clicked.all(|spot| spot.index == 2));
}

#[test]
fn auto_goes_on_at_the_next_move_after_an_undo() {
    let clock = std::sync::Arc::new(solgame_app::clock::ManualClock::default());
    let table = GenericTable::new_with_clock("klondike-draw1", 5, clock.clone()).unwrap();
    let mut app = App::new(table, Err(io::Error::other("no history")), true);
    app.table.inherit_autoplay(true, true);
    for key in ['d', 'u'] {
        press(&mut app, KeyCode::Char(key));
        app.tick();
    }
    let home = app.table.game.cards_home();
    clock.advance(Duration::from_millis(300));
    app.tick();
    assert_eq!(app.table.game.cards_home(), home, "paused by the undo");
    press(&mut app, KeyCode::Char('d'));
    app.tick();
    // The ace of hearts is open in this deal.
    for _ in 0..3 {
        clock.advance(Duration::from_millis(300));
        app.tick();
    }
    assert!(app.table.game.cards_home() > home);
}

#[test]
fn terminal_win_reports_storage_failure_once_without_opening_a_window_dialog() {
    let mut app = app("klondike-draw1", 5);
    app.history = Err(io::Error::other("history unavailable"));
    crate::frontend::play_until(&mut app.table, |_| false);
    app.settle_win();
    assert!(app.unrecorded_win);
    assert_eq!(
        app.error.take().as_deref(),
        Some("This win could not be recorded.")
    );
    app.settle_win();
    assert!(app.error.is_none());
    #[cfg(feature = "window")]
    assert!(!crate::win_dialog::pending());
}

#[test]
fn finish_waits_for_the_table_clock() {
    let clock = std::sync::Arc::new(solgame_app::clock::ManualClock::default());
    let mut table = GenericTable::new_with_clock("klondike-draw1", 5, clock.clone()).unwrap();
    crate::frontend::play_until(&mut table, |table| {
        solgame_core::engine::assist::finish_plan(&table.game).is_some_and(|plan| plan.len() > 2)
    });
    table.toggle_finish();
    let mut app = App::new(table, Err(io::Error::other("no history")), false);
    app.tick();
    let remaining = app.table.finish_remaining();
    assert!(remaining >= 2);
    clock.advance(Duration::from_millis(149));
    app.tick();
    assert_eq!(app.table.finish_remaining(), remaining);
    clock.advance(Duration::from_millis(1));
    app.tick();
    assert_eq!(app.table.finish_remaining(), remaining - 1);
}

fn pointer_modes() -> impl Iterator<Item = bool> {
    [false, true]
        .into_iter()
        .filter(|graphics| !graphics || cfg!(feature = "tui-graphics"))
}

fn show_pointer_board(app: &mut App, area: Rect) {
    #[cfg(feature = "tui-graphics")]
    {
        let drag = app.drag_visual();
        if let Some(graphics) = &mut app.graphics {
            graphics.show_for_test(
                &app.table,
                app.hints.actions.get(app.hints.index).copied(),
                parts(area)[1],
                app.chooser.is_none() && app.help.is_none(),
                drag,
            );
        }
    }
    #[cfg(not(feature = "tui-graphics"))]
    let _ = (app, area);
}

fn pointer_app(id: &str, seed: u64, graphical: bool, area: Rect) -> App {
    let table = GenericTable::new(id, seed).unwrap();
    // An isolated test must not touch the user's persistent game records.
    let mut app = App::new(table, Err(io::Error::other("no history")), false);
    app.table.inherit_autoplay(false, false);
    #[cfg(feature = "tui-graphics")]
    if graphical {
        app.graphics = Some(graphics::Graphics::for_test());
    }
    let _ = graphical;
    show_pointer_board(&mut app, area);
    app
}

fn pointer_at(app: &App, area: Rect, spot: Spot) -> Option<(u16, u16)> {
    let middle = parts(area)[1];
    let board = app.board(middle);
    middle
        .positions()
        .find(|at| board.hit(at.x, at.y) == Some(spot))
        .map(|at| (at.x, at.y))
}

fn pointer(app: &mut App, area: Rect, kind: MouseEventKind, at: (u16, u16)) {
    app.event(
        Event::Mouse(ratatui::crossterm::event::MouseEvent {
            kind,
            column: at.0,
            row: at.1,
            modifiers: KeyModifiers::NONE,
        }),
        area,
    );
    show_pointer_board(app, area);
}

fn drag(app: &mut App, area: Rect, from: (u16, u16), to: (u16, u16)) {
    pointer(app, area, MouseEventKind::Down(MouseButton::Left), from);
    pointer(app, area, MouseEventKind::Drag(MouseButton::Left), to);
    assert!(
        app.drag_visual().is_some(),
        "liftable cards should show a drag preview"
    );
    pointer(app, area, MouseEventKind::Up(MouseButton::Left), to);
    assert!(app.mouse_press.is_none());
}

#[test]
fn freecell_drag_commits_once_on_release_and_clicks_still_work() {
    let area = Rect::new(0, 0, 100, 34);
    for mode in pointer_modes() {
        let mut app = pointer_app("freecell", 42, mode, area);
        let zone = app.table.game.spec().first_of(ZoneRole::Tableau).unwrap();
        let cell = app.table.game.spec().first_of(ZoneRole::Cell).unwrap();
        let from = Spot {
            zone,
            index: app.table.game.zone(zone).len() - 1,
        };
        let to = Spot {
            zone: cell,
            index: 0,
        };
        let at = pointer_at(&app, area, from).unwrap();
        let target = pointer_at(&app, area, to).unwrap();
        let before = app.table.game.clone();
        let face = before.zone(zone)[from.index].card;
        pointer(&mut app, area, MouseEventKind::Down(MouseButton::Left), at);
        assert_eq!(app.table.game, before);
        pointer(
            &mut app,
            area,
            MouseEventKind::Drag(MouseButton::Left),
            target,
        );
        assert!(app.drag_visual().is_some());
        assert_eq!(app.table.game, before);
        app.tick();
        assert_eq!(app.table.game, before);
        pointer(
            &mut app,
            area,
            MouseEventKind::Up(MouseButton::Left),
            target,
        );
        assert_eq!(app.table.game.zone(cell)[0].card, face);
        assert_eq!(app.table.game.move_count(), 1);
        press(&mut app, KeyCode::Char('u'));
        assert_eq!(app.table.game.zone(zone), before.zone(zone));
        assert!(app.table.game.zone(cell).is_empty());
        show_pointer_board(&mut app, area);
        let at = pointer_at(&app, area, from).unwrap();
        let target = pointer_at(&app, area, to).unwrap();
        for point in [at, target] {
            pointer(
                &mut app,
                area,
                MouseEventKind::Down(MouseButton::Left),
                point,
            );
            pointer(&mut app, area, MouseEventKind::Up(MouseButton::Left), point);
        }
        assert_eq!(app.table.game.zone(cell)[0].card, face);
    }
}

#[test]
fn legal_freecell_stack_transfers_as_one_engine_move() {
    let (seed, action) = (0..256).find_map(|seed| {
        let table = GenericTable::new("freecell", seed).unwrap();
        table.game.legal_actions().into_iter().find(|action| {
            matches!(action, solgame_core::engine::Action::Move { count, .. } | solgame_core::engine::Action::CompoundMove { count, .. } if *count > 1)
        }).map(|action| (seed, action))
    }).expect("at least one seeded FreeCell has an opening stack move");
    let (from, count, to) = match action {
        solgame_core::engine::Action::Move {
            from, count, to, ..
        }
        | solgame_core::engine::Action::CompoundMove { from, count, to } => {
            (from, usize::from(count), to)
        }
        _ => unreachable!(),
    };
    let area = Rect::new(0, 0, 100, 36);
    for mode in pointer_modes() {
        let mut app = pointer_app("freecell", seed, mode, area);
        let origin = Spot {
            zone: from,
            index: app.table.game.zone(from).len() - count,
        };
        let dest = Spot {
            zone: to,
            index: app.table.game.zone(to).len().saturating_sub(1),
        };
        let mut expected = app.table.game.clone();
        expected.apply(action).unwrap();
        let start = pointer_at(&app, area, origin).unwrap();
        let end = pointer_at(&app, area, dest).unwrap();
        drag(&mut app, area, start, end);
        assert_eq!(app.table.game, expected);
    }
}

#[test]
fn outside_release_resize_keyboard_and_focus_loss_cancel_a_drag() {
    let area = Rect::new(0, 0, 100, 34);
    for mode in pointer_modes() {
        let mut app = pointer_app("freecell", 42, mode, area);
        let zone = app.table.game.spec().first_of(ZoneRole::Tableau).unwrap();
        let cell = app.table.game.spec().first_of(ZoneRole::Cell).unwrap();
        let before = app.table.game.clone();
        for interrupt in [
            None,
            Some(Event::Resize(110, 40)),
            Some(Event::FocusLost),
            Some(Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE))),
        ] {
            let at = pointer_at(
                &app,
                area,
                Spot {
                    zone,
                    index: before.zone(zone).len() - 1,
                },
            )
            .unwrap();
            let target = pointer_at(
                &app,
                area,
                Spot {
                    zone: cell,
                    index: 0,
                },
            )
            .unwrap();
            pointer(&mut app, area, MouseEventKind::Down(MouseButton::Left), at);
            pointer(
                &mut app,
                area,
                MouseEventKind::Drag(MouseButton::Left),
                target,
            );
            if let Some(event) = interrupt {
                app.event(event, area);
                show_pointer_board(&mut app, area);
                pointer(
                    &mut app,
                    area,
                    MouseEventKind::Up(MouseButton::Left),
                    target,
                );
            } else {
                pointer(
                    &mut app,
                    area,
                    MouseEventKind::Up(MouseButton::Left),
                    (0, 0),
                );
            }
            assert_eq!(app.table.game, before);
            assert!(app.mouse_press.is_none());
        }
    }
}

#[test]
fn stock_drag_does_not_draw_but_click_does() {
    let area = Rect::new(0, 0, 100, 34);
    for mode in pointer_modes() {
        let mut app = pointer_app("klondike-draw3", 5, mode, area);
        let stock = app.table.game.spec().first_of(ZoneRole::Stock).unwrap();
        let from = Spot {
            zone: stock,
            index: app.table.game.zone(stock).len() - 1,
        };
        let at = pointer_at(&app, area, from).unwrap();
        let before = app.table.game.clone();
        pointer(&mut app, area, MouseEventKind::Down(MouseButton::Left), at);
        pointer(
            &mut app,
            area,
            MouseEventKind::Drag(MouseButton::Left),
            (0, 0),
        );
        pointer(
            &mut app,
            area,
            MouseEventKind::Up(MouseButton::Left),
            (0, 0),
        );
        assert_eq!(app.table.game, before);
        pointer(&mut app, area, MouseEventKind::Down(MouseButton::Left), at);
        pointer(&mut app, area, MouseEventKind::Up(MouseButton::Left), at);
        assert_eq!(app.table.game.move_count(), 1);
    }
}

#[test]
fn legal_pyramid_pair_drag_and_golf_move_match_the_engine() {
    use solgame_core::engine::Action as Move;
    let area = Rect::new(0, 0, 100, 34);
    for mode in pointer_modes() {
        for id in ["pyramid-single-pass", "golf-non-wrapping"] {
            let (mut app, action, start, end) = (0..100)
                .find_map(|seed| {
                    let app = pointer_app(id, seed, mode, area);
                    app.table
                        .game
                        .legal_actions()
                        .into_iter()
                        .find_map(|action| {
                            let (from, to) = match action {
                                Move::Pair(a, b) if id.starts_with("pyramid") => (a, b),
                                Move::Move { from, to, count: 1 } if id.starts_with("golf") => {
                                    (from, to)
                                }
                                _ => return None,
                            };
                            let tip = |zone| Spot {
                                zone,
                                index: app.table.game.zone(zone).len().saturating_sub(1),
                            };
                            let origin = tip(from);
                            app.table.lift(origin)?;
                            Some((
                                action,
                                pointer_at(&app, area, origin)?,
                                pointer_at(&app, area, tip(to))?,
                            ))
                        })
                        .map(|(action, start, end)| (app, action, start, end))
                })
                .unwrap_or_else(|| panic!("no visible legal drag for {id}"));
            let mut expected = app.table.game.clone();
            expected.apply(action).unwrap();
            drag(&mut app, area, start, end);
            assert_eq!(app.table.game, expected, "{id}");
        }
    }
}

#[test]
fn an_illegal_drop_on_another_pile_is_not_a_click() {
    let area = Rect::new(0, 0, 100, 34);
    for mode in pointer_modes() {
        let mut app = pointer_app("freecell", 42, mode, area);
        let zone = app.table.game.spec().first_of(ZoneRole::Tableau).unwrap();
        let card = app.table.game.zone(zone).last().unwrap().card;
        let home = app
            .table
            .game
            .spec()
            .zones_of(ZoneRole::Foundation)
            .into_iter()
            .find(|&zone| {
                !app.table
                    .game
                    .can_apply(solgame_core::engine::Action::Move {
                        from: app.table.game.spec().first_of(ZoneRole::Tableau).unwrap(),
                        count: 1,
                        to: zone,
                    })
            })
            .expect("one wrong home for the first card");
        let before = app.table.game.clone();
        let at = pointer_at(
            &app,
            area,
            Spot {
                zone,
                index: before.zone(zone).len() - 1,
            },
        )
        .unwrap();
        let target = pointer_at(
            &app,
            area,
            Spot {
                zone: home,
                index: 0,
            },
        )
        .unwrap();
        drag(&mut app, area, at, target);
        assert_eq!(app.table.game, before, "{card:?} must return");
    }
}

#[test]
fn active_auto_and_finish_wait_while_a_mouse_gesture_is_held() {
    let area = Rect::new(0, 0, 100, 34);
    let clock = std::sync::Arc::new(solgame_app::clock::ManualClock::default());
    let mut table = GenericTable::new_with_clock("klondike-draw1", 5, clock.clone()).unwrap();
    table.draw();
    table.inherit_autoplay(true, true);
    let mut app = App::new(table, Err(io::Error::other("no history")), true);
    let middle = parts(area)[1];
    let actual = middle
        .positions()
        .find(|at| {
            app.board(middle)
                .hit(at.x, at.y)
                .is_some_and(|spot| app.table.lift(spot).is_some())
        })
        .unwrap();
    pointer(
        &mut app,
        area,
        MouseEventKind::Down(MouseButton::Left),
        (actual.x, actual.y),
    );
    let before = app.table.game.clone();
    clock.advance(Duration::from_secs(2));
    app.tick();
    assert_eq!(app.table.game, before);
    app.event(Event::FocusLost, area);
    for _ in 0..3 {
        clock.advance(Duration::from_secs(2));
        app.tick();
    }
    assert!(
        app.table.game.cards_home() > before.cards_home(),
        "a safe move was waiting"
    );

    let mut table = GenericTable::new_with_clock("klondike-draw1", 5, clock.clone()).unwrap();
    crate::frontend::play_until(&mut table, |table| {
        solgame_core::engine::assist::finish_plan(&table.game).is_some_and(|plan| plan.len() > 2)
    });
    table.toggle_finish();
    let mut app = App::new(table, Err(io::Error::other("no history")), false);
    assert!(app.table.is_finishing());
    let before = app.table.finish_remaining();
    let at = middle
        .positions()
        .find(|at| app.board(middle).hit(at.x, at.y).is_some())
        .unwrap();
    pointer(
        &mut app,
        area,
        MouseEventKind::Down(MouseButton::Left),
        (at.x, at.y),
    );
    clock.advance(Duration::from_secs(2));
    app.tick();
    assert_eq!(app.table.finish_remaining(), before);
    app.event(Event::FocusLost, area);
    app.tick();
    assert_eq!(app.table.finish_remaining(), before - 1);
}

#[test]
fn queued_drag_keeps_release_resize_keys_and_a_round_trip_is_not_a_click() {
    fn motion(x: u16, y: u16, kind: MouseEventKind) -> Event {
        Event::Mouse(ratatui::crossterm::event::MouseEvent {
            kind,
            column: x,
            row: y,
            modifiers: KeyModifiers::NONE,
        })
    }
    let drag = |x, y| motion(x, y, MouseEventKind::Drag(MouseButton::Left));
    for stop in [
        motion(3, 4, MouseEventKind::Up(MouseButton::Left)),
        Event::Resize(90, 40),
        Event::FocusLost,
        Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
    ] {
        let mut queued = [drag(6, 8), drag(3, 4), stop.clone(), drag(9, 9)].into_iter();
        let (latest, pending, excursion) = coalesce_drag(drag(3, 4), || Ok(queued.next())).unwrap();
        assert_eq!(latest, drag(3, 4));
        assert_eq!(pending, Some(stop));
        assert!(excursion);
        assert_eq!(queued.next(), Some(drag(9, 9)));
    }
    let mut consumed = 0;
    let (latest, pending, _) = coalesce_drag(drag(0, 0), || {
        consumed += 1;
        Ok(Some(drag(consumed, 0)))
    })
    .unwrap();
    assert_eq!(consumed, 64);
    assert_eq!(latest, drag(64, 0));
    assert!(pending.is_none());
}

fn right_click(app: &mut App, area: Rect, at: (u16, u16)) {
    pointer(app, area, MouseEventKind::Down(MouseButton::Right), at);
    pointer(app, area, MouseEventKind::Up(MouseButton::Right), at);
}

fn two_open_aces() -> (u64, Spot, Spot) {
    use solgame_core::engine::assist::foundation_action;
    (0..256)
        .find_map(|seed| {
            let table = GenericTable::new("klondike-draw1", seed).unwrap();
            let sources: Vec<_> = table
                .game
                .spec()
                .zones_of(ZoneRole::Tableau)
                .into_iter()
                .filter(|&zone| foundation_action(&table.game, zone).is_some())
                .map(|zone| Spot {
                    zone,
                    index: table.game.zone(zone).len() - 1,
                })
                .collect();
            if sources.len() >= 2 {
                Some((seed, sources[0], sources[1]))
            } else {
                None
            }
        })
        .unwrap()
}

#[test]
fn right_click_prefers_foundation_at_pointer_not_selected_card_and_undoes_once() {
    let area = Rect::new(0, 0, 100, 34);
    let (seed, a, b) = two_open_aces();
    for mode in pointer_modes() {
        let mut app = pointer_app("klondike-draw1", seed, mode, area);
        // Even with a *different* selected, legal ace, the pointer wins.
        app.table.selected = Some(a);
        app.table.focus = a;
        app.table.inherit_autoplay(true, true);
        app.session_auto = true;
        show_pointer_board(&mut app, area);
        let at = pointer_at(&app, area, b).unwrap();
        let before = app.table.game.clone();
        let mut expected = before.clone();
        expected
            .apply(solgame_core::engine::assist::foundation_action(&before, b.zone).unwrap())
            .unwrap();
        pointer(&mut app, area, MouseEventKind::Down(MouseButton::Right), at);
        assert_eq!(app.table.game, before);
        app.tick();
        assert_eq!(app.table.game, before);
        pointer(&mut app, area, MouseEventKind::Up(MouseButton::Right), at);
        assert_eq!(app.table.game, expected);
        assert_eq!(app.table.selected, None);
        app.tick();
        assert_eq!(
            app.table.game, expected,
            "the release must not also play an Auto move"
        );
        assert!(app.table.autoplay_enabled());
        // Stray repeated releases never execute another move.
        pointer(&mut app, area, MouseEventKind::Up(MouseButton::Right), at);
        assert_eq!(app.table.game, expected);
        press(&mut app, KeyCode::Char('u'));
        assert_eq!(app.table.game.move_count(), 0);
    }
}

#[test]
fn right_click_respects_foundation_priority_tableau_setting_and_drag_only_mode() {
    let area = Rect::new(0, 0, 100, 34);
    for mode in pointer_modes() {
        let mut app = pointer_app("klondike-draw1", 36, mode, area);
        let zone = app.table.game.spec().zones_of(ZoneRole::Tableau)[5];
        let source = Spot {
            zone,
            index: app.table.game.zone(zone).len() - 1,
        };
        let at = pointer_at(&app, area, source).unwrap();
        let original = app.table.game.clone();
        let mut home = original.clone();
        home.apply(solgame_core::engine::assist::foundation_action(&original, zone).unwrap())
            .unwrap();
        app.appearance.right_tableau = true;
        right_click(&mut app, area, at);
        assert_eq!(app.table.game, home, "foundation first when both enabled");
        press(&mut app, KeyCode::Char('u'));
        show_pointer_board(&mut app, area);
        let at = pointer_at(&app, area, source).unwrap();
        app.appearance.right_foundation = Some(false);
        app.appearance.right_tableau = false;
        right_click(&mut app, area, at);
        assert_eq!(app.table.game.zone(zone), original.zone(zone));
        assert_eq!(app.table.game.move_count(), 0);
        app.appearance.right_tableau = true;
        app.appearance.input = crate::appearance::InputStyle::Drag;
        right_click(&mut app, area, at);
        assert_eq!(app.table.game.move_count(), 0);
        app.appearance.input = crate::appearance::InputStyle::Both;
        // Exact same source, foundation disabled: use first legal tableau.
        let mut expected = original.clone();
        let action = original
            .spec()
            .zones_of(ZoneRole::Tableau)
            .into_iter()
            .map(|to| solgame_core::engine::Action::Move {
                from: zone,
                count: 1,
                to,
            })
            .find(|&action| original.can_apply(action))
            .unwrap();
        expected.apply(action).unwrap();
        right_click(&mut app, area, at);
        assert_eq!(app.table.game, expected);
    }
}

#[test]
fn right_click_rejects_long_hold_covered_stock_empty_control_and_interrupted_input() {
    use std::sync::Arc;
    let area = Rect::new(0, 0, 100, 34);
    let (seed, a, b) = two_open_aces();
    for mode in pointer_modes() {
        let clock = Arc::new(solgame_app::clock::ManualClock::default());
        let table = GenericTable::new_with_clock("klondike-draw1", seed, clock.clone()).unwrap();
        let mut app = App::new(table, Err(io::Error::other("no history")), false);
        #[cfg(feature = "tui-graphics")]
        if mode {
            app.graphics = Some(graphics::Graphics::for_test());
        }
        let _ = mode;
        app.table.selected = Some(a);
        let before = app.table.game.clone();
        show_pointer_board(&mut app, area);
        let at = pointer_at(&app, area, b).unwrap();
        let stock = app.table.game.spec().first_of(ZoneRole::Stock).unwrap();
        let covered = app.table.game.spec().zones_of(ZoneRole::Tableau)[2];
        let stock_at = pointer_at(
            &app,
            area,
            Spot {
                zone: stock,
                index: app.table.game.zone(stock).len() - 1,
            },
        )
        .unwrap();
        let covered_at = pointer_at(
            &app,
            area,
            Spot {
                zone: covered,
                index: 0,
            },
        )
        .unwrap();
        for point in [(0, 0), stock_at, covered_at] {
            right_click(&mut app, area, point);
            assert_eq!(app.table.game, before);
            assert_eq!(app.table.selected, Some(a));
        }
        pointer(&mut app, area, MouseEventKind::Down(MouseButton::Right), at);
        clock.advance(RIGHT_CLICK_HOLD);
        pointer(&mut app, area, MouseEventKind::Up(MouseButton::Right), at);
        assert_eq!(app.table.game, before);
        for kind in [
            MouseEventKind::Down(MouseButton::Right),
            MouseEventKind::Up(MouseButton::Right),
        ] {
            app.event(
                Event::Mouse(ratatui::crossterm::event::MouseEvent {
                    kind,
                    column: at.0,
                    row: at.1,
                    modifiers: KeyModifiers::CONTROL,
                }),
                area,
            );
        }
        assert_eq!(app.table.game, before);
        for interrupt in [
            Event::Resize(110, 40),
            Event::FocusLost,
            Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
        ] {
            pointer(&mut app, area, MouseEventKind::Down(MouseButton::Right), at);
            app.event(interrupt, area);
            show_pointer_board(&mut app, area);
            pointer(&mut app, area, MouseEventKind::Up(MouseButton::Right), at);
            assert_eq!(app.table.game, before);
        }
        pointer(&mut app, area, MouseEventKind::Down(MouseButton::Right), at);
        pointer(&mut app, area, MouseEventKind::Drag(MouseButton::Right), at);
        pointer(&mut app, area, MouseEventKind::Up(MouseButton::Right), at);
        assert_eq!(app.table.game, before);
        // A right click cannot play while left drag or a modal owns input.
        pointer(&mut app, area, MouseEventKind::Down(MouseButton::Left), at);
        right_click(&mut app, area, at);
        assert_eq!(app.table.game, before);
        app.event(Event::FocusLost, area);
        app.help = Some(0);
        show_pointer_board(&mut app, area);
        right_click(&mut app, area, at);
        assert_eq!(app.help, Some(0));
        assert_eq!(app.table.game, before);
    }
}

#[test]
fn right_click_from_freecell_cell_uses_common_quick_move_and_pair_games_do_not_invent_moves() {
    use solgame_core::engine::{assist::foundation_action, Action as EngineAction};
    let area = Rect::new(0, 0, 100, 34);
    let (seed, zone) = (0..256)
        .find_map(|seed| {
            let table = GenericTable::new("freecell", seed).unwrap();
            table
                .game
                .spec()
                .zones_of(ZoneRole::Tableau)
                .into_iter()
                .find(|&zone| foundation_action(&table.game, zone).is_some())
                .map(|zone| (seed, zone))
        })
        .unwrap();
    for mode in pointer_modes() {
        let mut app = pointer_app("freecell", seed, mode, area);
        let cell = app.table.game.spec().first_of(ZoneRole::Cell).unwrap();
        let from = Spot {
            zone,
            index: app.table.game.zone(zone).len() - 1,
        };
        let to = Spot {
            zone: cell,
            index: 0,
        };
        app.table.transfer(from, to);
        assert!(app.table.game.zone(cell).len() == 1);
        show_pointer_board(&mut app, area);
        let at = pointer_at(&app, area, to).unwrap();
        let mut expected = app.table.game.clone();
        let action = foundation_action(&expected, cell).unwrap();
        expected.apply(action).unwrap();
        right_click(&mut app, area, at);
        assert_eq!(app.table.game, expected);

        let pyramid_seed = (0..100)
            .find(|seed| {
                GenericTable::new("pyramid-single-pass", *seed)
                    .unwrap()
                    .game
                    .legal_actions()
                    .into_iter()
                    .any(|action| {
                        matches!(action, EngineAction::Pair(..) | EngineAction::Remove(..))
                    })
            })
            .unwrap();
        let mut pyramid = pointer_app("pyramid-single-pass", pyramid_seed, mode, area);
        pyramid.appearance.right_foundation = Some(true);
        pyramid.appearance.right_tableau = true;
        let before = pyramid.table.game.clone();
        // Click a legal pair member (or the open king), without converting
        // right-click into a left-click removal or group selection.
        let zone = before
            .legal_actions()
            .into_iter()
            .find_map(|a| match a {
                EngineAction::Pair(zone, _) | EngineAction::Remove(zone) => Some(zone),
                _ => None,
            })
            .expect("opening pyramid has a legal removal");
        let at = pointer_at(
            &pyramid,
            area,
            Spot {
                zone,
                index: before.zone(zone).len() - 1,
            },
        )
        .unwrap();
        right_click(&mut pyramid, area, at);
        assert_eq!(pyramid.table.game, before);
    }
}
