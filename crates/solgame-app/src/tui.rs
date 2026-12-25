//! Playing in a terminal: `solgame --tui`, with the Cargo feature `tui`. A build
//! without the feature `window` always does.
//!
//! The table, the keys, the saved deals and the history are the window's own.
//! This only turns terminal input into theirs and draws the result as text.
mod board;
mod chooser;
#[cfg(test)]
mod tests;

use crate::{
    abandoned_on_replacement, apply_auto_policy, auto_policy, autosave, catalog, command,
    deal_picker, keep_for_next_start, keep_open_deal, motion_speed, new_table, recent_games, said,
    save_win, series, start_seed, switch_game_with_autosave, view_options, Action, Appearance,
    Hints, SwitchOutcome,
};
use board::Board;
use chooser::{Choice, Chooser};
use macroquad::input::KeyCode as Key;
use ratatui::{
    crossterm::{
        event::{
            self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEvent, KeyEventKind,
            KeyModifiers, MouseButton, MouseEventKind,
        },
        execute,
    },
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Clear, Padding, Paragraph, Wrap},
    DefaultTerminal, Frame,
};
use solgame_app::{
    generic_table::GenericTable,
    history::{AttemptId, History, Win},
    host::shared_keys,
    resume::Store,
    spec_game::SpecGame,
};
use solgame_core::engine::{Game as _, Outcome, RuleGame};
use std::{
    io,
    time::{Duration, Instant},
};

const BAR: Style = Style::new().bg(Color::Indexed(236)).fg(Color::Indexed(252));
const DIM: Style = Style::new().fg(Color::Indexed(245));

const KEYS: &str = "\
Arrows, Tab   move between piles and cards
Enter, Space  pick up a card, then put it down
D             play the stock
Q             send the card home
U, Ctrl+Z     undo
Ctrl+Y        redo
H             hint; again for another one
A, F7         Auto on or off
F, F8         finish the deal, when it is certain
N             new deal
R             the same deal from the start
G, F10        choose a game
Esc           let go of the card, close
Ctrl+Q        quit; the deal is kept

The mouse works too: click a card, then where it goes.";

pub fn run() -> io::Result<()> {
    let mut app = App::start();
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        let _ = execute!(io::stdout(), DisableMouseCapture);
        hook(panic);
    }));
    let mut terminal = ratatui::try_init()
        .map_err(|error| io::Error::other(format!("could not use the terminal: {error}")))?;
    let result = execute!(io::stdout(), EnableMouseCapture)
        .and_then(|()| app.play(&mut terminal))
        .and(execute!(io::stdout(), DisableMouseCapture));
    ratatui::restore();
    // Also when the terminal has gone away.
    if app.chooser.is_none_or(|chooser| !chooser.opening) {
        keep_for_next_start(&app.table);
    }
    result
}

struct App {
    table: GenericTable,
    history: io::Result<History>,
    chooser: Option<Chooser>,
    /// The rules and keys, scrolled down this far.
    help: Option<u16>,
    hints: Hints,
    /// The command that waits for a second press, as it replaces the deal.
    confirm: Option<Action>,
    /// Says why something failed, until the next key.
    error: Option<String>,
    session_auto: bool,
    /// Auto may turn hidden cards.
    forced_reveals: bool,
    unrecorded_win: bool,
    open_attempt: Option<(AttemptId, Option<Win>)>,
    /// The slot that deal is kept in.
    open_game: String,
    last_loss: Option<AttemptId>,
    last_played: Option<SpecGame>,
    /// The position that the deal's slot holds.
    kept: Option<RuleGame>,
    /// The attempt and its moves at the last tick.
    seen: (AttemptId, usize),
    next_finish: Instant,
    started: Instant,
    quit: bool,
}

