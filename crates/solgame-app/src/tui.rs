//! Playing in a terminal: `solgame --tui`, or without a graphical environment.
//! Needs the Cargo feature `tui`.
//!
//! The table, the keys, the saved deals and the history are the window's own.
//! This only turns terminal input into theirs and draws the result as text.
mod board;
mod chooser;
#[cfg(feature = "tui-graphics")]
mod graphics;
mod herdr;
#[cfg(test)]
mod tests;

use crate::frontend::{right_click_at, Frontend, Saved, RIGHT_CLICK_HOLD};
use crate::launch::Terminal;
use crate::{
    abandoned_on_replacement, apply_auto_policy, auto_policy, autosave, deal_number,
    keep_for_next_start, keep_open_deal, motion_speed, new_table, recent_games, said, saved_rules,
    series, start_seed, switch_game_with_autosave_using, view_options, Action, Appearance,
    HintRequest, Hints, SwitchOutcome,
};
use board::{Board, DragPreview, Projection};
use chooser::{Choice, Chooser};
use ratatui::{
    crossterm::{
        event::{
            self, DisableFocusChange, DisableMouseCapture, EnableFocusChange, EnableMouseCapture,
            Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind,
        },
        execute,
    },
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Clear, Padding, Paragraph, Wrap},
    DefaultTerminal, Frame,
};
use solgame_app::host::PlayKey as Key;
use solgame_app::{
    generic_table::{GenericTable, Spot},
    history::{AttemptId, History, Win},
    host::play_keys,
    resume::Store,
    spec_game::SpecGame,
};
use solgame_core::engine::{Game as _, Outcome, RuleGame};
use std::{io, time::Duration};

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

The mouse works too: drag a card or run, or click it then where it goes.
A short right-click makes the configured quick move (where legal).";

/// Collapse contiguous queued left-button motion, not release, resize or
/// other input. Keep the first non-motion event for the very next dispatch.
/// A round trip back to the press cell is still a drag, not a click.
fn coalesce_drag(
    mut event: Event,
    mut next: impl FnMut() -> io::Result<Option<Event>>,
) -> io::Result<(Event, Option<Event>, bool)> {
    let Some(mut position) = drag_position(&event) else {
        return Ok((event, None, false));
    };
    let mut excursion = false;
    // Bound a continuously arriving stream so it cannot starve the renderer.
    for _ in 0..64 {
        let Some(following) = next()? else { break };
        let Some(at) = drag_position(&following) else {
            return Ok((event, Some(following), excursion));
        };
        excursion |= at != position;
        position = at;
        event = following;
    }
    Ok((event, None, excursion))
}

fn drag_position(event: &Event) -> Option<(u16, u16)> {
    match event {
        Event::Mouse(mouse) if mouse.kind == MouseEventKind::Drag(MouseButton::Left) => {
            Some((mouse.column, mouse.row))
        }
        _ => None,
    }
}

