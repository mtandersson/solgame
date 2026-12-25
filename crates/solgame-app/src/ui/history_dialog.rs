//! The Past deals and Statistics views of the local history.

use crate::art::{plate, rgb, words};
use crate::palette::palette;
use crate::screen_reader::scene;
use crate::toolkit::*;
use crate::{art, dialog_style, history_replay, shortcut_button, statistics, viewport};
use solgame_app::history::{Outcome, RecordedScore, Summary, Win};

pub(crate) const HISTORY_CLOSE: Rect = Rect::new(707., 528., 102., 35.);
pub(crate) const HISTORY_PANEL: Rect = Rect::new(38., 94., 924., 492.);

pub(crate) const HISTORY_VIEW: Rect = Rect::new(632., 124., 177., 36.);
pub(crate) const HISTORY_FILTER: Rect = Rect::new(432., 124., 190., 36.);
pub(crate) const HISTORY_GAME: Rect = Rect::new(819., 124., 130., 36.);

/// Capped frames (#577): each screen is centred in the window at its design
/// size and shrinks to fit a small one, with its own pointer mapping.
pub(crate) fn history_frame() -> viewport::ModalFrame {
    viewport::ModalFrame::around(HISTORY_PANEL)
}

pub(crate) fn render_history(
    statistics: &statistics::Statistics,
    recent: &Result<Vec<Win>, String>,
    summary: Option<&Result<Summary, String>>,
    replay: &history_replay::Selection,
) {
    history_frame().show(|mouse| {
        history_body(statistics, recent, summary, replay, mouse);
    });
}

