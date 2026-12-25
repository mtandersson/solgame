//! Tables whose stock deals in an order of its own, against their rules written again.

mod shared;

use shared::table::{count, legal, piles, single_moves, stock, walk, Face};
use shared::{first_win, start};
use solgame_core::engine::{Action, Game as _, RuleGame, ZoneRole};
use ZoneRole::{Foundation, Reserve, Stock, Tableau, Waste};

/// Whether `card` is the next one of a foundation: the first four go up in suit from
/// the Ace, the others down from the King.
fn goes_home(homes: &[Vec<Face>], at: usize, card: Face) -> bool {
    let next = homes[at].len() + 1;
    let next = if at < 4 { next } else { 14 - next };
    card == (next as u8, at % 4)
}

#[test]
fn a_card_in_the_rows_needs_a_gap_beside_it() {
    for id in ["parallels", "british-blockade"] {
        let (mut free, mut locked, mut deals) = (0, 0, 0);
        for seed in 1..=15 {
            walk(id, seed, 200, |before, action, after| {
                let table = piles(before, Tableau);
                let moves = legal(before);
                let homes = piles(before, Foundation);
                let filled = |at: usize| table.get(at).is_some_and(|place| !place.is_empty());
                for (at, place) in table.iter().enumerate() {
                    let Some(&card) = place.last() else { continue };
                    let shut = (10..50).contains(&at) && filled(at - 10) && filled(at + 10);
                    for home in 0..8 {
                        let fits = goes_home(&homes, home, card);
                        let wanted = (("column", at), 1, ("home", home));
                        assert_eq!(moves.contains(&wanted), fits && !shut, "{id} {seed}");
                        free += usize::from(fits && !shut);
                        locked += usize::from(fits && shut);
                    }
                }
                // A row is in use until its last card is gone.
                let in_use = table.iter().rposition(|place| !place.is_empty());
                let in_use = (in_use.unwrap_or(0) / 10 + 1) * 10;
                let gaps: Vec<usize> = (0..in_use).filter(|&at| !filled(at)).collect();
                let left = stock(before);
                let targets = if gaps.is_empty() {
                    (in_use..60.min(in_use + 10)).collect()
                } else {
                    gaps
                };
                assert_eq!(
                    before.can_apply(Action::DealRow),
                    !left.is_empty() && !targets.is_empty()
                );
                let mut expected = table.clone();
                match action {
                    Action::DealRow => {
                        deals += 1;
                        for (&card, at) in left.iter().zip(targets) {
                            expected[at] = vec![card];
                        }
                    }
                    Action::Move { from, .. } => {
                        let columns = before.spec().zones_of(Tableau);
                        let at = columns.iter().position(|&zone| zone == from).unwrap();
                        expected[at].clear();
                        if id == "british-blockade" {
                            expected[at].extend(left.first());
                        }
                    }
                    _ => panic!("no other actions"),
                }
                assert_eq!(piles(after, Tableau), expected, "{id} {seed}");
            });
        }
        assert!(
            free > 50 && locked > 20 && deals > 20,
            "{id}: {free} {locked} {deals}"
        );
    }
}

/// How the next row falls: a hidden card to the first reserve, one to each pile and a
/// hidden one to the last reserve.
fn dealt_between(
    mut side: Vec<Vec<Face>>,
    mut open: Vec<Vec<Face>>,
    left: &[Face],
    hides: bool,
) -> [Vec<Vec<Face>>; 2] {
    let mut left = left.iter().copied();
    if hides {
        side[0].extend(left.next());
    }
    for pile in &mut open {
        pile.extend(left.next());
    }
    if hides {
        side[1].extend(left.next());
    }
    [side, open]
}

