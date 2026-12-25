//! Grids of open cards with gaps, against their rules written again.

mod shared;

use shared::{first_win, start};
use solgame_core::engine::{Action, Game as _, RuleGame, ZoneRole};
use std::collections::BTreeSet;

/// Rank from 1 to 13, and suit.
type Face = (u8, usize);

/// A game, its columns, its lowest rank and how often it can be redealt.
const GAMES: [(&str, usize, u8, usize); 10] = [
    ("gaps", 13, 2, 2),
    ("free-parking", 13, 2, 2),
    ("galary", 14, 1, 2),
    ("jungle", 14, 1, 1),
    ("spaces-and-aces", 14, 1, 0),
    ("maze", 9, 1, 0),
    ("red-moon", 14, 1, 2),
    ("house-of-commons", 10, 2, 1),
    ("pretzel", 5, 2, 0),
    ("paganini", 10, 1, 1),
];

/// The last rank of a row.
fn last(id: &str) -> u8 {
    match id {
        "maze" => 12,
        "house-of-commons" => 10,
        "pretzel" => 5,
        "paganini" => 9,
        _ => 13,
    }
}

fn board(game: &RuleGame) -> Vec<Option<Face>> {
    let zones = game.spec().zones_of(ZoneRole::Tableau).into_iter();
    let face = |zone| {
        let card = game.zone(zone).first()?.card;
        let rank = card.rank.value();
        // There the Six follows the Ace.
        let skipped = if game.spec().id.as_str() == "paganini" && rank > 1 {
            4
        } else {
            0
        };
        Some((rank - skipped, card.suit as usize))
    };
    zones.map(face).collect()
}

fn fits(
    id: &str,
    columns: usize,
    first: u8,
    board: &[Option<Face>],
    card: Face,
    to: usize,
) -> bool {
    let size = board.len();
    let above = |low: Face, high: Face| low.1 == high.1 && low.0 + 1 == high.0;
    if id == "maze" {
        let left = board[(to + size - 1) % size];
        let right = board[(to + 1) % size];
        return left.is_some_and(|left| above(left, card) || (left.0, card.0) == (12, 1))
            || right.is_some_and(|right| above(card, right));
    }
    if to.is_multiple_of(columns) {
        return card.0 == first;
    }
    let left = board[to - 1].is_some_and(|left| match id {
        "jungle" => left.0 + 1 == card.0,
        "spaces-and-aces" => left.1 == card.1 && left.0 < card.0,
        _ => above(left, card),
    });
    let both = matches!(id, "free-parking" | "galary");
    let right = both && !(to + 1).is_multiple_of(columns);
    left || right && board[to + 1].is_some_and(|right| above(card, right))
}

/// How many cards of each row stay in a redeal.
fn in_order(columns: usize, first: u8, board: &[Option<Face>]) -> Vec<usize> {
    let rows = board.chunks(columns);
    rows.map(|row| {
        let suit = row[0].map(|card| card.1);
        let right = |&(at, card): &(usize, &Option<Face>)| {
            card.is_some_and(|c| Some(c.1) == suit && usize::from(c.0) == at + usize::from(first))
        };
        row.iter().enumerate().take_while(right).count()
    })
    .collect()
}

#[test]
fn moves_and_redeals_follow_the_rules() {
    for (id, columns, first, redeals) in GAMES {
        for seed in 1..=12 {
            let mut game = start(id, seed);
            let mut redealt = 0;
            for step in 0..400_usize {
                let before = board(&game);
                let mut moves = BTreeSet::new();
                for (to, _) in before.iter().enumerate().filter(|(_, c)| c.is_none()) {
                    for (from, card) in before.iter().enumerate() {
                        if card.is_some_and(|c| fits(id, columns, first, &before, c, to)) {
                            moves.insert((from, to));
                        }
                    }
                }
                let legal = game.legal_actions();
                let found: BTreeSet<_> = legal
                    .iter()
                    .filter_map(|action| match *action {
                        Action::Move { from, to, .. } => Some((from.index(), to.index())),
                        _ => None,
                    })
                    .collect();
                assert_eq!(found, moves, "{id} {seed} {step}");
                assert_eq!(
                    legal.contains(&Action::Redeal),
                    moves.is_empty() && redealt < redeals,
                    "{id}"
                );
                if legal.is_empty() {
                    break;
                }
                let action = legal[step * 31 % legal.len()];
                game.apply(action).unwrap();
                if action != Action::Redeal {
                    continue;
                }
                redealt += 1;
                let after = board(&game);
                let kept = in_order(columns, first, &before);
                for (row, kept) in kept.into_iter().enumerate() {
                    let row = row * columns..(row + 1) * columns;
                    assert_eq!(after[row.clone()][..kept], before[row.clone()][..kept]);
                    let gaps: Vec<_> = (0..columns)
                        .filter(|&i| after[row.clone()][i].is_none())
                        .collect();
                    assert_eq!(gaps, [kept], "{id}");
                }
                let cards = |board: &[Option<Face>]| -> BTreeSet<Face> {
                    board.iter().flatten().copied().collect()
                };
                assert_eq!(cards(&after), cards(&before));
            }
        }
    }
}

