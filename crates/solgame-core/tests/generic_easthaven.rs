use std::collections::HashSet;
use std::sync::Arc;

use solgame_core::engine::{
    klondike::{easthaven, EASTHAVEN},
    spider::spider,
    Action, DealStep, Event, Game as _, IllegalMove, RuleGame, ZoneRole,
};
use solgame_core::{Destination, Game, Move, Source, Suit, TableauCard};

fn parity(generic: &RuleGame, native: &Game) {
    for (column, zone) in generic
        .spec()
        .zones_of(ZoneRole::Tableau)
        .into_iter()
        .enumerate()
    {
        let pile: Vec<_> = generic
            .zone(zone)
            .iter()
            .map(|state| TableauCard {
                card: state.card,
                face_up: state.face_up,
            })
            .collect();
        assert_eq!(native.column(column), pile);
    }
    for (suit, zone) in Suit::ALL
        .into_iter()
        .zip(generic.spec().zones_of(ZoneRole::Foundation))
    {
        let pile: Vec<_> = generic.zone(zone).iter().map(|state| state.card).collect();
        assert_eq!(native.foundation(suit), pile);
    }
    let stock = generic.spec().first_of(ZoneRole::Stock).unwrap();
    assert_eq!(generic.zone(stock).len(), native.stock_len());
    assert_eq!(generic.is_won(), native.is_won());
    assert_eq!(generic.move_count(), native.move_count());
    assert!(native.waste().is_empty());
    assert!(generic.spec().zones_of(ZoneRole::Waste).is_empty());
    let view = generic.view();
    let mut instances = HashSet::new();
    let mut faces = HashSet::new();
    for state in view.zones.iter().flat_map(|zone| zone.cards) {
        assert!(instances.insert(state.instance));
        assert!(faces.insert(state.card));
    }
    assert_eq!(instances.len(), 52);
}

#[test]
fn seeded_opening_and_stock_rows_match_native_through_final_partial_and_undo() {
    let seed = 4;
    let mut generic = RuleGame::new(easthaven(), seed).unwrap();
    let mut native = Game::easthaven(seed);
    assert_eq!(generic.spec().id.as_str(), EASTHAVEN);
    let initial = generic.clone();
    let native_initial = native.clone();
    parity(&generic, &native);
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
    assert_eq!(native.stock_len(), 31);
    assert!(generic.zone(stock).iter().all(|state| !state.face_up));
    assert!(generic
        .zone(stock)
        .iter()
        .rev()
        .map(|state| state.instance.0)
        .eq(fixture.next().unwrap()));
    assert!(fixture.next().is_none());

    // Clear the last column: 8♦ onto 9♣, then 7♦ onto 8♣, then 3♣ onto 4♥.
    for (index, to) in [(2, 1), (1, 5), (0, 0)] {
        generic
            .apply(Action::Move {
                from: columns[6],
                count: 1,
                to: columns[to],
            })
            .unwrap();
        native
            .apply(Move::Transfer {
                from: Source::Tableau { column: 6, index },
                to: Destination::Tableau(to),
            })
            .unwrap();
        parity(&generic, &native);
    }
    assert!(native.column(6).is_empty());
    let wrong_generic = Action::Move {
        from: columns[0],
        count: 1,
        to: columns[6],
    };
    let wrong_native = Move::Transfer {
        from: Source::Tableau {
            column: 0,
            index: 3,
        },
        to: Destination::Tableau(6),
    };
    assert_eq!(generic.apply(wrong_generic), Err(IllegalMove::DoesNotFit));
    assert!(!native.can_apply(wrong_native));
    assert!(!generic.legal_actions().contains(&Action::Draw));

    for count in [7, 7, 7, 7, 3] {
        let earlier: Vec<_> = (0..Game::COLUMN_COUNT)
            .map(|c| native.column(c).to_vec())
            .collect();
        let top: Vec<_> = generic
            .zone(stock)
            .iter()
            .rev()
            .take(count)
            .copied()
            .collect();
        let before = (generic.clone(), native.clone());
        let events = generic.apply(Action::DealRow).unwrap();
        native.apply(Move::Draw).unwrap();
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
            assert_eq!(&native.column(c)[..prior.len()], prior);
            if let Some(state) = top.get(c) {
                assert_eq!(native.column(c).len(), prior.len() + 1);
                assert_eq!(
                    native.column(c).last().unwrap(),
                    &TableauCard {
                        card: state.card,
                        face_up: true
                    }
                );
            } else {
                assert_eq!(native.column(c), prior);
            }
        }
        parity(&generic, &native);
        if count == 3 {
            assert!(generic.undo() && native.undo());
            assert_eq!(generic, before.0);
            assert_eq!(native, before.1);
            let stock_before = native.stock_len();
            assert_eq!(stock_before, 3);
            generic.apply(Action::DealRow).unwrap();
            native.apply(Move::Draw).unwrap();
            parity(&generic, &native);
        }
    }

    assert_eq!(native.stock_len(), 0);
    assert_eq!(generic.apply(Action::DealRow), Err(IllegalMove::Empty));
    assert!(!native.can_apply(Move::Draw));
    while native.undo() {
        assert!(generic.undo());
        parity(&generic, &native);
    }
    assert_eq!(generic, initial);
    assert_eq!(native, native_initial);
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
