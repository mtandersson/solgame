//! The "You won!" panel shown after the celebration, for every game.
//! State is thread-local so any game loop can open it through `save_win`.
use crate::toolkit::*;
use crate::{
    art::{centered, rgb, strong},
    dialog_style,
    palette::palette,
};
use solgame_app::history::{RecordedScore, Win, WinStats};
use solgame_core::scoring::Natural;
use std::cell::RefCell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    New,
    /// The deal was part of a series: see how it goes on.
    Series,
    Replay,
    Statistics,
    Close,
}

struct State {
    win: Win,
    focus: usize,
    /// False when the history already held this attempt, so no best applies.
    recorded: bool,
    best_time: bool,
    best_moves: bool,
    first_win: bool,
    saved: bool,
    series: bool,
    helped: bool,
    warned: bool,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
    /// Dispatch on the next frame so the activation key cannot play a card.
    static PENDING: RefCell<Option<Choice>> = const { RefCell::new(None) };
    static CELEBRATING: RefCell<bool> = const { RefCell::new(false) };
}

const PANEL: Rect = Rect::new(280., 210., 440., 268.);

/// Floats centred at its design size and shrinks to fit a small window,
/// with its own pointer mapping (#578).
fn frame() -> crate::viewport::ModalFrame {
    crate::viewport::ModalFrame::around(PANEL)
}
const BUTTONS: [(Choice, &str); 4] = [
    (Choice::New, "New game"),
    (Choice::Replay, "Replay"),
    (Choice::Statistics, "Statistics"),
    (Choice::Close, "Close"),
];

/// In a series the first button goes on with it instead.
fn buttons(series: bool) -> [(Choice, &'static str); 4] {
    let mut buttons = BUTTONS;
    if series {
        buttons[0] = (Choice::Series, "Series");
    }
    buttons
}

fn button(index: usize) -> Rect {
    Rect::new(
        PANEL.x + 30. + 96. * index as f32,
        PANEL.y + PANEL.h - 62.,
        86.,
        34.,
    )
}

/// Whether a win beats what `before` (the stats ahead of recording it) holds.
fn bests(win: &Win, before: &WinStats) -> (bool, bool, bool) {
    let first = before.wins == 0;
    (
        !first && before.quickest_ms.is_none_or(|best| win.elapsed_ms < best),
        !first && before.fewest_moves.is_none_or(|best| win.moves < best),
        first,
    )
}

/// What saving a win told about it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Saved {
    /// The game's stats ahead of this win.
    pub before: Option<WinStats>,
    pub saved: bool,
    /// False when the history already held this attempt.
    pub recorded: bool,
    pub series: bool,
    /// Its hidden cards were shown.
    pub helped: bool,
    /// It was played with the warning about lost deals on.
    pub warned: bool,
}

/// Open the panel for a fresh win.
pub fn open(win: Win, how: Saved) {
    let (best_time, best_moves, first_win) = how
        .before
        .filter(|_| how.recorded && !how.helped)
        .map_or((false, false, false), |b| bests(&win, &b));
    STATE.with(|s| {
        *s.borrow_mut() = Some(State {
            win,
            focus: 0,
            recorded: how.recorded,
            best_time,
            best_moves,
            first_win,
            saved: how.saved,
            series: how.series,
            helped: how.helped,
            warned: how.warned,
        });
    });
}

/// The cascade runs first; the panel waits until it ends.
pub fn set_celebrating(busy: bool) {
    CELEBRATING.with(|c| *c.borrow_mut() = busy);
}

pub fn is_open() -> bool {
    STATE.with(|s| s.borrow().is_some()) && !CELEBRATING.with(|c| *c.borrow())
}

pub fn pending() -> bool {
    STATE.with(|s| s.borrow().is_some())
}

fn navigate(index: usize, backwards: bool) -> usize {
    (index + if backwards { BUTTONS.len() - 1 } else { 1 }) % BUTTONS.len()
}

fn results(win: &Win) -> Vec<(&'static str, String)> {
    let mut fields = vec![
        ("Time", clock(win.elapsed_ms)),
        ("Moves", win.moves.to_string()),
    ];
    if let Some(score) = win.score {
        fields.push(match score {
            RecordedScore::Natural(Natural::Golf, points) => ("Cards left", points.to_string()),
            RecordedScore::Natural(_, points) => ("Score", points.to_string()),
            _ => ("Score", score.label()),
        });
    }
    fields
}

