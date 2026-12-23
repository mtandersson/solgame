//! Crescent and Crescent Four, checked against rules written out here rather
//! than against the specs.

use solgame_core::engine::{
    registry, save::SaveGame, Action, CardState, Game as _, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::{Card, Rank, Suit};
use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use ZoneRole::{Foundation, Stock, Tableau};

const GAMES: [(&str, u8); 2] = [("crescent", 3), ("crescent-four", 4)];

fn start(id: &str, seed: u64) -> RuleGame {
    registry::lookup_str(id).unwrap().start(seed).unwrap()
}

fn piles(game: &RuleGame, role: ZoneRole) -> Vec<Vec<CardState>> {
    let zones = game.spec().zones_of(role);
    zones.iter().map(|&z| game.zone(z).to_vec()).collect()
}

/// Neighbours in rank and suit; King and Ace are neighbours too.
fn builds(upper: Card, lower: Card) -> bool {
    let apart = upper.rank.value().abs_diff(lower.rank.value());
    upper.suit == lower.suit && matches!(apart, 1 | 12)
}

/// Whether `card` goes on foundation `home`: four go up from Ace, four down from King.
fn goes_home(card: Card, home: usize, pile: &[CardState]) -> bool {
    let up = home < 4;
    match pile.last() {
        None => card.rank == if up { Rank::Ace } else { Rank::King },
        Some(top) => {
            let (upper, lower) = (card.rank.value(), top.card.rank.value());
            card.suit == top.card.suit
                && if up {
                    upper == lower + 1
                } else {
                    upper + 1 == lower
                }
        }
    }
}

#[test]
fn every_suit_starts_with_an_ace_and_a_king_at_home() {
    for (id, _) in GAMES {
        for seed in 0..20 {
            let game = start(id, seed);
            let homes = piles(&game, Foundation);
            assert_eq!(homes.len(), 8);
            for (i, home) in homes.iter().enumerate() {
                let rank = if i < 4 { Rank::Ace } else { Rank::King };
                assert_eq!(home.len(), 1);
                assert_eq!(home[0].card.rank, rank);
                assert_eq!(home[0].card.suit, Suit::ALL[i % 4]);
            }
            let columns = piles(&game, Tableau);
            assert_eq!(columns.len(), 16);
            assert!(columns
                .iter()
                .all(|column| column.len() == 6 && column.iter().all(|card| card.face_up)));
        }
    }
}

#[test]
fn moves_match_the_written_rules() {
    let mut passed_over = 0;
    for (id, turns) in GAMES {
        for seed in 0..12 {
            let mut game = start(id, seed);
            let mut save = SaveGame::new(game.deal_id());
            for step in 0..160_usize {
                let columns = game.spec().zones_of(Tableau);
                let homes = game.spec().zones_of(Foundation);
                let mut expected = HashSet::new();
                for &from in columns.iter().chain(&homes) {
                    let Some(card) = game.zone(from).last().map(|top| top.card) else {
                        continue;
                    };
                    for (home, &to) in homes.iter().enumerate() {
                        if from != to && goes_home(card, home, game.zone(to)) {
                            expected.insert((from.index(), to.index()));
                        }
                    }
                    for &to in columns.iter().filter(|_| columns.contains(&from)) {
                        let onto = game.zone(to).last();
                        if from != to && onto.is_some_and(|top| builds(card, top.card)) {
                            expected.insert((from.index(), to.index()));
                        }
                    }
                }
                let legal = game.legal_actions();
                let moves: HashSet<_> = legal
                    .iter()
                    .filter_map(|&action| match action {
                        Action::Move { from, count, to } => {
                            assert_eq!(count, 1, "{id}");
                            Some((from.index(), to.index()))
                        }
                        Action::Redeal => None,
                        other => panic!("{id}: {other:?}"),
                    })
                    .collect();
                assert_eq!(moves, expected, "{id} {seed}");
                passed_over += moves
                    .iter()
                    .filter(|(from, _)| homes.contains(&ZoneId(*from as u16)))
                    .count();
                let can_turn = game.redeals_used() < turns
                    && columns.iter().any(|&column| game.zone(column).len() > 1);
                assert_eq!(legal.contains(&Action::Redeal), can_turn, "{id}");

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
            let replayed = saved.replay().unwrap();
            assert_eq!(replayed.view(), game.view(), "{id}");
            assert_eq!(replayed.redeals_used(), game.redeals_used(), "{id}");
        }
    }
    assert!(passed_over > 0);
}

#[test]
fn a_turn_brings_every_bottom_card_to_the_top_and_nothing_else() {
    for (id, turns) in GAMES {
        let mut game = start(id, 3);
        for turn in 0..turns {
            // Unequal columns, so that no column can take another one's card.
            let play = game
                .legal_actions()
                .into_iter()
                .find(|action| matches!(action, Action::Move { .. }));
            if let Some(play) = play {
                game.apply(play).unwrap();
            }
            let (columns, homes) = (piles(&game, Tableau), piles(&game, Foundation));
            assert_eq!(game.redeals_used(), turn);
            game.apply(Action::Redeal).unwrap();
            for (before, after) in columns.iter().zip(piles(&game, Tableau)) {
                assert_eq!(after.last(), before.first());
                assert_eq!(after[..after.len() - 1], before[1..]);
            }
            assert_eq!(piles(&game, Foundation), homes);
            assert_eq!(piles(&game, Stock), [vec![]]);
        }
        assert!(!game.can_apply(Action::Redeal), "{id}");
        assert!(game.undo());
        assert!(game.can_apply(Action::Redeal), "{id}");
    }
}

/// What a position is worth to the player below.
fn worth(game: &RuleGame) -> i64 {
    let homes = piles(game, Foundation);
    let cards: usize = homes.iter().map(Vec::len).sum();
    let ordered = piles(game, Tableau)
        .iter()
        .flat_map(|column| column.windows(2))
        .filter(|pair| builds(pair[1].card, pair[0].card))
        .count();
    12 * cards as i64 + 10 * ordered as i64 - 25 * i64::from(game.redeals_used())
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

/// A deal that the player above wins while it follows few lines.
#[test]
fn both_games_can_be_won() {
    for (id, _) in GAMES {
        assert!(wins(id, 3, 40), "{id}");
    }
}
