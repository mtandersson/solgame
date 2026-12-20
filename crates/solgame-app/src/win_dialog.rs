//! The "You won!" panel shown after the celebration, for every game.
//! State is thread-local so any game loop can open it through `save_win`.
use crate::art::{centered, plate, rgb, strong};
use macroquad::prelude::*;
use solgame_app::history::{Win, WinStats};
use std::cell::RefCell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    New,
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
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
    /// Dispatch on the next frame so the activation key cannot play a card.
    static PENDING: RefCell<Option<Choice>> = const { RefCell::new(None) };
    static CELEBRATING: RefCell<bool> = const { RefCell::new(false) };
}

const PANEL: Rect = Rect::new(280., 210., 440., 268.);

/// Floats at its nominal board position and shrinks to fit a small window,
/// with its own pointer mapping (#578).
pub fn frame() -> crate::viewport::ModalFrame {
    crate::viewport::ModalFrame::for_window(PANEL.size(), PANEL.h, PANEL.point())
}
const BUTTONS: [(Choice, &str); 4] = [
    (Choice::New, "New game"),
    (Choice::Replay, "Replay"),
    (Choice::Statistics, "Statistics"),
    (Choice::Close, "Close"),
];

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

/// Open the panel for a fresh win. `before` is the game's stats ahead of this win.
pub fn open(win: Win, before: Option<WinStats>, saved: bool, recorded: bool) {
    let (best_time, best_moves, first_win) = before
        .as_ref()
        .filter(|_| recorded)
        .map_or((false, false, false), |b| bests(&win, b));
    STATE.with(|s| {
        *s.borrow_mut() = Some(State {
            win,
            focus: 0,
            recorded,
            best_time,
            best_moves,
            first_win,
            saved,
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
        fields.push(("Score", score.label()));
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

pub fn input(pressed: bool) {
    use KeyCode::*;
    let mouse = frame().cursor();
    STATE.with(|cell| {
        let mut slot = cell.borrow_mut();
        let Some(state) = slot.as_mut() else { return };
        let choice = if is_key_pressed(Escape) {
            Some(Choice::Close)
        } else if is_key_pressed(F5) {
            Some(Choice::Statistics)
        } else if is_key_pressed(Enter) || is_key_pressed(KpEnter) || is_key_pressed(Space) {
            Some(BUTTONS[state.focus].0)
        } else if pressed {
            BUTTONS
                .iter()
                .enumerate()
                .find(|&(i, _)| button(i).contains(mouse))
                .map(|(_, b)| b.0)
        } else {
            let tab = is_key_pressed(Tab);
            let back = is_key_pressed(Left)
                || is_key_pressed(Up)
                || tab && (is_key_down(LeftShift) || is_key_down(RightShift));
            if back || tab || is_key_pressed(Right) || is_key_pressed(Down) {
                state.focus = navigate(state.focus, back);
            }
            None
        };
        if let Some(choice) = choice {
            *slot = None;
            PENDING.with(|p| *p.borrow_mut() = Some(choice));
        }
    });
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
        plate(PANEL, 6., rgb(0xc3cfdd));
        plate(
            Rect::new(PANEL.x + 1., PANEL.y + 1., PANEL.w - 2., PANEL.h - 2.),
            5.,
            rgb(0xf7f9fc),
        );
        let cx = PANEL.x + PANEL.w / 2.;
        let ink = rgb(0x1b2430);
        let muted = rgb(0x55606e);
        let title = state.win.deal.variant.title();
        let heading = "You won!";
        strong(
            heading,
            cx - crate::art::text_width(heading, 34.) / 2.,
            PANEL.y + 52.,
            34.,
            ink,
        );
        centered(
            &format!("{title} · Deal #{}", state.win.deal.seed),
            cx,
            PANEL.y + 78.,
            15.,
            muted,
        );
        draw_line(
            PANEL.x + 30.,
            PANEL.y + 94.,
            PANEL.x + PANEL.w - 30.,
            PANEL.y + 94.,
            1.,
            rgb(0xc3cfdd),
        );
        let fields = results(&state.win);
        let width = (PANEL.w - 60.) / fields.len() as f32;
        for (i, (label, value)) in fields.into_iter().enumerate() {
            let x = PANEL.x + 30. + width * (i as f32 + 0.5);
            centered(label, x, PANEL.y + 118., 13., muted);
            let size =
                (24. * ((width - 10.) / crate::art::text_width(&value, 24.)).min(1.)).floor();
            strong(
                &value,
                x - crate::art::text_width(&value, size) / 2.,
                PANEL.y + 144.,
                size,
                ink,
            );
        }
        draw_line(
            PANEL.x + 30.,
            PANEL.y + 156.,
            PANEL.x + PANEL.w - 30.,
            PANEL.y + 156.,
            1.,
            rgb(0xc3cfdd),
        );
        let note = if !state.saved {
            Some((
                "Could not save local history. The deal is unchanged.",
                rgb(0xa22d3d),
            ))
        } else if !state.recorded {
            None
        } else if state.first_win {
            Some(("First win of this game!", rgb(0x2a5ea8)))
        } else if state.best_time && state.best_moves {
            Some((
                "New personal best: quickest time and fewest moves.",
                rgb(0x2a5ea8),
            ))
        } else if state.best_time {
            Some(("New personal best: quickest time.", rgb(0x2a5ea8)))
        } else if state.best_moves {
            Some(("New personal best: fewest moves.", rgb(0x2a5ea8)))
        } else {
            None
        };
        if let Some((text, color)) = note {
            centered(text, cx, PANEL.y + 182., 15., color);
        }
        for (i, &(_, label)) in BUTTONS.iter().enumerate() {
            let r = button(i);
            let primary = i == state.focus;
            let hover = r.contains(mouse);
            let (fill, text) = if primary {
                (if hover { 0x1f5fbf } else { 0x2a6fd6 }, 0xffffff)
            } else {
                (if hover { 0xe3ecf8 } else { 0xffffff }, 0x1b2430)
            };
            plate(
                Rect::new(r.x - 1., r.y - 1., r.w + 2., r.h + 2.),
                4.,
                rgb(if primary { fill } else { 0xc3cfdd }),
            );
            plate(r, 4., rgb(fill));
            centered(label, r.x + r.w / 2., r.y + 22., 15., rgb(text));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_app::history::{Attempt, Deal, Variant};

    fn win(ms: u64, moves: u64) -> Win {
        let mut attempt = Attempt::start(Deal {
            variant: Variant::KlondikeDrawOne,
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
}
