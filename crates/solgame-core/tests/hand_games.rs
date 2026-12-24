//! Games in which rows of cards count as hands of poker or cribbage. The points are
//! counted here a second time, in another way than the engine does.

mod shared;

use shared::{first_win, start};
use solgame_core::engine::{Action, Game as _, Outcome, RuleGame, ZoneId, ZoneRole};
use solgame_core::{Card, Rank};
use std::collections::HashSet;

fn cards(game: &RuleGame, role: ZoneRole) -> Vec<Vec<Card>> {
    let zones = game.spec().zones_of(role);
    let pile = |zone: ZoneId| game.zone(zone).iter().map(|c| c.card).collect();
    zones.into_iter().map(pile).collect()
}

/// Every group of these cards.
fn groups(cards: &[Card]) -> impl Iterator<Item = Vec<Card>> + '_ {
    (1..1_u32 << cards.len()).map(|set| {
        let chosen = (0..cards.len()).filter(|i| set >> i & 1 == 1);
        chosen.map(|i| cards[i]).collect()
    })
}

fn is_run(cards: &[Card]) -> bool {
    let ranks: HashSet<_> = cards.iter().map(|c| c.rank as i32).collect();
    let span = ranks.iter().max().unwrap() - ranks.iter().min().unwrap();
    ranks.len() == cards.len() && span == cards.len() as i32 - 1
}

fn one_suit(cards: &[Card]) -> bool {
    cards.iter().all(|c| c.suit == cards[0].suit)
}

fn cribbage(hand: &[Card], starter: Option<Card>) -> u32 {
    let ace = Rank::Ace as u32;
    let all: Vec<_> = hand.iter().copied().chain(starter).collect();
    let mut points = 0;
    for group in groups(&all) {
        let sum: u32 = group
            .iter()
            .map(|c| (c.rank as u32 - ace + 1).min(10))
            .sum();
        points += 2 * u32::from(sum == 15);
        points += 2 * u32::from(group.len() == 2 && group[0].rank == group[1].rank);
    }
    if let Some(longest) = (3..=5)
        .rev()
        .find(|&n| groups(&all).any(|g| g.len() == n && is_run(&g)))
    {
        let runs = groups(&all).filter(|g| g.len() == longest && is_run(g));
        points += (runs.count() * longest) as u32;
    }
    if hand.len() == 4 && one_suit(hand) {
        points += if one_suit(&all) { all.len() as u32 } else { 4 };
    }
    if let Some(starter) = starter {
        let nobs = |c: &&Card| c.rank == Rank::Jack && c.suit == starter.suit;
        points += hand.iter().filter(nobs).count() as u32;
    }
    points
}

/// The points of a poker hand, told by the number of pairs of equal cards in it.
fn poker(hand: &[Card]) -> u32 {
    let pairs = groups(hand).filter(|g| g.len() == 2 && g[0].rank == g[1].rank);
    let pairs = pairs.count();
    let ace = Rank::Ace as i32;
    let mut ranks: Vec<_> = hand.iter().map(|c| c.rank as i32 - ace).collect();
    ranks.sort_unstable();
    let whole = hand.len() == 5;
    let royal = ranks == [0, 9, 10, 11, 12];
    let straight = whole && (royal || is_run(hand));
    match pairs {
        1 => 2,
        2 => 5,
        3 => 10,
        4 => 25,
        6 => 50,
        _ if straight && one_suit(hand) => 75 + 25 * u32::from(royal),
        _ if whole && one_suit(hand) => 20,
        _ if straight => 15,
        _ => 0,
    }
}

fn lines(game: &RuleGame, size: usize) -> Vec<Vec<Card>> {
    let table = cards(game, ZoneRole::Tableau);
    let row = |r: usize| table[r * size..][..size].concat();
    let column = |c: usize| {
        (0..size)
            .flat_map(|r| table[r * size + c].clone())
            .collect()
    };
    (0..size).map(row).chain((0..size).map(column)).collect()
}

fn heels(starter: Option<Card>) -> u32 {
    2 * u32::from(starter.is_some_and(|c| c.rank == Rank::Jack))
}

/// What the board of a square is worth.
fn square(game: &RuleGame) -> u32 {
    let table = cards(game, ZoneRole::Tableau);
    if table.len() == 25 {
        let lines = lines(game, 5);
        return if game.spec().id.as_str() == "maverick" {
            lines[..5].iter().filter(|hand| poker(hand) >= 15).count() as u32
        } else {
            lines.iter().map(|hand| poker(hand)).sum()
        };
    }
    let full = table.iter().all(|place| !place.is_empty());
    let starter = cards(game, ZoneRole::Waste)[0].last().copied();
    let starter = starter.filter(|_| full);
    let hands = lines(game, 4);
    hands.iter().map(|h| cribbage(h, starter)).sum::<u32>() + heels(starter)
}

const PLACED: [(&str, usize); 2] = [("poker-squares", 25), ("cribbage-square", 16)];
const SWAPPED: [(&str, usize); 3] = [
    ("poker-shuffle", 25),
    ("maverick", 25),
    ("cribbage-shuffle", 16),
];

