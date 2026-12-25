//! Tables where a card has to find its way past other cards: what they allow while
//! they are played.

mod shared;

use shared::table::{count, legal, piles, single_moves, stock, walk, Face, Place};
use shared::{first_win, start};
use solgame_core::engine::dead_end::{DeadEndSearch, Verdict};
use solgame_core::engine::{Action, Game as _, RuleGame, ZoneRole};
use std::collections::BTreeSet;
use ZoneRole::{Cell, Foundation, Reserve, Stock, Tableau, Waste};

const GAMES: [&str; 6] = [
    "catherine-the-great",
    "british-constitution",
    "new-british-constitution",
    "shady-lanes",
    "princess-patience",
    "grandmammas-patience",
];

const PILES: [(&str, ZoneRole); 5] = [
    ("column", Tableau),
    ("reserve", Reserve),
    ("cell", Cell),
    ("waste", Waste),
    ("home", Foundation),
];

fn is_red(card: Face) -> bool {
    matches!(card.1, 1 | 2)
}

/// The next rank, with the Ace after the King.
fn next(rank: u8) -> u8 {
    rank % 13 + 1
}

/// Whether foundation number `at` takes the card. `base` is the first card of a deal.
fn takes_home(id: &str, homes: &[Vec<Face>], at: usize, card: Face, base: u8) -> bool {
    let pile = &homes[at];
    let top = pile.last().copied();
    let up = pile.len() as u8 + 1;
    match id {
        "catherine-the-great" => {
            let up = pile[0].0 == 13;
            let follows = |low: u8, high: u8| next(low) == high;
            let (top, suit) = top.unwrap();
            let fits = if up {
                follows(top, card.0)
            } else {
                follows(card.0, top)
            };
            pile.len() < 13 && suit == card.1 && fits
        }
        "british-constitution" | "new-british-constitution" => card == (up, at % 4) && up <= 11,
        "shady-lanes" => card.0 == up && top.is_none_or(|top| is_red(top) == is_red(card)),
        "princess-patience" => card == (up, at % 4),
        "grandmammas-patience" => {
            let wanted = match top {
                Some((top, _)) if at < 4 => (top + 11) % 13 + 1,
                Some((top, _)) => next(top),
                None if at < 4 => base,
                None => next(base),
            };
            pile.len() < 13 && card == (wanted, at % 4)
        }
        _ => unreachable!("{id}"),
    }
}

/// Whether nothing lies between this pile of the squares and the foundations.
fn is_free(columns: &[Vec<Face>], at: usize) -> bool {
    let row = at / 4 * 4;
    let mut inner = if at < 16 { at + 1..row + 4 } else { row..at };
    inner.all(|other| columns[other].is_empty())
}

fn expected(id: &str, game: &RuleGame, base: u8) -> BTreeSet<(Place, usize, Place)> {
    let (columns, homes) = (piles(game, Tableau), piles(game, Foundation));
    let from_top = |from: Place| from.0 == "column" && from.1 < 8;
    single_moves(game, &PILES[..4], &PILES, |from, card, to, pile| {
        let top = pile.last().copied();
        let down = |top: Face| card.0 + 1 == top.0;
        let alternating = |top: Face| down(top) && is_red(top) != is_red(card);
        if id == "princess-patience" && from.0 == "column" && !is_free(&columns, from.1) {
            return false;
        }
        if to.0 == "home" {
            let climbs = !id.contains("constitution") || from_top(from);
            return climbs && takes_home(id, &homes, to.1, card, base);
        }
        if (id, to.0) == ("grandmammas-patience", "cell") {
            return pile.is_empty() && from.0 != "cell";
        }
        if to.0 != "column" {
            return false;
        }
        match id {
            "catherine-the-great" => top.is_none_or(|top| card.0 == next(top.0)),
            "british-constitution" | "new-british-constitution" => {
                let below = match from.0 {
                    "waste" => to.1 >= 24,
                    _ => from.1 / 8 == to.1 / 8 + 1,
                };
                let strict = id == "british-constitution";
                below
                    && match top {
                        Some(top) if strict => alternating(top),
                        Some(top) => down(top),
                        None => strict || card.0 == 11,
                    }
            }
            "shady-lanes" => top.map_or(from.0 == "reserve", alternating),
            "princess-patience" => {
                top.map_or(from.0 == "waste", |top| down(top) && top.1 == card.1)
            }
            _ => from.0 != "column" && pile.len() < 2,
        }
    })
}

