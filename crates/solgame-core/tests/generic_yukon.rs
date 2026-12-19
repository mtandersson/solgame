use solgame_core::engine::{
    klondike::{klondike, russian, yukon, RUSSIAN, YUKON},
    Action, Game as _, IllegalMove, RuleGame, ZoneRole,
};
use solgame_core::{Destination, Game, Move, MoveError, Source, Suit, TableauCard};
use std::collections::HashSet;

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
    assert_eq!(generic.move_count(), native.move_count());
    assert_eq!(generic.is_won(), native.is_won());
    assert!(!native.has_stock() && !native.has_waste());
    assert_eq!(native.stock_len(), 0);
    assert!(native.waste().is_empty());
    assert!(generic.spec().zones_of(ZoneRole::Stock).is_empty());
    assert!(generic.spec().zones_of(ZoneRole::Waste).is_empty());
    let mut ids = HashSet::new();
    let mut faces = HashSet::new();
    for state in generic.view().zones.iter().flat_map(|zone| zone.cards) {
        assert!(ids.insert(state.instance));
        assert!(faces.insert(state.card));
    }
    assert_eq!(ids.len(), 52);
}

fn native_move(column: usize, index: usize, target: usize) -> Move {
    Move::Transfer {
        from: Source::Tableau { column, index },
        to: Destination::Tableau(target),
    }
}

#[test]
fn seeded_yukon_drops_and_rewinds_the_exact_unordered_suffix_and_newly_revealed_card() {
    let seed = 8;
    let mut generic = RuleGame::new(yukon(), seed).unwrap();
    let mut native = Game::yukon(seed);
    assert_eq!(generic.spec().id.as_str(), YUKON);
    let initial = generic.clone();
    let native_initial = native.clone();
    let columns = generic.spec().zones_of(ZoneRole::Tableau);
    let mut fixture = include_str!("fixtures/yukon-seed-8.instances")
        .lines()
        .map(|line| {
            line.split_whitespace()
                .map(|word| word.parse::<usize>().unwrap())
                .collect::<Vec<_>>()
        });
    parity(&generic, &native);
    for (i, &zone) in columns.iter().enumerate() {
        let cards = generic.zone(zone);
        assert!(cards
            .iter()
            .map(|state| state.instance.0)
            .eq(fixture.next().unwrap()));
        assert!(cards
            .iter()
            .map(|state| state.face_up)
            .eq(std::iter::repeat_n(false, i)
                .chain(std::iter::repeat_n(true, if i == 0 { 1 } else { 5 }))));
    }
    assert!(fixture.next().is_none());

    assert_eq!(generic.apply(Action::Draw), Err(IllegalMove::NoStock));
    assert_eq!(generic.apply(Action::DealRow), Err(IllegalMove::NoStock));
    assert_eq!(native.apply(Move::Draw), Err(MoveError::Empty));
    let hidden = Action::Move {
        from: columns[2],
        to: columns[5],
        count: 6,
    };
    assert_eq!(generic.apply(hidden), Err(IllegalMove::FaceDown));
    assert_eq!(native.apply(native_move(2, 1, 5)), Err(MoveError::FaceDown));
    // The five-card suffix is movable, but its head Q♦ cannot go onto 3♣.
    let wrong = Action::Move {
        from: columns[2],
        to: columns[1],
        count: 5,
    };
    assert_eq!(generic.apply(wrong), Err(IllegalMove::DoesNotFit));
    assert_eq!(
        native.apply(native_move(2, 2, 1)),
        Err(MoveError::CannotBuild)
    );
    assert_eq!(generic, initial);
    assert_eq!(native, native_initial);

    // Move the out-of-order Q♦ group onto K♣; move Q♠ away from the first
    // column; move the now longer K♣ group into that vacancy.
    for (column, index, target) in [(2, 2, 5), (0, 0, 5), (5, 9, 0)] {
        let tail = native.column(column)[index..].to_vec();
        let mv = Action::Move {
            from: columns[column],
            to: columns[target],
            count: tail.len() as u8,
        };
        assert!(generic.legal_actions().contains(&mv));
        assert!(native.is_movable_run(column, index));
        generic.apply(mv).unwrap();
        native.apply(native_move(column, index, target)).unwrap();
        assert!(native.column(target).ends_with(&tail));
        parity(&generic, &native);
        if column == 2 {
            assert_eq!(native.column(2).len(), 2);
            assert!(native.column(2).last().unwrap().face_up);
            assert!(!native.column(2)[0].face_up);
        }
        if column == 0 {
            assert!(native.column(0).is_empty());
            assert_eq!(
                native.apply(native_move(2, 1, 0)),
                Err(MoveError::CannotBuild)
            );
            assert_eq!(
                generic.apply(Action::Move {
                    from: columns[2],
                    to: columns[0],
                    count: 1
                }),
                Err(IllegalMove::DoesNotFit),
            );
        }
    }
    assert_eq!(native.column(0).len(), 7);
    while native.undo() {
        assert!(generic.undo());
        parity(&generic, &native);
    }
    assert_eq!(generic, initial);
    assert_eq!(native, native_initial);
}

