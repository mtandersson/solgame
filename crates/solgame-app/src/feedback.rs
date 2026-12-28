//! One presentation cue per frame. The graphical player consumes these on desktop and web.
//! The caller checks the live attempt and move count to discard replay/probe events.
use solgame_core::engine::{Event, RuleGame, ZoneRole};
use std::cell::Cell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    Deal,
    Place,
    Flip,
    Invalid,
    Complete,
    Win,
    Stuck,
}

thread_local! { static CUE:Cell<Option<Cue>>=const{Cell::new(None)}; }

pub fn take() -> Option<Cue> {
    CUE.take()
}
pub fn rejected() {
    CUE.set(Some(Cue::Invalid));
}

pub(crate) fn applied(game: &RuleGame, events: &[Event]) {
    crate::announcer::note_applied(game, events);
    let cue = if events.contains(&Event::Won) {
        Cue::Win
    } else if events.iter().any(|e| match *e {
        Event::RunCompleted { .. } => true,
        Event::CardsMoved { to, .. } => {
            game.spec().zones[to.index()].role == ZoneRole::Foundation
                && game.zone(to).len() == game.spec().ranks().count()
        }
        _ => false,
    }) {
        Cue::Complete
    } else if events.iter().any(|e| match *e {
        Event::CardFlipped { .. } | Event::StockRecycled => true,
        Event::CardsMoved { from, .. } => game.spec().zones[from.index()].role == ZoneRole::Stock,
        _ => false,
    }) {
        Cue::Flip
    } else {
        Cue::Place
    };
    CUE.set(Some(cue));
}

#[test]
fn events_prioritize_the_final_result() {
    use solgame_core::engine::{klondike::KLONDIKE_DRAW1, registry, Game as _};
    let mut game = registry::lookup_str(KLONDIKE_DRAW1)
        .unwrap()
        .start(5)
        .unwrap();
    let events = game.apply(solgame_core::engine::Action::Draw).unwrap();
    applied(&game, &events);
    assert_eq!(take(), Some(Cue::Flip));
    let stock = game.spec().first_of(ZoneRole::Stock).unwrap();
    let run = Event::RunCompleted {
        from: stock,
        to: stock,
        count: 13,
    };
    applied(&game, &[run]);
    assert_eq!(take(), Some(Cue::Complete));
    applied(&game, &[run, Event::Won]);
    assert_eq!(take(), Some(Cue::Win));
    rejected();
    assert_eq!(take(), Some(Cue::Invalid));
    assert_eq!(take(), None);
}

#[test]
fn a_foundation_of_a_short_deck_is_full_at_eight_cards() {
    use solgame_core::engine::{assist::foundation_action, registry, Action, Game as _, ZoneId};
    let (mut full, mut cues) = (0, 0);
    for seed in 0..60 {
        let mut game = registry::lookup_str("junction")
            .unwrap()
            .start(seed)
            .unwrap();
        loop {
            let zones = game.spec().zones.len() as u16;
            let mut home = (0..zones)
                .map(ZoneId)
                .filter_map(|from| foundation_action(&game, from));
            let action = home.next().unwrap_or(Action::Draw);
            let Ok(events) = game.apply(action) else {
                break;
            };
            applied(&game, &events);
            let complete = take() == Some(Cue::Complete);
            let filled = matches!(action, Action::Move { to, .. } if game.zone(to).len() == 8);
            assert_eq!(complete, filled);
            full += usize::from(filled);
            cues += 1;
        }
    }
    assert!(full > 0 && cues > full, "{full} of {cues}");
}
