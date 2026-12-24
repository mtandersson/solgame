//! Klondike, FreeCell and Spider turned around, checked against rules written out
//! here rather than against the specs.

use solgame_core::engine::{
    registry, save::SaveGame, Action, CardState, Game as _, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::{Card, Rank, Suit};
use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use ZoneRole::{Cell, Foundation, Stock, Tableau, Waste};

const KLONDIKE: &str = "kingsley";
const FREECELL: &str = "inverted-freecell";
const SPIDERS: [&str; 3] = [
    "inverted-spider-1suit",
    "inverted-spider-2suit",
    "inverted-spider-4suit",
];

fn start(id: &str, seed: u64) -> RuleGame {
    registry::lookup_str(id).unwrap().start(seed).unwrap()
}

fn all() -> impl Iterator<Item = &'static str> {
    [KLONDIKE, FREECELL].into_iter().chain(SPIDERS)
}

fn piles(game: &RuleGame, role: ZoneRole) -> Vec<Vec<CardState>> {
    let zones = game.spec().zones_of(role);
    zones.iter().map(|&z| game.zone(z).to_vec()).collect()
}

fn red(card: Card) -> bool {
    matches!(card.suit, Suit::Hearts | Suit::Diamonds)
}

fn one_higher(upper: Card, lower: Card) -> bool {
    upper.rank.value() == lower.rank.value() + 1
}

/// Whether `upper` can be put on `lower` in a column.
fn builds(id: &str, upper: Card, lower: Card) -> bool {
    one_higher(upper, lower) && (SPIDERS.contains(&id) || red(upper) != red(lower))
}

/// Whether two cards stay together when the lower one is moved.
fn holds_together(id: &str, upper: Card, lower: Card) -> bool {
    builds(id, upper, lower) && (!SPIDERS.contains(&id) || upper.suit == lower.suit)
}

fn goes_home(card: Card, home: &[CardState]) -> bool {
    match home.last() {
        None => card.rank == Rank::King,
        Some(top) => card.suit == top.card.suit && one_higher(top.card, card),
    }
}

/// How many cards FreeCell lets go to a column at once.
fn capacity(game: &RuleGame, to: ZoneId) -> usize {
    let empty = |role| {
        let zones = game.spec().zones_of(role).into_iter();
        zones
            .filter(|&zone| zone != to && game.zone(zone).is_empty())
            .count()
    };
    (empty(Cell) + 1) << empty(Tableau)
}

fn expected(game: &RuleGame, id: &str) -> HashSet<(usize, usize, usize)> {
    let mut moves = HashSet::new();
    let (columns, cells) = (game.spec().zones_of(Tableau), game.spec().zones_of(Cell));
    let wastes = game.spec().zones_of(Waste);
    for &from in columns.iter().chain(&cells).chain(&wastes) {
        let pile = game.zone(from);
        let Some(top) = pile.last().map(|state| state.card) else {
            continue;
        };
        if !SPIDERS.contains(&id) {
            // Homes may be bound to a suit.
            for (home, &to) in game.spec().zones_of(Foundation).iter().enumerate() {
                let suit = game.spec().zones[to.index()].fixed_suit;
                let mine = suit.is_none_or(|suit| suit == top.suit);
                if mine && goes_home(top, game.zone(to)) {
                    assert!(home < 4);
                    moves.insert((from.index(), 1, to.index()));
                }
            }
        }
        if !cells.contains(&from) {
            for &to in cells.iter().filter(|&&to| game.zone(to).is_empty()) {
                moves.insert((from.index(), 1, to.index()));
            }
        }
        let longest = if columns.contains(&from) {
            pile.len()
        } else {
            1
        };
        for count in 1..=longest {
            let run = &pile[pile.len() - count..];
            if !run.iter().all(|state| state.face_up)
                || !run
                    .windows(2)
                    .all(|pair| holds_together(id, pair[1].card, pair[0].card))
            {
                break;
            }
            for &to in columns.iter().filter(|&&to| to != from) {
                let fits = match game.zone(to).last() {
                    None => id != KLONDIKE || run[0].card.rank == Rank::Ace,
                    Some(onto) => builds(id, run[0].card, onto.card),
                };
                if fits && (id != FREECELL || count <= capacity(game, to)) {
                    moves.insert((from.index(), count, to.index()));
                }
            }
        }
    }
    moves
}

