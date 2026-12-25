//! The games that bring cards of one rank together, checked against rules written
//! out here rather than against the specs.

mod shared;

use shared::{first_win, start};

use solgame_core::engine::{
    save::SaveGame, Action, Game as _, Outcome, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::{Card, Rank};

use ZoneRole::{Cell, Foundation, Reserve, Stock, Tableau, Waste};

const IDS: [&str; 11] = [
    "pile-on",
    "quads",
    "quads-plus",
    "troika",
    "roaming-proils",
    "open-proils",
    "school",
    "simplex",
    "perpetual-motion",
    "quartets",
    "foursome",
];

fn cards(game: &RuleGame, zone: ZoneId) -> Vec<Card> {
    game.zone(zone).iter().map(|state| state.card).collect()
}

fn sizes(game: &RuleGame, role: ZoneRole) -> Vec<usize> {
    let zones = game.spec().zones_of(role).into_iter();
    zones.map(|zone| game.zone(zone).len()).collect()
}

fn held(game: &RuleGame, role: ZoneRole) -> usize {
    sizes(game, role).iter().sum()
}

/// How many open cards of its last card's rank a pile ends with.
fn alike(game: &RuleGame, zone: ZoneId) -> usize {
    let pile = game.zone(zone);
    pile.iter()
        .rev()
        .take_while(|card| card.face_up && card.card.rank == pile[pile.len() - 1].card.rank)
        .count()
}

fn next_to_each_other(a: Card, b: Card) -> bool {
    let apart = a.rank.value().abs_diff(b.rank.value());
    a.suit.is_red() != b.suit.is_red() && (apart == 1 || apart == 12)
}

fn legal(game: &RuleGame, id: &str, from: ZoneId, to: ZoneId, count: usize) -> bool {
    let role = |zone: ZoneId| game.spec().zones[zone.index()].role;
    let card = *cards(game, from).last().unwrap();
    let on = cards(game, to).last().copied();
    let there = game.zone(to).len();
    let same = on.is_some_and(|on| on.rank == card.rank);
    let run = count <= alike(game, from);
    match (id, role(from), role(to)) {
        (
            "quads" | "quads-plus" | "troika" | "roaming-proils" | "open-proils" | "school",
            _,
            Foundation,
        ) => {
            let next = on.map_or(card.rank == Rank::Ace, |on| {
                on.suit == card.suit && on.rank.value() + 1 == card.rank.value()
            });
            // Every suit has its own place, also while that is empty.
            let own = game.spec().zones[to.index()].fixed_suit == Some(card.suit);
            count == 1 && next && own
        }
        ("pile-on", Tableau, Tableau) => run && there + count <= 4 && (same || there == 0),
        ("quads" | "quads-plus", Tableau, Tableau) => {
            count == 1 && there < 4 && (same || there == 0)
        }
        ("troika", Tableau, Tableau) => count == 1 && there < 3 && same,
        ("roaming-proils" | "open-proils", Tableau | Reserve, Tableau) => {
            count == 1 && same && alike(game, to) < 3
        }
        ("roaming-proils" | "open-proils", Tableau, Reserve) => {
            count == 1 && there == 0 && card.rank == Rank::King
        }
        ("school", Tableau, Tableau) => count == 1 && same,
        ("simplex", Tableau, Tableau) => run && (same || there == 0),
        ("simplex", Waste, Tableau) => count == 1 && (same || there == 0),
        ("perpetual-motion", Tableau, Tableau) => run && same,
        ("quartets" | "foursome", Tableau | Cell, Tableau) => {
            count == 1 && on.is_none_or(|on| next_to_each_other(card, on))
        }
        ("quartets" | "foursome", Tableau, Cell) => count == 1 && there == 0,
        _ => false,
    }
}

fn is_over(game: &RuleGame, id: &str) -> bool {
    if id != "pile-on" {
        return held(game, Foundation) == 52;
    }
    let piles = game.spec().zones_of(Tableau).into_iter();
    piles
        .filter(|&pile| !game.zone(pile).is_empty())
        .all(|pile| alike(game, pile) == 4)
}

fn check(game: &RuleGame, id: &str) -> usize {
    assert_eq!(game.outcome() == Outcome::Won, is_over(game, id), "{id}");
    let mut allowed = 0;
    let zones = (0..game.spec().zones.len() as u16).map(ZoneId);
    for from in zones.clone() {
        for to in zones.clone().filter(|&to| to != from) {
            for count in 1..=game.zone(from).len() {
                let expected = !is_over(game, id) && legal(game, id, from, to, count);
                let action = Action::Move {
                    from,
                    to,
                    count: count as u8,
                };
                assert_eq!(game.can_apply(action), expected, "{id}: {action:?}");
                allowed += usize::from(expected);
            }
        }
    }
    // Nothing that could go home as four of a kind is left lying.
    if matches!(id, "simplex" | "perpetual-motion") {
        let piles = game.spec().zones_of(Tableau).into_iter();
        assert!(piles.into_iter().all(|pile| alike(game, pile) < 4), "{id}");
    }
    if matches!(id, "quartets" | "foursome") {
        let cells = game.spec().zones_of(Cell).into_iter();
        let ranks: Vec<_> = cells.flat_map(|cell| cards(game, cell)).collect();
        assert!(ranks.len() < 4 || ranks.iter().any(|card| card.rank != ranks[0].rank));
    }
    allowed
}

#[test]
fn same_rank_games_follow_the_written_rules() {
    for id in IDS {
        let (mut allowed, mut home) = (0, 0);
        for seed in 0..12 {
            let mut game = start(id, seed);
            let opening = game.clone();
            let mut save = SaveGame::new(game.deal_id());
            let mut pick = seed + 1;
            for _ in 0..200 {
                allowed += check(&game, id);
                let actions = game.legal_actions();
                if actions.is_empty() {
                    break;
                }
                pick = pick.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                let action = actions[(pick >> 33) as usize % actions.len()];
                let before = game.clone();
                game.apply(action).unwrap();
                save.actions.push(action);
                home += held(&game, Foundation).saturating_sub(held(&before, Foundation));
            }
            if !game.is_won() {
                let restored = SaveGame::decode(&save.encode().unwrap()).unwrap();
                assert_eq!(restored.replay().unwrap(), game, "{id}");
            }
            while game.undo() {}
            assert_eq!(game.view(), opening.view(), "{id}");
        }
        assert!(allowed > 50, "{id}: {allowed}");
        assert!(
            home > 0 || matches!(id, "pile-on" | "quartets" | "foursome"),
            "{id}"
        );
    }
}

#[test]
fn openings_are_laid_out_as_written() {
    let four_and_three = [[7; 4], [6; 4]].concat();
    for seed in 0..10 {
        for (id, columns, stock) in [
            ("pile-on", [vec![4; 13], vec![0; 2]].concat(), 0),
            ("quads-plus", [vec![4; 12], vec![0]].concat(), 0),
            ("roaming-proils", vec![3; 17], 0),
            ("open-proils", vec![3; 17], 0),
            ("school", vec![3; 16], 0),
            ("simplex", vec![1; 9], 43),
            ("perpetual-motion", vec![1; 4], 48),
            ("quartets", four_and_three.clone(), 0),
            ("foursome", vec![1; 6], 42),
        ] {
            let game = start(id, seed);
            assert_eq!(sizes(&game, Tableau), columns, "{id}");
            assert_eq!(held(&game, Stock), stock, "{id}");
            let closed = game.spec().zones_of(Tableau).into_iter();
            let closed: usize = closed
                .map(|zone| game.zone(zone).iter().filter(|card| !card.face_up).count())
                .sum();
            assert_eq!(closed, if id == "roaming-proils" { 34 } else { 0 }, "{id}");
        }
        assert_eq!(sizes(&start("foursome", seed), Cell), [1; 4]);
        assert_eq!(sizes(&start("roaming-proils", seed), Reserve), [1]);
        for id in ["quads", "quads-plus", "troika", "school"] {
            let game = start(id, seed);
            for home in game.spec().zones_of(Foundation) {
                let aces = cards(&game, home);
                assert!(aces.len() == 1 && aces[0].rank == Rank::Ace, "{id}");
            }
        }
        // Only the Aces make a column shorter.
        for (id, size, last) in [("quads", 4, 4), ("troika", 3, 1)] {
            let mut columns = sizes(&start(id, seed), Tableau);
            let short = columns.pop().unwrap();
            let missing: usize = columns.iter().map(|have| size - have).sum();
            assert_eq!(missing + last - short, 4, "{id}: {columns:?} {short}");
        }
    }
}

/// The columns are picked up from left to right, each from its bottom card, and
/// dealt again in that order.
#[test]
fn perpetual_motion_deals_the_same_cards_again() {
    let mut game = start("perpetual-motion", 3);
    for _ in 0..300 {
        while game.can_apply(Action::DealRow) {
            assert!(!game.can_apply(Action::Redeal));
            game.apply(Action::DealRow).unwrap();
        }
        let columns = game.spec().zones_of(Tableau);
        let gathered: Vec<_> = columns
            .iter()
            .flat_map(|&zone| cards(&game, zone))
            .collect();
        game.apply(Action::Redeal).unwrap();
        let next: Vec<_> = columns
            .iter()
            .flat_map(|&zone| cards(&game, zone))
            .collect();
        if next.len() < 4 {
            return; // Four of a kind went home at once.
        }
        assert_eq!(next, gathered[..4]);
        let stock = game.spec().first_of(Stock).unwrap();
        let left: Vec<_> = cards(&game, stock).into_iter().rev().collect();
        assert_eq!(left, gathered[4..]);
    }
}

fn wins(id: &str, seed: u64, width: usize) -> bool {
    first_win(start(id, seed), 600, width, |game| worth(game, id)).is_some()
}

/// How promising a board is.
fn worth(game: &RuleGame, id: &str) -> i64 {
    let piles: Vec<_> = game.spec().zones_of(Tableau);
    let home = held(game, Foundation) as i64;
    let linked = |fits: fn(Card, Card) -> bool| -> i64 {
        let pairs = piles.iter().map(|&pile| {
            cards(game, pile)
                .windows(2)
                .filter(|two| fits(two[0], two[1]))
                .count()
        });
        pairs.sum::<usize>() as i64
    };
    let empty = piles
        .iter()
        .filter(|&&pile| game.zone(pile).is_empty())
        .count() as i64;
    match id {
        "pile-on" => 3 * linked(|a, b| a.rank == b.rank) + empty,
        "quartets" | "foursome" => {
            // Some rank has to come free as a whole.
            let covered = |rank: Rank| -> i64 {
                let below = piles.iter().flat_map(|&pile| {
                    let pile = cards(game, pile);
                    let last = pile.len();
                    let own = move |(at, card): (usize, Card)| {
                        (card.rank == rank).then_some((last - at) as i64)
                    };
                    pile.into_iter().enumerate().filter_map(own)
                });
                let cells = game.spec().zones_of(Cell).into_iter();
                let strangers = cells
                    .flat_map(|cell| cards(game, cell))
                    .filter(|card| card.rank != rank)
                    .count();
                let stock = game.spec().first_of(Stock);
                let to_come = stock.map_or(0, |stock| {
                    let same = |card: &Card| card.rank == rank;
                    cards(game, stock).into_iter().filter(same).count()
                });
                below.sum::<i64>() + 4 * strangers as i64 + 12 * to_come as i64
            };
            let left = |rank: &Rank| {
                let zones = [Tableau, Cell, Stock].map(|role| game.spec().zones_of(role));
                let mut left = zones.iter().flatten().flat_map(|&zone| cards(game, zone));
                left.any(|card| card.rank == *rank)
            };
            let nearest = Rank::ALL.into_iter().filter(left).map(covered).min();
            20 * home + 3 * empty - nearest.unwrap_or(0) + linked(next_to_each_other) / 4
        }
        "simplex" => 10 * home + 4 * linked(|a, b| a.rank == b.rank) - held(game, Waste) as i64 * 3,
        "perpetual-motion" => 10 * home + linked(|a, b| a.rank == b.rank),
        _ => {
            // Low cards deep in a pile stand in the way.
            let deep: i64 = piles
                .iter()
                .flat_map(|&pile| {
                    let pile = cards(game, pile);
                    let last = pile.len();
                    pile.into_iter().enumerate().map(move |(at, card)| {
                        (last - at - 1) as i64 * i64::from(14 - card.rank.value())
                    })
                })
                .sum();
            60 * home - deep - 300 * i64::from(game.redeals_used())
        }
    }
}

/// Deals that a simple player wins. It also wins deal 2 of Foursome from 602 boards
/// at a time, which takes too long here.
#[test]
fn every_same_rank_game_can_be_won() {
    for (id, seed, width) in [
        ("pile-on", 1, 60),
        ("quads", 0, 10),
        ("quads-plus", 0, 10),
        ("troika", 24, 10),
        ("roaming-proils", 9, 10),
        ("open-proils", 9, 10),
        ("school", 0, 10),
        ("simplex", 19, 100),
        ("perpetual-motion", 0, 10),
        ("quartets", 3, 40),
    ] {
        assert!(wins(id, seed, width), "{id}");
    }
}
