//! Games with decks of 32 cards, where the Seven follows the Ace. Checked against
//! rules written out here rather than against the specs.

use solgame_core::engine::{
    assist::safe_foundation_action, registry, save::SaveGame, Action, CardState, Game as _,
    RuleGame, ZoneId, ZoneRole,
};
use solgame_core::{Card, Rank, Suit};
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use ZoneRole::{Foundation, Stock, Tableau, Waste};

const GAMES: [(&str, usize); 3] = [("the-wish", 1), ("strata", 2), ("junction", 4)];
/// The whole deck, from the lowest card up.
const ORDER: [Rank; 8] = [
    Rank::Ace,
    Rank::Seven,
    Rank::Eight,
    Rank::Nine,
    Rank::Ten,
    Rank::Jack,
    Rank::Queen,
    Rank::King,
];

fn start(id: &str, seed: u64) -> RuleGame {
    registry::lookup_str(id).unwrap().start(seed).unwrap()
}

fn piles(game: &RuleGame, role: ZoneRole) -> Vec<Vec<CardState>> {
    let zones = game.spec().zones_of(role);
    zones.iter().map(|&z| game.zone(z).to_vec()).collect()
}

fn height(card: Card) -> usize {
    ORDER.iter().position(|&rank| rank == card.rank).unwrap()
}

fn red(card: Card) -> bool {
    matches!(card.suit, Suit::Hearts | Suit::Diamonds)
}

/// Down by one in alternating colours, an Ace on a Seven.
fn builds(upper: Card, lower: Card) -> bool {
    height(upper) + 1 == height(lower) && red(upper) != red(lower)
}

fn goes_home(card: Card, pile: &[CardState]) -> bool {
    match pile.last() {
        None => card.rank == Rank::Ace,
        Some(top) => card.suit == top.card.suit && height(card) == height(top.card) + 1,
    }
}

#[test]
fn the_decks_have_no_twos_to_sixes() {
    for (id, decks) in GAMES {
        for seed in 0..10 {
            let game = start(id, seed);
            let mut copies = HashMap::new();
            for zone in 0..game.spec().zones.len() {
                for state in game.zone(ZoneId(zone as u16)) {
                    *copies.entry(state.card).or_insert(0) += 1;
                }
            }
            assert_eq!(copies.len(), 32, "{id}");
            assert!(copies.keys().all(|card| ORDER.contains(&card.rank)));
            assert!(copies.values().all(|&count| count == decks), "{id}");
            let heights: Vec<_> = piles(&game, Tableau).iter().map(Vec::len).collect();
            let (wanted, stock) = match id {
                "the-wish" => (vec![4; 8], 0),
                "strata" => (vec![8; 8], 0),
                _ => (vec![1; 7], 121),
            };
            assert_eq!(heights, wanted, "{id}");
            assert_eq!(piles(&game, Stock).concat().len(), stock, "{id}");
            assert!(piles(&game, Tableau).concat().iter().all(|c| c.face_up));
        }
    }
}

/// Moves of one card, as (from, to).
fn expected(game: &RuleGame) -> HashSet<(usize, usize)> {
    let mut moves = HashSet::new();
    let columns = game.spec().zones_of(Tableau);
    let sources = columns.iter().copied().chain(game.spec().zones_of(Waste));
    for from in sources {
        let Some(card) = game.zone(from).last().map(|top| top.card) else {
            continue;
        };
        for to in game.spec().zones_of(Foundation) {
            if goes_home(card, game.zone(to)) {
                moves.insert((from.index(), to.index()));
            }
        }
        for &to in &columns {
            let onto = game.zone(to).last();
            if to != from && onto.is_none_or(|top| builds(card, top.card)) {
                moves.insert((from.index(), to.index()));
            }
        }
    }
    moves
}

