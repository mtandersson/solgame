//! The Golf relatives with rules of their own, checked against rules written out
//! here rather than against the specs.
use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};

use solgame_core::engine::{
    registry, save::SaveGame, Action, Game as _, Outcome, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::{Card, Rank};

use ZoneRole::{Cell, Discard, Foundation, Pyramid, Reserve, Stock, Tableau, Waste};

struct Case {
    id: &'static str,
    /// Columns, single cards beside them, cells, foundations, cards in the stock.
    columns: Vec<usize>,
    beside: Vec<usize>,
    cells: usize,
    homes: Vec<usize>,
    stock: usize,
}

fn cases() -> Vec<Case> {
    let case = |id, columns: &[usize], homes: &[usize], stock| Case {
        id,
        columns: columns.to_vec(),
        beside: vec![],
        cells: 0,
        homes: homes.to_vec(),
        stock,
    };
    vec![
        Case {
            beside: vec![1; 4],
            ..case("striptease", &[11; 4], &[0; 4], 0)
        },
        Case {
            cells: 4,
            ..case("dolphin", &[7, 7, 7, 7, 6, 6, 6, 6], &[0], 0)
        },
        case("flake", &[9, 9, 9, 9, 8, 8], &[0], 0),
        case("four-leaf-clovers", &[4; 13], &[0], 0),
        case("wasatch", &[], &[1], 51),
        case("uintah", &[], &[1; 4], 48),
        case("bobby", &[], &[1, 0], 51),
        case("ricochet", &[], &[], 19),
        case("elevator", &[], &[], 23),
        Case {
            beside: vec![0],
            ..case("all-in-a-row-ii", &[4; 13], &[0], 0)
        },
        Case {
            beside: vec![1; 16],
            ..case("sticko", &[], &[1], 15)
        },
    ]
}

fn start(id: &str, seed: u64) -> RuleGame {
    registry::lookup_str(id).unwrap().start(seed).unwrap()
}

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

/// Whether the ranks are neighbours in a circle of these ranks.
fn neighbours(circle: &[u8], a: Card, b: Card) -> bool {
    let place = |card: Card| circle.iter().position(|&rank| rank == card.rank.value());
    let (Some(a), Some(b)) = (place(a), place(b)) else {
        return false;
    };
    (a + 1) % circle.len() == b || (b + 1) % circle.len() == a
}

const ALL: [u8; 13] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13];
const NO_QUEENS: [u8; 12] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 13];
const SHORT: [u8; 8] = [7, 8, 9, 10, 11, 12, 13, 1];

fn follows(circle: &[u8], next: Card, last: Card) -> bool {
    let place = |card: Card| circle.iter().position(|&rank| rank == card.rank.value());
    place(next) == place(last).map(|last| (last + 1) % circle.len())
}

/// The cards of a wall in Ricochet, from the back to the front: which of the 32
/// belong to the top, right, bottom and left one.
const WALLS: [[usize; 9]; 4] = [
    [0, 1, 8, 9, 10, 20, 21, 22, 23],
    [2, 3, 11, 12, 13, 23, 24, 25, 26],
    [4, 5, 14, 15, 16, 26, 27, 28, 29],
    [6, 7, 17, 18, 19, 29, 30, 31, 20],
];

/// Whether nothing lies on a card of Ricochet or Elevator.
fn uncovered(game: &RuleGame, id: &str, card: usize) -> bool {
    let places = game.spec().zones_of(Pyramid);
    let on: Vec<usize> = if id == "ricochet" {
        let wall = WALLS.iter().find(|wall| wall[..8].contains(&card)).unwrap();
        match wall.iter().position(|&other| other == card).unwrap() {
            at @ 0..2 => vec![wall[2 + at], wall[3 + at]],
            at @ 2..5 => vec![wall[3 + at], wall[4 + at]],
            _ => vec![],
        }
    } else {
        let row = (0..7).find(|row| card < (row + 1) * (row + 2) / 2).unwrap();
        if row == 6 {
            vec![]
        } else {
            vec![card + row + 1, card + row + 2]
        }
    };
    on.iter().all(|&other| game.zone(places[other]).is_empty())
}

