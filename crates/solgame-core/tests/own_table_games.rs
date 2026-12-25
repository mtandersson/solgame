//! Games with foundations and tables of their own, against their rules written again.

mod shared;

use shared::{first_win, start};
use solgame_core::engine::{Action, Game as _, RuleGame, ZoneId, ZoneRole};
use std::collections::BTreeSet;
use ZoneRole::{Cell, Foundation, Reserve, Stock, Tableau, Waste};

/// Rank from 1 to 13 and suit. Clubs are 0, diamonds 1, hearts 2 and spades 3.
type Face = (u8, usize);

/// A pile: what it is for and which one of its kind.
type Place = (char, usize);

/// A game and a deal of it that a search wins, 0 where it found none.
const GAMES: [(&str, u64); 13] = [
    ("der-kleine-napoleon", 1),
    ("napoleon", 3),
    ("master", 3),
    ("the-little-corporal", 1),
    ("ladies-battle", 9),
    ("hospital-patience", 1),
    ("four-winds", 10),
    ("dial", 1),
    ("german-clock", 2),
    ("kings-audience", 2),
    ("fire-and-ice", 2),
    ("bonaparte", 1),
    ("boxing-the-compass", 0),
];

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

fn is_red(card: Face) -> bool {
    card.1 == 1 || card.1 == 2
}

/// Whether `high` comes after `low`, with the Ace after the King.
fn round(low: u8, high: u8) -> bool {
    high == low + 1 || (low, high) == (13, 1)
}

/// Whether the card may go to this foundation.
fn goes_home(id: &str, homes: &[Vec<Face>], at: usize, card: Face) -> bool {
    let home = &homes[at];
    let (rank, suit) = card;
    let top = home.last().copied();
    match id {
        "der-kleine-napoleon" | "napoleon" | "the-little-corporal" | "bonaparte" => {
            let up = homes.iter().find(|home| home.len() > 1);
            let up = up.map(|home| round(home[0].0, home[1].0));
            let (top, _) = top.unwrap();
            let fits_up = round(top, rank) && up != Some(false);
            let fits_down = round(rank, top) && up != Some(true);
            suit == at && home.len() < 13 && (fits_up || fits_down)
        }
        "master" | "four-winds" | "boxing-the-compass" => {
            suit == at % 4 && usize::from(rank) == home.len() + 1
        }
        "ladies-battle" => suit == at && home.len() < 13 && round(top.unwrap().0, rank),
        // The first four go up and the others down.
        "hospital-patience" => {
            let next = if at < 4 {
                home.len() + 1
            } else {
                13 - home.len()
            };
            suit == at % 4 && usize::from(rank) == next
        }
        "dial" | "german-clock" => {
            let place = home.len();
            let mut others = homes.iter().filter_map(|other| other.get(place));
            usize::from(rank) == at + 1
                && top.is_none_or(|top| is_red(top) != is_red(card))
                && (id == "dial" || others.all(|other| other.1 == suit))
        }
        "kings-audience" => {
            at >= 4 && suit == at - 4 && top.is_some_and(|(top, _)| rank + 1 == top)
        }
        _ => unreachable!("{id}"),
    }
}

/// Whether a run that starts with `card` may go on this column.
fn goes_on_column(id: &str, column: &[Face], from: char, card: Face) -> bool {
    let Some(&top) = column.last() else {
        return true;
    };
    match id {
        "the-little-corporal" | "bonaparte" if from == 'c' => false,
        "der-kleine-napoleon" | "napoleon" | "master" | "the-little-corporal" | "bonaparte" => {
            top.1 == card.1 && (round(top.0, card.0) || round(card.0, top.0))
        }
        "ladies-battle" => is_red(top) != is_red(card) && round(card.0, top.0),
        "fire-and-ice" => card.0 + 1 == top.0,
        _ => unreachable!("{id}"),
    }
}