#[test]
fn the_deals_are_those_of_the_ordinary_games() {
    for (id, ordinary) in [
        (KLONDIKE, "klondike-draw1"),
        (FREECELL, "freecell"),
        (SPIDERS[0], "spider-1suit"),
        (SPIDERS[1], "spider-2suit"),
        (SPIDERS[2], "spider-4suit"),
    ] {
        let (ours, theirs) = (start(id, 7), start(ordinary, 7));
        let cards = |game: &RuleGame| {
            let columns = piles(game, Tableau).into_iter();
            columns
                .map(|column| {
                    column
                        .into_iter()
                        .map(|state| state.face_up)
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(cards(&ours), cards(&theirs), "{id}");
        assert!(piles(&ours, Foundation).concat().is_empty());
        assert_eq!(
            piles(&ours, Stock).concat().len(),
            piles(&theirs, Stock).concat().len(),
            "{id}"
        );
    }
}

#[test]
fn moves_match_the_written_rules() {
    let mut runs = 0;
    for id in all() {
        for seed in 0..10 {
            let mut game = start(id, seed);
            let mut save = SaveGame::new(game.deal_id());
            for step in 0..150_usize {
                let legal = game.legal_actions();
                let expected = expected(&game, id);
                runs += expected.iter().filter(|(_, count, _)| *count > 1).count();
                for &action in &legal {
                    if let Action::Move { from, count, to } = action {
                        let found = (from.index(), count.into(), to.index());
                        assert!(expected.contains(&found), "{id} {seed}: {found:?}");
                    }
                }
                // Some lists leave out moves that change nothing, so ask for each.
                for &(from, count, to) in &expected {
                    let action = Action::Move {
                        from: ZoneId(from as u16),
                        count: count as u8,
                        to: ZoneId(to as u16),
                    };
                    assert!(game.can_apply(action), "{id} {seed}: {action:?}");
                }
                let stock = !piles(&game, Stock).concat().is_empty();
                let columns_full = piles(&game, Tableau).iter().all(|pile| !pile.is_empty());
                let deals = match id {
                    KLONDIKE => stock,
                    FREECELL => false,
                    _ => stock && columns_full,
                };
                let others: Vec<_> = legal
                    .iter()
                    .filter(|action| !matches!(action, Action::Move { .. }))
                    .collect();
                assert_eq!(others.len(), usize::from(deals), "{id} {others:?}");
                let Some(&action) = legal.get((step * 7 + seed as usize) % legal.len().max(1))
                else {
                    break;
                };
                let before = game.clone();
                game.apply(action).unwrap();
                assert!(game.undo());
                assert_eq!(game.view(), before.view(), "{id}");
                game.apply(action).unwrap();
                save.actions.push(action);
            }
            let saved = SaveGame::decode(&save.encode().unwrap()).unwrap();
            assert_eq!(saved.replay().unwrap().view(), game.view(), "{id}");
        }
    }
    assert!(runs > 0);
}

/// What a position is worth to the player below.
fn worth(game: &RuleGame, id: &str) -> i64 {
    let columns = piles(game, Tableau);
    let home = piles(game, Foundation).concat().len() as i64;
    let hidden = columns.concat().iter().filter(|card| !card.face_up).count() as i64;
    let pairs = |test: fn(&str, Card, Card) -> bool| {
        columns
            .iter()
            .flat_map(|column| column.windows(2))
            .filter(|pair| pair[0].face_up && test(id, pair[1].card, pair[0].card))
            .count() as i64
    };
    let empty = columns.iter().filter(|column| column.is_empty()).count() as i64;
    let cells = piles(game, Cell).concat().len() as i64;
    // Cards that keep a higher card of the columns from going home.
    let covering: i64 = columns
        .iter()
        .flat_map(|column| {
            (1..column.len()).filter(|&i| {
                let highest = column[..i].iter().map(|state| state.card.rank).max();
                highest > Some(column[i].card.rank)
            })
        })
        .count() as i64;
    let stock = piles(game, Stock).concat().len() as i64;
    let sorting = if SPIDERS.contains(&id) { 0 } else { 4 };
    14 * home + 4 * pairs(builds) + 8 * pairs(holds_together) + 12 * empty
        - 15 * hidden
        - 6 * cells
        - sorting * covering
        - stock
}

/// A player that follows the most promising lines side by side.
fn wins(id: &str, seed: u64, width: usize) -> bool {
    let mut seen = HashSet::new();
    let mut lines = vec![start(id, seed)];
    for _ in 0..400 {
        let mut next = Vec::new();
        for (line, game) in lines.iter_mut().enumerate() {
            for action in game.legal_actions() {
                game.apply(action).unwrap();
                if game.is_won() {
                    return true;
                }
                let mut hash = std::hash::DefaultHasher::new();
                for zone in 0..game.spec().zones.len() {
                    for state in game.zone(ZoneId(zone as u16)) {
                        (zone, state.card).hash(&mut hash);
                    }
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
    false
}

#[test]
fn a_deal_of_each_kind_can_be_won() {
    // The other Spiders differ only in the suits, and are too hard for this player.
    for (id, seed) in [(KLONDIKE, 59), (FREECELL, 0), (SPIDERS[0], 0)] {
        assert!(wins(id, seed, 40), "{id}");
    }
}
