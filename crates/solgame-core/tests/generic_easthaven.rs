use std::collections::HashSet;
use std::sync::Arc;

use solgame_core::engine::{
    klondike::{easthaven, EASTHAVEN},
    spider::spider,
    Action, DealStep, Event, Game as _, IllegalMove, RuleGame, ZoneRole,
};

fn assert_conserved(game: &RuleGame) {
    let mut ids = HashSet::new();
    let mut faces = HashSet::new();
    for state in game.view().zones.iter().flat_map(|zone| zone.cards) {
        assert!(ids.insert(state.instance));
        assert!(faces.insert(state.card));
    }
    assert_eq!(ids.len(), 52);
}

#[test]
fn seeded_opening_and_stock_rows_through_the_final_partial_row_and_undo() {
    let seed = 4;
    let mut generic = RuleGame::new(easthaven(), seed).unwrap();
    assert_eq!(generic.spec().id.as_str(), EASTHAVEN);
    let initial = generic.clone();
    assert!(generic.spec().zones_of(ZoneRole::Waste).is_empty());
    assert_conserved(&generic);
    let stock = generic.spec().first_of(ZoneRole::Stock).unwrap();
    let columns = generic.spec().zones_of(ZoneRole::Tableau);
    let mut fixture = include_str!("fixtures/easthaven-seed-4.instances")
        .lines()
        .map(|line| {
            line.split_whitespace()
                .map(|word| word.parse::<usize>().unwrap())
                .collect::<Vec<_>>()
        });
    for &zone in &columns {
        let cards = generic.zone(zone);
        assert!(cards
            .iter()
            .map(|state| state.face_up)
            .eq([false, false, true]));
        assert!(cards
            .iter()
            .map(|state| state.instance.0)
            .eq(fixture.next().unwrap()));
    }
    assert_eq!(generic.zone(stock).len(), 31);
    assert!(generic.zone(stock).iter().all(|state| !state.face_up));
    assert!(generic
        .zone(stock)
        .iter()
        .rev()
        .map(|state| state.instance.0)
        .eq(fixture.next().unwrap()));
    assert!(fixture.next().is_none());

    // Clear the last column: 8♦ onto 9♣, then 7♦ onto 8♣, then 3♣ onto 4♥.
    for to in [1, 5, 0] {
        generic
            .apply(Action::Move {
                from: columns[6],
                count: 1,
                to: columns[to],
            })
            .unwrap();
        assert_conserved(&generic);
    }
    assert!(generic.zone(columns[6]).is_empty());
    let wrong = Action::Move {
        from: columns[0],
        count: 1,
        to: columns[6],
    };
    assert_eq!(generic.apply(wrong), Err(IllegalMove::DoesNotFit));
    assert!(!generic.legal_actions().contains(&Action::Draw));

    for count in [7, 7, 7, 7, 3] {
        let earlier: Vec<_> = columns.iter().map(|&c| generic.zone(c).to_vec()).collect();
        let top: Vec<_> = generic
            .zone(stock)
            .iter()
            .rev()
            .take(count)
            .copied()
            .collect();
        let before = generic.clone();
        let events = generic.apply(Action::DealRow).unwrap();
        assert_eq!(
            events,
            columns
                .iter()
                .take(count)
                .map(|&to| {
                    Event::CardsMoved {
                        from: stock,
                        to,
                        count: 1,
                    }
                })
                .collect::<Vec<_>>()
        );
        for (c, prior) in earlier.iter().enumerate() {
            let now = generic.zone(columns[c]);
            assert_eq!(&now[..prior.len()], prior.as_slice());
            if let Some(state) = top.get(c) {
                assert_eq!(now.len(), prior.len() + 1);
                let dealt = now.last().unwrap();
                assert_eq!((dealt.card, dealt.face_up), (state.card, true));
            } else {
                assert_eq!(now.len(), prior.len());
            }
        }
        assert_conserved(&generic);
        if count == 3 {
            assert!(generic.undo());
            assert_eq!(generic, before);
            assert_eq!(generic.zone(stock).len(), 3);
            generic.apply(Action::DealRow).unwrap();
        }
    }

    assert!(generic.zone(stock).is_empty());
    assert_eq!(generic.apply(Action::DealRow), Err(IllegalMove::Empty));
    while generic.undo() {}
    assert_eq!(generic, initial);
}

#[test]
fn spider_still_needs_a_full_row_and_no_empty_columns() {
    let spec = spider(false);
    for (heights, expected) in [
        (
            vec![10, 10, 10, 10, 10, 10, 10, 10, 10, 5],
            IllegalMove::Empty,
        ),
        (
            vec![0, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            IllegalMove::BlockedByEmptyZone,
        ),
    ] {
        let mut modified = (*spec).clone();
        modified.deal[0] = DealStep::Heights {
            role: ZoneRole::Tableau,
            heights,
            face_up_tail: 1,
        };
        let mut game = RuleGame::new(Arc::new(modified), 4).unwrap();
        let untouched = game.clone();
        assert!(!game.legal_actions().contains(&Action::DealRow));
        assert_eq!(game.apply(Action::DealRow), Err(expected));
        assert_eq!(game, untouched);
    }
}