impl App {
    fn start() -> Self {
        view_options::load_quietly();
        catalog::load_own_rules();
        auto_policy::load();
        motion_speed::load();
        series::load();
        let look = Appearance::load();
        look.publish();
        let history = History::for_user();
        let table = GenericTable::classic(look.draw, start_seed(), look.scoring)
            .expect("Klondike is a registered game");
        let mut app = Self::new(table, history, look.auto_move);
        app.forced_reveals = look.forced_reveals;
        if std::env::args().any(|arg| arg == "--seed") {
            app.dealt(false);
            return app;
        }
        match autosave::restore_last(view_options::current().autosave, &app.history) {
            Ok(Some(saved)) => {
                saved.install(&mut app.table);
                app.dealt(true);
            }
            result => {
                app.error = result.err();
                let recent = recent_games::load();
                let first = recent_games::opening_choice(&recent, app.table.variant());
                app.chooser = Some(Chooser::new(first, true));
            }
        }
        app
    }

    fn new(table: GenericTable, history: io::Result<History>, auto: bool) -> Self {
        Self {
            seen: (table.attempt_state().0, 0),
            forced_reveals: false,
            table,
            history,
            chooser: None,
            help: None,
            hints: Hints::default(),
            confirm: None,
            error: None,
            session_auto: auto,
            unrecorded_win: false,
            open_attempt: None,
            open_game: String::new(),
            last_loss: None,
            last_played: None,
            kept: None,
            next_finish: Instant::now(),
            started: Instant::now(),
            quit: false,
        }
    }

    fn play(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.quit {
            terminal.draw(|frame| self.draw(frame))?;
            if event::poll(self.patience())? {
                let size = terminal.size()?;
                let area = Rect::new(0, 0, size.width, size.height);
                // Everything that waits is handled before the next drawing.
                loop {
                    self.event(event::read()?, area);
                    if self.quit || !event::poll(Duration::ZERO)? {
                        break;
                    }
                }
            } else {
                self.keep();
            }
            self.tick();
            if self.chooser.is_none() {
                recent_games::observe_launch(&mut self.last_played, self.table.variant());
            }
        }
        Ok(())
    }

    /// How long nothing needs to be drawn when no key is pressed.
    fn patience(&self) -> Duration {
        let moving = self.table.autoplay || self.table.is_finishing();
        Duration::from_millis(if moving { 50 } else { 1000 })
    }

    fn event(&mut self, event: Event, area: Rect) {
        match event {
            Event::Key(key) if key.kind != KeyEventKind::Release => self.key(key),
            Event::Mouse(mouse) => match mouse.kind {
                MouseEventKind::Down(MouseButton::Left) => {
                    self.click(area, mouse.column, mouse.row);
                }
                MouseEventKind::ScrollUp => self.scroll(-1),
                MouseEventKind::ScrollDown => self.scroll(1),
                _ => {}
            },
            _ => {}
        }
        self.settle();
    }

    fn scroll(&mut self, step: i16) {
        if let Some(chooser) = &mut self.chooser {
            chooser.step(isize::from(step));
        } else if let Some(line) = &mut self.help {
            *line = line.saturating_add_signed(step);
        }
    }

    fn click(&mut self, area: Rect, column: u16, row: u16) {
        self.error = None;
        if self.help.take().is_some() {
            return;
        }
        if self.chooser.is_some() {
            return;
        }
        self.confirm = None;
        let [_, middle, _] = parts(area);
        self.table.begin_command();
        match Board::new(&self.table, middle).hit(column, row) {
            Some(spot) => self.table.activate(spot),
            None => self.table.cancel(),
        }
    }

