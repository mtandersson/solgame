//! Games with turns of their own, against their rules written again.

mod shared;

use shared::{first_win, start};
use solgame_core::engine::{Action, Game as _, RuleGame, ZoneId, ZoneRole};
use std::collections::BTreeSet;
use ZoneRole::{Cell, Discard, Foundation, Pyramid, Reserve, Stock, Tableau, Waste};

/// Rank from 1 to 13 and suit. Clubs are 0, diamonds 1, hearts 2 and spades 3.
type Face = (u8, usize);

fn piles(game: &RuleGame, role: ZoneRole) -> Vec<Vec<Face>> {
    let zones = game.spec().zones_of(role).into_iter();
    let face = |zone| -> Vec<Face> {
        let cards = game.zone(zone).iter();
        cards
            .map(|c| (c.card.rank.value(), c.card.suit as usize))
            .collect()
    };
    zones.map(face).collect()
}

fn count(game: &RuleGame, role: ZoneRole) -> usize {
    piles(game, role).concat().len()
}

/// The cards of the stock, the next one first.
fn stock(game: &RuleGame) -> Vec<Face> {
    piles(game, Stock).concat().into_iter().rev().collect()
}

/// A pile: what it is for and which one of its kind.
type Place = (&'static str, usize);

fn place(game: &RuleGame, zone: ZoneId) -> Place {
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
fn legal(game: &RuleGame) -> BTreeSet<(Place, usize, Place)> {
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
fn single_moves(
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
fn walk(id: &str, seed: u64, steps: usize, mut look: impl FnMut(&RuleGame, Action, &RuleGame)) {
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

#[test]
fn knockout_deals_three_rounds_of_five_rows() {
    for (id, suit) in [("knockout", 0), ("herz-zu-herz", 2)] {
        for seed in 1..=10 {
            let mut game = start(id, seed);
            assert_eq!((count(&game, Tableau), count(&game, Stock)), (3, 29));
            'game: for round in 0..3 {
                for row in 0..4 {
                    if game.is_won() {
                        break 'game;
                    }
                    let home = count(&game, Foundation);
                    game.apply(Action::DealRow).unwrap();
                    assert_eq!(count(&game, Foundation), home);
                    let columns = piles(&game, Tableau);
                    let expected = columns.iter().enumerate().filter_map(|(at, column)| {
                        (column.last()?.1 == suit).then_some((("column", at), 1, ("home", 0)))
                    });
                    assert_eq!(legal(&game), expected.collect(), "{id} {seed}");
                    while let Some(&((_, at), ..)) = legal(&game).iter().next() {
                        let before = (piles(&game, Tableau), stock(&game));
                        let from = game.spec().zones_of(Tableau)[at];
                        let to = game.spec().zones_of(Foundation)[0];
                        game.apply(Action::Move { from, count: 1, to }).unwrap();
                        let mut column = before.0[at].clone();
                        column.pop();
                        if id == "knockout" {
                            column.push(before.1[0]);
                        }
                        assert_eq!(piles(&game, Tableau)[at], column);
                    }
                    assert_eq!(game.can_apply(Action::DealRow), row < 3 && !game.is_won());
                }
                if game.is_won() {
                    break;
                }
                assert_eq!(game.can_apply(Action::Redeal), round < 2, "{id} {seed}");
                if round < 2 {
                    game.apply(Action::Redeal).unwrap();
                    assert_eq!(count(&game, Tableau), 3);
                }
            }
            assert_eq!(game.is_won(), count(&game, Foundation) == 8);
        }
    }
}

#[test]
fn a_hit_is_a_card_of_the_rank_that_is_called() {
    let mut lost = 0;
    for seed in 1..=20 {
        let mut game = start("hit-or-miss", seed);
        let mut deck = stock(&game);
        let (mut called, mut vain) = (0, 0);
        while vain < 2 && !deck.is_empty() {
            let mut kept = Vec::new();
            let mut hits = 0;
            for &card in &deck {
                assert!(!game.is_stuck());
                game.apply(Action::Draw).unwrap();
                called = called % 13 + 1;
                assert_eq!(game.called_rank().unwrap().value(), called);
                let hit = card.0 == called;
                assert_eq!(legal(&game).len(), usize::from(hit), "{seed}");
                if hit {
                    hits += 1;
                    let actions = game.legal_actions();
                    let play = |a: &&Action| matches!(a, Action::Move { .. });
                    game.apply(*actions.iter().find(play).unwrap()).unwrap();
                    assert!(legal(&game).is_empty(), "each call takes one card");
                } else {
                    kept.push(card);
                }
            }
            vain = if hits == 0 { vain + 1 } else { 0 };
            deck = kept;
            if !deck.is_empty() && vain < 2 {
                game.apply(Action::Draw).unwrap();
                assert_eq!(stock(&game), deck);
            }
        }
        assert_eq!(game.is_won(), deck.is_empty());
        if !game.is_won() {
            assert!(!game.can_apply(Action::Draw), "{seed}");
            lost += 1;
        }
    }
    assert!(lost > 10);
}

#[test]
fn cards_capture_their_neighbours() {
    let mut captures = [0; 2];
    for seed in 1..=10 {
        let look = |before: &RuleGame, action, after: &RuleGame| {
            let grid = piles(before, Tableau);
            let homes = piles(before, Foundation);
            let free = piles(before, Reserve).iter().position(Vec::is_empty);
            let at_home = |card: Face| usize::from(card.0) == homes[card.1].len() + 1;
            let mut expected = single_moves(
                before,
                &[("reserve", Reserve)],
                &[("home", Foundation)],
                |_, card, (_, home), _| card.1 == home && at_home(card),
            );
            expected.extend(single_moves(
                before,
                &[("column", Tableau)],
                &[("column", Tableau)],
                |(_, a), _, (_, b), pile| {
                    let beside = (a / 13 == b / 13 && a.abs_diff(b) == 1) || a.abs_diff(b) == 13;
                    let place = |&card: &Face| at_home(card) || free.is_some();
                    beside && pile.last().is_some_and(place)
                },
            ));
            assert_eq!(legal(before), expected, "{seed}");
            let Action::Move { from, to, .. } = action else {
                panic!("no other actions");
            };
            let (("column", from), ("column", to)) = (place(before, from), place(before, to))
            else {
                return;
            };
            let taken = grid[to][0];
            let mut moved = grid.clone();
            moved[to] = std::mem::take(&mut moved[from]);
            assert_eq!(piles(after, Tableau), moved);
            if at_home(taken) {
                captures[0] += 1;
                assert_eq!(piles(after, Foundation)[taken.1].last(), Some(&taken));
            } else {
                captures[1] += 1;
                assert_eq!(piles(after, Reserve)[free.unwrap()], [taken]);
            }
        };
        walk("the-last-monarch", seed, 60, look);
    }
    assert!(captures.iter().all(|&met| met > 10), "{captures:?}");
}

#[test]
fn the_card_of_the_bogey_goes_first() {
    let (mut forced, mut shuffled) = (0, 0);
    for seed in 1..=15 {
        let deal = start("the-bogey", seed);
        assert_eq!((count(&deal, Cell), count(&deal, Stock)), (5, 47));
        walk("the-bogey", seed, 200, |before, action, after| {
            let bogey = count(before, Waste) == 1;
            let lower = |card: Face, pile: &[Face]| {
                pile.last()
                    .is_none_or(|top| top.1 == card.1 && card.0 < top.0)
            };
            let from: &[_] = if bogey {
                &[("waste", Waste)]
            } else {
                &[("cell", Cell)]
            };
            let to = [("column", Tableau), ("discard", Discard)];
            let expected = single_moves(before, from, &to, |_, card, (to, _), pile| {
                if to == "discard" {
                    !bogey
                } else {
                    lower(card, pile)
                }
            });
            assert_eq!(legal(before), expected, "{seed}");
            let left = count(before, Stock) + count(before, Discard);
            assert_eq!(before.can_apply(Action::Draw), !bogey && left > 0);
            if bogey {
                forced += 1;
                let hand = (count(before, Cell) + left).min(5);
                assert_eq!((count(after, Cell), count(after, Waste)), (hand, 0));
            }
            if action == Action::Draw {
                assert_eq!(count(after, Waste), 1);
                if count(before, Stock) == 0 {
                    shuffled += 1;
                    assert_eq!(count(after, Stock), left - 1);
                    assert_eq!(count(after, Discard), 0);
                }
            }
        });
    }
    assert!(forced > 50, "{forced}");
    // Sensible play goes through the stock more than once.
    let mut game = start("the-bogey", 1);
    let mut before = 0;
    while count(&game, Waste) == 0 || !legal(&game).is_empty() {
        let actions = game.legal_actions();
        let discard = game.spec().zones_of(Discard)[0];
        let low = |action: &&Action| match **action {
            Action::Move { from, to, .. } if to == discard => {
                game.zone(from).last().unwrap().card.rank.value() < 9
            }
            Action::Move { from, .. } => game
                .zone(from)
                .last()
                .is_some_and(|top| top.card.rank.value() >= 9 || place(&game, from).0 == "waste"),
            _ => false,
        };
        let Some(&action) = actions.iter().find(low).or(actions.last()) else {
            break;
        };
        game.apply(action).unwrap();
        shuffled += usize::from(count(&game, Stock) > before);
        before = count(&game, Stock);
    }
    assert!(shuffled > 1, "{shuffled}");
}

#[test]
fn valentine_puts_the_columns_under_the_stock() {
    let mut rounds = 0;
    for seed in 1..=10 {
        walk("valentine", seed, 300, |before, action, after| {
            let columns = piles(before, Tableau);
            let waste = piles(before, Waste).concat();
            let next = |low: Face, high: Option<&Face>| high == Some(&(low.0 + 1, low.1));
            let mut expected = BTreeSet::new();
            for (at, column) in columns.iter().enumerate() {
                for (to, other) in columns.iter().enumerate() {
                    let sorted = |from: usize| {
                        let run = column[from..].windows(2);
                        run.clone().all(|two| next(two[1], Some(&two[0])))
                    };
                    for from in (0..column.len()).filter(|&from| to != at && sorted(from)) {
                        if next(column[from], other.last()) {
                            expected.insert((("column", at), column.len() - from, ("column", to)));
                        }
                    }
                }
                if waste.last().is_some_and(|&card| next(card, column.last())) {
                    expected.insert((("waste", 0), 1, ("column", at)));
                }
            }
            assert_eq!(legal(before), expected, "{seed}");
            let left = stock(before);
            assert_eq!(
                before.can_apply(Action::Draw),
                waste.is_empty() && !left.is_empty()
            );
            assert!(left.is_empty() || columns.iter().all(|column| !column.is_empty()));
            if action != Action::Redeal {
                return;
            }
            rounds += 1;
            let stream = [waste, left, columns.concat()].concat();
            let dealt = [piles(after, Tableau), piles(after, Waste)].concat();
            assert_eq!(dealt.concat(), stream[..5]);
            assert_eq!(stock(after), stream[5..]);
        });
    }
    assert!(rounds > 100, "{rounds}");
}

#[test]
fn moojub_starts_its_homes_in_order() {
    let mut met = 0;
    for seed in 1..=30 {
        walk("moojub", seed, 100, |before, action, after| {
            let homes = piles(before, Foundation);
            let hands = piles(before, Reserve);
            let tops: Vec<Face> = hands.iter().filter_map(|p| p.last().copied()).collect();
            let after_top = |card: Face, top: Face| card == (top.0 % 13 + 1, top.1);
            let first = homes.iter().position(Vec::is_empty).unwrap();
            let expected = single_moves(
                before,
                &[("reserve", Reserve)],
                &[("home", Foundation)],
                |_, card, (_, at), pile| match pile.last() {
                    Some(&top) => after_top(card, top),
                    None if at != first => false,
                    None => {
                        let suit = if at < 4 {
                            homes[..at].iter().all(|home| home[0].1 != card.1)
                        } else {
                            homes[at - 4][0].1 == card.1
                        };
                        suit && !tops.iter().any(|top| top.1 == card.1 && top.0 < card.0)
                            && !homes
                                .iter()
                                .any(|home| home.last().is_some_and(|&top| after_top(card, top)))
                    }
                },
            );
            met += expected.len();
            assert_eq!(legal(before), expected, "{seed}");
            if action == Action::DealRow {
                assert_eq!(count(after, Reserve), count(before, Reserve) + 4);
            }
        });
    }
    assert!(met > 200, "{met}");
}

#[test]
fn rosamund_leaves_last_but_for_the_king() {
    let mut turned = 0;
    for seed in 1..=10 {
        walk("rosamunds-bower", seed, 250, |before, action, after| {
            let home = piles(before, Foundation).concat();
            assert_eq!(home[0], (11, 3));
            let top = *home.last().unwrap();
            let from = [
                ("cell", Cell),
                ("waste", Waste),
                ("column", Tableau),
                ("last", Pyramid),
            ];
            let to = [("home", Foundation), ("waste", Waste)];
            let expected = single_moves(before, &from, &to, |(from, _), card, (to, _), _| {
                if to == "waste" {
                    return from == "cell";
                }
                card.0 % 13 + 1 == top.0 && (from != "last" || home.len() >= 50)
            });
            assert_eq!(legal(before), expected, "{seed}");
            let guards = piles(before, Reserve).concat();
            if let Action::Move { from, .. } = action {
                let (name, at) = place(before, from);
                if name == "column" {
                    let next: Vec<Face> = guards.last().copied().into_iter().collect();
                    assert_eq!(piles(after, Tableau)[at], next);
                }
            }
            if action == Action::DealRow && count(before, Stock) == 0 {
                turned += 1;
                // The first pile is turned up again first, from its bottom card.
                let mut cards = piles(before, Waste).concat();
                let drawn = piles(after, Cell).concat();
                cards.drain(..drawn.len());
                assert_eq!(stock(after), cards);
            }
        });
    }
    assert!(turned > 5, "{turned}");
}

/// A game and a deal of it that a search wins.
const WINS: [(&str, u64); 6] = [
    ("knockout", 1),
    ("herz-zu-herz", 1),
    ("the-last-monarch", 2),
    ("the-bogey", 1),
    ("moojub", 1),
    ("rosamunds-bower", 1),
];

/// How promising a board is.
fn worth(id: &str, game: &RuleGame) -> i64 {
    let home = count(game, Foundation) as i64;
    let columns = piles(game, Tableau);
    match id {
        "the-last-monarch" => {
            // No gap is filled again, so the cards have to stay in one piece.
            let mut left: BTreeSet<usize> = (0..52).filter(|&at| !columns[at].is_empty()).collect();
            let mut islands = 0;
            while let Some(first) = left.pop_first() {
                islands += 1;
                let mut found = vec![first];
                while let Some(at) = found.pop() {
                    let near = [(at % 13 > 0, 1), (at > 12, 13)];
                    let before = near.iter().filter(|(on, _)| *on).map(|(_, by)| at - by);
                    let after = [(at % 13 < 12, 1), (at < 39, 13)];
                    let after = after.iter().filter(|(on, _)| *on).map(|(_, by)| at + by);
                    let near: Vec<usize> = before.chain(after).collect();
                    found.extend(near.into_iter().filter(|at| left.remove(at)));
                }
            }
            let held = piles(game, Reserve).concat();
            let homes = piles(game, Foundation);
            let wait = held
                .iter()
                .map(|card| usize::from(card.0) - homes[card.1].len());
            let filled = |at: usize| !columns[at].is_empty();
            let beside = |at: usize| {
                i64::from(at % 13 < 12 && filled(at + 1)) + i64::from(at < 39 && filled(at + 13))
            };
            let links: i64 = (0..52).filter(|&at| filled(at)).map(beside).sum();
            3 * home + links - 100 * islands - wait.sum::<usize>() as i64
        }
        "the-bogey" => {
            let room = columns.iter().map(|column| match column.last() {
                None => 14,
                Some(top) => i64::from(top.0),
            });
            10 * columns.concat().len() as i64 + 4 * room.sum::<i64>()
        }
        "rosamunds-bower" => {
            let mut order = 0;
            for pile in piles(game, Waste) {
                order += pile
                    .windows(2)
                    .map(|two| if two[0].0 >= two[1].0 { -2 } else { 1 })
                    .sum::<i64>();
            }
            20 * home + order - 10 * i64::from(game.redeals_used())
        }
        _ => 20 * home + count(game, Stock) as i64,
    }
}

#[test]
fn luck_wins_some_games() {
    for (id, seed) in [("valentine", 1), ("hit-or-miss", 333)] {
        assert!(lucky(id, seed), "no win in {id}");
    }
}

/// Play the cards that fit, and turn the stock when none does. Now and then a card has
/// to wait, or Valentine comes round to the same deal.
fn lucky(id: &str, seed: u64) -> bool {
    let mut game = start(id, seed);
    let mut chance = seed;
    for _ in 0..40_000 {
        let actions = game.legal_actions();
        let play = |action: &&Action| matches!(action, Action::Move { .. });
        let action = actions.iter().find(play);
        let turn = actions.iter().find(|action| !play(action));
        chance ^= chance << 13;
        chance ^= chance >> 7;
        chance ^= chance << 17;
        let wait = id == "valentine" && chance.is_multiple_of(16);
        let Some(&action) = (if wait {
            turn.or(action)
        } else {
            action.or(turn)
        }) else {
            break;
        };
        game.apply(action).unwrap();
    }
    game.is_won()
}

#[test]
fn games_can_be_won() {
    for (id, seed) in WINS {
        let won = first_win(start(id, seed), 1500, 30, |game| worth(id, game));
        assert!(won.is_some(), "no win in {id}");
    }
}