fn clock(ms: u64) -> String {
    let s = ms / 1000;
    format!("{}:{:02}", s / 60, s % 60)
}

pub fn take_choice() -> Option<Choice> {
    PENDING.with(|p| p.borrow_mut().take())
}

fn button_at(series: bool, mouse: Vec2) -> Option<Choice> {
    let hit = (0..BUTTONS.len()).find(|&i| button(i).contains(mouse))?;
    Some(buttons(series)[hit].0)
}

fn close_with(choice: Choice) {
    STATE.set(None);
    PENDING.set(Some(choice));
}

pub fn input(pressed: bool) {
    use KeyCode::*;
    let mouse = frame().cursor();
    let choice = STATE.with(|cell| {
        let mut slot = cell.borrow_mut();
        let state = slot.as_mut()?;
        if is_key_pressed(Escape) {
            Some(Choice::Close)
        } else if is_key_pressed(F5) {
            Some(Choice::Statistics)
        } else if keys::confirm() || is_key_pressed(Space) {
            Some(buttons(state.series)[state.focus].0)
        } else if pressed {
            button_at(state.series, mouse)
        } else {
            let tab = is_key_pressed(Tab);
            let back = is_key_pressed(Left) || is_key_pressed(Up) || tab && keys::shift();
            if back || tab || is_key_pressed(Right) || is_key_pressed(Down) {
                state.focus = navigate(state.focus, back);
            }
            None
        }
    });
    if let Some(choice) = choice {
        close_with(choice);
    }
}

pub fn draw() {
    if !is_open() {
        return;
    }
    let frame = frame();
    let mouse = frame.cursor();
    frame.paint(|| paint(mouse));
}