    fn key(&mut self, key: KeyEvent) {
        self.error = None;
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        if ctrl && matches!(key.code, KeyCode::Char('q' | 'c')) {
            self.quit = true;
            return;
        }
        if let Some(chooser) = &mut self.chooser {
            match chooser.key(key) {
                Choice::None => {}
                Choice::Close if chooser.opening => self.quit = true,
                Choice::Close => self.chooser = None,
                Choice::Play(game) => self.open(game),
            }
            return;
        }
        if let Some(line) = &mut self.help {
            match key.code {
                KeyCode::Down => *line = line.saturating_add(1),
                KeyCode::Up => *line = line.saturating_sub(1),
                KeyCode::PageDown => *line = line.saturating_add(10),
                KeyCode::PageUp => *line = line.saturating_sub(10),
                _ => self.help = None,
            }
            return;
        }
        let code = match key.code {
            KeyCode::Char(c) => KeyCode::Char(c.to_ascii_lowercase()),
            code => code,
        };
        let action = match code {
            KeyCode::Char('z') if ctrl => Some(Action::Undo),
            KeyCode::Char('y') if ctrl => Some(Action::Redo),
            _ if ctrl => return,
            KeyCode::Char('u') => Some(Action::Undo),
            KeyCode::Char('a') | KeyCode::F(7) => Some(Action::Auto),
            KeyCode::Char('f') | KeyCode::F(8) => Some(Action::Finish),
            KeyCode::Char('n') => Some(Action::New),
            KeyCode::Char('r') => Some(Action::Restart),
            _ => None,
        };
        if let Some(action) = action {
            self.table.begin_command();
            if command(&mut self.table, action, &mut self.confirm) {
                self.dealt(false);
            }
            if action == Action::Auto {
                self.session_auto = self.table.autoplay_enabled();
                auto_policy::remember(self.table.variant().id(), self.session_auto);
            }
            return;
        }
        self.confirm = None;
        match code {
            KeyCode::Char('h') => {
                self.table.stop_finish();
                self.hints.update(true, &self.table.game);
                return;
            }
            KeyCode::Char('?') | KeyCode::F(1) => {
                self.help = Some(0);
                return;
            }
            KeyCode::Char('g') | KeyCode::F(10) => {
                self.chooser = Some(Chooser::new(self.table.variant(), false));
                return;
            }
            KeyCode::Esc => {
                self.hints.clear();
                self.table.cancel();
                return;
            }
            _ => {}
        }
        if let Some(pressed) = window_key(code) {
            let shift = code == KeyCode::BackTab;
            shared_keys(&mut self.table, |key| key == pressed, shift);
        }
    }

    /// Put `game` on the table, with its unfinished deal if it has one.
    fn open(&mut self, game: SpecGame) {
        let opening = self.chooser.as_ref().is_some_and(|c| c.opening);
        let goes_on = self.table.attempt_state().1.is_some();
        if !opening && game == self.table.variant() && goes_on {
            self.chooser = None;
            return;
        }
        let switched = if view_options::current().autosave {
            switch_game_with_autosave(
                &mut self.table,
                game,
                &self.history,
                self.unrecorded_win,
                &|id| Store::for_game(id),
                true,
            )
        } else {
            let seed = deal_picker::random_deal(Some(self.table.game.seed()));
            self.table = new_table(game, seed, self.table.next_scoring());
            Ok(SwitchOutcome::default())
        };
        match switched {
            Ok(switched) => {
                if switched.saved {
                    self.open_attempt = None;
                }
                self.chooser = None;
                self.dealt(switched.resumed);
            }
            Err(error) => self.error = Some(format!("Could not open the game: {error}")),
        }
    }

    /// Another deal has come on the table.
    fn dealt(&mut self, resumed: bool) {
        self.hints.clear();
        self.confirm = None;
        self.table.inherit_autoplay(self.session_auto, !resumed);
        if !resumed {
            apply_auto_policy(&mut self.table, &mut self.session_auto);
        }
    }

    /// Play for the player where Auto or Finish does.
    fn tick(&mut self) {
        let blocked = self.chooser.is_some() || self.help.is_some() || self.confirm.is_some();
        self.table.set_clock_paused(
            self.chooser.is_some()
                || self.help.is_some()
                || self.table.game.outcome() != Outcome::Playing,
        );
        let (attempt, moves) = self.seen;
        let now = (self.table.attempt_state().0, self.table.game.move_count());
        // Undo, redo and Finish pause Auto until the player's next move, but
        // not while moves are being redone: Auto would discard the rest.
        if self.session_auto
            && self.table.safe_home()
            && !self.table.can_redo()
            && now.0 == attempt
            && now.1 > moves
            && !self.table.game.is_won()
        {
            self.table.resume_autoplay();
        }
        self.table.set_forced_reveals(self.forced_reveals);
        self.table.set_animation_scale(motion_speed::scale());
        self.table
            .advance_autoplay(self.started.elapsed().as_secs_f64(), blocked);
        if self.table.is_finishing() && !blocked && Instant::now() >= self.next_finish {
            self.table.tick_finish();
            self.next_finish = Instant::now() + Duration::from_millis(150);
        }
        // Moves made here are not the player's.
        self.seen = (self.table.attempt_state().0, self.table.game.move_count());
        self.settle();
    }

