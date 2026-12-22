//! Pair removal on the Pyramid spec.
use solgame_core::engine::{pyramid::pyramid, Action, Game as _, RuleGame};

#[test]
fn a_pair_is_legal_whichever_card_is_named_first_and_play_rewinds() {
    let mut removals = 0;
    for seed in 1..=12u64 {
        let mut game = RuleGame::new(pyramid(), seed).unwrap();
        let initial = game.clone();
        for _ in 0..200 {
            let legal = game.legal_actions();
            for &action in &legal {
                if let Action::Pair(a, b) = action {
                    assert!(game.can_apply(Action::Pair(b, a)), "seed {seed} {action:?}");
                }
            }
            // Take a removal when there is one, so the play gets somewhere.
            let Some(&action) = legal
                .iter()
                .find(|a| **a != Action::Draw)
                .or_else(|| legal.first())
            else {
                break;
            };
            removals += usize::from(action != Action::Draw);
            game.apply(action).unwrap();
        }
        while game.undo() {}
        assert_eq!(game, initial);
    }
    assert!(removals > 60, "only {removals} removals");
}