fn legal(
    game: &RuleGame,
    id: &str,
    last_wall_card: Option<usize>,
    from: ZoneId,
    to: ZoneId,
    count: usize,
) -> bool {
    let role = |zone: ZoneId| game.spec().zones[zone.index()].role;
    let pile = cards(game, from);
    let card = *pile.last().unwrap();
    let on = cards(game, to).last().copied();
    match (id, role(from), role(to)) {
        ("all-in-a-row-ii", Reserve, Foundation) => count > 1 && count == pile.len(),
        _ if count != 1 => false,
        ("all-in-a-row-ii", Tableau, Reserve) => on.is_none_or(|on| follows(&ALL, card, on)),
        ("striptease", Tableau, Foundation) => on.is_none_or(|on| neighbours(&NO_QUEENS, card, on)),
        ("striptease", Reserve, Foundation) => {
            held(game, Tableau) == 0 && on.is_none_or(|on| neighbours(&NO_QUEENS, card, on))
        }
        ("dolphin", Tableau, Cell) => on.is_none(),
        ("dolphin", Tableau | Cell, Foundation) => on.is_none_or(|on| follows(&ALL, card, on)),
        ("flake", Tableau, Tableau | Foundation) => on.is_none_or(|on| neighbours(&ALL, card, on)),
        ("four-leaf-clovers", Tableau, Tableau) => on.is_some_and(|on| neighbours(&ALL, card, on)),
        ("four-leaf-clovers", Tableau, Foundation) => {
            on.map_or(card.rank == Rank::Ace, |on| follows(&ALL, card, on))
        }
        ("wasatch" | "bobby", Waste, Foundation) => on.is_none_or(|on| neighbours(&ALL, card, on)),
        ("uintah", Waste, Foundation) => on
            .is_some_and(|on| neighbours(&ALL, card, on) && card.suit.is_red() == on.suit.is_red()),
        ("ricochet" | "elevator", Pyramid, Waste) => {
            let places = game.spec().zones_of(Pyramid);
            let at = places.iter().position(|&zone| zone == from).unwrap();
            let same_wall = |last: usize| {
                WALLS
                    .iter()
                    .any(|wall| wall.contains(&last) && wall.contains(&at))
            };
            neighbours(&ALL, card, on.unwrap())
                && uncovered(game, id, at)
                && !(id == "ricochet" && last_wall_card.is_some_and(same_wall))
        }
        ("sticko", Reserve, Foundation) => {
            let on = on.unwrap();
            if card.suit == on.suit {
                follows(&SHORT, card, on)
            } else if card.suit.is_red() == on.suit.is_red() {
                follows(&SHORT, on, card)
            } else {
                card.rank == on.rank
            }
        }
        _ => false,
    }
}

fn is_over(game: &RuleGame, id: &str) -> bool {
    match id {
        "striptease" => held(game, Tableau) + held(game, Reserve) == 0,
        "ricochet" | "elevator" => held(game, Pyramid) == 0,
        "sticko" => held(game, Foundation) == 32,
        _ => held(game, Foundation) == 52,
    }
}

fn check(game: &RuleGame, id: &str, last: Option<usize>) -> usize {
    assert_eq!(game.outcome() == Outcome::Won, is_over(game, id), "{id}");
    let mut allowed = 0;
    let zones = (0..game.spec().zones.len() as u16).map(ZoneId);
    for from in zones.clone() {
        for to in zones.clone().filter(|&to| to != from) {
            for count in 1..=game.zone(from).len() {
                let expected = !is_over(game, id) && legal(game, id, last, from, to, count);
                let action = Action::Move {
                    from,
                    to,
                    count: count as u8,
                };
                assert_eq!(
                    game.can_apply(action),
                    expected,
                    "{id}: {action:?} {:?} on {:?}",
                    cards(game, from),
                    cards(game, to).last()
                );
                allowed += usize::from(expected);
            }
        }
    }
    allowed
}

