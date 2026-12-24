//! Osmosis and its relatives and Grandfather's Clock, checked
//! against rules written out here rather than against the specs.

use solgame_core::engine::{
    assist, registry, save::SaveGame, Action, CardState, Game as _, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::{Card, Rank, Suit};
use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use ZoneRole::{Cell, Foundation, Reserve, Stock, Tableau, Waste};

/// Each suit takes only ranks that the foundation before it has.
const AS_BEFORE: [&str; 4] = ["osmosis", "peek", "open-peek", "bridesmaids"];
/// All suits take the ranks in one order.
const ALL_ALIKE: [&str; 4] = ["osmium", "open-osmium", "genesis", "genesis-plus"];
const CLOCK: &str = "grandfathers-clock";

fn all() -> impl Iterator<Item = &'static str> {
    AS_BEFORE.into_iter().chain(ALL_ALIKE).chain([CLOCK])
}

fn start(id: &str, seed: u64) -> RuleGame {
    registry::lookup_str(id).unwrap().start(seed).unwrap()
}

fn piles(game: &RuleGame, role: ZoneRole) -> Vec<Vec<CardState>> {
    let zones = game.spec().zones_of(role);
    zones.iter().map(|&z| game.zone(z).to_vec()).collect()
}

fn next_rank(rank: Rank) -> Rank {
    Rank::ALL[usize::from(rank.value()) % 13]
}

fn goes_home(id: &str, card: Card, homes: &[Vec<CardState>], at: usize) -> bool {
    let home = &homes[at];
    let suited = home.iter().all(|other| other.card.suit == card.suit);
    if AS_BEFORE.contains(&id) {
        let before = |state: &CardState| state.card.rank == card.rank;
        let first = homes[0][0].card.rank;
        return suited
            && (at == 0 || homes[at - 1].iter().any(before))
            && (!home.is_empty() || card.rank == first);
    }
    if ALL_ALIKE.contains(&id) {
        // The ranks so far, as the fullest foundation has them.
        let longest = homes.iter().max_by_key(|home| home.len()).unwrap();
        let set = longest.get(home.len()).map(|state| state.card.rank);
        return suited && set.is_none_or(|rank| rank == card.rank);
    }
    let top = home.last().unwrap().card;
    // The foundation for one o'clock is the first, and an Ace ends it.
    let hour = at + 1;
    usize::from(top.rank.value()) != hour
        && card.suit == top.suit
        && card.rank == next_rank(top.rank)
}

fn goes_on_column(id: &str, card: Card, column: &[CardState]) -> bool {
    let Some(top) = column.last() else {
        return id == CLOCK;
    };
    id == CLOCK && card.rank.value() + 1 == top.card.rank.value()
}

fn expected(game: &RuleGame, id: &str) -> HashSet<(usize, usize)> {
    let mut moves = HashSet::new();
    let homes = piles(game, Foundation);
    let zones = |role| game.spec().zones_of(role).into_iter();
    for role in [Tableau, Reserve, Waste, Cell] {
        for from in zones(role) {
            let Some(top) = game.zone(from).last() else {
                continue;
            };
            assert!(top.face_up);
            for (at, to) in zones(Foundation).enumerate() {
                if goes_home(id, top.card, &homes, at) {
                    moves.insert((from.index(), to.index()));
                }
            }
            for to in zones(Tableau).filter(|&to| to != from) {
                if goes_on_column(id, top.card, game.zone(to)) {
                    moves.insert((from.index(), to.index()));
                }
            }
            for to in zones(Cell).filter(|&to| role == Tableau && game.zone(to).is_empty()) {
                moves.insert((from.index(), to.index()));
            }
        }
    }
    moves
}

#[test]
fn deals_match_the_written_layouts() {
    for id in all() {
        let game = start(id, 5);
        let sizes = |role| -> Vec<usize> { piles(&game, role).iter().map(Vec::len).collect() };
        let hidden = piles(&game, Tableau).concat();
        let hidden = hidden.iter().filter(|card| !card.face_up).count();
        let covered = if ["osmosis", "osmium"].contains(&id) {
            12
        } else {
            0
        };
        assert_eq!(hidden, covered, "{id}");
        let (homes, columns, single, stock) = match id {
            "osmosis" | "peek" | "osmium" => (vec![1, 0, 0, 0], vec![4; 4], 0, 35),
            "open-peek" | "open-osmium" => (vec![1, 0, 0, 0], vec![4; 4], 35, 0),
            "bridesmaids" => (vec![1, 0, 0, 0], vec![], 0, 51),
            "genesis" | "genesis-plus" => (vec![0; 4], vec![3; 13], 13, 0),
            _ => (vec![1; 12], vec![5; 8], 0, 0),
        };
        assert_eq!(sizes(Foundation), homes, "{id}");
        assert_eq!(sizes(Tableau), columns, "{id}");
        assert_eq!(sizes(Reserve), vec![1; single], "{id}");
        assert_eq!(sizes(Stock).iter().sum::<usize>(), stock, "{id}");
        assert_eq!(sizes(Cell).len(), if id == "genesis-plus" { 2 } else { 0 });
    }
}

