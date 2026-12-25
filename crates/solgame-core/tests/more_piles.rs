//! Games that remove cards, or bring them all to a few piles: what they allow while
//! they are played.

mod shared;

use shared::table::{count, legal, piles, single_moves, stock, walk, Face, Place};
use shared::{first_win, start};
use solgame_core::engine::{Action, Game as _, RuleGame, ZoneRole};
use ZoneRole::{Discard, Foundation, Reserve, Stock, Tableau, Waste};

const COLUMN: (&str, ZoneRole) = ("column", Tableau);
const DIAMONDS: usize = 1;

fn is_red(card: Face) -> bool {
    matches!(card.1, 1 | 2)
}

fn next(card: u8) -> u8 {
    card % 13 + 1
}

/// The cards of a pile that move together, from its top.
fn run(pile: &[Face], below: impl Fn(Face, Face) -> bool) -> usize {
    let linked = pile
        .windows(2)
        .rev()
        .take_while(|two| below(two[0], two[1]));
    linked.count() + usize::from(!pile.is_empty())
}

#[test]
fn a_few_piles_take_the_whole_deck() {
    let down = |card: Face, top: Face| card.0 + 1 == top.0;
    let up = |card: Face, top: Face| card.0 == next(top.0);
    type Fit = fn(Face, Face) -> bool;
    let games: [(&str, ZoneRole, &str, Fit); 3] = [
        ("knotty-nines", Stock, "none", down),
        ("sweet-sixteen", Stock, "none", |card, top| {
            card.0 + 1 == top.0 && is_red(card) != is_red(top)
        }),
        ("up-and-up", Reserve, "reserve", up),
    ];
    for (id, supply, name, fits) in games {
        let mut brought = 0;
        for seed in 1..=40 {
            walk(id, seed, 200, |before, _, after| {
                let from = [COLUMN, (name, supply)];
                let from = if supply == Stock { &from[..1] } else { &from };
                let fits = |_: Place, card, _: Place, pile: &[Face]| {
                    pile.last().is_some_and(|&top| fits(card, top))
                };
                if !after.is_won() {
                    assert_eq!(legal(after), single_moves(after, from, &[COLUMN], fits));
                }
                // The next card fills a gap at once.
                let gaps = piles(after, Tableau).iter().any(Vec::is_empty);
                assert!(!gaps || count(after, supply) == 0, "{id}");
                brought += count(before, supply) - count(after, supply);
            });
        }
        assert!(brought > 40, "{id} {brought}");
    }
}

#[test]
fn a_ring_only_takes_cards_from_the_waste() {
    walk("circle-eight", 1, 200, |_, _, after| {
        let fits =
            |_: Place, card: Face, _: Place, pile: &[Face]| card.0 == next(pile[pile.len() - 1].0);
        let ours = single_moves(after, &[("waste", Waste)], &[COLUMN], fits);
        assert_eq!(legal(after), ours);
    });
}

#[test]
fn runs_move_in_a_bunker_and_under_a_beacon() {
    let (mut long, mut filled) = (0, 0);
    for seed in 1..=20 {
        walk("bunker", seed, 200, |_, _, after| {
            let columns = piles(after, Tableau);
            for (from, cards, to) in legal(after) {
                if from.0 == "column" {
                    let pile = &columns[from.1];
                    let first = pile[pile.len() - cards];
                    assert!(cards <= run(pile, |low, high| high.0 == low.0 + 1));
                    assert!(columns[to.1].last().is_none_or(|top| first.0 == top.0 + 1));
                    long = long.max(cards);
                }
            }
        });
        walk("beacon", seed, 200, |before, _, after| {
            let columns = piles(after, Tableau);
            let gaps = columns.iter().any(Vec::is_empty);
            assert!(!gaps || count(after, Stock) == 0);
            filled += count(before, Stock) - count(after, Stock);
            let home = piles(after, Foundation).concat();
            assert!(home.windows(2).all(|two| two[1].0 == next(two[0].0)));
            for (from, cards, to) in legal(after) {
                let pile = &columns[from.1];
                let first = pile[pile.len() - cards];
                assert!(cards <= run(pile, |high, low| high.0 == next(low.0)));
                if let ("column", Some(top)) = (to.0, columns[to.1].last()) {
                    assert_eq!(top.0, next(first.0));
                }
            }
        });
    }
    assert!(long > 2 && filled > 20, "{long} {filled}");
}

#[test]
fn diamonds_never_lie_on_another_column() {
    let mut home = 0;
    for seed in 1..=30 {
        walk("diamond-mine", seed, 200, |_, action, after| {
            let columns = piles(after, Tableau);
            for (from, cards, to) in legal(after) {
                let pile = &columns[from.1];
                let moved = &pile[pile.len() - cards..];
                let diamond = |card: &Face| card.1 == DIAMONDS;
                if to.0 == "home" {
                    assert!(cards == 1 && diamond(&moved[0]));
                    let home = piles(after, Foundation).concat();
                    assert!(home.last().is_none_or(|top| moved[0].0 == next(top.0)));
                } else {
                    let top = columns[to.1].last();
                    assert!(!moved.iter().chain(top).any(diamond), "{action:?}");
                    assert!(top.is_none_or(|top| moved[0].0 + 1 == top.0));
                }
            }
            home = home.max(count(after, Foundation));
        });
    }
    assert!(home > 2, "{home}");
}