/// The card of the walls that a move takes.
fn wall_card(game: &RuleGame, action: Action) -> Option<usize> {
    let Action::Move { from, .. } = action else {
        return None;
    };
    let places = game.spec().zones_of(Pyramid);
    places.iter().position(|&zone| zone == from)
}

#[test]
fn golf_with_own_rules_follows_the_written_rules() {
    for case in cases() {
        let id = case.id;
        let mut allowed = 0;
        for seed in 0..12 {
            let mut game = start(id, seed);
            assert_eq!(sizes(&game, Tableau), case.columns, "{id}");
            assert_eq!(sizes(&game, Reserve), case.beside, "{id}");
            assert_eq!(sizes(&game, Cell), vec![0; case.cells], "{id}");
            assert_eq!(sizes(&game, Foundation), case.homes, "{id}");
            assert_eq!(held(&game, Stock), case.stock, "{id}");
            let opening = game.clone();
            let mut save = SaveGame::new(game.deal_id());
            let mut last = None;
            let mut pick = seed + 1;
            for _ in 0..200 {
                allowed += check(&game, id, last);
                let actions = game.legal_actions();
                if actions.is_empty() {
                    break;
                }
                pick = pick.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                let moves: Vec<_> = actions
                    .iter()
                    .filter(|action| matches!(action, Action::Move { .. }))
                    .collect();
                let action = if moves.is_empty() || pick >> 61 == 0 {
                    actions[(pick >> 33) as usize % actions.len()]
                } else {
                    *moves[(pick >> 33) as usize % moves.len()]
                };
                last = wall_card(&game, action).or(last);
                game.apply(action).unwrap();
                save.actions.push(action);
            }
            if !game.is_won() {
                let restored = SaveGame::decode(&save.encode().unwrap()).unwrap();
                assert_eq!(restored.replay().unwrap(), game, "{id}");
            }
            while game.undo() {}
            assert_eq!(game.view(), opening.view(), "{id}");
        }
        assert!(allowed > 50, "{id}: {allowed}");
    }
}

#[test]
fn openings_show_the_cards_they_should() {
    for seed in 0..10 {
        let game = start("striptease", seed);
        for queen in game.spec().zones_of(Discard) {
            assert_eq!(cards(&game, queen)[0].rank, Rank::Queen);
        }
        for (id, open) in [("ricochet", 12), ("elevator", 7)] {
            let game = start(id, seed);
            let places = game.spec().zones_of(Pyramid);
            for (at, &zone) in places.iter().enumerate() {
                let is_open = at >= places.len() - open;
                assert_eq!(game.zone(zone)[0].face_up, is_open, "{id}: {at}");
                assert_eq!(uncovered(&game, id, at), is_open, "{id}: {at}");
            }
        }
        let game = start("uintah", seed);
        let suits: HashSet<_> = game
            .spec()
            .zones_of(Foundation)
            .into_iter()
            .map(|zone| cards(&game, zone)[0].suit)
            .collect();
        assert_eq!(suits.len(), 4);
        let game = start("sticko", seed);
        let ranks = (0..game.spec().zones.len()).flat_map(|i| cards(&game, ZoneId(i as u16)));
        assert!(ranks
            .into_iter()
            .all(|card| SHORT.contains(&card.rank.value())));
    }
}