fn expected(id: &str, game: &RuleGame) -> BTreeSet<(Place, usize, Place)> {
    let (columns, homes) = (piles(game, Tableau), piles(game, Foundation));
    let (cells, sides) = (piles(game, Cell), piles(game, Reserve));
    let wastes = piles(game, Waste);
    let mut moves = BTreeSet::new();
    let locked = |cell: usize| match id {
        "napoleon" => !sides[cell].is_empty(),
        "der-kleine-napoleon" | "master" => sides.iter().all(|side| !side.is_empty()),
        _ => false,
    };
    let sources = [
        ('t', &columns),
        ('c', &cells),
        ('r', &sides),
        ('w', &wastes),
    ];
    for (role, piles) in sources {
        for (at, pile) in piles.iter().enumerate() {
            let Some(&card) = pile.last().filter(|_| role != 'c' || !locked(at)) else {
                continue;
            };
            let from = (role, at);
            for home in 0..homes.len() {
                if goes_home(id, &homes, home, card) {
                    moves.insert((from, 1, ('f', home)));
                }
            }
            if role == 't' || role == 'r' {
                for (cell, held) in cells.iter().enumerate() {
                    if held.is_empty() || matches!(id, "the-little-corporal" | "bonaparte") {
                        moves.insert((from, 1, ('c', cell)));
                    }
                }
            }
            // The four places of each suit.
            if matches!(id, "four-winds" | "boxing-the-compass") {
                for (place, held) in sides.iter().enumerate() {
                    if held.is_empty() && place / 4 == card.1 {
                        moves.insert((from, 1, ('r', place)));
                    }
                }
            }
            if id == "kings-audience" || (id == "ladies-battle" && role == 'r') {
                continue;
            }
            let most = if id == "fire-and-ice" { pile.len() } else { 1 };
            for count in 1..=most {
                let run = &pile[pile.len() - count..];
                if run.windows(2).any(|two| two[1].0 + 1 != two[0].0) {
                    break;
                }
                for (to, column) in columns.iter().enumerate() {
                    if from != ('t', to) && goes_on_column(id, column, role, run[0]) {
                        moves.insert((from, count, ('t', to)));
                    }
                }
            }
        }
    }
    moves
}

fn place(game: &RuleGame, zone: ZoneId) -> Place {
    let role = game.spec().zones[zone.index()].role;
    let letter = match role {
        Tableau => 't',
        Cell => 'c',
        Reserve => 'r',
        Waste => 'w',
        Foundation => 'f',
        _ => '?',
    };
    let zones = game.spec().zones_of(role);
    (letter, zones.iter().position(|&z| z == zone).unwrap())
}

fn legal(game: &RuleGame) -> BTreeSet<(Place, usize, Place)> {
    let actions = game.legal_actions().into_iter();
    actions
        .filter_map(|action| match action {
            Action::Move { from, count, to } => {
                Some((place(game, from), count.into(), place(game, to)))
            }
            _ => None,
        })
        .collect()
}

/// The two cards of King's Audience that go home together.
fn couples(game: &RuleGame) -> BTreeSet<[Face; 2]> {
    let open = [piles(game, Tableau), piles(game, Waste)].concat();
    let tops: Vec<_> = open
        .iter()
        .filter_map(|pile| pile.last().copied())
        .collect();
    let mut couples = BTreeSet::new();
    for &high in &tops {
        for &low in &tops {
            if high.1 == low.1 && [(13, 12), (11, 1)].contains(&(high.0, low.0)) {
                couples.insert([low, high]);
            }
        }
    }
    couples
}

#[test]
fn moves_follow_the_rules() {
    for (id, _) in GAMES {
        let mut met = 0;
        for seed in 1..=15 {
            let mut game = start(id, seed);
            for step in 0..200_usize {
                let moves = legal(&game);
                assert_eq!(moves, expected(id, &game), "{id} {seed} {step}");
                met += moves.len();
                if id == "kings-audience" {
                    let actions = game.legal_actions().into_iter();
                    let top = |zone: ZoneId| {
                        let card = game.zone(zone).last().unwrap().card;
                        (card.rank.value(), card.suit as usize)
                    };
                    let pairs = actions.filter_map(|action| match action {
                        Action::Pair(a, b) => Some([top(a).min(top(b)), top(a).max(top(b))]),
                        _ => None,
                    });
                    assert_eq!(pairs.collect::<BTreeSet<_>>(), couples(&game), "{seed}");
                }
                let actions = game.legal_actions();
                let Some(&action) = actions.get(step * 31 % actions.len().max(1)) else {
                    break;
                };
                game.apply(action).unwrap();
                // These fill their gaps at once, for as long as there are cards.
                if ["kings-audience", "ladies-battle"].contains(&id) {
                    let left = [piles(&game, Stock), piles(&game, Waste)].concat().concat();
                    let gap = piles(&game, Tableau).iter().any(Vec::is_empty);
                    assert!(left.is_empty() || !gap, "{id} {seed} {step}");
                }
            }
        }
        assert!(met > 20, "{id}");
    }
}