#[test]
fn classic_klondike_still_requires_a_descending_alternating_run() {
    let yukon = yukon();
    let mut sorted = (*yukon).clone();
    let ordinary = klondike(1);
    let alternating = ordinary
        .rules
        .iter()
        .find(|r| r.from == ZoneRole::Tableau && r.to == ZoneRole::Tableau)
        .unwrap()
        .run;
    let table = sorted
        .rules
        .iter_mut()
        .find(|r| r.from == ZoneRole::Tableau && r.to == ZoneRole::Tableau)
        .unwrap();
    table.run = alternating;
    let mut game = RuleGame::new(std::sync::Arc::new(sorted), 8).unwrap();
    let columns = game.spec().zones_of(ZoneRole::Tableau);
    assert_eq!(
        game.apply(Action::Move {
            from: columns[2],
            to: columns[5],
            count: 5
        }),
        Err(IllegalMove::BrokenRun),
    );
}

#[test]
fn russian_is_the_same_seeded_game_except_for_the_same_suit_landing_rule() {
    let seed = 8;
    let russian_spec = russian();
    let yukon_spec = yukon();
    assert_eq!(russian_spec.id.as_str(), RUSSIAN);
    assert_eq!(russian_spec.zones, yukon_spec.zones);
    assert_eq!(russian_spec.deal, yukon_spec.deal);
    let mut rules = russian_spec.rules.clone();
    let to_tableau = |r: &solgame_core::engine::MoveRule| r.to == ZoneRole::Tableau;
    for (r, y) in rules
        .iter_mut()
        .zip(&yukon_spec.rules)
        .filter(|(r, _)| to_tableau(r))
    {
        assert_ne!(r.onto, y.onto);
        r.onto = y.onto;
    }
    assert_eq!(rules, yukon_spec.rules);
    let mut generic = RuleGame::new(russian_spec, seed).unwrap();
    let yukon_generic = RuleGame::new(yukon_spec, seed).unwrap();
    let mut native = Game::russian(seed);
    let yukon_native = Game::yukon(seed);
    let initial = generic.clone();
    let native_initial = native.clone();
    parity(&generic, &native);
    let columns = generic.spec().zones_of(ZoneRole::Tableau);
    for (column, &id) in columns.iter().enumerate() {
        assert_eq!(generic.zone(id), yukon_generic.zone(id));
        assert_eq!(native.column(column), yukon_native.column(column));
    }

    // Yukon: Q♦ can carry its unordered tail to K♣; Russian forbids that.
    let alternate = Action::Move {
        from: columns[2],
        to: columns[5],
        count: 5,
    };
    assert!(yukon_generic.legal_actions().contains(&alternate));
    assert!(yukon_native.can_apply(native_move(2, 2, 5)));
    assert_eq!(generic.apply(alternate), Err(IllegalMove::DoesNotFit));
    assert_eq!(
        native.apply(native_move(2, 2, 5)),
        Err(MoveError::CannotBuild)
    );
    // Russian: 7♦ can carry the K♦ behind it to 8♦. Yukon forbids this landing.
    let suited = Action::Move {
        from: columns[2],
        to: columns[6],
        count: 2,
    };
    assert!(generic.legal_actions().contains(&suited));
    assert!(native.can_apply(native_move(2, 5, 6)));
    assert!(!yukon_generic.legal_actions().contains(&suited));
    assert!(!yukon_native.can_apply(native_move(2, 5, 6)));
    // A hidden anchor remains unplayable even though the inside of a face-up group is unrestricted.
    let hidden = Action::Move {
        from: columns[2],
        to: columns[6],
        count: 6,
    };
    assert_eq!(generic.apply(hidden), Err(IllegalMove::FaceDown));
    assert_eq!(native.apply(native_move(2, 1, 6)), Err(MoveError::FaceDown));
    assert_eq!(generic, initial);
    assert_eq!(native, native_initial);

    for (from, index, to) in [(2, 5, 6), (6, 9, 1), (4, 8, 3)] {
        let tail = native.column(from)[index..].to_vec();
        let mv = Action::Move {
            from: columns[from],
            to: columns[to],
            count: tail.len() as u8,
        };
        assert!(generic.legal_actions().contains(&mv));
        assert!(native.is_movable_run(from, index));
        generic.apply(mv).unwrap();
        native.apply(native_move(from, index, to)).unwrap();
        assert!(native.column(to).ends_with(&tail));
        parity(&generic, &native);
    }
    while native.undo() {
        assert!(generic.undo());
        parity(&generic, &native);
    }
    assert_eq!(generic, initial);
    assert_eq!(native, native_initial);
}