pub(crate) fn history_body(
    statistics: &statistics::Statistics,
    recent: &Result<Vec<Win>, String>,
    summary: Option<&Result<Summary, String>>,
    replay: &history_replay::Selection,
    mouse: Vec2,
) {
    dialog_style::panel(HISTORY_PANEL);
    let scores = statistics.high_scores;
    let title = statistics.title(summary.is_some());
    // The table and the charts use the full width.
    let left = if summary.is_some() { 62. } else { 184. };
    words(title, left - 1., 148., 36., rgb(palette().ink));
    let subtitle = match (summary, scores) {
        (Some(Ok(summary)), _) => statistics.scope().unwrap_or_else(|| {
            let warned = match summary.warned_wins {
                0 => String::new(),
                1 => " · 1 win with the warning on".to_owned(),
                n => format!(" · {n} wins with the warning on"),
            };
            overall_line(summary.overall()) + &warned
        }),
        (None, Some(game)) if statistics.warned.contains(&true) => {
            format!("{} · * the warning about lost deals was on", game.title())
        }
        (None, Some(game)) => game.title().to_owned(),
        _ if statistics.warned.contains(&true) => {
            "Local history only · * the warning about lost deals was on".to_owned()
        }
        _ => "Local history only".to_owned(),
    };
    words(&subtitle, left, 178., 18., rgb(palette().muted));
    shortcut_button(
        HISTORY_VIEW,
        match (summary, scores) {
            (Some(_), _) => "Past deals (Tab)",
            (None, None) => "High scores (Tab)",
            (None, Some(_)) => "Summary (Tab)",
        },
        18.,
        mouse,
    );
    if let Some(summary) = summary {
        statistics.draw(summary, mouse);
        shortcut_button(HISTORY_CLOSE, "Close", 20., mouse);
        return;
    } else {
        if scores.is_none() {
            shortcut_button(HISTORY_FILTER, &statistics.filter_label(), 18., mouse);
            shortcut_button(HISTORY_GAME, statistics.game_label(), 16., mouse);
        }
        match recent {
            Ok(wins) if wins.is_empty() => {
                words(
                    if scores.is_some() {
                        "No scores here yet."
                    } else {
                        "No recorded deals here yet."
                    },
                    184.,
                    240.,
                    24.,
                    rgb(palette().ink),
                );
            }
            Ok(wins) => {
                let first = if scores.is_some() { "Score" } else { "Game" };
                words(first, 184., 220., 20., rgb(palette().accent));
                words("Deal", 370., 220., 20., rgb(palette().accent));
                words("Time", 663., 220., 18., rgb(palette().accent));
                words("Moves", 748., 220., 17., rgb(palette().accent));
                words("Started", 525., 220., 16., rgb(palette().accent));
                let last = if scores.is_some() {
                    "Result"
                } else {
                    "Result / score"
                };
                words(last, 812., 220., 16., rgb(palette().accent));
                let start = replay.start();
                for (index, win) in wins
                    .iter()
                    .enumerate()
                    .skip(start)
                    .take(history_replay::PAGE)
                {
                    let rect = history_replay::row(index - start);
                    scene::row(rect, replay.index() == index);
                    if replay.index() == index || rect.contains(mouse) {
                        plate(
                            rect,
                            4.,
                            rgb(if replay.index() == index {
                                palette().selected
                            } else {
                                palette().bar
                            }),
                        );
                    }
                    let y = rect.y + 23.;
                    let ranked = win
                        .score
                        .filter(|_| scores.is_some())
                        .map(|score| format!("{}.  {}", index + 1, score.label()));
                    let name = ranked.as_deref().unwrap_or(win.deal.variant.title());
                    let seconds = win.elapsed_ms / 1000;
                    let name = art::shortened(name, 18., 178.);
                    words(&name, 184., y, 18., rgb(palette().ink));
                    let seed = win.deal.seed.to_string();
                    words(
                        &seed,
                        370.,
                        y,
                        art::fitted(&seed, 16., 145.),
                        rgb(palette().ink),
                    );
                    if let Some(date) = statistics.dates.get(index) {
                        words(
                            date,
                            525.,
                            y,
                            art::fitted(date, 16., 128.),
                            rgb(palette().ink),
                        );
                    }
                    words(
                        &format!("{}:{:02}", seconds / 60, seconds % 60),
                        663.,
                        y,
                        18.,
                        rgb(palette().ink),
                    );
                    words(&win.moves.to_string(), 748., y, 18., rgb(palette().ink));
                    let outcome = statistics.outcomes.get(index).copied();
                    let score = match outcome {
                        Some(outcome) if scores.is_some() => outcome.label().to_owned(),
                        Some(Outcome::Lost | Outcome::Abandoned | Outcome::Helped) => {
                            let ended = outcome.map(Outcome::label).unwrap_or_default();
                            win.score
                                .map_or(ended.into(), |s| format!("{ended} · {}", s.points()))
                        }
                        _ => win.score.map_or("Won".into(), RecordedScore::label),
                    };
                    let score = if statistics.warned.get(index) == Some(&true) {
                        score + " *"
                    } else {
                        score
                    };
                    let size = art::fitted(&score, 16., 128.);
                    words(&score, 812., y, size, rgb(palette().ink));
                }
            }
            Err(_) => {
                words(
                    "Could not read local history. Your deal is unchanged.",
                    184.,
                    240.,
                    21.,
                    rgb(palette().ink),
                );
                words(
                    "Check accessibility of the Solgame data directory.",
                    184.,
                    270.,
                    18.,
                    rgb(palette().muted),
                );
            }
        }
    }
    shortcut_button(HISTORY_CLOSE, "Close", 20., mouse);
    let page_hint;
    let status = if let (None, Ok(wins)) = (summary, recent) {
        if let Some(win) = wins.get(replay.index()) {
            if history_replay::replay_game(win.deal).is_some() {
                dialog_style::button(
                    history_replay::BUTTON,
                    if replay.armed() {
                        "Confirm replay"
                    } else {
                        "Replay deal (Enter)"
                    },
                    18.,
                    true,
                    false,
                    mouse,
                );
                if replay.armed() {
                    "Replace the current deal? Esc cancels."
                } else {
                    page_hint = format!(
                        "↑ ↓ or scroll · Deal {} of {}",
                        replay.index() + 1,
                        wins.len()
                    );
                    &page_hint
                }
            } else {
                "This older shuffle version cannot be replayed."
            }
        } else {
            "F5 or Esc: return to the deal"
        }
    } else {
        "F5 or Esc: return to the deal"
    };
    words(status, 184., 552., 16., rgb(palette().muted));
}

fn overall_line((points, games): (i64, usize)) -> String {
    let games = match games {
        1 => "1 game".to_owned(),
        n => format!("{n} games"),
    };
    format!("Overall score {points} · best scores of {games} added up")
}

#[test]
fn the_overall_line_counts_games() {
    assert_eq!(
        overall_line((260, 1)),
        "Overall score 260 · best scores of 1 game added up"
    );
    assert_eq!(
        overall_line((0, 0)),
        "Overall score 0 · best scores of 0 games added up"
    );
}