    /// Record what the last change on the table means for the history.
    fn settle(&mut self) {
        self.hints.update(false, &self.table.game);
        if let Some(win) = self.table.observe_win() {
            if !save_win(&self.history, win, true) {
                self.unrecorded_win = true;
                self.error = Some("This win could not be recorded.".into());
            }
            self.forget(win.attempt);
        }
        let (id, record) = self.table.attempt_state();
        let state = Some((id, record.filter(|_| self.table.counts_as_played())));
        let abandoned = abandoned_on_replacement(self.open_attempt, state);
        if let Some((old, _)) = self.open_attempt.filter(|&(old, _)| old != id) {
            self.forget(old);
        }
        self.open_attempt = state;
        self.open_game = self.table.game.spec().id.as_str().to_owned();
        let stuck = self.table.game.outcome() == Outcome::Stuck && self.last_loss != Some(id);
        let mut result = Ok(true);
        if let (Some(record), Ok(history)) = (abandoned, &self.history) {
            result = history.record_abandoned(record);
        }
        if stuck {
            self.last_loss = Some(id);
            self.forget(id);
            if let Ok(history) = &self.history {
                result = result.and(history.record_lost(self.table.progress()));
            }
        }
        if let Err(error) = result {
            self.error = Some(format!("Could not write the history: {error}"));
        }
    }

    /// A deal that has ended is not offered again.
    fn forget(&mut self, ended: AttemptId) {
        self.kept = None;
        if !view_options::current().autosave || self.open_game.is_empty() {
            return;
        }
        let game = self.open_game.as_str();
        let slot = Store::for_game(game).map_err(|e| e.to_string());
        if let Err(error) = slot.and_then(|slot| autosave::discard_attempt(&slot, game, ended)) {
            self.error = Some(format!("Could not remove the saved deal: {error}"));
        }
    }

    /// Save the deal when the player stops to think: a terminal that is closed
    /// gives no warning.
    fn keep(&mut self) {
        if self.kept.as_ref() == Some(&self.table.game)
            || !view_options::current().autosave
            || self.chooser.is_some()
        {
            return;
        }
        self.kept = Some(self.table.game.clone());
        if let Err(error) = keep_open_deal(&self.table) {
            self.error = Some(format!("Could not save the deal: {error}"));
        }
    }