#[test]
fn the_deal_leaves_the_right_gaps() {
    for seed in 1..=20 {
        for (id, columns, first, _) in GAMES {
            let board = board(&start(id, seed));
            let held = board.iter().flatten().count();
            let left: Vec<_> = board.iter().step_by(columns).copied().collect();
            match id {
                "gaps" | "free-parking" => assert_eq!((board.len(), held), (52, 48)),
                "maze" => assert_eq!(
                    (board.len(), held, board[52..].to_vec()),
                    (54, 48, vec![None; 2])
                ),
                "spaces-and-aces" => assert_eq!((held, left), (52, vec![None; 4])),
                "house-of-commons" => assert_eq!((board.len(), held), (40, 36)),
                "pretzel" => assert_eq!((board.len(), held), (20, 16)),
                _ => {
                    assert_eq!(held, if id == "paganini" { 36 } else { 52 });
                    assert!(left.iter().all(|card| card.is_some_and(|c| c.0 == first)));
                }
            }
            if matches!(id, "galary" | "red-moon") {
                assert!((0..4).all(|row| board[row * columns + 1].is_none()));
            }
            let banned = match id {
                "maze" => 13,
                _ => first - 1,
            };
            assert!(board.iter().flatten().all(|card| card.0 != banned));
        }
    }
}

#[test]
fn games_can_be_won() {
    for (id, columns, first, _) in GAMES {
        let last = last(id);
        let worth = |game: &RuleGame| {
            let board = board(game);
            let at = |i: usize| board[i % board.len()];
            let mut worth = 6 * game.cards_home() as i64;
            for (i, card) in board.iter().enumerate() {
                let next = (id == "maze" || (i + 1) % columns > 0).then(|| at(i + 1));
                let Some(next) = next else { continue };
                worth += match (*card, next) {
                    (Some(a), Some(b)) if a.1 == b.1 && a.0 + 1 == b.0 => 4,
                    // Nothing can follow the last card.
                    (Some(a), None) if a.0 == last && game.cards_home() < 40 => -4,
                    _ => 0,
                };
            }
            worth
        };
        // Deals that a narrow search wins, from a trial of the first sixty.
        let (seed, width) = match id {
            "gaps" => (9, 5),
            "free-parking" => (12, 5),
            "galary" => (34, 5),
            "jungle" => (10, 5),
            "maze" => (4, 5),
            "red-moon" => (1, 5),
            "house-of-commons" | "pretzel" => (2, 5),
            "paganini" => (8, 5),
            _ => (5, 40),
        };
        let won = first_win(start(id, seed), 200, width, worth);
        let game = won.unwrap_or_else(|| panic!("no win in {id}"));
        let board = board(&game);
        if id == "maze" {
            let ring: Vec<_> = board.iter().chain(&board).copied().collect();
            for suit in 0..4 {
                let ace = board
                    .iter()
                    .position(|&card| card == Some((1, suit)))
                    .unwrap();
                let run: Vec<_> = (1..=12).map(|rank| Some((rank, suit))).collect();
                assert_eq!(ring[ace..ace + 12], run);
            }
        } else {
            let length = usize::from(last + 1 - first);
            assert_eq!(in_order(columns, first, &board), [length; 4], "{id}");
        }
    }
}
