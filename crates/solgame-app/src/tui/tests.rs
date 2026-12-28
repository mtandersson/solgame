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
