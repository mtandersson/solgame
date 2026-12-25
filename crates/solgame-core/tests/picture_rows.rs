//! Rows of piles that build by threes or twos, against their rules written again.

mod shared;

use shared::table::{count, legal, piles, single_moves, stock, walk, Face};
use shared::{first_win, start};
use solgame_core::engine::{Action, Game as _, RuleGame, ZoneRole};
use std::collections::BTreeSet;
use ZoneRole::{Foundation, Reserve, Stock, Tableau, Waste};

/// The decks of a game, the first ranks of its rows, and whether cards change places,
/// gaps stop the stock, and reserves take cards.
type Rules = (&'static str, usize, [u8; 3], bool, bool, bool);

const GALLERIES: [Rules; 8] = [
    ("picture-gallery", 2, [4, 3, 2], false, false, true),
    ("big-picture-gallery", 3, [4, 3, 2], false, false, true),
    ("huge-picture-gallery", 4, [4, 3, 2], false, false, true),
    ("royal-parade", 2, [2, 3, 4], true, false, false),
    ("big-parade", 3, [2, 3, 4], true, false, false),
    ("virginia-reel", 2, [2, 3, 4], true, true, false),
    ("three-up", 3, [2, 3, 4], true, true, false),
    ("blue-jacket", 2, [2, 3, 4], true, true, true),
];

fn next_by_three(low: Face, high: Face) -> bool {
    low.1 == high.1 && low.0 + 3 == high.0
}

/// Whether a pile of a row takes `card`, by the rank that starts this row.
fn row_takes(first: u8, pile: &[Face], card: Face) -> bool {
    match pile {
        [] => card.0 == first,
        [start, ..] => start.0 == first && next_by_three(*pile.last().unwrap(), card),
    }
}

#[test]
fn galleries_follow_their_rules() {
    for (id, decks, firsts, trade, gaps_stop, open) in GALLERIES {
        let opening = start(id, 1);
        let rows = piles(&opening, Tableau);
        assert_eq!(
            (rows.len(), count(&opening, Tableau)),
            (12 * decks, 12 * decks)
        );
        assert_eq!(count(&opening, Reserve), 4 * decks);
        assert_eq!(count(&opening, Stock), 36 * decks);
        if gaps_stop {
            assert_eq!([rows[0][0].0, rows[1][0].0, rows[2][0].0], firsts);
        }
        let (mut placed, mut traded, mut stopped) = (0, 0, 0);
        // These walks end early.
        let seeds = if gaps_stop { 60 } else { 8 };
        for seed in 1..=seeds {
            walk(id, seed, 250, |before, action, after| {
                let rows = piles(before, Tableau);
                let reserves = piles(before, Reserve);
                let first = |at: usize| firsts[at % 3];
                let settled = |at: usize| rows[at].first().is_some_and(|card| card.0 == first(at));
                let both_right = |a: usize, b: usize| {
                    let rank = |at: usize| rows[at].first().map(|card| card.0);
                    trade && rank(a) == Some(first(b)) && rank(b) == Some(first(a)) && !settled(a)
                };
                let expected = single_moves(
                    before,
                    &[("column", Tableau), ("reserve", Reserve)],
                    &[
                        ("column", Tableau),
                        ("reserve", Reserve),
                        ("home", Foundation),
                    ],
                    |(from, at), card, (to, target), pile| {
                        if from == "column" && settled(at) {
                            return false;
                        }
                        match to {
                            "home" => card.0 == 1,
                            "reserve" => open && pile.is_empty(),
                            _ => {
                                row_takes(first(target), pile, card)
                                    || from == "column" && both_right(at, target)
                            }
                        }
                    },
                );
                assert_eq!(legal(before), expected, "{id} {seed}");

                let left = stock(before);
                let gap = gaps_stop && rows.iter().any(Vec::is_empty);
                stopped += usize::from(gap && !left.is_empty());
                assert_eq!(
                    before.can_apply(Action::DealRow),
                    !left.is_empty() && !gap,
                    "{id}"
                );
                let (mut rows, mut reserves) = (rows.clone(), reserves);
                let mut left = left.into_iter();
                if let Action::Move { from, to, .. } = action {
                    let at =
                        |zone, role| before.spec().zones_of(role).iter().position(|&z| z == zone);
                    let target = at(to, Tableau);
                    if let (Some(a), Some(b)) = (at(from, Tableau), target) {
                        if both_right(a, b) {
                            rows.swap(a, b);
                            traded += 1;
                            assert_eq!(piles(after, Tableau), rows, "{id} {seed}");
                            return;
                        }
                    }
                    let source = match at(from, Tableau) {
                        Some(a) => &mut rows[a],
                        None => &mut reserves[at(from, Reserve).unwrap()],
                    };
                    let card = source.pop().unwrap();
                    if let Some(b) = target {
                        rows[b].push(card);
                        placed += 1;
                    } else if let Some(b) = at(to, Reserve) {
                        reserves[b].push(card);
                    }
                } else {
                    assert_eq!(action, Action::DealRow);
                    for pile in &mut reserves {
                        pile.extend(left.next());
                    }
                }
                if !gaps_stop {
                    for pile in reserves.iter_mut().filter(|pile| pile.is_empty()) {
                        pile.extend(left.next());
                    }
                }
                assert_eq!(
                    [piles(after, Tableau), piles(after, Reserve)],
                    [rows, reserves],
                    "{id}"
                );
            });
        }
        assert!(placed > 50, "{id}: {placed}");
        assert_eq!((traded > 0, stopped > 0), (trade, gaps_stop), "{id}");
    }
}

#[test]
fn piles_change_places_in_devils_grip() {
    let first = |at: usize| [2, 3, 4][at % 3];
    let (mut traded, mut built, mut runs, mut refilled) = (0, 0, 0, 0);
    for seed in 1..=15 {
        walk("devils-grip", seed, 300, |before, action, after| {
            let rows = piles(before, Tableau);
            let waste = piles(before, Waste).concat();
            let settled = |at: usize| rows[at].first().is_some_and(|card| card.0 == first(at));
            let fits = |pile: &[Face], card: Face, at: usize| match pile.last() {
                None => card.0 == first(at),
                Some(&top) => next_by_three(top, card),
            };
            let trades = |a: usize, b: usize| {
                !settled(a)
                    && !settled(b)
                    && !rows[a].is_empty()
                    && !rows[b].is_empty()
                    && (rows[a][0].0 == first(b) || rows[b][0].0 == first(a))
            };
            let mut expected = BTreeSet::new();
            for (b, pile) in rows.iter().enumerate() {
                if waste.last().is_some_and(|&card| fits(pile, card, b)) {
                    expected.insert((("waste", 0), 1, ("column", b)));
                }
                for (a, source) in rows
                    .iter()
                    .enumerate()
                    .filter(|&(a, _)| a != b && !settled(a))
                {
                    for length in 1..=source.len() {
                        let card = source[source.len() - length];
                        let whole = length == source.len();
                        if fits(pile, card, b) || whole && trades(a, b) {
                            expected.insert((("column", a), length, ("column", b)));
                        }
                    }
                }
            }
            assert_eq!(legal(before), expected, "{seed}");

            let Action::Move { from, count, to } = action else {
                return;
            };
            let columns = before.spec().zones_of(Tableau);
            let at = |zone| columns.iter().position(|&column| column == zone);
            let (mut rows, mut waste) = (rows.clone(), waste);
            let target = at(to).unwrap();
            let Some(source) = at(from) else {
                rows[target].push(waste.pop().unwrap());
                assert_eq!(piles(after, Tableau), rows);
                return;
            };
            let split = rows[source].len() - usize::from(count);
            if fits(&rows[target], rows[source][split], target) {
                let run = rows[source].split_off(split);
                built += 1;
                runs += usize::from(run.len() > 1);
                rows[target].extend(run);
            } else {
                rows.swap(source, target);
                traded += 1;
            }
            if rows[source].is_empty() {
                let next = waste.pop().or_else(|| stock(before).first().copied());
                refilled += usize::from(next.is_some());
                rows[source].extend(next);
            }
            assert_eq!(piles(after, Tableau), rows, "{seed}");
            assert_eq!(piles(after, Waste).concat(), waste, "{seed}");
        });
    }
    assert!(
        traded > 50 && built > 50 && refilled > 50,
        "{traded} {built} {refilled}"
    );
    assert!(runs > 0);
}

#[test]
fn wheels_build_only_without_a_stock() {
    for (id, decks, columns) in [("great-wheel", 2, 8), ("greater-wheel", 4, 12)] {
        let height = decks + 2;
        let opening = start(id, 1);
        assert_eq!(
            piles(&opening, Tableau)
                .iter()
                .map(Vec::len)
                .collect::<Vec<_>>(),
            vec![height; columns]
        );
        let (mut built, mut filled) = (0, 0);
        for seed in 1..=8 {
            walk(id, seed, 500, |before, action, after| {
                let closed = count(before, Stock) > 0;
                let expected = single_moves(
                    before,
                    &[("column", Tableau), ("waste", Waste)],
                    &[("home", Foundation), ("column", Tableau)],
                    |_, card, (to, at), pile| match (to, at, pile.last()) {
                        ("column", _, _) if closed => false,
                        ("column", _, top) => top.is_none_or(|top| (card.0 + 1, card.1) == *top),
                        // Hearts and diamonds are the red suits.
                        (_, 0, top) => {
                            card.0 == 1 && top.is_none_or(|top| is_red(*top) != is_red(card))
                        }
                        (_, _, Some(top)) => (card.0, card.1) == (top.0 + 2, top.1),
                        (_, at, None) => {
                            let start = if at <= 4 * decks { 2 } else { 3 };
                            card == (start, (at - 1) % 4)
                        }
                    },
                );
                assert_eq!(legal(before), expected, "{id} {seed}");
                let columns = before.spec().zones_of(Tableau);
                let Action::Move { from, to, .. } = action else {
                    return;
                };
                built += usize::from(columns.contains(&to));
                if columns.contains(&from) && before.zone(from).len() == 1 {
                    let waste = count(before, Waste);
                    let supply = if waste > 0 {
                        waste
                    } else {
                        count(before, Stock)
                    };
                    assert_eq!(after.zone(from).len(), supply.min(height), "{id} {seed}");
                    filled += usize::from(supply > 0);
                }
            });
        }
        assert!(built > 0 && filled > 0, "{id}: {built} {filled}");
    }
}

fn is_red(card: Face) -> bool {
    solgame_core::Suit::ALL[card.1].is_red()
}

#[test]
fn zeus_keeps_empty_columns_for_the_court() {
    let (mut opened, mut refused) = (0, 0);
    for seed in 1..=20 {
        walk("zeus", seed, 400, |before, _, _| {
            let columns = piles(before, Tableau);
            let empty = columns.iter().position(Vec::is_empty);
            assert!(empty.is_none() || count(before, Stock) == 0);
            let Some(empty) = empty else { return };
            for (at, column) in columns.iter().enumerate() {
                let Some(top) = column.last() else { continue };
                let goes = legal(before).contains(&(("column", at), 1, ("column", empty)));
                assert_eq!(goes, top.0 >= 12);
                opened += usize::from(goes);
                refused += usize::from(!goes);
            }
        });
    }
    assert!(opened > 0 && refused > 0, "{opened} {refused}");
}

/// Cards at home and in line count. A card costs something if it lies on one that is
/// wanted before it, and so does a gap that stops the stock.
fn worth(game: &RuleGame) -> i64 {
    let home = 20 * game.cards_home() as i64;
    let left = count(game, Stock) as i64;
    let columns = piles(game, Tableau);
    if game.spec().gallery().is_some() {
        let buries = |pile: &Vec<Face>| {
            let pairs = (0..pile.len()).flat_map(|high| (0..high).map(move |low| (low, high)));
            let buries = pairs.filter(|&(low, high)| pile[low].0 < pile[high].0);
            buries.count() as i64
        };
        let buried: i64 = piles(game, Reserve).iter().map(buries).sum();
        let gaps = columns.iter().filter(|column| column.is_empty()).count() as i64;
        let gaps_stop = game.spec().deal_row.is_some_and(|row| row.require_no_empty);
        return match gaps_stop {
            true if left > 0 => home - 40 * gaps - 4 * buried + left,
            true => home + 40 * gaps - 4 * buried,
            false => home + 8 * gaps * if left > 0 { -1 } else { 1 } - 2 * buried,
        };
    }
    let linked = |column: &Vec<Face>| {
        let pairs = column.windows(2);
        let linked = |pair: &&[Face]| pair[0].1 == pair[1].1 && pair[0].0 == pair[1].0 + 2;
        pairs.filter(linked).count() as i64
    };
    let runs: i64 = columns.iter().map(linked).sum();
    home + 12 * runs + 3 * left - count(game, Waste) as i64
}

/// A game and a deal of it that a search wins, with how many boards it follows.
const WINS: [(&str, u64, usize); 12] = [
    ("picture-gallery", 1, 20),
    ("big-picture-gallery", 1, 20),
    ("huge-picture-gallery", 1, 20),
    ("royal-parade", 5, 40),
    ("big-parade", 6, 30),
    ("virginia-reel", 311, 60),
    ("three-up", 208, 25),
    ("blue-jacket", 1, 60),
    ("devils-grip", 4, 12),
    ("great-wheel", 20, 12),
    ("greater-wheel", 4, 12),
    ("zeus", 8, 60),
];

#[test]
fn games_can_be_won() {
    // Several at a time, since the large games take some seconds each.
    std::thread::scope(|scope| {
        for (id, seed, width) in WINS {
            scope.spawn(move || {
                let won = first_win(start(id, seed), 400, width, worth);
                assert!(won.is_some(), "no win in {id}");
            });
        }
    });
}