#[test]
fn thirteen_cards_leave_when_they_add_up_to_ninety_one() {
    let mut hands = 0;
    for seed in 1..=60 {
        walk("ninety-one", seed, 300, |before, action, after| {
            let Action::Move { from, to, .. } = action else {
                panic!("{action:?}");
            };
            let mut columns = piles(before, Tableau);
            let card = columns[from.index()].pop().unwrap();
            columns[to.index()].push(card);
            while columns.iter().all(|pile| !pile.is_empty())
                && columns
                    .iter()
                    .map(|pile| pile[pile.len() - 1].0)
                    .sum::<u8>()
                    == 91
            {
                columns
                    .iter_mut()
                    .for_each(|pile| pile.truncate(pile.len() - 1));
                hands += 1;
            }
            assert_eq!(piles(after, Tableau), columns);
        });
    }
    assert!(hands > 10, "{hands}");
    // A set that is dealt leaves before the first move.
    let left = |seed| count(&start("ninety-one", seed), Tableau);
    let dealt: Vec<_> = (1..=200).map(left).filter(|&left| left < 52).collect();
    assert!(!dealt.is_empty() && dealt.iter().all(|left| left % 13 == 0));
}

#[test]
fn both_ends_of_a_labyrinth_column_are_free() {
    let (mut first, mut dealt) = (0, 0);
    for seed in 1..=60 {
        walk("labyrinth", seed, 200, |before, action, after| {
            let home = piles(after, Foundation);
            let fits = |card: Face| home[card.1].len() + 1 == usize::from(card.0);
            let columns = piles(after, Tableau);
            let ends = columns.iter().flat_map(|pile| match pile[..] {
                [] => vec![],
                [only] => vec![only],
                [first, .., last] => vec![first, last],
            });
            let mut plays = after.legal_actions();
            plays.retain(|&action| action != Action::DealRow);
            assert_eq!(plays.len(), ends.filter(|&card| fits(card)).count());
            if let Action::ExtractBuried { from, index, .. } = action {
                assert_eq!(index, 0);
                let old = piles(before, Tableau);
                let at = shared::table::place(before, from).1;
                assert_eq!(columns[at], old[at][1..]);
                first += 1;
            }
            dealt += usize::from(action == Action::DealRow);
        });
    }
    assert!(first > 20 && dealt > 100, "{first} {dealt}");
}

#[test]
fn a_capture_from_the_second_deck_leaves_no_gap() {
    for seed in 1..=5 {
        walk("the-last-monarch-ii", seed, 200, |before, _, after| {
            let gaps = piles(after, Tableau)
                .iter()
                .filter(|p| p.is_empty())
                .count();
            assert!(gaps == 0 || count(after, Stock) == 0);
            if count(after, Stock) < count(before, Stock) {
                let next = stock(before)[0];
                assert!(piles(after, Tableau).concat().contains(&next));
            }
        });
    }
}

#[test]
fn several_cards_move_to_an_empty_column_of_fortunes_together() {
    let mut most = 0;
    for seed in 1..=40 {
        let mut game = start("fortunes", seed);
        for _ in 0..200 {
            let actions = game.legal_actions();
            // Discard, else split a column, else deal.
            let removes = |action: &&Action| matches!(action, Action::Remove(_));
            let columns = piles(&game, Tableau);
            let split = legal(&game).into_iter().filter(|&(from, cards, to)| {
                assert!(columns[to.1].is_empty());
                cards < columns[from.1].len()
            });
            let split = split.map(|(_, cards, _)| cards).max();
            let splits = |action: &&Action| matches!(action, Action::Move { count, .. } if Some(usize::from(*count)) == split);
            let deals = |action: &&Action| **action == Action::DealRow;
            let mut next = actions.iter().find(removes);
            if next.is_none() {
                next = actions.iter().find(splits).or(actions.iter().find(deals));
                most = most.max(split.unwrap_or(0));
            }
            let Some(&action) = next else { break };
            game.apply(action).unwrap();
        }
    }
    assert!(most > 3, "{most}");
}

#[test]
fn these_deals_can_be_won() {
    let worth = |game: &RuleGame| {
        let brought = 10 * (count(game, Foundation) + count(game, Discard));
        let columns = piles(game, Tableau);
        let gaps = columns.iter().filter(|pile| pile.is_empty());
        brought as i64 - 6 * count(game, Stock) as i64 - 3 * gaps.count() as i64
    };
    for (id, seed) in [
        ("aces-up-5", 1),
        ("up-and-down", 1),
        ("sweet-sixteen", 4),
        ("up-and-up", 4),
        ("beacon", 1),
        ("take-away-8", 2),
        ("simple-tens", 8),
        ("labyrinth", 44),
    ] {
        assert!(first_win(start(id, seed), 300, 60, worth).is_some(), "{id}");
    }
}
