//! Exercise the real desktop table with window-only rendering hooks replaced.
#[allow(dead_code)]
#[path = "../src/spider_table.rs"]
mod spider_table;

mod art {
    pub fn text_width(text: &str, size: f32) -> f32 {
        text.len() as f32 * size * 0.5
    }
}

mod run_clear {
    use macroquad::prelude::Rect;
    use solgame_core::Card;
    use std::cell::Cell;

    thread_local! { static SWEEPS: Cell<usize> = const { Cell::new(0) }; }

    pub fn clear() {
        SWEEPS.set(0);
    }

    pub fn count() -> usize {
        SWEEPS.get()
    }

    pub fn queue(cards: Vec<(Card, Rect)>, _: Rect, _: f64) {
        assert_eq!(cards.len(), 13);
        SWEEPS.set(count() + 1);
    }
}

use solgame_app::{
    board::Zone,
    resume::{Action as SavedAction, Timeline},
    spider_game::{SpiderGame, SpiderProfile},
};
use solgame_core::{
    engine::{assist, Event, Game as _, ZoneRole},
    spider::Action,
};
use spider_table::{SpiderTable, Spot};

const ONE_SUIT: &str = include_str!("fixtures/spider-auto-1suit.replay");
const SPIDERETTE: &str = include_str!("fixtures/spider-auto-spiderette.replay");

fn fixture(script: &str, profile: &str) -> (u64, usize, Vec<Action>) {
    let mut tokens = script.split_whitespace();
    assert_eq!(tokens.next(), Some(profile));
    let seed = tokens.next().unwrap().parse().unwrap();
    let finish_count = tokens.next().unwrap().parse().unwrap();
    let moves = tokens
        .map(|token| {
            if token == "D" {
                Action::DealRow
            } else {
                let mut n = token.split('/').map(|n| n.parse().unwrap());
                Action::Move {
                    from: n.next().unwrap(),
                    index: n.next().unwrap(),
                    to: n.next().unwrap(),
                }
            }
        })
        .collect();
    (seed, finish_count, moves)
}

fn replay(profile: SpiderProfile, seed: u64, prefix: &[Action]) -> (SpiderGame, Timeline) {
    let mut game = SpiderGame::with_profile(seed, profile);
    let mut timeline = Timeline::new_spider(profile, seed);
    for &action in prefix {
        game.apply(action).unwrap();
        timeline.applied(SavedAction::Spider(action));
    }
    (game, timeline)
}

fn verify_native_finish(
    profile: SpiderProfile,
    script: &str,
    name: &str,
    runs: usize,
) -> std::io::Result<()> {
    let (seed, finish_count, moves) = fixture(script, name);
    assert_eq!(finish_count, runs);
    let (game, timeline) = replay(profile, seed, &moves);
    let plan = assist::collection_finish_plan(game.rules()).expect("stockless visible winner");
    assert_eq!(plan.len(), finish_count);
    assert!(finish_count > 0);
    let checkpoint = timeline.checkpoint(false)?;
    let attempt = checkpoint.attempt;
    let mut table = SpiderTable::from_checkpoint(checkpoint.clone(), game)?;
    table.inherit_autoplay(true, false);
    table.advance_autoplay(0., false);
    assert!(table.autoplay_enabled() && !table.autoplay_running());
    assert_eq!(table.game.rules().move_count(), moves.len());

    // A real selection must survive toggles and block the proof while held.
    let first = table.game.legacy_for(plan[0]).unwrap();
    let Action::Move { from, index, .. } = first else {
        panic!("collection proof must begin with a tableau transfer");
    };
    let spot = Spot(Zone::Column(from), index);
    table.activate(spot);
    table.toggle_autoplay();
    table.toggle_autoplay();
    assert_eq!(table.selected, Some(spot));
    table.advance_autoplay(1., false);
    assert_eq!(table.game.rules().move_count(), moves.len());
    assert_eq!(table.selected, Some(spot));

    table.cancel();
    table.advance_autoplay(2., true);
    assert!(!table.autoplay_running());
    table.advance_autoplay(3., false);
    assert!(table.autoplay_running());
    table.advance_autoplay(3.1, false);
    assert_eq!(table.game.rules().move_count(), moves.len());

    run_clear::clear();
    let mut expected = table.game.rules().clone();
    let mut before_last = expected.clone();
    for (i, action) in plan.into_iter().enumerate() {
        before_last = expected.clone();
        let events = expected.apply(action).unwrap();
        assert!(events
            .iter()
            .any(|event| matches!(event, Event::RunCompleted { .. })));
        table.advance_autoplay(5. + 10. * i as f64, false);
        assert_eq!(table.game.rules(), &expected);
        assert_eq!(table.progress().moves, (moves.len() + i + 1) as u64);
    }
    assert!(table.game.is_won());
    assert!(run_clear::count() >= finish_count);
    assert!(table.autoplay_enabled() && !table.autoplay_running());
    table.undo();
    assert_eq!(table.game.rules(), &before_last);
    table.advance_autoplay(100., false);
    assert_eq!(table.game.rules(), &before_last);
    assert!(!table.autoplay_running());
    table.redo();
    assert_eq!(table.game.rules(), &expected);
    assert_eq!(table.observe_win().unwrap().attempt, attempt);
    assert!(table.observe_win().is_none());
    Ok(())
}