fn paint(mouse: Vec2) {
    STATE.with(|s| {
        let s = s.borrow();
        let Some(state) = s.as_ref() else { return };
        draw_rectangle(
            PANEL.x + 3.,
            PANEL.y + 5.,
            PANEL.w,
            PANEL.h,
            Color::new(0., 0., 0., 0.35),
        );
        dialog_style::panel(PANEL);
        let cx = PANEL.x + PANEL.w / 2.;
        let ink = rgb(palette().ink);
        let muted = rgb(palette().muted);
        let accent = rgb(palette().accent);
        let title = state.win.deal.variant.title();
        let heading = "You won!";
        strong(
            heading,
            cx - crate::art::text_width(heading, 34.) / 2.,
            PANEL.y + 52.,
            34.,
            ink,
        );
        let deal = format!(" · Deal #{}", state.win.deal.seed);
        let room = PANEL.w - 40. - crate::art::text_width(&deal, 15.);
        centered(
            &format!("{}{deal}", crate::art::shortened(title, 15., room)),
            cx,
            PANEL.y + 78.,
            15.,
            muted,
        );
        dialog_style::rule(PANEL.x + 30., PANEL.y + 94., PANEL.w - 60.);
        let fields = results(&state.win);
        let width = (PANEL.w - 60.) / fields.len() as f32;
        for (i, (label, value)) in fields.into_iter().enumerate() {
            let x = PANEL.x + 30. + width * (i as f32 + 0.5);
            centered(label, x, PANEL.y + 118., 13., muted);
            let size = crate::art::fitted(&value, 24., width - 10.);
            strong(
                &value,
                x - crate::art::text_width(&value, size) / 2.,
                PANEL.y + 144.,
                size,
                ink,
            );
        }
        dialog_style::rule(PANEL.x + 30., PANEL.y + 156., PANEL.w - 60.);
        let note = if !state.saved {
            Some((
                "Could not save local history. The deal is unchanged.",
                rgb(dialog_style::red(palette())),
            ))
        } else if state.helped {
            Some(("Won with hidden cards shown, so it is not counted.", accent))
        } else if !state.recorded {
            None
        } else if state.first_win {
            Some(("First win of this game!", accent))
        } else if state.best_time && state.best_moves {
            Some(("New personal best: quickest time and fewest moves.", accent))
        } else if state.best_time {
            Some(("New personal best: quickest time.", accent))
        } else if state.best_moves {
            Some(("New personal best: fewest moves.", accent))
        } else if state.warned {
            Some(("Won with the warning about lost deals on.", muted))
        } else {
            None
        };
        if let Some((text, color)) = note {
            centered(text, cx, PANEL.y + 182., 15., color);
        }
        for (i, &(_, label)) in buttons(state.series).iter().enumerate() {
            dialog_style::button(button(i), label, 15., i == 0, i == state.focus, mouse);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_app::history::{Attempt, Deal};
    use solgame_app::spec_game::SpecGame;

    fn win(ms: u64, moves: u64) -> Win {
        let mut attempt = Attempt::start(Deal {
            variant: SpecGame::DRAW_ONE,
            shuffle_version: 1,
            seed: 7,
        });
        Win {
            elapsed_ms: ms,
            moves,
            ..attempt.won(moves)
        }
    }

    #[test]
    fn panel_and_buttons_fit_every_window_shape() {
        let buttons: Vec<Rect> = (0..BUTTONS.len()).map(button).collect();
        crate::viewport::assert_modal_fits(
            |client| crate::viewport::ModalFrame::at(client, PANEL.size(), PANEL.h, PANEL.point()),
            &[&[PANEL][..], &buttons[..]].concat(),
        );
        for b in buttons {
            assert!(PANEL.contains(b.point()) && PANEL.contains(b.point() + b.size()));
        }
    }

    #[test]
    fn keyboard_focus_cycles_through_all_choices() {
        assert_eq!(BUTTONS[0].0, Choice::New);
        let mut focus = 0;
        for expected in [
            Choice::Replay,
            Choice::Statistics,
            Choice::Close,
            Choice::New,
        ] {
            focus = navigate(focus, false);
            assert_eq!(BUTTONS[focus].0, expected);
        }
        assert_eq!(navigate(0, true), 3);
    }

    #[test]
    fn personal_bests_compare_with_the_stats_before_the_win() {
        let none = WinStats::default();
        assert_eq!(bests(&win(5000, 90), &none), (false, false, true));
        let before = WinStats {
            wins: 2,
            quickest_ms: Some(6000),
            fewest_moves: Some(80),
            ..WinStats::default()
        };
        assert_eq!(bests(&win(5000, 90), &before), (true, false, false));
        assert_eq!(bests(&win(7000, 70), &before), (false, true, false));
        assert_eq!(bests(&win(6000, 80), &before), (false, false, false));
    }

    #[test]
    fn results_show_only_the_score_saved_for_this_deal() {
        use solgame_app::history::RecordedScore;
        let mut deal = win(61000, 50);
        assert_eq!(
            results(&deal),
            [("Time", "1:01".into()), ("Moves", "50".into())]
        );
        deal.score = Some(RecordedScore::Standard(0));
        assert_eq!(results(&deal)[2], ("Score", "Standard 0".into()));
        deal.score = Some(RecordedScore::Vegas(208));
        assert_eq!(results(&deal)[2], ("Score", "Vegas 208".into()));
    }

    #[test]
    fn clock_formats_minutes_and_seconds() {
        assert_eq!(clock(341_000), "5:41");
        assert_eq!(clock(59_999), "0:59");
    }

    #[test]
    fn buttons_fit_in_the_panel_without_overlap() {
        for i in 0..BUTTONS.len() {
            assert!(button(i).x + button(i).w <= PANEL.x + PANEL.w - 20.);
            if i > 0 {
                assert!(!button(i).overlaps(&button(i - 1)));
            }
        }
    }

    #[test]
    fn a_choice_closes_the_panel_and_is_carried_out_once() {
        let saved = |series| Saved {
            before: None,
            recorded: true,
            saved: true,
            series,
            helped: false,
            warned: false,
        };
        for (series, first) in [(false, Choice::New), (true, Choice::Series)] {
            let choices = [first, Choice::Replay, Choice::Statistics, Choice::Close];
            for (i, expected) in choices.into_iter().enumerate() {
                open(win(5000, 90), saved(series));
                assert!(pending() && take_choice().is_none());
                let choice = button_at(series, button(i).center()).unwrap();
                assert_eq!(choice, expected);
                close_with(choice);
                assert!(!pending());
                assert_eq!(take_choice(), Some(expected));
                assert_eq!(take_choice(), None);
            }
        }
        assert_eq!(button_at(false, PANEL.point()), None);
    }
}
