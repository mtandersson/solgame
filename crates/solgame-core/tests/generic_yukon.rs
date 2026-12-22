use solgame_core::engine::{
    klondike::{klondike, russian, yukon, RUSSIAN, YUKON},
    Action, Game as _, IllegalMove, RuleGame, ZoneRole,
};
use std::collections::HashSet;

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
fn seeded_yukon_drops_and_rewinds_the_exact_unordered_suffix_and_newly_revealed_card() {
    let seed = 8;
    let mut generic = RuleGame::new(yukon(), seed).unwrap();
    assert_eq!(generic.spec().id.as_str(), YUKON);
    assert!(generic.spec().zones_of(ZoneRole::Stock).is_empty());
    assert!(generic.spec().zones_of(ZoneRole::Waste).is_empty());
    let initial = generic.clone();
    let columns = generic.spec().zones_of(ZoneRole::Tableau);
    let mut fixture = include_str!("fixtures/yukon-seed-8.instances")
        .lines()
        .map(|line| {
            line.split_whitespace()
                .map(|word| word.parse::<usize>().unwrap())
                .collect::<Vec<_>>()
        });
    assert_conserved(&generic);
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
    let hidden = Action::Move {
        from: columns[2],
        to: columns[5],
        count: 6,
    };
    assert_eq!(generic.apply(hidden), Err(IllegalMove::FaceDown));
    // The five-card suffix is movable, but its head Q♦ cannot go onto 3♣.
    let wrong = Action::Move {
        from: columns[2],
        to: columns[1],
        count: 5,
    };
    assert_eq!(generic.apply(wrong), Err(IllegalMove::DoesNotFit));
    assert_eq!(generic, initial);

    // Move the out-of-order Q♦ group onto K♣; move Q♠ away from the first
    // column; move the now longer K♣ group into that vacancy.
    for (column, index, target) in [(2, 2, 5), (0, 0, 5), (5, 9, 0)] {
        let tail = generic.zone(columns[column])[index..].to_vec();
        let mv = Action::Move {
            from: columns[column],
            to: columns[target],
            count: tail.len() as u8,
        };
        assert!(generic.legal_actions().contains(&mv));
        assert!(generic.can_lift(columns[column], tail.len()));
        generic.apply(mv).unwrap();
        assert!(generic.zone(columns[target]).ends_with(&tail));
        assert_conserved(&generic);
        if column == 2 {
            let left = generic.zone(columns[2]);
            assert_eq!(left.len(), 2);
            assert!(left[1].face_up);
            assert!(!left[0].face_up);
        }
        if column == 0 {
            assert!(generic.zone(columns[0]).is_empty());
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
    assert_eq!(generic.zone(columns[0]).len(), 7);
    while generic.undo() {}
    assert_eq!(generic, initial);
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
    let initial = generic.clone();
    let columns = generic.spec().zones_of(ZoneRole::Tableau);
    for &id in &columns {
        assert_eq!(generic.zone(id), yukon_generic.zone(id));
    }

    // Yukon: Q♦ can carry its unordered tail to K♣; Russian forbids that.
    let alternate = Action::Move {
        from: columns[2],
        to: columns[5],
        count: 5,
    };
    assert!(yukon_generic.legal_actions().contains(&alternate));
    assert_eq!(generic.apply(alternate), Err(IllegalMove::DoesNotFit));
    // Russian: 7♦ can carry the K♦ behind it to 8♦. Yukon forbids this landing.
    let suited = Action::Move {
        from: columns[2],
        to: columns[6],
        count: 2,
    };
    assert!(generic.legal_actions().contains(&suited));
    assert!(!yukon_generic.legal_actions().contains(&suited));
    // A hidden anchor remains unplayable even though the inside of a face-up group is unrestricted.
    let hidden = Action::Move {
        from: columns[2],
        to: columns[6],
        count: 6,
    };
    assert_eq!(generic.apply(hidden), Err(IllegalMove::FaceDown));
    assert_eq!(generic, initial);

    for (from, index, to) in [(2, 5, 6), (6, 9, 1), (4, 8, 3)] {
        let tail = generic.zone(columns[from])[index..].to_vec();
        let mv = Action::Move {
            from: columns[from],
            to: columns[to],
            count: tail.len() as u8,
        };
        assert!(generic.legal_actions().contains(&mv));
        assert!(generic.can_lift(columns[from], tail.len()));
        generic.apply(mv).unwrap();
        assert!(generic.zone(columns[to]).ends_with(&tail));
        assert_conserved(&generic);
    }
    while generic.undo() {}
    assert_eq!(generic, initial);
}
