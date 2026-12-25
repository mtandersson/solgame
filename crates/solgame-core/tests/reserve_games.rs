//! Games that play from several reserves, against their rules written again.

mod shared;

use shared::table::{count, legal, piles, place, single_moves, stock, walk, Face, Place};
use shared::{first_win, start};
use solgame_core::engine::{Action, RuleGame, ZoneRole};
use std::collections::BTreeSet;
use ZoneRole::{Cell, Foundation, Reserve, Stock, Tableau, Waste};

const GAMES: [&str; 12] = [
    "alhambra",
    "granada",
    "grants-reinforcement",
    "big-alhambra",
    "carthage",
    "algiers",
    "algerian-patience",
    "algerian-patience-three-decks",
    "saxony",
    "twilight-zone",
    "gloria",
    "reserves",
];

const REDS: [usize; 2] = [1, 2];

fn is_next_to(a: u8, b: u8) -> bool {
    matches!(a.abs_diff(b), 1 | 12)
}

/// Whether foundation number `at`, which holds this pile, takes the card.
fn takes_home(id: &str, at: usize, pile: &[Face], card: Face) -> bool {
    if pile.len() == 13 {
        return false;
    }
    let up = pile.len() as u8 + 1;
    let down = 13 - pile.len() as u8;
    match id {
        "twilight-zone" => {
            let red = |card: Face| REDS.contains(&card.1);
            card.0 == up && pile.last().is_none_or(|&top| red(top) != red(card))
        }
        // Clubs 0, diamonds 1, hearts 2 and spades 3.
        "big-alhambra" if at < 6 => card == (up, [0, 1, 2, 3, 0, 3][at]),
        "big-alhambra" => card == (down, [1, 2, 0, 1, 2, 3][at - 6]),
        "gloria" => card == (if at < 8 { down } else { up }, at % 4),
        "algerian-patience" if at < 4 => card == (down, at),
        "alhambra" | "granada" | "grants-reinforcement" | "reserves" if at >= 4 => {
            card == (down, at % 4)
        }
        _ => card == (up, at % 4),
    }
}

fn may_go(id: &str, from: &str, card: Face, to: Place, pile: &[Face]) -> bool {
    let red = |card: Face| REDS.contains(&card.1);
    let top = pile.last().copied();
    let down_in_suit = top.is_none_or(|top| (card.0 + 1, card.1) == top);
    let beside_in_suit =
        |empty: bool| top.map_or(empty, |top| card.1 == top.1 && is_next_to(card.0, top.0));
    match (id, from, to.0) {
        ("twilight-zone", "waste", _) | ("twilight-zone", "reserve", "home") => false,
        (_, _, "home") => takes_home(id, to.1, pile, card),
        ("alhambra" | "big-alhambra", "reserve", "waste") => beside_in_suit(true),
        ("granada", _, "waste") => beside_in_suit(true),
        ("grants-reinforcement", "reserve", "waste") => beside_in_suit(false),
        ("reserves", "reserve", "waste") => top.is_some_and(|top| is_next_to(card.0, top.0)),
        ("carthage" | "algiers", _, "column") => down_in_suit,
        ("algerian-patience" | "algerian-patience-three-decks", _, "column") => {
            beside_in_suit(true)
        }
        (
            "carthage" | "algiers" | "algerian-patience" | "algerian-patience-three-decks",
            _,
            "reserve",
        ) => pile.is_empty(),
        ("saxony", _, "reserve") => down_in_suit,
        ("saxony" | "gloria", "column", "cell") | ("saxony", "reserve", "cell") => pile.is_empty(),
        ("twilight-zone", _, "column") => {
            top.is_none_or(|top| card.0 + 1 == top.0 && red(card) != red(top))
        }
        _ => false,
    }
}

const PILES: [(&str, ZoneRole); 5] = [
    ("column", Tableau),
    ("reserve", Reserve),
    ("cell", Cell),
    ("waste", Waste),
    ("home", Foundation),
];