#[test]
fn hidden_reserves_open_when_the_stock_is_empty() {
    for id in ["grand-duchess", "parisienne"] {
        let (mut buried, mut redeals) = (0, 0);
        for seed in 1..=10 {
            assert_eq!(
                count(&start(id, seed), Foundation),
                if id == "parisienne" { 8 } else { 0 }
            );
            walk(id, seed, 400, |before, action, after| {
                let homes = piles(before, Foundation);
                let (side, open) = (piles(before, Reserve), piles(before, Tableau));
                let left = stock(before);
                let turned_up = left.is_empty();
                for reserve in before.spec().zones_of(Reserve) {
                    let cards = before.zone(reserve).iter();
                    assert!(
                        cards.clone().all(|card| card.face_up == turned_up),
                        "{id} {seed}"
                    );
                }
                let from: &[_] = if turned_up {
                    &[("column", Tableau), ("reserve", Reserve)]
                } else {
                    &[("column", Tableau)]
                };
                let expected = single_moves(
                    before,
                    from,
                    &[("home", Foundation)],
                    |_, card, (_, at), _| goes_home(&homes, at, card),
                );
                assert_eq!(legal(before), expected, "{id} {seed}");
                // Cards further down in the reserves.
                let deep = side
                    .iter()
                    .filter(|_| turned_up)
                    .flat_map(|pile| pile.split_last().map_or(&[][..], |(_, rest)| rest));
                let deep: usize = deep
                    .map(|&card| (0..8).filter(|&at| goes_home(&homes, at, card)).count())
                    .sum();
                let actions = before.legal_actions();
                let extracts = |action: &&Action| matches!(action, Action::ExtractBuried { .. });
                assert_eq!(actions.iter().filter(extracts).count(), deep, "{id} {seed}");
                buried += deep;
                let used = before.redeals_used();
                assert_eq!(
                    before.can_apply(Action::Redeal),
                    turned_up && used < 3 && !before.is_won()
                );
                match action {
                    Action::DealRow => {
                        let expected = dealt_between(side, open, &left, used < 3);
                        assert_eq!([piles(after, Reserve), piles(after, Tableau)], expected);
                    }
                    Action::Redeal => {
                        redeals += 1;
                        // From the last reserve to the first pile, each from its bottom card.
                        let gathered = side.iter().rev().chain(open.iter().rev());
                        let cards = gathered.flatten().copied().collect::<Vec<_>>();
                        let expected =
                            dealt_between(vec![vec![]; 2], vec![vec![]; 4], &cards, used < 2);
                        assert_eq!([piles(after, Reserve), piles(after, Tableau)], expected);
                    }
                    _ => {}
                }
            });
        }
        assert!(buried > 20 && redeals > 10, "{id}: {buried} {redeals}");
    }
}

#[test]
fn big_ben_tops_up_short_columns_first() {
    let deal = start("big-ben", 1);
    let homes = piles(&deal, Foundation);
    // Two of clubs at nine, Three of hearts at ten, Four of spades at eleven.
    assert_eq!(
        [homes[8][0], homes[9][0], homes[10][0], homes[11][0]],
        [(2, 0), (3, 2), (4, 3), (5, 1)]
    );
    assert_eq!([homes[0][0], homes[7][0]], [(6, 0), (13, 1)]);
    let (mut topped, mut wasted) = (0, 0);
    for seed in 1..=15 {
        walk("big-ben", seed, 300, |before, action, after| {
            let homes = piles(before, Foundation);
            let columns = piles(before, Tableau);
            let next = |low: Face, high: Face| low.1 == high.1 && low.0 % 13 + 1 == high.0;
            let expected = single_moves(
                before,
                &[("column", Tableau), ("waste", Waste)],
                &[("home", Foundation), ("column", Tableau)],
                |_, card, (to, at), pile| {
                    let Some(&top) = pile.last() else {
                        return false;
                    };
                    if to == "column" {
                        return next(card, top);
                    }
                    // One o'clock ends with an Ace.
                    next(top, card) && usize::from(top.0) != at + 1
                },
            );
            assert_eq!(legal(before), expected, "{seed}");
            let left = stock(before);
            assert_eq!(before.can_apply(Action::Draw), !left.is_empty());
            if action != Action::Draw {
                return;
            }
            let mut wanted = columns.clone();
            let mut cards = left.into_iter();
            for _ in 0..3 {
                for column in wanted.iter_mut().filter(|column| column.len() < 3) {
                    column.extend(cards.next());
                }
            }
            if wanted == columns {
                wasted += 1;
                assert_eq!(count(after, Waste), count(before, Waste) + 1);
            } else {
                topped += 1;
                assert_eq!(count(after, Waste), count(before, Waste));
            }
            assert_eq!(piles(after, Tableau), wanted, "{seed}");
            assert!(homes.iter().all(|home| !home.is_empty()));
        });
    }
    assert!(topped > 20 && wasted > 20, "{topped} {wasted}");
}

/// A game and a deal of it that a search wins.
const WINS: [(&str, u64); 5] = [
    ("parallels", 10),
    ("british-blockade", 20),
    ("grand-duchess", 21),
    ("parisienne", 22),
    ("big-ben", 33),
];

fn worth(game: &RuleGame) -> i64 {
    let home = count(game, Foundation) as i64;
    20 * home - count(game, Waste) as i64 - 25 * i64::from(game.redeals_used())
        + count(game, Stock) as i64
}

#[test]
fn games_can_be_won() {
    for (id, seed) in WINS {
        let won = first_win(start(id, seed), 1500, 20, worth);
        assert!(won.is_some(), "no win in {id}");
    }
}