pub fn run(kind: Terminal) -> io::Result<()> {
    #[cfg_attr(not(feature = "window"), expect(unused_mut))]
    let mut unavailable: Option<String> = None;
    #[cfg(feature = "window")]
    if kind == Terminal::Full {
        #[cfg(all(feature = "tui-graphics", target_os = "linux"))]
        match graphics::framebuffer::run() {
            Ok(result) => return result,
            Err(reason) => unavailable = Some(reason),
        }
        #[cfg(not(all(feature = "tui-graphics", target_os = "linux")))]
        {
            unavailable = Some("it needs Linux and a build with tui-graphics".into());
        }
    }
    let mut app = App::start();
    if let Some(reason) = &unavailable {
        // A deal that could not be restored matters more.
        app.error.get_or_insert_with(|| {
            format!("The whole window cannot be shown: {reason}. Playing with text.")
        });
    }
    let graphics_requested = matches!(kind, Terminal::Pictures { .. });
    app.graphics_requested = graphics_requested;
    let context = herdr::Context::detect();
    app.in_herdr = context.is_some();
    let requested = std::env::args_os().any(|arg| arg == "--herdr-right-click");
    match herdr::configure(context.as_ref(), requested, herdr::cli) {
        Ok(configured) => app.herdr_configured = configured,
        Err(reason) => app.error = Some(format!("Herdr right-click: {reason}")),
    }
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        let _ = execute!(io::stdout(), DisableMouseCapture, DisableFocusChange);
        hook(panic);
    }));
    let mut terminal = ratatui::try_init()
        .map_err(|error| io::Error::other(format!("could not use the terminal: {error}")))?;
    #[cfg(feature = "tui-graphics")]
    {
        let mut answered = unavailable.is_none_or(|reason| reason != graphics::NO_ANSWER);
        if let Terminal::Pictures { iterm2 } = kind {
            // Other terminals that name themselves the same way may not show them.
            let iterm2 =
                iterm2 || std::env::var("TERM_PROGRAM").is_ok_and(|name| name == "iTerm.app");
            match graphics::Graphics::detect(iterm2) {
                Ok(graphics) => app.graphics = Some(graphics),
                Err(reason) => {
                    app.graphics_fallback = Some(reason);
                    answered = reason != graphics::NO_ANSWER;
                }
            }
        }
        if !answered {
            let _ = discard_late_answers();
        }
    }
    #[cfg(not(feature = "tui-graphics"))]
    if graphics_requested {
        app.graphics_fallback = Some("build with tui-graphics");
    }
    let result = execute!(io::stdout(), EnableMouseCapture, EnableFocusChange)
        .and_then(|()| app.play(&mut terminal))
        .and(execute!(
            io::stdout(),
            DisableMouseCapture,
            DisableFocusChange
        ));
    #[cfg(feature = "tui-graphics")]
    if let Some(graphics) = &mut app.graphics {
        let _ = graphics.erase();
        let _ = terminal.clear();
    }
    ratatui::restore();
    // Also when the terminal has gone away.
    if app.chooser.is_none_or(|chooser| !chooser.opening) {
        keep_for_next_start(&app.table);
    }
    result
}

/// A slow connection may deliver the terminal's answer after the wait for it,
/// where it would be read as key presses.
#[cfg(feature = "tui-graphics")]
fn discard_late_answers() -> io::Result<()> {
    let mut wait = Duration::from_secs(2);
    while event::poll(wait)? {
        event::read()?;
        wait = Duration::from_millis(100);
    }
    Ok(())
}

#[derive(Clone, Copy)]
struct MousePress {
    at: (u16, u16),
    from: Option<Spot>,
    projection: Projection,
    stamp: (AttemptId, usize),
    moved: bool,
    drag: Option<DragPreview>,
}

#[derive(Clone, Copy)]
struct RightPress {
    spot: Spot,
    projection: Projection,
    stamp: (AttemptId, usize),
    since: Duration,
}

struct App {
    graphics_requested: bool,
    graphics_fallback: Option<&'static str>,
    mouse_press: Option<MousePress>,
    right_press: Option<RightPress>,
    secondary_input: bool,
    appearance: Appearance,
    in_herdr: bool,
    herdr_configured: bool,
    #[cfg(feature = "tui-graphics")]
    graphics: Option<graphics::Graphics>,
    numbers: Box<dyn deal_number::DealNumberSource>,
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
    next_finish: Duration,
    quit: bool,
}

impl Frontend for App {
    const SHOW_RECORDS: bool = false;

    fn controls(
        &mut self,
    ) -> (
        &mut GenericTable,
        &mut Option<Action>,
        &dyn deal_number::DealNumberSource,
    ) {
        (&mut self.table, &mut self.confirm, self.numbers.as_ref())
    }

    fn history(&self) -> &io::Result<History> {
        &self.history
    }

    fn deal_replaced(&mut self) {
        self.dealt(false);
    }

    fn show_win(&mut self, win: Win, result: Saved) {
        if !result.saved {
            self.unrecorded_win = true;
            self.error = Some("This win could not be recorded.".into());
        }
        self.forget(win.attempt);
    }
}