    fn draw(&self, frame: &mut Frame) {
        let [top, middle, bottom] = parts(frame.area());
        if let Some(chooser) = self.chooser.as_ref().filter(|chooser| chooser.opening) {
            chooser.draw(frame, frame.area(), self.error.as_deref());
            return;
        }
        let game = &self.table.game;
        let time = self.table.progress().elapsed_ms / 1000;
        let state = format!(
            "  Deal {}   Moves {}   {}:{:02}   {}{}Auto {}",
            game.seed(),
            game.move_count(),
            time / 60,
            time % 60,
            match game.cards_home() {
                _ if game.spec().hands.is_some() => format!("Points {}   ", game.hand_points()),
                _ if game.total().is_some() => format!("Total {}   ", game.total().unwrap_or(0)),
                0 => String::new(),
                home => format!("Home {home}   "),
            },
            game.last_card().map_or_else(String::new, |card| format!(
                "Last {}   ",
                board::card_label(card)
            )),
            if self.table.autoplay_enabled() {
                "on"
            } else {
                "off"
            },
        );
        let title = Span::styled(
            format!(" {}", self.table.variant().title()),
            BAR.fg(Color::Indexed(220)),
        );
        frame.render_widget(Line::from(vec![title, state.into()]).style(BAR), top);

        let board = Board::new(&self.table, middle);
        let hint = self.hints.actions.get(self.hints.index).copied();
        board.draw(&self.table, hint, frame.buffer_mut());

        let keys = " Enter play  D stock  U undo  H hint  N new  G games  ? help  Ctrl+Q quit";
        let mut lines = vec![Line::from(format!(" {}", self.says()))];
        lines.push(Line::styled(
            if board.is_cut() {
                " The table is larger than the terminal: move to see the rest."
            } else {
                keys
            },
            DIM,
        ));
        frame.render_widget(Paragraph::new(lines).style(BAR), bottom);
        if let Some(chooser) = &self.chooser {
            chooser.draw(frame, frame.area(), self.error.as_deref());
        } else if let Some(line) = self.help {
            self.draw_help(frame, line);
        }
    }

    /// The most important thing to tell now.
    fn says(&self) -> String {
        if let Some(error) = &self.error {
            return error.clone();
        }
        match self.confirm {
            Some(Action::New) => return "Press N again to leave this deal for a new one.".into(),
            Some(_) => return "Press R again to start this deal over.".into(),
            None => {}
        }
        if self.table.game.is_won() {
            return "You won! N deals again, G shows the games.".into();
        }
        if self.hints.position.is_some() {
            return self.hints.message(&self.table.game).into();
        }
        if self.table.game.outcome() == Outcome::Stuck {
            return "No moves left. U takes the last one back, N deals again.".into();
        }
        said(self.table.message, self.table.announcement())
    }

    fn draw_help(&self, frame: &mut Frame, line: u16) {
        let rules = &self.table.variant().metadata().rules;
        let mut text = vec![heading("Keys")];
        text.extend(KEYS.lines().map(Line::from));
        text.push(Line::default());
        text.push(heading(self.table.variant().title()));
        for (title, body) in [
            ("Objective", &[rules.objective][..]),
            ("Layout", &[rules.layout]),
            ("Moves", rules.moves),
            ("Stock", &[rules.stock]),
            ("Tip", &[rules.tip]),
        ] {
            text.push(Line::default());
            text.push(heading(title));
            text.extend(body.iter().map(|&body| Line::from(body)));
        }
        let area = centered(frame.area(), 76);
        let help = Paragraph::new(text)
            .wrap(Wrap { trim: false })
            .style(BAR)
            .block(panel(" Help: Up and Down scroll, Esc closes "));
        frame.render_widget(Clear, area);
        frame.render_widget(help.scroll((line, 0)), area);
    }
}

fn heading(text: &str) -> Line<'_> {
    Line::styled(text, Style::new().fg(Color::Indexed(220)))
}

fn panel(title: &str) -> ratatui::widgets::Block<'_> {
    ratatui::widgets::Block::bordered()
        .title(title)
        .padding(Padding::horizontal(1))
}

fn centered(area: Rect, width: u16) -> Rect {
    let width = width.min(area.width);
    Rect {
        x: area.x + (area.width - width) / 2,
        width,
        ..area
    }
}

/// The title, the table and the messages.
fn parts(area: Rect) -> [Rect; 3] {
    Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(2),
    ])
    .areas(area)
}

/// The keys that mean the same as in the window.
fn window_key(code: KeyCode) -> Option<Key> {
    Some(match code {
        KeyCode::Enter => Key::Enter,
        KeyCode::Char(' ') => Key::Space,
        KeyCode::Tab | KeyCode::BackTab => Key::Tab,
        KeyCode::Left => Key::Left,
        KeyCode::Right => Key::Right,
        KeyCode::Up => Key::Up,
        KeyCode::Down => Key::Down,
        KeyCode::Char('d') => Key::D,
        KeyCode::Char('q') => Key::Q,
        _ => return None,
    })
}