#[test]
fn every_move_follows_the_rules() {
    for id in GAMES {
        let mut kinds = BTreeSet::new();
        for seed in 1..=20 {
            let base = piles(&start(id, seed), Foundation).concat();
            let base = base.first().map_or(1, |card| card.0);
            walk(id, seed, 400, |before, _, _| {
                let moves = expected(id, before, base);
                assert_eq!(legal(before), moves, "{id} {seed}");
                kinds.extend(moves.iter().map(|(from, _, to)| (from.0, to.0)));
            });
        }
        assert!(kinds.contains(&("column", "home")), "{id}: {kinds:?}");
        assert!(kinds.len() > 2, "{id}: {kinds:?}");
    }
}

#[test]
fn an_empty_place_is_filled_at_once() {
    // The piles that never stay empty, and where their cards come from.
    let games: [(&str, ZoneRole, usize, &[ZoneRole]); 5] = [
        ("catherine-the-great", Tableau, 0, &[Waste, Stock]),
        ("british-constitution", Tableau, 24, &[Waste, Stock]),
        ("new-british-constitution", Tableau, 24, &[Waste, Stock]),
        ("shady-lanes", Reserve, 0, &[Waste, Stock]),
        ("grandmammas-patience", Tableau, 0, &[Reserve]),
    ];
    for (id, role, first, sources) in games {
        let mut filled = vec![0; sources.len()];
        for seed in 1..=20 {
            walk(id, seed, 400, |before, action, after| {
                let Action::Move { from, .. } = action else {
                    return;
                };
                let zones = before.spec().zones_of(role);
                let Some(at) = zones.iter().position(|&zone| zone == from) else {
                    return;
                };
                if at < first || before.zone(from).len() > 1 {
                    return;
                }
                let next = |source: ZoneRole| match source {
                    Stock => stock(before).first().copied(),
                    _ => piles(before, source).concat().last().copied(),
                };
                let source = sources.iter().position(|&source| next(source).is_some());
                let card = source.and_then(|source| next(sources[source]));
                let pile = &piles(after, role)[at];
                assert_eq!(*pile, Vec::from_iter(card), "{id} {seed}");
                if let Some(source) = source {
                    filled[source] += 1;
                }
            });
        }
        assert!(filled.iter().all(|&times| times > 0), "{id}: {filled:?}");
    }
}

/// A deal that a search wins, and how many boards it looks at side by side. It found
/// none in New British Constitution.
const WINNABLE: [(&str, u64, usize); 5] = [
    ("catherine-the-great", 11, 10),
    ("british-constitution", 41, 100),
    ("shady-lanes", 192, 10),
    ("princess-patience", 76, 10),
    ("grandmammas-patience", 10, 10),
];

#[test]
fn these_games_are_won_by_a_search() {
    let worth = |game: &RuleGame| {
        let waiting = count(game, Waste) + count(game, Cell);
        let mut worth = 20 * count(game, Foundation) as i64 - 3 * waiting as i64;
        if game.spec().id.as_str() == "british-constitution" {
            // Every row that a card has climbed.
            let columns = piles(game, Tableau).into_iter().enumerate();
            let climbed = columns.map(|(at, pile)| (4 - at / 8) * pile.len());
            worth += 3 * climbed.sum::<usize>() as i64;
        }
        worth
    };
    for (id, seed, width) in WINNABLE {
        let won = first_win(start(id, seed), 900, width, worth);
        let mut game = won.unwrap_or_else(|| panic!("no win in {id}"));
        // No board on the way to the win may be called lost.
        while game.undo() {
            let mut search = DeadEndSearch::new(&game);
            let verdict = (0..20).find_map(|_| search.step());
            assert_ne!(verdict, Some(Verdict::Dead), "{id}");
        }
    }
}