impl App {
    fn start() -> Self {
        view_options::load_quietly();
        saved_rules::load();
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
        app.appearance = look;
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
            graphics_requested: false,
            graphics_fallback: None,
            mouse_press: None,
            right_press: None,
            secondary_input: false,
            appearance: Appearance::default(),
            in_herdr: false,
            herdr_configured: false,
            #[cfg(feature = "tui-graphics")]
            graphics: None,
            numbers: Box::new(deal_number::SystemDealNumbers),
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
            next_finish: Duration::ZERO,
            quit: false,
        }
    }

    fn play(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        let mut pending = None;
        while !self.quit {
            #[cfg(feature = "tui-graphics")]
            let drag = self.drag_visual();
            #[cfg(feature = "tui-graphics")]
            if let Some(graphics) = &mut self.graphics {
                // Capture the same physical cell rectangle the frame and input use.
                terminal.autoresize()?;
                let size = terminal.size()?;
                let [_, middle, _] = parts(Rect::new(0, 0, size.width, size.height));
                let hint = self.hints.actions.get(self.hints.index).copied();
                if graphics.prepare(
                    &self.table,
                    hint,
                    middle,
                    self.chooser.is_none() && self.help.is_none(),
                    drag,
                ) {
                    graphics.erase()?;
                    terminal.clear()?;
                }
                graphics.before_draw()?;
            }
            terminal.draw(|frame| self.draw(frame))?;
            #[cfg(feature = "tui-graphics")]
            if let Some(graphics) = &mut self.graphics {
                graphics.after_draw()?;
            }
            if pending.is_some() || event::poll(self.patience())? {
                let size = terminal.size()?;
                let area = Rect::new(0, 0, size.width, size.height);
                // Everything that waits is handled before the next drawing.
                loop {
                    let input = pending.take().map(Ok).unwrap_or_else(event::read)?;
                    let (input, following, excursion) = coalesce_drag(input, || {
                        if event::poll(Duration::ZERO)? {
                            event::read().map(Some)
                        } else {
                            Ok(None)
                        }
                    })?;
                    pending = following;
                    if excursion {
                        if let Some(press) = &mut self.mouse_press {
                            press.moved = true;
                        }
                    }
                    let resized = matches!(input, Event::Resize(..) | Event::FocusLost);
                    self.event(input, area);
                    if self.quit
                        || resized
                        || self.redraw_between_events()
                        || (pending.is_none() && !event::poll(Duration::ZERO)?)
                    {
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

    // A graphics session draws each event's new snapshot before processing
    // further input, including a queued resize. Text-only keeps its batching.
    fn redraw_between_events(&self) -> bool {
        #[cfg(feature = "tui-graphics")]
        let graphical = self.graphics.is_some();
        #[cfg(not(feature = "tui-graphics"))]
        let graphical = false;
        self.mouse_press.is_some() || self.right_press.is_some() || graphical
    }

    /// How long nothing needs to be drawn when no key is pressed.
    fn patience(&self) -> Duration {
        let moving = self.table.autoplay
            || self.table.is_finishing()
            || self.mouse_press.is_some()
            || self.right_press.is_some();
        Duration::from_millis(if moving { 50 } else { 1000 })
    }

    fn event(&mut self, event: Event, area: Rect) {
        match event {
            Event::Key(key) if key.kind != KeyEventKind::Release => self.key(key),
            Event::Mouse(mouse) => match mouse.kind {
                MouseEventKind::Down(MouseButton::Left) => {
                    self.mouse_down(area, mouse.column, mouse.row)
                }
                MouseEventKind::Drag(MouseButton::Left) => {
                    self.mouse_drag(area, mouse.column, mouse.row)
                }
                MouseEventKind::Up(MouseButton::Left) => {
                    self.mouse_up(area, mouse.column, mouse.row)
                }
                MouseEventKind::Down(MouseButton::Right) => {
                    self.secondary_input = true;
                    self.right_down(area, mouse.column, mouse.row, mouse.modifiers)
                }
                MouseEventKind::Up(MouseButton::Right) => {
                    self.secondary_input = true;
                    self.right_up(area, mouse.column, mouse.row, mouse.modifiers)
                }
                MouseEventKind::Drag(MouseButton::Right) => {
                    // A right drag is not an unambiguous short click.
                    self.secondary_input = true;
                    self.right_press = None;
                }
                MouseEventKind::ScrollUp => self.scroll(-1),
                MouseEventKind::ScrollDown => self.scroll(1),
                _ => {}
            },
            Event::Resize(..) | Event::FocusLost => {
                self.mouse_press = None;
                self.right_press = None;
            }
            _ => {}
        }
        self.settle();
    }

    fn scroll(&mut self, step: i16) {
        self.mouse_press = None;
        self.right_press = None;
        if let Some(chooser) = &mut self.chooser {
            chooser.step(isize::from(step));
        } else if let Some(line) = &mut self.help {
            *line = line.saturating_add_signed(step);
        }
    }

    fn drag_visual(&self) -> Option<DragPreview> {
        let press = self.mouse_press?;
        if press.moved && press.stamp == self.table.move_stamp() {
            press.drag
        } else {
            None
        }
    }

    fn matches_displayed(&self, _middle: Rect) -> bool {
        #[cfg(feature = "tui-graphics")]
        if let Some(graphics) = &self.graphics {
            if graphics.has_picture() {
                return graphics.matches_displayed(
                    &self.table,
                    self.hints.actions.get(self.hints.index).copied(),
                    _middle,
                );
            }
        }
        true
    }

    fn mouse_down(&mut self, area: Rect, column: u16, row: u16) {
        self.right_press = None;
        self.error = None;
        if self.help.take().is_some() || self.chooser.is_some() {
            self.mouse_press = None;
            return;
        }
        let [_, middle, _] = parts(area);
        if !self.matches_displayed(middle) {
            self.mouse_press = None;
            return;
        }
        let board = self.board(middle);
        let at = (column, row);
        let from = board.hit(column, row);
        let drag = from.and_then(|spot| {
            let (zone, first) = self.table.lift(spot)?;
            let last = if self.table.lifts_alone(spot) {
                first
            } else {
                usize::MAX
            };
            Some(DragPreview {
                zone,
                first,
                last,
                origin: at,
                pointer: at,
            })
        });
        // Do not play any pointer action on press. In particular clicking
        // stock/pairs or a one-press game must not accidentally commit a drag.
        self.mouse_press = Some(MousePress {
            at,
            from,
            projection: board.projection(),
            stamp: self.table.move_stamp(),
            moved: false,
            drag,
        });
    }

    fn mouse_drag(&mut self, area: Rect, column: u16, row: u16) {
        let [_, middle, _] = parts(area);
        let projection = self.board(middle).projection();
        let stamp = self.table.move_stamp();
        let Some(press) = &mut self.mouse_press else {
            return;
        };
        if press.projection != projection || press.stamp != stamp {
            self.mouse_press = None;
            return;
        }
        let at = (column, row);
        press.moved |= press.at != at;
        if let Some(drag) = &mut press.drag {
            drag.pointer = at;
        }
    }

    fn mouse_up(&mut self, area: Rect, column: u16, row: u16) {
        let [_, middle, _] = parts(area);
        let shown = self.matches_displayed(middle);
        let Some(press) = self.mouse_press.take() else {
            return;
        };
        let board = self.board(middle);
        if !shown
            || press.stamp != self.table.move_stamp()
            || press.projection != board.projection()
            || self.chooser.is_some()
            || self.help.is_some()
        {
            return;
        }
        self.confirm = None;
        self.table.begin_command();
        if press.moved || press.at != (column, row) {
            let target = board.hit(column, row);
            if let (Some(from), Some(_), Some(to)) = (press.from, press.drag, target) {
                if !GenericTable::same_pile(from, to) {
                    self.table.transfer(from, to);
                    return;
                }
            }
            // Same-pile release, non-liftable card or the space outside a pile
            // merely returns the preview; never turn a failed drag into a click.
            self.table.cancel();
        } else {
            match press.from {
                Some(spot) => self.table.activate(spot),
                None => self.table.cancel(),
            }
        }
    }

    fn right_blocked(&self, modifiers: KeyModifiers) -> bool {
        modifiers.contains(KeyModifiers::CONTROL)
            || self.mouse_press.is_some()
            || self.chooser.is_some()
            || self.help.is_some()
            || self.confirm.is_some()
            || self.appearance.input == crate::appearance::InputStyle::Drag
    }

    fn right_down(&mut self, area: Rect, column: u16, row: u16, modifiers: KeyModifiers) {
        self.right_press = None;
        let [_, middle, _] = parts(area);
        if self.right_blocked(modifiers) || !self.matches_displayed(middle) {
            return;
        }
        let board = self.board(middle);
        self.right_press = board.hit(column, row).map(|spot| RightPress {
            spot,
            projection: board.projection(),
            stamp: self.table.move_stamp(),
            since: self.table.clock().now(),
        });
    }

    fn right_up(&mut self, area: Rect, column: u16, row: u16, modifiers: KeyModifiers) {
        let Some(press) = self.right_press.take() else {
            return;
        };
        let [_, middle, _] = parts(area);
        if self.right_blocked(modifiers)
            || !self.matches_displayed(middle)
            || press.stamp != self.table.move_stamp()
            || self.table.clock().now().saturating_sub(press.since) >= RIGHT_CLICK_HOLD
        {
            return;
        }
        let board = self.board(middle);
        // An unchanged press/release must still hit the exact visible source.
        if board.projection() != press.projection || board.hit(column, row) != Some(press.spot) {
            return;
        }
        self.error = None;
        right_click_at(&mut self.table, press.spot, self.appearance);
    }

    fn key(&mut self, key: KeyEvent) {
        self.right_press = None;
        self.mouse_press = None;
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
            self.handle_action(action);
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
                self.hints.update(Some(HintRequest::Next), &self.table.game);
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
        if let Some(pressed) = play_key(code) {
            let shift = code == KeyCode::BackTab;
            play_keys(&mut self.table, |key| key == pressed, shift);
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
            switch_game_with_autosave_using(
                self.numbers.as_ref(),
                &mut self.table,
                game,
                &self.history,
                self.unrecorded_win,
                &|id| Store::for_game(id),
                true,
            )
        } else {
            let seed =
                deal_number::from_source(self.numbers.as_ref(), Some(self.table.game.seed()));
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
        self.mouse_press = None;
        self.right_press = None;
        self.hints.clear();
        self.confirm = None;
        self.table.inherit_autoplay(self.session_auto, !resumed);
        if !resumed {
            apply_auto_policy(&mut self.table, &mut self.session_auto);
        }
    }

    /// Play for the player where Auto or Finish does.
    fn tick(&mut self) {
        let now = self.table.clock().now();
        let secondary_input = std::mem::take(&mut self.secondary_input);
        let blocked = self.chooser.is_some()
            || self.help.is_some()
            || self.confirm.is_some()
            || self.mouse_press.is_some()
            || self.right_press.is_some()
            || secondary_input;
        self.table.set_clock_paused(
            self.chooser.is_some()
                || self.help.is_some()
                || self.table.game.outcome() != Outcome::Playing,
        );
        self.advance_auto(
            self.seen,
            self.session_auto,
            self.forced_reveals,
            now.as_secs_f64(),
            blocked,
        );
        if self.table.is_finishing() && !blocked && now >= self.next_finish {
            self.table.tick_finish();
            self.next_finish = now + Duration::from_millis(150);
        }
        // Moves made here are not the player's.
        self.seen = self.table.move_stamp();
        self.settle();
    }

    /// Record what the last change on the table means for the history.
    fn settle(&mut self) {
        self.hints.update(None, &self.table.game);
        self.settle_win();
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

    fn board(&self, area: Rect) -> Board {
        #[cfg(feature = "tui-graphics")]
        if let Some(viewport) = self.graphics.as_ref().and_then(|g| g.board_area(area)) {
            return Board::graphical(&self.table, viewport);
        }
        Board::new(&self.table, area)
    }

    fn graphic_fallback(&self) -> &'static str {
        #[cfg(feature = "tui-graphics")]
        if let Some(reason) = self
            .graphics
            .as_ref()
            .and_then(graphics::Graphics::fallback)
        {
            return reason;
        }
        self.graphics_fallback.unwrap_or("waiting for redraw")
    }

    fn graphic_active(&self, _area: Rect) -> bool {
        #[cfg(feature = "tui-graphics")]
        {
            self.graphics.as_ref().is_some_and(|g| g.ready(_area))
        }
        #[cfg(not(feature = "tui-graphics"))]
        {
            false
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
        let mode = if self.graphics_requested {
            if self.graphic_active(middle) {
                " [graphics]".to_owned()
            } else {
                format!(" [text: {}]", self.graphic_fallback())
            }
        } else {
            String::new()
        };
        let title = Span::styled(
            format!(" {}{mode}", self.table.variant().title()),
            BAR.fg(Color::Indexed(220)),
        );
        frame.render_widget(Line::from(vec![title, state.into()]).style(BAR), top);

        let board = self.board(middle);
        let hint = self.hints.actions.get(self.hints.index).copied();
        if self.graphic_active(middle) {
            #[cfg(feature = "tui-graphics")]
            if let Some(graphics) = &self.graphics {
                graphics.render(frame, middle);
            }
        } else {
            board.draw(&self.table, hint, self.drag_visual(), frame.buffer_mut());
        }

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
        if self.in_herdr {
            text.push(Line::from(""));
            text.push(Line::from(if self.herdr_configured {
                "Herdr: right-click forwarding enabled for this pane."
            } else {
                "Herdr: its pane menu may intercept right-click."
            }));
            text.push(Line::from(
                "Launch with --herdr-right-click to opt in to forwarding.",
            ));
            text.push(Line::from(
                "The setting persists for this pane. To restore Herdr's menu:",
            ));
            text.push(Line::from("herdr pane input --right-click herdr --current"));
        }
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
fn play_key(code: KeyCode) -> Option<Key> {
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
