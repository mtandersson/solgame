//! What the tests of several families have in common.
#![allow(dead_code)] // Each test file is a program of its own and uses a part.
pub mod table;

use solgame_core::engine::{registry, Action, Game as _, RuleGame, ZoneId};
use std::{
    cmp::Reverse,
    collections::HashSet,
    hash::{DefaultHasher, Hash as _, Hasher as _},
};

pub fn start(id: &str, seed: u64) -> RuleGame {
    registry::lookup_str(id).unwrap().start(seed).unwrap()
}

/// Search for a win: play every move from the `width` most promising boards at a
/// time, for so many moves. `worth` says how promising a board is.
pub fn first_win(
    game: RuleGame,
    moves: usize,
    width: usize,
    worth: impl Fn(&RuleGame) -> i64,
) -> Option<RuleGame> {
    let mut seen = HashSet::new();
    let mut lines = vec![game];
    for _ in 0..moves {
        let mut next = Vec::new();
        for (line, game) in lines.iter_mut().enumerate() {
            for action in game.legal_actions() {
                // The single moves lead to the same boards.
                if matches!(action, Action::CompoundMove { .. }) {
                    continue;
                }
                game.apply(action).unwrap();
                if game.is_won() {
                    return Some(game.clone());
                }
                if seen.insert(position(game)) {
                    next.push((worth(game), line, action));
                }
                game.undo();
            }
        }
        if next.is_empty() {
            return None;
        }
        next.sort_by_key(|&(worth, ..)| Reverse(worth));
        next.truncate(width);
        lines = next
            .into_iter()
            .map(|(_, line, action)| {
                let mut game = lines[line].clone();
                game.apply(action).unwrap();
                game
            })
            .collect();
    }
    None
}

fn position(game: &RuleGame) -> u64 {
    let mut hash = DefaultHasher::new();
    // With unlimited turns of the stock the same board could come back for ever.
    game.redeals_used().min(9).hash(&mut hash);
    for zone in 0..game.spec().zones.len() {
        for state in game.zone(ZoneId(zone as u16)) {
            (zone, state.card).hash(&mut hash);
        }
    }
    hash.finish()
}
