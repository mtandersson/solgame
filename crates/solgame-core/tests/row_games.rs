//! Games on one row of 52 cards that closes up, against their rules written again.

mod shared;

use shared::{first_win, start};
use solgame_core::engine::{Action, Game as _, Outcome, RuleGame, ZoneId, ZoneRole};
use solgame_core::{Card, Rank, Suit};

/// The top cards of the row, without the gaps, and the pile each of them lies on.
fn row(game: &RuleGame) -> (Vec<Card>, Vec<ZoneId>) {
    let zones = game.spec().zones_of(ZoneRole::Tableau).into_iter();
    zones
        .filter_map(|zone| Some((game.zone(zone).last()?.card, zone)))
        .unzip()
}

fn matches(a: Card, b: Card) -> bool {
    a.rank == b.rank || a.suit == b.suit
}

/// Which places of the row can leave together, from the first to the last. In Bayan
/// only these two leave.
fn groups(id: &str, row: &[Card]) -> Vec<(usize, usize)> {
    let mut groups = Vec::new();
    for from in 0..row.len() {
        for to in from..row.len() {
            let worth = |most: u32| -> u32 {
                let ranks = row[from..=to].iter().map(|card| card.rank.value().into());
                ranks.map(|value: u32| value.min(most)).sum()
            };
            let len = to - from + 1;
            let leaves = match id {
                "push-pin" | "royal-marriage" => {
                    len <= 2
                        && from > 0
                        && to + 1 < row.len()
                        && matches(row[from - 1], row[to + 1])
                }
                "decade" => len > 1 && [10, 20, 30].contains(&worth(10)),
                "seven-up" => len <= 4 && worth(13) % 7 == 0,
                "bayan" => (len == 2 || len == 4) && matches(row[from], row[to]),
                _ => unreachable!(),
            };
            if leaves {
                groups.push((from, to));
            }
        }
    }
    groups
}

#[test]
fn groups_leave_and_the_row_closes_up() {
    let games = [
        ("push-pin", 50),
        ("royal-marriage", 50),
        ("decade", 52),
        ("seven-up", 52),
        ("bayan", 52),
    ];
    for (id, goal) in games {
        for seed in 1..=8 {
            let mut game = start(id, seed);
            for step in 0..60_usize {
                let (cards, zones) = row(&game);
                assert_eq!(
                    zones[..],
                    game.spec().zones_of(ZoneRole::Tableau)[..zones.len()]
                );
                let gone = 52 - cards.len();
                assert_eq!(game.is_won(), gone == goal, "{id}");
                if game.is_won() {
                    break;
                }
                let groups = groups(id, &cards);
                let mut expected: Vec<_> = groups
                    .iter()
                    .map(|&(from, to)| match from == to {
                        true => Action::Remove(zones[from]),
                        false => Action::Pair(zones[from], zones[to]),
                    })
                    .collect();
                let mut legal = game.legal_actions();
                legal.sort_by_key(|action| format!("{action:?}"));
                expected.sort_by_key(|action| format!("{action:?}"));
                assert_eq!(legal, expected, "{id} {seed}");
                let Some(&(from, to)) = groups.get(step * 31 % groups.len().max(1)) else {
                    assert_eq!(game.outcome(), Outcome::Stuck);
                    break;
                };
                let mut left = cards.clone();
                if id == "bayan" {
                    left.remove(to);
                    left.remove(from);
                } else {
                    left.drain(from..=to);
                }
                let action = match from == to {
                    true => Action::Remove(zones[from]),
                    false => Action::Pair(zones[from], zones[to]),
                };
                game.apply(action).unwrap();
                assert_eq!(row(&game).0, left, "{id}");
                game.undo();
                assert_eq!(row(&game).0, cards, "{id}");
                game.redo();
            }
        }
    }
}

#[test]
fn the_royal_couple_stands_at_the_ends() {
    let hearts = |rank| Card {
        rank,
        suit: Suit::Hearts,
    };
    for seed in 1..=20 {
        let (cards, _) = row(&start("royal-marriage", seed));
        assert_eq!(cards.len(), 52);
        assert_eq!(cards[0], hearts(Rank::Queen));
        assert_eq!(cards[51], hearts(Rank::King));
    }
}

