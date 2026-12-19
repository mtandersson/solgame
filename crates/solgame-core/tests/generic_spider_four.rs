use std::collections::{HashMap, HashSet};

use solgame_core::engine::{
    spider::{spider, spider_with_profile, SpiderProfile, SPIDER_4SUIT},
    Action, CardInstanceId, Event, Game as _, IllegalMove, RuleGame, ZoneRole,
};
use solgame_core::{Rank, Suit};

fn new(seed: u64) -> RuleGame {
    RuleGame::new(spider_with_profile(SpiderProfile::FourSuit), seed).unwrap()
}

fn assert_instances(game: &RuleGame) {
    let mut instances = HashSet::new();
    let mut faces = HashMap::new();
    for state in game.view().zones.iter().flat_map(|zone| zone.cards) {
        assert!(instances.insert(state.instance));
        assert_eq!(state.card.rank, Rank::ALL[state.instance.0 % 13]);
        assert_eq!(state.card.suit, Suit::ALL[(state.instance.0 / 13) % 4]);
        *faces.entry(state.card).or_insert(0) += 1;
    }
    assert_eq!(instances.len(), 104);
    assert_eq!(faces.len(), 52);
    assert!(faces.values().all(|&count| count == 2));
}

#[test]
fn seed_42_pins_two_physical_decks_and_the_original_deal_schedule() {
    let game = new(42);
    assert_eq!(game.spec().id.as_str(), SPIDER_4SUIT);
    assert_eq!(game.spec().shuffle_revision, 1);
    assert_instances(&game);
    let mut fixture = include_str!("fixtures/spider-four-seed-42.instances")
        .lines()
        .map(|line| {
            line.split_whitespace()
                .map(|id| id.parse::<usize>().unwrap())
                .collect::<Vec<_>>()
        });

    for (column, zone) in game
        .spec()
        .zones_of(ZoneRole::Tableau)
        .into_iter()
        .enumerate()
    {
        let pile = game.zone(zone);
        assert_eq!(pile.len(), if column < 4 { 6 } else { 5 });
        assert_eq!(
            pile.iter().map(|c| c.instance.0).collect::<Vec<_>>(),
            fixture.next().unwrap()
        );
        assert_eq!(
            pile.iter().map(|c| c.face_up).collect::<Vec<_>>(),
            (0..pile.len())
                .map(|i| i + 1 == pile.len())
                .collect::<Vec<_>>()
        );
    }
    let stock = game.zone(game.spec().first_of(ZoneRole::Stock).unwrap());
    assert_eq!(stock.len(), 50);
    assert!(stock.iter().all(|card| !card.face_up));
    assert_eq!(
        stock.iter().rev().map(|c| c.instance.0).collect::<Vec<_>>(),
        fixture.next().unwrap()
    );
    assert!(fixture.next().is_none());

    for (legacy, typed) in [
        (false, SpiderProfile::OneSuit),
        (true, SpiderProfile::TwoSuit),
    ] {
        assert_eq!(
            RuleGame::new(spider(legacy), 42).unwrap(),
            RuleGame::new(spider_with_profile(typed), 42).unwrap()
        );
    }
}

#[test]
fn seed_replay_keeps_exact_instance_placement_through_mixed_build_stock_move_and_undo() {
    let start = new(42);
    let mut game = start.clone();
    let columns = game.spec().zones_of(ZoneRole::Tableau);
    let one = game.zone(columns[1]).last().unwrap().instance;
    let base = game.zone(columns[3]).last().unwrap().instance;
    let first = Action::Move {
        from: columns[1],
        count: 1,
        to: columns[3],
    };
    assert!(game.legal_actions().contains(&first));
    let events = game.apply(first).unwrap();
    assert!(events.contains(&Event::CardFlipped {
        zone: columns[1],
        index: 4,
        face_up: true
    }));
    assert_eq!(one, CardInstanceId(70)); // two suits can build by rank
    assert_eq!(base, CardInstanceId(97));
    let mixed = &game.zone(columns[3])[5..];
    assert_eq!(
        mixed.iter().map(|card| card.instance).collect::<Vec<_>>(),
        [base, one]
    );
    assert_ne!(mixed[0].card.suit, mixed[1].card.suit);
    let blocked = Action::Move {
        from: columns[3],
        count: 2,
        to: columns[2],
    };
    let after_first = game.clone();
    assert_eq!(game.apply(blocked), Err(IllegalMove::BrokenRun));
    assert_eq!(game, after_first);

    assert!(game.legal_actions().contains(&Action::DealRow));
    game.apply(Action::DealRow).unwrap();
    let after_row = game.clone();
    let tops: Vec<_> = columns
        .iter()
        .map(|&zone| game.zone(zone).last().unwrap().instance.0)
        .collect();
    assert_eq!(tops, [92, 25, 1, 14, 12, 58, 103, 15, 22, 46]);
    let second = Action::Move {
        from: columns[3],
        count: 1,
        to: columns[7],
    };
    assert!(game.legal_actions().contains(&second));
    game.apply(second).unwrap();
    assert_eq!(
        game.zone(columns[7]).last().unwrap().instance,
        CardInstanceId(14)
    );
    let twin = game
        .view()
        .zones
        .iter()
        .flat_map(|zone| zone.cards)
        .find(|card| card.instance == CardInstanceId(66))
        .copied()
        .unwrap();
    let moved = game.zone(columns[7]).last().unwrap();
    assert_eq!(moved.card, twin.card);
    assert_ne!(moved.instance, twin.instance);
    assert_instances(&game);

    assert!(game.undo());
    assert_eq!(game, after_row);
    assert!(game.undo());
    assert_eq!(game, after_first);
    assert!(game.undo());
    assert_eq!(game, start);
}