/// Play moves picked by a simple counter and show every board.
fn play(mut game: RuleGame, moves: usize, mut look: impl FnMut(&RuleGame)) -> RuleGame {
    look(&game);
    for step in 0..moves {
        let legal = game.legal_actions();
        let Some(&action) = legal.get(step * 7919 % legal.len().max(1)) else {
            break;
        };
        let before = game.clone();
        game.apply(action).unwrap();
        look(&game);
        let after = game.clone();
        game.undo();
        assert_eq!(all(&game), all(&before));
        game.redo();
        assert_eq!(all(&game), all(&after));
    }
    game
}

fn all(game: &RuleGame) -> Vec<Vec<(Card, bool)>> {
    let zones = (0..game.spec().zones.len()).map(|i| ZoneId(i as u16));
    zones
        .map(|z| game.zone(z).iter().map(|c| (c.card, c.face_up)).collect())
        .collect()
}

#[test]
fn placed_cards_stay_and_the_next_one_follows() {
    for (id, places) in PLACED {
        for seed in 1..=8 {
            let mut placed = 0;
            let end = play(start(id, seed), 100, |game| {
                let free = game.legal_actions().len();
                // A won game has no moves, also before we have looked at them.
                assert_eq!(free, places - placed, "{id}");
                assert_eq!(cards(game, ZoneRole::Waste)[0].len(), 1);
                assert_eq!(cards(game, ZoneRole::Stock)[0].len(), 51 - placed);
                assert_eq!(game.hand_points(), square(game), "{id} {seed}");
                placed += 1;
            });
            assert_eq!(placed, places + 1);
            assert!(end.outcome() != Outcome::Playing);
        }
    }
}

#[test]
fn any_two_cards_change_places() {
    for (id, places) in SWAPPED {
        for seed in 1..=4 {
            let mut sets = HashSet::new();
            play(start(id, seed), 40, |game| {
                let table = cards(game, ZoneRole::Tableau).concat();
                assert_eq!(table.len(), places);
                let set: std::collections::BTreeSet<_> =
                    table.iter().map(|card| format!("{card:?}")).collect();
                sets.insert(set);
                if game.outcome() == Outcome::Playing {
                    assert_eq!(game.legal_actions().len(), places * (places - 1));
                }
                assert_eq!(game.hand_points(), square(game), "{id} {seed}");
            });
            assert_eq!(sets.len(), 1, "{id} deals no other cards");
        }
    }
}

#[test]
fn five_rounds_of_cribbage() {
    for seed in 1..=20 {
        let mut game = start("cribbage-patience", seed);
        let mut earned = 0;
        for round in 1..=5 {
            let crib = game.spec().zones_of(ZoneRole::Cell);
            assert_eq!(cards(&game, ZoneRole::Tableau).concat().len(), 6);
            assert!(crib[..2].iter().all(|&zone| !game.zone(zone)[0].face_up));
            assert_eq!(game.hand_points(), earned, "hidden cards tell nothing");
            for _ in 0..2 {
                assert!(!game.can_apply(Action::DealRow));
                let legal = game.legal_actions();
                game.apply(legal[seed as usize % legal.len()]).unwrap();
            }
            assert!(crib.iter().all(|&zone| game.zone(zone)[0].face_up));
            let starter = cards(&game, ZoneRole::Waste)[0].last().copied();
            assert!(starter.is_some());
            earned += heels(starter)
                + cribbage(&cards(&game, ZoneRole::Cell).concat(), starter)
                + cribbage(&cards(&game, ZoneRole::Tableau).concat(), starter);
            assert_eq!(game.hand_points(), earned, "seed {seed}, round {round}");
            assert_eq!(game.can_apply(Action::DealRow), round < 5);
            if round < 5 {
                game.apply(Action::DealRow).unwrap();
            }
        }
        assert!(game.outcome() != Outcome::Playing);
        assert_eq!(game.is_won(), earned >= 61, "{earned} points");
    }
}

fn maverick_rows(game: &RuleGame) -> Vec<Vec<Card>> {
    if game.spec().id.as_str() == "maverick" {
        lines(game, 5)[..5].to_vec()
    } else {
        Vec::new()
    }
}

/// The most cards that share a suit, or that are left in a pat hand of equal ranks.
fn nearly_pat(hand: &[Card]) -> u32 {
    let suited = groups(hand).filter(|g| one_suit(g)).map(|g| g.len());
    let suited = suited.max().unwrap_or(0) as u32;
    (suited * suited).max(poker(hand).min(25))
}

/// Every game can be won, with moves found by a search.
#[test]
fn each_game_can_be_won() {
    let games = [
        ("poker-squares", 26, 60),
        ("poker-shuffle", 30, 3),
        ("maverick", 40, 10),
        ("cribbage-square", 17, 60),
        ("cribbage-shuffle", 30, 3),
        ("cribbage-patience", 20, 100),
    ];
    for (id, moves, width) in games {
        let worth = |game: &RuleGame| {
            let rows = maverick_rows(game);
            let nearly: u32 = rows.iter().map(|hand| nearly_pat(hand)).sum();
            i64::from(100 * game.hand_points() + nearly)
        };
        let won = (1..=6).find_map(|seed| first_win(start(id, seed), moves, width, worth));
        let won = won.unwrap_or_else(|| panic!("no win found for {id}"));
        assert!(won.is_won());
    }
}
