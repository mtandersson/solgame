use solgame_core::engine::{registry, save::SaveGame, Action, Game as _, RuleGame, ZoneRole};
use solgame_core::Rank;

fn replay(mut game: RuleGame, actions: &[Action]) {
    let before = game.clone();
    let mut save = SaveGame::new(game.deal_id());
    for &action in actions {
        game.apply(action).unwrap();
    }
    save.actions = actions.to_vec();
    assert_eq!(
        SaveGame::decode(&save.encode().unwrap())
            .unwrap()
            .replay()
            .unwrap(),
        game
    );
    for _ in actions {
        assert!(game.undo());
    }
    assert_eq!(game.view(), before.view());
}

#[test]
fn trigon_family_matches_suited_contact_and_runs() {
    for (id, count, remaining, homes) in [("trigon", 7, 24, 4), ("double-trigon", 9, 59, 8)] {
        let entry = registry::lookup_str(id).unwrap();
        let initial = entry.start(0).unwrap();
        let cols = initial.spec().zones_of(ZoneRole::Tableau);
        let stock = initial.spec().first_of(ZoneRole::Stock).unwrap();
        let waste = initial.spec().first_of(ZoneRole::Waste).unwrap();
        assert_eq!(cols.len(), count);
        assert_eq!(initial.spec().zones_of(ZoneRole::Foundation).len(), homes);
        assert_eq!(initial.zone(stock).len(), remaining);
        assert!(initial.zone(waste).is_empty());
        for (i, &col) in cols.iter().enumerate() {
            assert_eq!(initial.zone(col).len(), i + 1);
            let cards = initial.zone(col);
            assert!(cards.last().unwrap().face_up);
            assert!(cards[..i].iter().all(|c| !c.face_up));
        }
        let mut known = (false, false, false);
        for seed in 0..128 {
            let game = entry.start(seed).unwrap();
            for &from in &cols {
                for &to in cols.iter().filter(|&&to| to != from) {
                    let moving = game.zone(from).last().unwrap().card;
                    let dest = game.zone(to).last().unwrap().card;
                    if moving.rank.value() + 1 != dest.rank.value() {
                        continue;
                    }
                    let action = Action::Move { from, to, count: 1 };
                    if moving.suit != dest.suit {
                        assert!(!game.can_apply(action));
                        known.0 = true;
                        continue;
                    }
                    assert!(game.can_apply(action));
                    if !known.1 {
                        replay(game.clone(), &[action, Action::Draw]);
                    }
                    known.1 = true;
                    let mut moved = game.clone();
                    moved.apply(action).unwrap();
                    assert!(moved.can_lift(to, 2));
                    if !known.2 {
                        for &third in cols.iter().filter(|&&z| z != from && z != to) {
                            let run_move = Action::Move {
                                from: to,
                                to: third,
                                count: 2,
                            };
                            if moved.can_apply(run_move) {
                                replay(game.clone(), &[action, run_move]);
                                known.2 = true;
                                break;
                            }
                        }
                    }
                }
            }
            if known == (true, true, true) {
                break;
            }
        }
        assert_eq!(known, (true, true, true), "{id}");
        let mut game = initial;
        for _ in 0..3 {
            for _ in 0..remaining {
                game.apply(Action::Draw).unwrap();
            }
            game.apply(Action::Draw).unwrap(); // Recycle, no card drawn yet.
            assert_eq!(game.zone(stock).len(), remaining);
            assert!(game.zone(waste).is_empty());
        }
    }
}

#[test]
fn eight_sages_restricts_columns_to_waste_and_recycles_once() {
    let entry = registry::lookup_str("eight-sages").unwrap();
    let initial = entry.start(0).unwrap();
    let cols = initial.spec().zones_of(ZoneRole::Tableau);
    let homes = initial.spec().zones_of(ZoneRole::Foundation);
    let stock = initial.spec().first_of(ZoneRole::Stock).unwrap();
    let waste = initial.spec().first_of(ZoneRole::Waste).unwrap();
    assert_eq!(cols.len(), 8);
    assert_eq!(homes.len(), 8);
    assert!(cols
        .iter()
        .all(|&z| initial.zone(z).len() == 1 && initial.zone(z)[0].face_up));
    assert_eq!(initial.zone(stock).len(), 95);
    assert_eq!(initial.zone(waste).len(), 1);
    assert!(initial.zone(waste)[0].face_up);
    let mut known = (false, false);
    for seed in 0..128 {
        let game = entry.start(seed).unwrap();
        let moving = game.zone(waste)[0].card;
        for &to in &cols {
            let dest = game.zone(to)[0].card;
            for &from in cols.iter().filter(|&&from| from != to) {
                assert!(!game.can_apply(Action::Move { from, to, count: 1 }));
            }
            let mv = Action::Move {
                from: waste,
                to,
                count: 1,
            };
            assert_eq!(
                game.can_apply(mv),
                moving.rank.value() + 1 == dest.rank.value()
                    && moving.suit.is_red() != dest.suit.is_red()
            );
            if !known.0 && game.can_apply(mv) {
                replay(game.clone(), &[mv, Action::Draw]);
                known.0 = true;
            }
            if !known.1 && dest.rank == Rank::Ace {
                let to_home = Action::Move {
                    from: to,
                    to: homes[0],
                    count: 1,
                };
                replay(game.clone(), &[to_home, mv]);
                known.1 = true;
            }
        }
        if known == (true, true) {
            break;
        }
    }
    assert_eq!(known, (true, true));
    let mut game = initial;
    for _ in 0..95 {
        game.apply(Action::Draw).unwrap();
    }
    game.apply(Action::Draw).unwrap();
    assert_eq!(game.zone(stock).len(), 96);
    for _ in 0..96 {
        game.apply(Action::Draw).unwrap();
    }
    assert!(!game.can_apply(Action::Draw));
}