#[test]
fn native_spider_auto_collects_only_proven_runs_and_preserves_history() -> std::io::Result<()> {
    verify_native_finish(SpiderProfile::OneSuit, ONE_SUIT, "spider-1suit", 1)
}

#[test]
fn native_four_suit_spiderette_auto_collects_two_real_runs_one_at_a_time() -> std::io::Result<()> {
    verify_native_finish(SpiderProfile::Spiderette, SPIDERETTE, "spiderette", 2)
}

#[test]
fn native_spiderette_waits_even_when_one_collection_is_possible_but_no_finish_is_proven(
) -> std::io::Result<()> {
    // The independently verified refusal is one legal manual rearrangement
    // short of the positive two-run fixture, not a crafted or hidden position.
    let (seed, _, mut moves) = fixture(SPIDERETTE, "spiderette");
    let preparation = moves.pop().unwrap();
    let (game, timeline) = replay(SpiderProfile::Spiderette, seed, &moves);
    assert_eq!(game.stock_len(), 0);
    assert!(game.columns().iter().flatten().all(|card| card.face_up));
    assert!(game.rules().legal_actions().into_iter().any(|action| {
        let mut probe = game.rules().clone();
        probe
            .apply(action)
            .unwrap()
            .iter()
            .any(|event| matches!(event, Event::RunCompleted { .. }))
    }));
    assert!(assist::collection_finish_plan(game.rules()).is_none());

    let mut prepared = game.rules().clone();
    prepared
        .apply(game.action_for(preparation).unwrap())
        .unwrap();
    assert_eq!(assist::collection_finish_plan(&prepared).unwrap().len(), 2);

    let mut table = SpiderTable::from_checkpoint(timeline.checkpoint(false)?, game)?;
    let initial = table.game.rules().clone();
    table.toggle_autoplay();
    for now in [0., 1., 5.] {
        table.advance_autoplay(now, false);
        assert_eq!(table.game.rules(), &initial);
        assert!(table.autoplay_enabled() && table.autoplay_running());
    }
    Ok(())
}

#[test]
fn native_spiderette_waits_for_the_stock_instead_of_dealing_or_guessing() {
    let mut table = SpiderTable::with_profile(5, SpiderProfile::Spiderette);
    let initial = table.game.rules().clone();
    let stock = initial.spec().first_of(ZoneRole::Stock).unwrap();
    assert!(!initial.zone(stock).is_empty());
    assert!(initial
        .legal_actions()
        .iter()
        .any(|a| matches!(a, solgame_core::engine::Action::Move { .. })));
    table.toggle_autoplay();
    for now in [0., 1., 5.] {
        table.advance_autoplay(now, false);
        assert_eq!(table.game.rules(), &initial);
        assert!(table.autoplay_enabled() && table.autoplay_running());
    }
}