#[test]
fn tables_are_dealt_as_written() {
    let heights =
        |game: &RuleGame, role| -> Vec<usize> { piles(game, role).iter().map(Vec::len).collect() };
    for id in ["der-kleine-napoleon", "napoleon", "master"] {
        let game = start(id, 5);
        assert_eq!(heights(&game, Tableau), [5; 8]);
        assert_eq!(heights(&game, Reserve), [4; 2]);
        assert_eq!(
            heights(&game, Cell).len(),
            1 + usize::from(id != "der-kleine-napoleon")
        );
        let homes = piles(&game, Foundation).concat();
        assert!(homes.len() == 4 && homes.iter().all(|card| card.0 == homes[0].0));
        assert!(id != "master" || homes[0].0 == 1);
    }
    let ladies = start("ladies-battle", 5);
    let ranks = |role| -> Vec<u8> {
        let cards = piles(&ladies, role).concat();
        cards.iter().map(|card| card.0).collect()
    };
    assert_eq!(
        (ranks(Foundation), ranks(Reserve)),
        (vec![12; 4], vec![11; 4])
    );
    assert_eq!((ranks(Tableau).len(), ranks(Stock).len()), (6, 38));
    let winds = start("four-winds", 5);
    assert_eq!(heights(&winds, Reserve), [1; 16]);
    assert_eq!(heights(&winds, Stock), [32]);
    let ice = start("fire-and-ice", 5);
    assert_eq!(heights(&ice, Tableau), [6, 5, 5, 5, 5, 5, 5, 5, 5, 6]);
}

#[test]
fn a_king_and_a_jack_bring_their_company_home() {
    let (mut kings, mut jacks) = (0, 0);
    for seed in 1..=30 {
        let mut game = start("kings-audience", seed);
        for _ in 0..80 {
            let actions = game.legal_actions();
            let pair = |action: &&Action| matches!(action, Action::Pair(..));
            let Some(&action) = actions.iter().find(pair).or(actions.first()) else {
                break;
            };
            game.apply(action).unwrap();
        }
        for (at, home) in piles(&game, Foundation).iter().enumerate() {
            let start: Vec<_> = home.iter().take(2).map(|card| card.0).collect();
            if home.is_empty() {
                continue;
            }
            assert!(home.iter().all(|card| card.1 == at % 4));
            if at < 4 {
                assert_eq!(start, [12, 13]);
                kings += 1;
            } else {
                assert_eq!(start, [1, 11]);
                jacks += 1;
            }
        }
    }
    assert!(kings > 10 && jacks > 10, "{kings} {jacks}");
}

/// How promising a board is.
fn worth(id: &str, game: &RuleGame) -> i64 {
    let columns = piles(game, Tableau);
    let home = piles(game, Foundation).concat().len() as i64;
    if id == "fire-and-ice" {
        let right = columns.iter().enumerate().map(|(at, column)| {
            let on_side = |card: &&Face| is_red(**card) == (at < 5);
            column.iter().filter(on_side).count() as i64
        });
        let mixed = columns.iter().map(|column| {
            let changes = column.windows(2);
            changes
                .filter(|two| is_red(two[0]) != is_red(two[1]))
                .count() as i64
        });
        let empty = columns.iter().filter(|column| column.is_empty()).count() as i64;
        return 3 * right.sum::<i64>() - 2 * mixed.sum::<i64>() + 3 * empty;
    }
    let linked = columns.iter().map(|column| {
        let link = |two: &&[Face]| two[0].1 == two[1].1 && two[0].0.abs_diff(two[1].0) == 1;
        column.windows(2).filter(link).count() as i64
    });
    let side = piles(game, Reserve).concat().len() as i64;
    let held = piles(game, Cell).concat().len() as i64;
    let empty = columns.iter().filter(|column| column.is_empty()).count() as i64;
    let stock = piles(game, Stock).concat().len() as i64;
    match id {
        "four-winds" | "boxing-the-compass" | "hospital-patience" | "dial" | "german-clock"
        | "kings-audience" => 20 * home + stock,
        "ladies-battle" => 10 * home + stock,
        _ => 10 * home + 4 * linked.sum::<i64>() - 4 * side - 3 * held + 5 * empty,
    }
}

#[test]
fn games_can_be_won() {
    for (id, seed) in GAMES.into_iter().filter(|game| game.1 > 0) {
        let won = first_win(start(id, seed), 250, 60, |game| worth(id, game));
        let game = won.unwrap_or_else(|| panic!("no win in {id}"));
        if id != "fire-and-ice" {
            assert_eq!(piles(&game, Foundation).concat().len(), 52, "{id}");
            continue;
        }
        let columns = piles(&game, Tableau);
        let (fire, ice) = columns.split_at(5);
        assert!(fire.concat().iter().all(|&card| is_red(card)));
        assert!(ice.concat().iter().all(|&card| !is_red(card)));
    }
}
