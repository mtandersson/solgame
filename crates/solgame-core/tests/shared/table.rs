//! The table as plain cards and places, for rules that are written again in a test.

use super::start;
use solgame_core::engine::{Action, Game as _, RuleGame, ZoneId, ZoneRole};
use std::collections::BTreeSet;
use ZoneRole::{Cell, Discard, Foundation, Pyramid, Reserve, Stock, Tableau, Waste};

/// Rank from 1 to 13 and suit. Clubs are 0, diamonds 1, hearts 2 and spades 3.
pub type Face = (u8, usize);

pub fn piles(game: &RuleGame, role: ZoneRole) -> Vec<Vec<Face>> {
    let zones = game.spec().zones_of(role).into_iter();
    let face = |zone| -> Vec<Face> {
        let cards = game.zone(zone).iter();
        cards
            .map(|c| (c.card.rank.value(), c.card.suit as usize))
            .collect()
    };
    zones.map(face).collect()
}

pub fn count(game: &RuleGame, role: ZoneRole) -> usize {
    piles(game, role).concat().len()
}

/// The cards of the stock, the next one first.
pub fn stock(game: &RuleGame) -> Vec<Face> {
    piles(game, Stock).concat().into_iter().rev().collect()
}

/// A pile: what it is for and which one of its kind.
pub type Place = (&'static str, usize);

pub fn place(game: &RuleGame, zone: ZoneId) -> Place {
    let role = game.spec().zones[zone.index()].role;
    let name = match role {
        Cell => "cell",
        Discard => "discard",
        Foundation => "home",
        Pyramid => "last",
        Reserve => "reserve",
        Tableau => "column",
        Waste => "waste",
        _ => "other",
    };
    let of_kind = game.spec().zones_of(role);
    (
        name,
        of_kind.iter().position(|&other| other == zone).unwrap(),
    )
}

/// The moves of one card or run that the game allows.
pub fn legal(game: &RuleGame) -> BTreeSet<(Place, usize, Place)> {
    let actions = game.legal_actions().into_iter();
    let moves = actions.filter_map(|action| match action {
        Action::Move { from, count, to } => {
            Some((place(game, from), usize::from(count), place(game, to)))
        }
        _ => None,
    });
    moves.collect()
}

/// Every pair of a top card and a pile that `fits` allows.
pub fn single_moves(
    game: &RuleGame,
    from: &[(&'static str, ZoneRole)],
    to: &[(&'static str, ZoneRole)],
    fits: impl Fn(Place, Face, Place, &[Face]) -> bool,
) -> BTreeSet<(Place, usize, Place)> {
    let mut moves = BTreeSet::new();
    for &(name, role) in from {
        for (at, pile) in piles(game, role).into_iter().enumerate() {
            let Some(&card) = pile.last() else { continue };
            for &(target, role) in to {
                for (spot, pile) in piles(game, role).into_iter().enumerate() {
                    let (from, to) = ((name, at), (target, spot));
                    if from != to && fits(from, card, to, &pile) {
                        moves.insert((from, 1, to));
                    }
                }
            }
        }
    }
    moves
}

/// Play some moves and give the board before and after each of them.
pub fn walk(id: &str, seed: u64, steps: usize, mut look: impl FnMut(&RuleGame, Action, &RuleGame)) {
    let mut game = start(id, seed);
    for step in 0..steps {
        let actions = game.legal_actions();
        let Some(&action) = actions.get(step * 31 % actions.len().max(1)) else {
            return;
        };
        let before = game.clone();
        game.apply(action).unwrap();
        look(&before, action, &game);
    }
}