/// A run moves only when every card but one finds an empty column on the way.
fn run_is_possible(game: &RuleGame, from: ZoneId, to: ZoneId, count: usize) -> bool {
    let pile = game.zone(from);
    let run = &pile[pile.len() - count..];
    let free = game.spec().zones_of(Tableau);
    let free = free
        .iter()
        .filter(|&&zone| zone != to && game.zone(zone).is_empty())
        .count();
    run.windows(2)
        .all(|pair| builds(pair[1].card, pair[0].card))
        && count <= free + 1
        && game
            .zone(to)
            .last()
            .is_none_or(|top| builds(run[0].card, top.card))
}

#[test]
fn building_games_follow_the_written_rules() {
    let (mut runs, mut sevens, mut aces) = (0, 0, 0);
    for id in ["strata", "junction"] {
        for seed in 0..12 {
            let mut game = start(id, seed);
            let mut save = SaveGame::new(game.deal_id());
            for step in 0..200_usize {
                let legal = game.legal_actions();
                let mut moves = HashSet::new();
                for &action in &legal {
                    match action {
                        Action::Move { from, count: 1, to } => {
                            moves.insert((from.index(), to.index()));
                            let card = game.zone(from).last().unwrap().card.rank;
                            let home = game.spec().zones_of(Foundation).contains(&to);
                            sevens += usize::from(card == Rank::Seven && home);
                            let onto = game.zone(to).last().map(|top| top.card.rank);
                            aces += usize::from((card, onto) == (Rank::Ace, Some(Rank::Seven)));
                        }
                        Action::Draw => assert_eq!(id, "junction"),
                        Action::Redeal => assert_eq!(id, "strata"),
                        other => panic!("{id}: {other:?}"),
                    }
                }
                assert_eq!(moves, expected(&game), "{id} {seed}");
                let columns = game.spec().zones_of(Tableau);
                for &from in &columns {
                    for &to in columns.iter().filter(|&&to| to != from) {
                        for count in 2..=game.zone(from).len() {
                            let run = Action::CompoundMove {
                                from,
                                count: count as u8,
                                to,
                            };
                            let possible = run_is_possible(&game, from, to, count);
                            assert_eq!(game.can_apply(run), possible, "{id} {seed} {count}");
                            runs += usize::from(possible);
                        }
                    }
                }
                let stock = !piles(&game, Stock).concat().is_empty();
                assert_eq!(legal.contains(&Action::Draw), stock, "{id}");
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
    assert!(runs > 0 && sevens > 0 && aces > 0, "{runs} {sevens} {aces}");
}

#[test]
fn strata_deals_the_same_cards_again_from_the_right() {
    for seed in 0..10 {
        let mut game = start("strata", seed);
        for turn in 0..2 {
            for step in 0..15 {
                let legal = game.legal_actions();
                let moves: Vec<_> = legal
                    .into_iter()
                    .filter(|action| matches!(action, Action::Move { .. }))
                    .collect();
                if let Some(&action) = moves.get(step * 5 % moves.len().max(1)) {
                    game.apply(action).unwrap();
                }
            }
            let picked: Vec<_> = piles(&game, Tableau).into_iter().rev().flatten().collect();
            let homes = piles(&game, Foundation);
            assert_eq!(game.redeals_used(), turn);
            game.apply(Action::Redeal).unwrap();
            let columns = piles(&game, Tableau);
            for (place, card) in picked.iter().enumerate() {
                assert_eq!(columns[place % 8][place / 8].card, card.card);
            }
            assert_eq!(columns.concat().len(), picked.len());
            assert_eq!(piles(&game, Foundation), homes);
        }
        assert!(!game.can_apply(Action::Redeal));
    }
}

#[test]
fn the_wish_pairs_the_tops_of_two_columns() {
    let mut won = 0;
    for seed in 0..40 {
        let mut game = start("the-wish", seed);
        loop {
            let columns = game.spec().zones_of(Tableau);
            let tops: Vec<_> = columns
                .iter()
                .filter_map(|&zone| Some((zone, game.zone(zone).last()?.card.rank)))
                .collect();
            let mut pairs = 0;
            for (i, a) in tops.iter().enumerate() {
                pairs += tops[i + 1..].iter().filter(|b| b.1 == a.1).count();
            }
            let legal = game.legal_actions();
            assert_eq!(legal.len(), pairs);
            let Some(&action) = legal.first() else { break };
            let before = piles(&game, Tableau).concat().len();
            game.apply(action).unwrap();
            assert_eq!(piles(&game, Tableau).concat().len(), before - 2);
        }
        let empty = piles(&game, Tableau).concat().is_empty();
        assert_eq!(game.is_won(), empty);
        won += usize::from(empty);
    }
    assert!(won > 0);
}

/// Auto treats the Seven as the second card of a suit, as the Two is elsewhere.
#[test]
fn auto_sends_aces_and_sevens_home() {
    let mut sent = HashSet::new();
    for id in ["strata", "junction"] {
        for seed in 0..20 {
            let mut game = start(id, seed);
            for step in 0..100_usize {
                while let Some(action) = safe_foundation_action(&game) {
                    let Action::Move { from, .. } = action else {
                        panic!("{action:?}")
                    };
                    sent.insert((id, height(game.zone(from).last().unwrap().card)));
                    game.apply(action).unwrap();
                }
                let legal = game.legal_actions();
                let homes = game.spec().zones_of(Foundation);
                assert!(
                    !legal.iter().any(|action| matches!(*action,
                        Action::Move { to, .. }
                            if homes.contains(&to) && game.zone(to).len() < 2)),
                    "{id} {seed}"
                );
                let Some(&action) = legal.get(step * 7 % legal.len().max(1)) else {
                    break;
                };
                game.apply(action).unwrap();
            }
        }
        assert!((0..2).all(|place| sent.contains(&(id, place))), "{sent:?}");
    }
    // An Eight goes once every Seven that could lie on it can go home itself.
    assert!(sent.contains(&("strata", 2)), "{sent:?}");
}

/// What a position is worth to the player below.
fn worth(game: &RuleGame) -> i64 {
    let columns = piles(game, Tableau);
    let ordered = columns
        .iter()
        .flat_map(|column| column.windows(2))
        .filter(|pair| builds(pair[1].card, pair[0].card))
        .count();
    let empty = columns.iter().filter(|column| column.is_empty()).count();
    // Cards that keep a lower card from going home.
    let covering = columns
        .iter()
        .flat_map(|column| {
            (1..column.len()).filter(|&i| {
                let lowest = column[..i].iter().map(|state| height(state.card)).min();
                lowest < Some(height(column[i].card))
            })
        })
        .count();
    let home = piles(game, Foundation).concat().len();
    let waste = piles(game, Waste).concat().len();
    12 * home as i64 + 6 * ordered as i64 + 8 * empty as i64
        - 5 * covering as i64
        - 7 * waste as i64
        - 10 * i64::from(game.redeals_used())
}

/// A player that follows the most promising lines side by side.
fn wins(id: &str, seed: u64, width: usize) -> bool {
    let mut seen = HashSet::new();
    let mut lines = vec![start(id, seed)];
    for _ in 0..500 {
        let mut next = Vec::new();
        for (line, game) in lines.iter_mut().enumerate() {
            for action in game.legal_actions() {
                game.apply(action).unwrap();
                if game.is_won() {
                    return true;
                }
                let mut hash = std::hash::DefaultHasher::new();
                game.redeals_used().hash(&mut hash);
                for zone in 0..game.spec().zones.len() {
                    for state in game.zone(ZoneId(zone as u16)) {
                        (zone, state.card).hash(&mut hash);
                    }
                }
                if seen.insert(hash.finish()) {
                    next.push((worth(game), line, action));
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
fn the_building_games_can_be_won() {
    for (id, seed) in [("strata", 2), ("junction", 0)] {
        assert!(wins(id, seed, 40), "{id}");
    }
}