/// Wikipedia: the Two of hearts at five o'clock, then 3♠, 4♦, 5♣, 6♥ and so on.
#[test]
fn the_clock_starts_and_ends_at_the_right_hours() {
    let game = start(CLOCK, 1);
    let homes = piles(&game, Foundation);
    let suits = [Suit::Hearts, Suit::Spades, Suit::Diamonds, Suit::Clubs];
    for step in 0..12 {
        let hour = (4 + step) % 12 + 1;
        let card = homes[hour - 1][0].card;
        assert_eq!(usize::from(card.rank.value()), step + 2);
        assert_eq!(card.suit, suits[step % 4], "{hour} o'clock");
    }
}

#[test]
fn moves_match_the_written_rules() {
    for id in all() {
        for seed in 0..8 {
            let mut game = start(id, seed);
            let mut save = SaveGame::new(game.deal_id());
            for step in 0..150_usize {
                let legal = game.legal_actions();
                let expected = expected(&game, id);
                for action in &legal {
                    if let Action::Move { from, count, to } = *action {
                        assert_eq!(count, 1);
                        let found = (from.index(), to.index());
                        assert!(expected.contains(&found), "{id} {seed}: {found:?}");
                    }
                }
                for &(from, to) in &expected {
                    let action = Action::Move {
                        from: ZoneId(from as u16),
                        count: 1,
                        to: ZoneId(to as u16),
                    };
                    assert!(game.can_apply(action), "{id} {seed}: {action:?}");
                }
                if let Some(safe) = assist::safe_foundation_action(&game) {
                    assert!(game.can_apply(safe), "{id}");
                }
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
}

/// Where the order is open, Auto must not choose it for the player.
#[test]
fn auto_never_starts_a_new_rank_where_all_suits_go_alike() {
    let mut taken = 0;
    for id in ALL_ALIKE {
        for seed in 0..30 {
            let mut game = start(id, seed);
            for _ in 0..80 {
                while let Some(action) = assist::safe_foundation_action(&game) {
                    let Action::Move { to, .. } = action else {
                        panic!("{action:?}")
                    };
                    let homes = piles(&game, Foundation);
                    let longest = homes.iter().map(Vec::len).max().unwrap();
                    assert!(game.zone(to).len() < longest, "{id} {seed}");
                    game.apply(action).unwrap();
                    taken += 1;
                }
                let legal = game.legal_actions();
                let Some(&action) = legal.first() else { break };
                game.apply(action).unwrap();
            }
        }
    }
    assert!(taken > 100);
}

/// What a position is worth to the player below.
fn worth(game: &RuleGame, id: &str) -> i64 {
    let home = piles(game, Foundation).concat().len() as i64;
    let columns = piles(game, Tableau);
    let empty = columns.iter().filter(|column| column.is_empty()).count() as i64;
    let ordered = columns
        .iter()
        .flat_map(|column| column.windows(2))
        .filter(|pair| goes_on_column(id, pair[1].card, &pair[..1]))
        .count() as i64;
    12 * home + 3 * ordered + 6 * empty - 3 * piles(game, Cell).concat().len() as i64
}

/// A player that follows the most promising lines side by side.
fn wins(id: &str, seed: u64, width: usize) -> bool {
    let mut seen = HashSet::new();
    let mut lines = vec![start(id, seed)];
    for _ in 0..500 {
        let mut next = Vec::new();
        for game in &mut lines {
            for action in game.legal_actions() {
                let before = game.clone();
                game.apply(action).unwrap();
                // What the order asks for goes home at once.
                while ALL_ALIKE.contains(&id) {
                    let Some(safe) = assist::safe_foundation_action(game) else {
                        break;
                    };
                    game.apply(safe).unwrap();
                }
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
                    next.push((worth(game, id), game.clone()));
                }
                *game = before;
            }
        }
        next.sort_by_key(|&(worth, _)| std::cmp::Reverse(worth));
        next.truncate(width);
        if next.is_empty() {
            return false;
        }
        lines = next.into_iter().map(|(_, game)| game).collect();
    }
    false
}

#[test]
fn a_deal_of_each_game_can_be_won() {
    let deals = [
        ("osmosis", 12),
        ("peek", 12),
        ("open-peek", 6),
        ("bridesmaids", 1),
        ("osmium", 1),
        ("open-osmium", 0),
        ("genesis", 12),
        ("genesis-plus", 1),
        (CLOCK, 0),
    ];
    for (id, seed) in deals {
        let width = if id == "genesis" { 30 } else { 12 };
        assert!(wins(id, seed, width), "{id}");
    }
}

/// An earlier home waits for less, so the suit it gets is the player's choice.
#[test]
fn auto_leaves_the_choice_of_the_next_suit() {
    let mut choices = 0;
    for id in ["osmosis", "peek", "open-peek", "bridesmaids"] {
        for seed in 0..30 {
            let mut game = start(id, seed);
            for _ in 0..80 {
                while let Some(action) = assist::safe_foundation_action(&game) {
                    let homes = piles(&game, Foundation);
                    let empty = homes.iter().filter(|home| home.is_empty()).count();
                    let Action::Move { to, .. } = action else {
                        panic!("{action:?}")
                    };
                    assert!(!game.zone(to).is_empty() || empty == 1, "{id} {seed}");
                    game.apply(action).unwrap();
                }
                let legal = game.legal_actions();
                let opens = |action: &&Action| matches!(action, Action::Move { to, .. } if game.zone(*to).is_empty());
                choices += legal.iter().filter(opens).count();
                let Some(&action) = legal.first() else { break };
                game.apply(action).unwrap();
            }
        }
    }
    assert!(choices > 0);
}