#[test]
fn every_move_follows_the_rules() {
    for id in GAMES {
        let mut kinds = BTreeSet::new();
        for seed in 1..=12 {
            walk(id, seed, 300, |before, _, _| {
                let expected = single_moves(before, &PILES[..4], &PILES, |from, card, to, pile| {
                    may_go(id, from.0, card, to, pile)
                });
                assert_eq!(legal(before), expected, "{id} {seed}");
                kinds.extend(expected.iter().map(|(from, _, to)| (from.0, to.0)));
            });
        }
        assert!(kinds.contains(&("reserve", "home")) != matches!(id, "twilight-zone" | "gloria"));
        assert!(kinds.len() > 1, "{id}: {kinds:?}");
    }
}

/// How many cards a game has in its columns, reserves, cells and foundations.
type Heights = (
    &'static str,
    usize,
    (usize, usize),
    (usize, usize),
    usize,
    usize,
);

const HEIGHTS: [Heights; 12] = [
    ("alhambra", 2, (0, 0), (8, 4), 0, 8),
    ("granada", 2, (0, 0), (8, 4), 0, 8),
    ("grants-reinforcement", 2, (0, 0), (4, 12), 0, 8),
    ("reserves", 2, (0, 0), (4, 12), 0, 8),
    ("big-alhambra", 3, (0, 0), (10, 4), 0, 12),
    ("carthage", 2, (8, 1), (6, 6), 0, 0),
    ("algiers", 3, (12, 1), (9, 6), 0, 0),
    ("algerian-patience", 2, (8, 1), (6, 6), 0, 4),
    ("algerian-patience-three-decks", 3, (8, 1), (8, 6), 0, 12),
    ("saxony", 2, (8, 1), (4, 1), 4, 0),
    ("twilight-zone", 2, (4, 1), (4, 1), 1, 0),
    ("gloria", 2, (24, 4), (0, 0), 0, 8),
];

#[test]
fn each_table_is_dealt_in_its_shape() {
    for (id, decks, columns, reserves, cells, homes) in HEIGHTS {
        for seed in 1..=5 {
            let game = start(id, seed);
            let heights = |role| -> Vec<_> { piles(&game, role).iter().map(Vec::len).collect() };
            assert_eq!(heights(Tableau), vec![columns.1; columns.0], "{id}");
            assert_eq!(heights(Reserve), vec![reserves.1; reserves.0], "{id}");
            assert_eq!(
                (count(&game, Cell), count(&game, Waste)),
                (cells, 0),
                "{id}"
            );
            let table = columns.0 * columns.1 + reserves.0 * reserves.1 + cells + homes;
            assert_eq!(count(&game, Stock), 52 * decks - table, "{id}");
            let mut started = 0;
            for (at, home) in piles(&game, Foundation).iter().enumerate() {
                assert!(home.iter().all(|&card| takes_home(id, at, &[], card)));
                started += home.len();
            }
            assert_eq!(started, homes, "{id}");
        }
    }
}

#[test]
fn the_stock_deals_in_its_own_way() {
    let mut last_rows = 0;
    for id in GAMES {
        let mut deals = 0;
        for seed in 1..=8 {
            walk(id, seed, 300, |before, action, after| {
                if action != Action::DealRow || count(before, Stock) == 0 {
                    return;
                }
                deals += 1;
                let left = stock(before);
                let (role, each) = match id {
                    "granada" => (Waste, 1),
                    "saxony" => (Tableau, 1),
                    "algerian-patience" | "algerian-patience-three-decks" if left.len() == 8 => {
                        last_rows += 1;
                        (Tableau, 1)
                    }
                    _ => (Reserve, 2),
                };
                let mut expected = piles(before, role);
                for (at, card) in left.iter().enumerate().take(expected.len() * each) {
                    expected[at / each].push(*card);
                }
                assert_eq!(piles(after, role), expected, "{id} {seed}");
                let dealt = left.len() - stock(after).len();
                assert_eq!(dealt, left.len().min(expected.len() * each));
            });
        }
        let in_rows = !matches!(
            id,
            "alhambra"
                | "big-alhambra"
                | "grants-reinforcement"
                | "reserves"
                | "twilight-zone"
                | "gloria"
        );
        assert_eq!(deals > 0, in_rows, "{id}");
    }
    assert!(last_rows > 0);
}

