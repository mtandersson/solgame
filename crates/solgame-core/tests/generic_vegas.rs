use std::time::Duration;

use solgame_core::engine::{
    klondike::{klondike, vegas, VEGAS_DRAW1, VEGAS_DRAW3},
    save::{SaveError, SaveGame},
    Action, Event, Game as _, IllegalMove, RuleGame, ZoneRole,
};
use solgame_core::scoring::{Mode, Score};
use solgame_core::DrawProfile;

#[test]
fn vegas_changes_only_stock_limits_not_seeded_deals() {
    for (draw, id, n) in [
        (DrawProfile::One, VEGAS_DRAW1, 1),
        (DrawProfile::Three, VEGAS_DRAW3, 3),
    ] {
        for seed in [0, 5, 42, u64::MAX] {
            let vegas = RuleGame::new(vegas(draw), seed).unwrap();
            let classic = RuleGame::new(klondike(n), seed).unwrap();
            assert_eq!(vegas.view(), classic.view());
            assert_eq!(vegas.legal_actions(), classic.legal_actions());
            assert_eq!(vegas.deal_id().game.as_str(), id);
            assert_ne!(vegas.deal_id(), classic.deal_id());
            assert_eq!(
                vegas.deal_id().shuffle_revision,
                classic.deal_id().shuffle_revision
            );
        }
    }
}

#[test]
fn exact_pass_limit_survives_undo_redo_and_saved_replay() {
    for (draw, passes) in [(DrawProfile::One, 1), (DrawProfile::Three, 3)] {
        let n = if draw == DrawProfile::One { 1_usize } else { 3 };
        let mut game = RuleGame::new(vegas(draw), 42).unwrap();
        let mut classic = RuleGame::new(klondike(n as u8), 42).unwrap();
        let stock = game.spec().first_of(ZoneRole::Stock).unwrap();
        let waste = game.spec().first_of(ZoneRole::Waste).unwrap();
        let starting_stock = game.zone(stock).len();
        let mut save = SaveGame::new(game.deal_id());
        let draws = starting_stock.div_ceil(n);
        for pass in 0..passes {
            assert!(game.zone(waste).is_empty());
            for turn in 0..draws {
                assert!(game.legal_actions().contains(&Action::Draw));
                let events = game.apply(Action::Draw).unwrap();
                save.actions.push(Action::Draw);
                assert!(events.contains(&Event::CardsMoved {
                    from: stock,
                    to: waste,
                    count: n.min(starting_stock - turn * n) as u8,
                }));
                assert_eq!(events, classic.apply(Action::Draw).unwrap());
            }
            assert!(game.zone(stock).is_empty());
            assert_eq!(game.redeals_used(), pass);
            if pass + 1 < passes {
                let before_recycle = game.clone();
                assert!(game
                    .apply(Action::Draw)
                    .unwrap()
                    .contains(&Event::StockRecycled));
                save.actions.push(Action::Draw);
                classic.apply(Action::Draw).unwrap();
                let after_recycle = game.view();
                assert_eq!(after_recycle, classic.view());
                assert!(game.undo());
                assert_eq!(game.redeals_used(), pass);
                assert_eq!(game.view(), before_recycle.view());
                assert!(game.redo());
                assert_eq!(game.redeals_used(), pass + 1);
            }
        }

        assert!(!game.legal_actions().contains(&Action::Draw));
        let exhausted = game.clone();
        assert_eq!(game.apply(Action::Draw), Err(IllegalMove::NoRedeals));
        assert_eq!(game, exhausted);
        assert!(classic
            .apply(Action::Draw)
            .unwrap()
            .contains(&Event::StockRecycled));
        assert!(game.undo());
        assert!(game.legal_actions().contains(&Action::Draw));
        assert!(game.redo());
        assert_eq!(game, exhausted);

        let decoded = SaveGame::decode(&save.encode().unwrap()).unwrap();
        assert!(!decoded.standard_score);
        assert_eq!(decoded.replay().unwrap(), exhausted);
        save.actions.push(Action::Draw);
        assert_eq!(
            save.replay(),
            Err(SaveError::IllegalAction(save.actions.len() - 1))
        );
        save.standard_score = true;
        assert!(save.encode().is_err());
    }
}

#[test]
fn a_real_vegas_move_scores_five_points_without_a_clock_charge() {
    let mut game = RuleGame::new(vegas(DrawProfile::One), 5).unwrap();
    let mut score = Score::start(game.spec(), Mode::Vegas).unwrap();
    assert_eq!(score.points(Duration::ZERO), -52);
    let foundation = game.spec().zones_of(ZoneRole::Foundation);
    let target = loop {
        if let Some(action) = game
            .legal_actions()
            .into_iter()
            .find(|action| matches!(action, Action::Move { to, .. } if foundation.contains(to)))
        {
            break action;
        }
        let events = game
            .apply(Action::Draw)
            .expect("seed five exposes a playable ace in the first pass");
        score = score.after(game.spec(), &events).unwrap();
    };
    let events = game.apply(target).unwrap();
    let updated = score.after(game.spec(), &events).unwrap();
    assert_eq!(updated.points(Duration::MAX), -47);
    assert!(game.undo());
    assert_eq!(score.points(Duration::MAX), -52);
    assert!(game.redo());
    assert_eq!(updated.points(Duration::ZERO), -47);
}
