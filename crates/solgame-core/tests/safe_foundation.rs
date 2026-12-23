//! Safe single foundation moves, checked against the whole catalog.
use solgame_core::engine::{
    assist::safe_foundation_action, registry, Action, Event, Game as _, RuleGame, ZoneRole,
};

/// Small deterministic generator; the test needs variety, not quality.
struct Lines(u64);
impl Lines {
    fn pick(&mut self, len: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) as usize % len
    }
}

/// Legal actions, with cards coming back from the homes left out.
fn forward(game: &RuleGame) -> Vec<Action> {
    let home = |zone: solgame_core::engine::ZoneId| {
        game.spec().zones[zone.index()].role == ZoneRole::Foundation
    };
    let mut actions = game.legal_actions();
    actions.retain(|a| !matches!(*a, Action::Move { from, .. } if home(from)));
    actions
}

/// Prefer moves that reach deep positions: homes first, most of the time.
fn step(game: &mut RuleGame, lines: &mut Lines) -> Option<Vec<Event>> {
    let actions = forward(game);
    if actions.is_empty() {
        return None;
    }
    let homes: Vec<_> = actions
        .iter()
        .copied()
        .filter(|a| {
            matches!(*a, Action::Move { to, .. }
                if game.spec().zones[to.index()].role == ZoneRole::Foundation)
        })
        .collect();
    let action = if !homes.is_empty() && lines.pick(4) > 0 {
        homes[lines.pick(homes.len())]
    } else {
        actions[lines.pick(actions.len())]
    };
    Some(game.apply(action).unwrap())
}

#[test]
fn a_safe_card_is_never_wanted_as_a_support_in_any_game() {
    let mut covered = Vec::new();
    let mut never = Vec::new();
    for entry in registry::entries() {
        let mut found = 0;
        for seed in 0..2 {
            let mut game = entry.start(seed).unwrap();
            let mut lines = Lines(seed + 1);
            for _ in 0..120 {
                if let Some(action) = safe_foundation_action(&game) {
                    found += 1;
                    let Action::Move { from, count: 1, to } = action else {
                        panic!("{action:?}")
                    };
                    let card = game.zone(from).last().unwrap().card;
                    let mut taken = game.clone();
                    taken.apply(action).unwrap();
                    assert_eq!(taken.zone(to).last().unwrap().card, card);
                    // Leave the card where it is and play on: nothing may land on it.
                    if found % 5 == 1 {
                        let mut left = game.clone();
                        let mut other = Lines(found);
                        for _ in 0..25 {
                            let tops: Vec<_> = (0..left.spec().zones.len())
                                .map(|z| {
                                    left.zone(solgame_core::engine::ZoneId(z as u16))
                                        .last()
                                        .copied()
                                })
                                .collect();
                            let Some(events) = step(&mut left, &mut other) else {
                                break;
                            };
                            for event in events {
                                let Event::CardsMoved { to, .. } = event else {
                                    continue;
                                };
                                let role = left.spec().zones[to.index()].role;
                                assert!(
                                    !matches!(role, ZoneRole::Tableau | ZoneRole::Reserve)
                                        || tops[to.index()].is_none_or(|t| t.card != card)
                                        || left.spec().deal_row.is_some(),
                                    "{}: {card:?} was still useful",
                                    entry.id().as_str()
                                );
                            }
                        }
                    }
                }
                if step(&mut game, &mut lines).is_none() {
                    break;
                }
            }
        }
        if found > 0 {
            covered.push(entry.id().as_str());
        } else {
            never.push(entry.id().as_str());
        }
    }
    println!("safe moves in {}: {covered:?}", covered.len());
    println!("none in {}: {never:?}", never.len());
}

/// Every position on random lines where the rule found a safe card.
fn safe_positions(id: &str, mut check: impl FnMut(&RuleGame, Action)) -> usize {
    let entry = registry::entries()
        .iter()
        .find(|entry| entry.id().as_str() == id)
        .unwrap();
    let mut found = 0;
    for seed in 0..20 {
        let mut game = entry.start(seed).unwrap();
        let mut lines = Lines(seed + 1);
        for _ in 0..150 {
            if let Some(action) = safe_foundation_action(&game) {
                found += 1;
                check(&game, action);
            }
            if step(&mut game, &mut lines).is_none() {
                break;
            }
        }
    }
    found
}

#[test]
fn silk_road_sends_every_exposed_ace_home() {
    let entry = registry::entries()
        .iter()
        .find(|entry| entry.id().as_str() == "silk-road")
        .unwrap();
    let mut aces = 0;
    for seed in 0..40 {
        let mut game = entry.start(seed).unwrap();
        while let Some(action) = safe_foundation_action(&game) {
            aces += 1;
            game.apply(action).unwrap();
        }
        let spec = game.spec();
        assert!(spec
            .zones_of(ZoneRole::Tableau)
            .into_iter()
            .filter_map(|zone| game.zone(zone).last())
            .all(|top| top.card.rank != solgame_core::Rank::Ace));
    }
    assert!(aces > 20, "{aces}");
}

#[test]
fn no_card_leaves_while_a_gap_blocks_the_next_row() {
    let found = safe_positions("sunrise-ridge", |game, _| {
        let spec = game.spec();
        let empty = |role| {
            spec.zones_of(role)
                .into_iter()
                .any(|zone| game.zone(zone).is_empty())
        };
        assert!(empty(ZoneRole::Stock) || !empty(ZoneRole::Tableau));
    });
    assert!(found > 0);
}

#[test]
fn a_column_is_not_emptied_while_the_stock_would_refill_it_through_the_waste() {
    let found = safe_positions("royal-fountain", |game, action| {
        let Action::Move { from, .. } = action else {
            panic!("{action:?}")
        };
        let spec = game.spec();
        let stock = spec.first_of(ZoneRole::Stock).unwrap();
        assert!(
            spec.zones[from.index()].role != ZoneRole::Tableau
                || game.zone(from).len() > 1
                || game.zone(stock).is_empty()
        );
    });
    assert!(found > 0);
}

#[test]
fn safe_cards_go_home_at_once_in_games_that_redeal_the_piles() {
    // The opening of this deal has the two and three of diamonds in reach.
    let mut game = registry::lookup_str("cruel")
        .unwrap()
        .start(1_798_008_634)
        .unwrap();
    let mut sent = Vec::new();
    while let Some(action) = safe_foundation_action(&game) {
        let Action::Move { from, .. } = action else {
            panic!("{action:?}")
        };
        sent.push(game.zone(from).last().unwrap().card);
        game.apply(action).unwrap();
    }
    let diamonds = [solgame_core::Rank::Two, solgame_core::Rank::Three].map(|rank| {
        let suit = solgame_core::Suit::Diamonds;
        solgame_core::Card { suit, rank }
    });
    assert!(sent.starts_with(&diamonds), "{sent:?}");
    for id in [
        "trefoil",
        "la-belle-lucie",
        "super-flower-garden",
        "three-shuffles-and-a-draw",
    ] {
        let mut early = 0;
        safe_positions(id, |game, _| early += u32::from(game.redeals_used() == 0));
        assert!(early > 0, "{id}");
    }
}