#[test]
fn an_empty_reserve_gets_its_reinforcement_from_the_stock() {
    let mut filled = 0;
    for seed in 1..=40 {
        walk("grants-reinforcement", seed, 400, |before, _, after| {
            let empty = |game: &RuleGame| piles(game, Reserve).iter().any(Vec::is_empty);
            assert!(!empty(after) || count(after, Stock) == 0, "{seed}");
            let taken = piles(before, Reserve).iter().any(|pile| pile.len() == 1);
            filled += usize::from(taken && count(before, Stock) > count(after, Stock));
        });
    }
    assert!(filled > 0);
}

#[test]
fn the_twilight_zone_calls_cards_back_from_the_waste() {
    let id = "twilight-zone";
    let (mut from_waste, mut turned) = (0, 0);
    for seed in 1..=20 {
        walk(id, seed, 500, |before, action, after| {
            let mut columns = piles(before, Tableau);
            let mut reserves = piles(before, Reserve);
            let mut next = piles(before, Cell).concat();
            let mut waste = piles(before, Waste).concat();
            let mut left = stock(before);
            let redeals = before.redeals_used();
            match action {
                Action::Draw if next.is_empty() => {
                    assert_eq!((left.len(), redeals), (0, 0));
                    left = std::mem::take(&mut waste);
                    turned += 1;
                }
                Action::Draw => waste.append(&mut next),
                Action::Move { from, to, .. } => {
                    let from = place(before, from);
                    let card = match from.0 {
                        "column" => columns[from.1].pop(),
                        "reserve" => reserves[from.1].pop(),
                        _ => next.pop(),
                    };
                    if place(before, to).0 == "column" {
                        columns[place(before, to).1].extend(card);
                    }
                }
                _ => unreachable!(),
            }
            for (column, reserve) in columns.iter_mut().zip(&mut reserves) {
                if column.is_empty() {
                    column.extend(reserve.pop());
                }
                if reserve.is_empty() {
                    from_waste += usize::from(!waste.is_empty());
                    let call = waste.pop().or_else(|| next.pop());
                    reserve.extend(call);
                }
            }
            if next.is_empty() && !left.is_empty() {
                next.push(left.remove(0));
            }
            assert_eq!(piles(after, Tableau), columns, "{seed}");
            assert_eq!(piles(after, Reserve), reserves, "{seed}");
            assert_eq!(piles(after, Waste).concat(), waste, "{seed}");
            assert_eq!(piles(after, Cell).concat(), next, "{seed}");
            assert_eq!(stock(after), left, "{seed}");
        });
    }
    assert!(from_waste > 20 && turned > 3, "{from_waste} {turned}");
}

/// A deal that the search wins, and how many boards it looks at side by side. It
/// found none in Alhambra, Grant's Reinforcement and Big Alhambra.
const WINNABLE: [(&str, u64, usize); 8] = [
    ("granada", 2, 40),
    ("carthage", 3, 20),
    ("algiers", 23, 20),
    ("algerian-patience", 1, 20),
    ("algerian-patience-three-decks", 28, 20),
    ("saxony", 6, 20),
    ("twilight-zone", 4, 40),
    ("gloria", 2, 40),
];

#[test]
fn these_games_are_won_by_a_search() {
    let worth = |game: &RuleGame| {
        // Saxony builds on its reserves. Elsewhere they are what has to go.
        let builds = game.spec().id.as_str() == "saxony";
        let runs = piles(game, if builds { Reserve } else { Tableau });
        let linked = |two: &&[Face]| two[0].1 == two[1].1 && two[0].0.abs_diff(two[1].0) == 1;
        let runs = runs
            .iter()
            .map(|pile| pile.windows(2).filter(linked).count());
        let gaps = piles(game, Cell).iter().filter(|p| p.is_empty()).count();
        let good = 20 * count(game, Foundation) + 5 * runs.sum::<usize>() + 6 * gaps;
        let buried = if builds { 0 } else { 8 * count(game, Reserve) };
        let dealt_late = match game.spec().deal_row {
            Some(row) if row.to == Reserve => 9 * count(game, Stock),
            _ => 0,
        };
        good as i64 - (buried + dealt_late) as i64 - 25 * i64::from(game.redeals_used())
    };
    std::thread::scope(|scope| {
        for (id, seed, width) in WINNABLE {
            scope.spawn(move || {
                let won = first_win(start(id, seed), 700, width, worth).is_some();
                assert!(won, "{id} {seed}");
            });
        }
    });
}
