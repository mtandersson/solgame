use solgame_core::engine::{clock::clock, Game as _, Outcome, RuleGame, ZoneId};

fn game(seed: u64) -> RuleGame {
    RuleGame::new(clock(), seed).unwrap()
}

#[test]
fn deals_thirteen_face_down_piles_of_four() {
    let g = game(9);
    for i in 0..13 {
        let pile = g.zone(ZoneId(i));
        assert_eq!(pile.len(), 4);
        assert!(pile.iter().all(|c| !c.face_up));
    }
}

#[test]
fn play_is_forced_one_move_at_a_time_and_ends_won_or_lost() {
    let (mut wins, mut losses) = (0, 0);
    for seed in 0..300 {
        let mut g = game(seed);
        let mut steps = 0;
        loop {
            let legal = g.legal_actions();
            if legal.is_empty() {
                break;
            }
            assert_eq!(legal.len(), 1, "seed {seed} step {steps}");
            let before: Vec<usize> = (0..13).map(|i| g.zone(ZoneId(i)).len()).collect();
            g.apply(legal[0]).unwrap();
            steps += 1;
            // Pile sizes change by one card moving between two piles (or stay for kings).
            let after: Vec<usize> = (0..13).map(|i| g.zone(ZoneId(i)).len()).collect();
            assert_eq!(after.iter().sum::<usize>(), 52);
            assert!(before.iter().zip(&after).filter(|(a, b)| a != b).count() <= 2);
            assert!(steps <= 52);
        }
        // Every card turned over sits in the pile of its rank.
        for i in 0..13u16 {
            for c in g.zone(ZoneId(i)).iter().filter(|c| c.face_up) {
                assert_eq!(usize::from(c.card.rank.value()) - 1, usize::from(i));
            }
        }
        match g.outcome() {
            Outcome::Won => {
                wins += 1;
                assert!((0..13).all(|i| g.zone(ZoneId(i)).iter().all(|c| c.face_up)));
            }
            Outcome::Stuck => {
                losses += 1;
                // The fourth king ends a lost game with face-down cards left.
                assert!((0..13).any(|i| g.zone(ZoneId(i)).iter().any(|c| !c.face_up)));
            }
            Outcome::Playing => panic!("forced play always ends"),
        }
        while g.undo() {}
        assert_eq!(g, game(seed));
    }
    assert!(wins > 0 && losses > 0, "wins {wins} losses {losses}");
}
