//! One presentation cue per frame. Only the desktop player consumes these.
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
            game.spec().zones[to.index()].role == ZoneRole::Foundation && game.zone(to).len() == 13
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
