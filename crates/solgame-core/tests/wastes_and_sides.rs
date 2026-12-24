//! Apophis, Anubis, Demons and Thieves and Carousel, checked against rules
//! written out here rather than against the specs.

use solgame_core::engine::{
    assist::{safe_foundation_action, safe_single_removal},
    registry,
    save::SaveGame,
    Action, Game as _, IllegalMove, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::{Card, Rank};
use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use ZoneRole::{Discard, Foundation, Pyramid, Reserve, Stock, Tableau, Waste};

const PYRAMIDS: [(&str, usize, usize); 2] = [("apophis", 28, 24), ("anubis", 45, 59)];

fn start(id: &str, seed: u64) -> RuleGame {
    registry::lookup_str(id).unwrap().start(seed).unwrap()
}

fn faces(game: &RuleGame, role: ZoneRole) -> Vec<Vec<Card>> {
    let zones = game.spec().zones_of(role).into_iter();
    zones
        .map(|zone| game.zone(zone).iter().map(|state| state.card).collect())
        .collect()
}

fn held(game: &RuleGame, role: ZoneRole) -> usize {
    faces(game, role).iter().map(Vec::len).sum()
}

fn heights(game: &RuleGame, role: ZoneRole) -> Vec<usize> {
    faces(game, role).iter().map(Vec::len).collect()
}

#[test]
fn three_wastes_take_a_card_each_and_turn_over_twice() {
    for (id, pyramid, stock) in PYRAMIDS {
        let mut game = start(id, 3);
        assert_eq!((held(&game, Pyramid), held(&game, Stock)), (pyramid, stock));
        for pass in 0..3 {
            let mut left = faces(&game, Stock).concat();
            let mut expected = vec![Vec::new(); 3];
            while !left.is_empty() {
                for waste in &mut expected {
                    waste.extend(left.pop());
                }
                game.apply(Action::DealRow).unwrap();
                assert_eq!(faces(&game, Waste), expected, "{id}");
                assert_eq!(faces(&game, Stock).concat(), left, "{id}");
            }
            assert_eq!(game.redeals_used(), pass);
            if pass == 2 {
                break;
            }
            let before = game.clone();
            game.apply(Action::DealRow).unwrap();
            assert_eq!(held(&game, Waste), 0);
            // The first card dealt to the first waste comes first again.
            let mut again = faces(&game, Stock).concat();
            again.reverse();
            assert_eq!(again, expected.concat(), "{id}");
            assert!(game.undo());
            assert_eq!(game.view(), before.view());
            game.apply(Action::DealRow).unwrap();
        }
        assert_eq!(game.check(Action::DealRow), Err(IllegalMove::Empty));
    }
}

#[test]
fn wastes_pair_with_each_other_and_the_pyramid() {
    for (id, ..) in PYRAMIDS {
        let mut pairs = 0;
        for seed in 0..10 {
            let mut game = start(id, seed);
            for _ in 0..8 {
                game.apply(Action::DealRow).unwrap();
                let open = |zone: ZoneId| {
                    let spec = &game.spec().zones[zone.index()];
                    let free = spec
                        .blocked_by
                        .iter()
                        .all(|&over| game.zone(over).is_empty());
                    matches!(spec.role, Pyramid | Waste) && free
                };
                let zones: Vec<_> = (0..game.spec().zones.len() as u16).map(ZoneId).collect();
                for &a in &zones {
                    for &b in zones.iter().filter(|&&b| b > a) {
                        let fits = match (game.zone(a).last(), game.zone(b).last()) {
                            (Some(x), Some(y)) if open(a) && open(b) => {
                                x.card.rank.value() + y.card.rank.value() == 13
                            }
                            _ => false,
                        };
                        assert_eq!(game.can_apply(Action::Pair(a, b)), fits, "{id}");
                        pairs += usize::from(fits);
                    }
                }
            }
        }
        assert!(pairs > 0);
    }
}

fn demons(upper: Card, lower: Card, left: bool) -> bool {
    let next = upper.rank.value() % 13 + 1 == lower.rank.value();
    next && if left {
        upper.suit.is_red() != lower.suit.is_red()
    } else {
        upper.suit == lower.suit
    }
}

/// Whether `count` cards may go from one pile to the other, by the written rules.
fn demons_allow(game: &RuleGame, from: ZoneId, count: usize, to: ZoneId) -> bool {
    let columns = game.spec().zones_of(Tableau);
    let left = |zone| columns.iter().position(|&c| c == zone).map(|at| at < 4);
    let source = game.zone(from);
    let run = &source[source.len() - count..];
    let role = |zone: ZoneId| game.spec().zones[zone.index()].role;
    let together = match left(from) {
        Some(left) => run.windows(2).all(|p| demons(p[1].card, p[0].card, left)),
        None => count == 1 && matches!(role(from), Waste | Reserve),
    };
    let first = run[0].card;
    let fits = match (role(to), game.zone(to).last()) {
        (Tableau, None) => true,
        (Tableau, Some(top)) => demons(first, top.card, left(to).unwrap()),
        (Foundation, None) => {
            let base = faces(game, Foundation)[0][0].rank;
            count == 1 && first.rank == base
        }
        (Foundation, Some(top)) => {
            let next = top.card.rank.value() % 13 + 1 == first.rank.value();
            count == 1 && next && top.card.suit == first.suit && game.zone(to).len() < 13
        }
        _ => false,
    };
    together && fits
}

fn carousel_allows(game: &RuleGame, from: ZoneId, count: usize, to: ZoneId) -> bool {
    let role = |zone: ZoneId| game.spec().zones[zone.index()].role;
    let Some(card) = game.zone(from).last().map(|state| state.card) else {
        return false;
    };
    let rank = card.rank.value();
    let homes = game.spec().zones_of(Foundation);
    let fits = match (role(to), game.zone(to).last().map(|state| state.card)) {
        (Tableau, None) => true,
        (Tableau, Some(top)) => rank + 1 == top.rank.value() && card.suit == top.suit,
        (Foundation, top) => {
            let at = homes.iter().position(|&home| home == to).unwrap();
            let suit = game.spec().zones[to.index()].fixed_suit;
            match (at, top) {
                (0, None) => card.rank == Rank::Ace,
                (0, Some(top)) => card.rank == Rank::Ace && top.suit.is_red() != card.suit.is_red(),
                (at, None) => rank == if at < 9 { 2 } else { 3 } && suit == Some(card.suit),
                (_, Some(top)) => rank == top.rank.value() + 2 && top.suit == card.suit,
            }
        }
        _ => false,
    };
    count == 1 && matches!(role(from), Waste | Tableau) && fits
}

#[test]
fn moves_match_the_written_rules() {
    type Allows = fn(&RuleGame, ZoneId, usize, ZoneId) -> bool;
    let games: [(&str, Allows); 2] = [
        ("demons-and-thieves", demons_allow),
        ("carousel", carousel_allows),
    ];
    for (id, allows) in games {
        for seed in 0..8 {
            let mut game = start(id, seed);
            let mut save = SaveGame::new(game.deal_id());
            for turn in 0..250_usize {
                let zones: Vec<_> = (0..game.spec().zones.len() as u16).map(ZoneId).collect();
                for &from in &zones {
                    let open = game.zone(from).iter().rev().take_while(|card| card.face_up);
                    for count in 1..=open.count() {
                        for &to in zones.iter().filter(|&&to| to != from) {
                            let action = Action::Move {
                                from,
                                count: count as u8,
                                to,
                            };
                            assert_eq!(
                                game.can_apply(action),
                                allows(&game, from, count, to),
                                "{id}: {action:?}"
                            );
                        }
                    }
                }
                let legal = game.legal_actions();
                if legal.is_empty() {
                    break;
                }
                let action = legal[(turn * 7 + seed as usize) % legal.len()];
                let before = game.clone();
                game.apply(action).unwrap();
                save.actions.push(action);
                if let (Action::Move { from, .. }, "carousel") = (action, id) {
                    check_refill(&before, &game, from);
                }
            }
            let saved = SaveGame::decode(&save.encode().unwrap()).unwrap();
            assert_eq!(saved.replay().unwrap().view(), game.view(), "{id}");
        }
    }
}

/// An emptied column takes four cards from the waste, or else from the stock.
fn check_refill(before: &RuleGame, after: &RuleGame, from: ZoneId) {
    if before.spec().zones[from.index()].role != Tableau || before.zone(from).len() != 1 {
        return;
    }
    let waste = faces(before, Waste).concat();
    let source = if waste.is_empty() {
        faces(before, Stock).concat()
    } else {
        waste
    };
    let expected: Vec<_> = source.into_iter().rev().take(4).collect();
    let column: Vec<_> = after.zone(from).iter().map(|state| state.card).collect();
    assert_eq!(column, expected);
}

#[test]
fn openings_match_the_written_rules() {
    for seed in 0..20 {
        let game = start("demons-and-thieves", seed);
        assert_eq!(heights(&game, Tableau), [1, 1, 1, 1, 8, 8, 8, 8, 8]);
        assert_eq!(heights(&game, Reserve), [13]);
        assert_eq!((held(&game, Foundation), held(&game, Stock)), (1, 46));
        let game = start("carousel", seed);
        assert_eq!(heights(&game, Tableau), [4; 8]);
        assert_eq!((held(&game, Foundation), held(&game, Stock)), (0, 64));
        let cards = [faces(&game, Tableau), faces(&game, Stock)].concat();
        assert!(cards.concat().iter().all(|card| card.rank != Rank::King));
    }
}

/// What a position is worth to the player below.
fn worth(game: &RuleGame) -> i64 {
    let columns = game.spec().zones_of(Tableau);
    let demons_game = game.spec().id.as_str() == "demons-and-thieves";
    let ordered: i64 = columns
        .iter()
        .enumerate()
        .map(|(at, &column)| {
            let pairs = game.zone(column).windows(2);
            let good = pairs.filter(|p| demons(p[1].card, p[0].card, demons_game && at < 4));
            3 * good.count() as i64 - game.zone(column).len() as i64
        })
        .sum();
    12 * (held(game, Foundation) + held(game, Discard)) as i64 + ordered
        - 8 * held(game, Pyramid) as i64
        - 6 * held(game, Reserve) as i64
        - 2 * held(game, Waste) as i64
        - 3 * held(game, Stock) as i64
        - 60 * i64::from(game.redeals_used())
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
                for role in [Tableau, Pyramid, Waste, Reserve, Foundation] {
                    for pile in faces(game, role) {
                        for card in pile {
                            (card.rank.value(), card.suit as u8).hash(&mut hash);
                        }
                        0_u8.hash(&mut hash);
                    }
                }
                if seen.insert(hash.finish()) {
                    next.push((worth(game), line, action));
                }
                game.undo();
            }
        }
        if next.is_empty() {
            return false;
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
fn every_game_can_be_won() {
    for id in ["apophis", "anubis", "demons-and-thieves", "carousel"] {
        let won = (0..12).find(|&seed| wins(id, seed, 40));
        println!("{id}: {won:?}");
        assert!(won.is_some(), "{id}");
    }
}

/// Auto must not decide which waste the later cards come to.
#[test]
fn auto_leaves_kings_on_the_wastes_until_the_last_pass() {
    for (id, ..) in PYRAMIDS {
        let (mut stayed, mut left) = (0, 0);
        for seed in 0..20 {
            let mut game = start(id, seed);
            while game.can_apply(Action::DealRow) {
                game.apply(Action::DealRow).unwrap();
                let role = |zone: ZoneId| game.spec().zones[zone.index()].role;
                let on_waste =
                    |action: &Action| matches!(*action, Action::Remove(z) if role(z) == Waste);
                if !game.legal_actions().iter().any(on_waste) {
                    continue;
                }
                let chosen = safe_single_removal(&game).filter(on_waste);
                if game.redeals_used() < 2 {
                    assert_eq!(chosen, None, "{id}");
                    stayed += 1;
                } else {
                    left += usize::from(chosen.is_some());
                }
            }
        }
        assert!(stayed > 0 && left > 0, "{id}");
    }
}

/// Auto must not empty a column when the waste cannot fill it.
#[test]
fn auto_waits_for_a_full_refill() {
    let (mut waited, mut went) = (0, 0);
    for seed in 0..200 {
        let mut game = start("carousel", seed);
        for turn in 0..120_usize {
            if let Some(action @ Action::Move { from, .. }) = safe_foundation_action(&game) {
                if game.zone(from).len() == 1 && game.spec().zones[from.index()].role == Tableau {
                    assert!(!(1..4).contains(&held(&game, Waste)), "{seed}: {action:?}");
                    went += 1;
                }
            }
            let legal = game.legal_actions();
            let lone_two = legal.iter().any(|action| {
                matches!(*action, Action::Move { from, to, .. }
                    if game.spec().zones[to.index()].role == Foundation
                        && game.spec().zones[from.index()].role == Tableau
                        && game.zone(from).len() == 1)
            });
            waited += usize::from(lone_two && (1..4).contains(&held(&game, Waste)));
            if legal.is_empty() {
                break;
            }
            game.apply(legal[(turn * 5 + seed as usize) % legal.len()])
                .unwrap();
        }
    }
    assert!(waited > 0 && went > 0, "{waited} {went}");
}
