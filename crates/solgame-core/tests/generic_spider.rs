//! Longer play on the one- and two-suit Spider specs.
use solgame_core::engine::{spider::spider, Action, Game as _, RuleGame, ZoneRole};

#[test]
fn long_playouts_collect_runs_without_losing_a_card_and_rewind() {
    let mut collected = 0;
    for two in [false, true] {
        for seed in [1u64, 2, 3] {
            let mut game = RuleGame::new(spider(two), seed).unwrap();
            let initial = game.clone();
            let columns = game.spec().zones_of(ZoneRole::Tableau);
            let homes = game.spec().zones_of(ZoneRole::Foundation);
            let mut rng = seed * 13 + u64::from(two);
            for _ in 0..600 {
                let legal = game.legal_actions();
                if legal.is_empty() {
                    break;
                }
                // Favour moves that keep a run of one suit growing.
                let suited: Vec<_> = legal
                    .iter()
                    .copied()
                    .filter(|&action| match action {
                        Action::Move { from, count, to } => {
                            let pile = game.zone(from);
                            let base = pile[pile.len() - usize::from(count)].card;
                            columns.contains(&to)
                                && game
                                    .zone(to)
                                    .last()
                                    .is_some_and(|t| t.card.suit == base.suit)
                        }
                        _ => false,
                    })
                    .collect();
                rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
                let pick = (rng >> 33) as usize;
                let pool = if !suited.is_empty() && !pick.is_multiple_of(5) {
                    &suited
                } else {
                    &legal
                };
                game.apply(pool[pick / 5 % pool.len()]).unwrap();
                let cards: usize = game.view().zones.iter().map(|z| z.cards.len()).sum();
                assert_eq!(cards, 104);
            }
            collected += homes.iter().filter(|&&h| !game.zone(h).is_empty()).count();
            while game.undo() {}
            assert_eq!(game, initial);
        }
    }
    assert!(collected > 0, "playouts never collected a run");
}