/// Three cards at a time and without end, or one at a time in three rounds.
#[test]
fn stocks_go_round_as_often_as_written() {
    for id in ["wasatch", "uintah"] {
        let mut game = start(id, 1);
        let stock = held(&game, Stock);
        for _ in 0..5 {
            for turn in 1..=stock / 3 {
                game.apply(Action::Draw).unwrap();
                assert_eq!(held(&game, Waste), 3 * turn);
            }
            game.apply(Action::Draw).unwrap();
            assert_eq!(held(&game, Waste) % stock, 0);
        }
    }
    let mut game = start("bobby", 1);
    let mut turned = 0;
    while game.can_apply(Action::Draw) {
        turned += usize::from(held(&game, Stock) > 0);
        game.apply(Action::Draw).unwrap();
    }
    assert_eq!(turned, 3 * 51);
}

/// A player that follows the lines side by side in which most cards are played.
fn wins(id: &str, seed: u64, width: usize) -> Option<RuleGame> {
    let mut seen = HashSet::new();
    let mut lines = vec![start(id, seed)];
    for _ in 0..400 {
        let mut next = Vec::new();
        for (line, game) in lines.iter_mut().enumerate() {
            for action in game.legal_actions() {
                game.apply(action).unwrap();
                if game.is_won() {
                    return Some(game.clone());
                }
                let mut hash = DefaultHasher::new();
                game.redeals_used().hash(&mut hash);
                game.last_side_played().hash(&mut hash);
                for zone in 0..game.spec().zones.len() {
                    (zone, cards(game, ZoneId(zone as u16))).hash(&mut hash);
                }
                if seen.insert(hash.finish()) {
                    next.push((worth(game, id), line, action));
                }
                game.undo();
            }
        }
        next.sort_by_key(|&(worth, ..)| std::cmp::Reverse(worth));
        next.truncate(width);
        lines = next
            .into_iter()
            .map(|(_, line, action)| {
                let mut game = lines[line].clone();
                game.apply(action).unwrap();
                game
            })
            .collect();
    }
    None
}

fn worth(game: &RuleGame, id: &str) -> i64 {
    let linked: usize = game
        .spec()
        .zones_of(Tableau)
        .into_iter()
        .map(|zone| {
            let pile = cards(game, zone);
            pile.windows(2)
                .filter(|two| neighbours(&ALL, two[0], two[1]))
                .count()
        })
        .sum();
    let columns = sizes(game, Tableau);
    match id {
        // Chains in the columns are worth more than cards sent home too early.
        "flake" | "four-leaf-clovers" => (10 * linked + 11 * held(game, Foundation)) as i64,
        "ricochet" | "elevator" => {
            let places = game.spec().zones_of(Pyramid);
            let open = (0..places.len())
                .filter(|&at| !game.zone(places[at]).is_empty() && uncovered(game, id, at))
                .count();
            (3 * held(game, Stock) + open) as i64 - 10 * held(game, Pyramid) as i64
        }
        "dolphin" => {
            10 * held(game, Foundation) as i64 - 3 * held(game, Cell) as i64
                + columns.iter().filter(|&&n| n == 0).count() as i64
        }
        "all-in-a-row-ii" => {
            let most = columns.iter().max().copied().unwrap_or(0);
            2 * held(game, Foundation) as i64 + held(game, Reserve) as i64 * 2 - most as i64
        }
        _ => {
            10 * held(game, Foundation) as i64
                - 60 * i64::from(game.redeals_used())
                - held(game, Waste) as i64
        }
    }
}

/// Deals that the player above wins. No such deal is known for Wasatch.
#[test]
fn every_golf_with_own_rules_can_be_won() {
    for (id, seed, width) in [
        ("striptease", 9, 5),
        ("dolphin", 85, 50),
        ("flake", 10, 5),
        ("four-leaf-clovers", 64, 5),
        ("uintah", 21, 5),
        ("bobby", 41, 5),
        ("ricochet", 13, 5),
        ("elevator", 3, 5),
        ("all-in-a-row-ii", 0, 5),
        ("sticko", 0, 5),
    ] {
        assert!(wins(id, seed, width).is_some(), "{id}");
    }
}