#[test]
fn piles_fold_to_the_left() {
    for (id, steps, piles) in [
        ("twenty-three-skidoo", [2, 3], 2),
        ("accordions-revenge", [1, 3], 1),
    ] {
        for seed in 1..=8 {
            let mut game = start(id, seed);
            for step in 0..60_usize {
                let (cards, zones) = row(&game);
                let last = game.last_card().is_none_or(|card| cards.contains(&card));
                assert_eq!(game.is_won(), cards.len() == piles && last);
                let mut expected = Vec::new();
                for (at, back) in (0..cards.len()).flat_map(|at| steps.map(|back| (at, back))) {
                    if at >= back && matches(cards[at], cards[at - back]) {
                        expected.push((zones[at], zones[at - back]));
                    }
                }
                let mut legal: Vec<_> = game
                    .legal_actions()
                    .into_iter()
                    .map(|action| match action {
                        Action::Move { from, to, count } => {
                            assert_eq!(game.zone(from).len(), count.into());
                            (from, to)
                        }
                        other => panic!("{other:?}"),
                    })
                    .collect();
                if game.is_won() {
                    expected.clear();
                }
                legal.sort_unstable();
                expected.sort_unstable();
                assert_eq!(legal, expected, "{id} {seed}");
                let actions = game.legal_actions();
                let Some(&action) = actions.get(step * 31 % actions.len().max(1)) else {
                    break;
                };
                game.apply(action).unwrap();
            }
        }
    }
}

#[test]
fn a_card_from_the_third_on_is_named() {
    let mut named = std::collections::HashSet::new();
    for seed in 1..=60 {
        let game = start("accordions-revenge", seed);
        let last = game.last_card().unwrap();
        let at = row(&game).0.iter().position(|&card| card == last).unwrap();
        assert!(at >= 2);
        named.insert(at);
        assert_eq!(start("accordions-revenge", seed).last_card(), Some(last));
    }
    assert!(named.len() > 20);
    assert_eq!(start("accordion", 1).last_card(), None);
}

/// How many cards match one that can come near them, for the cards named `last` and
/// all others.
fn prospect(cards: &[Card], last: Option<Card>) -> i64 {
    let near = |apart: usize| {
        let pairs = cards.windows(apart);
        pairs.filter(move |w| matches(w[0], w[apart - 1])).count() as i64
    };
    let friends = last.map_or(0, |last| {
        let at = cards.iter().position(|&card| card == last);
        at.map_or(-10_000, |at| {
            let before = cards[..at].iter().filter(|&&card| matches(card, last));
            before.count() as i64
        })
    });
    (2..=4).map(near).sum::<i64>() + friends
}

#[test]
fn a_row_can_be_cleared() {
    for id in ["push-pin", "royal-marriage", "decade", "seven-up", "bayan"] {
        let worth = |game: &RuleGame| prospect(&row(game).0, None);
        let won = (1..=6).find_map(|seed| first_win(start(id, seed), 60, 20, worth));
        assert!(won.is_some_and(|game| game.is_won()), "no win for {id}");
    }
}

/// A row and the places and distances that led to it.
type Line = (Vec<Card>, Vec<(usize, usize)>);

/// Search on a bare row of cards, since a whole game is slow to copy.
fn moves_that_fold(cards: Vec<Card>, steps: [usize; 2], last: Option<Card>) -> Vec<(usize, usize)> {
    let mut lines = vec![(cards, Vec::new())];
    loop {
        let mut next: Vec<Line> = Vec::new();
        for (cards, moves) in &lines {
            for (at, back) in (0..cards.len()).flat_map(|at| steps.map(|back| (at, back))) {
                if at >= back && matches(cards[at], cards[at - back]) {
                    let mut after = cards.clone();
                    after[at - back] = after.remove(at);
                    let moves = moves.iter().copied().chain([(at, back)]).collect();
                    next.push((after, moves));
                }
            }
        }
        if next.is_empty() {
            return lines.swap_remove(0).1;
        }
        next.sort_by_cached_key(|(cards, _)| std::cmp::Reverse(prospect(cards, last)));
        next.dedup_by(|a, b| a.0 == b.0);
        next.truncate(300);
        lines = next;
    }
}

#[test]
fn a_row_can_be_folded() {
    for (id, steps, seeds) in [
        ("twenty-three-skidoo", [2, 3], 1..=6),
        ("accordions-revenge", [1, 3], 15..=20),
    ] {
        let won = seeds.into_iter().any(|seed| {
            let mut game = start(id, seed);
            for (at, back) in moves_that_fold(row(&game).0, steps, game.last_card()) {
                let zones = row(&game).1;
                let (from, to) = (zones[at], zones[at - back]);
                let count = game.zone(from).len() as u8;
                game.apply(Action::Move { from, count, to }).unwrap();
            }
            game.is_won()
        });
        assert!(won, "no win for {id}");
    }
}
