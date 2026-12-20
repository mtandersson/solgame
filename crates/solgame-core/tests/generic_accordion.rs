use solgame_core::engine::{accordion::accordion, Action, Game as _, RuleGame, ZoneId};

fn game(seed: u64) -> RuleGame {
    RuleGame::new(accordion(), seed).unwrap()
}

#[test]
fn deals_one_card_per_pile() {
    let g = game(3);
    for i in 0..52 {
        assert_eq!(g.zone(ZoneId(i)).len(), 1);
        assert!(g.zone(ZoneId(i))[0].face_up);
    }
}

#[test]
fn moves_reach_only_the_first_or_third_pile_to_the_left_as_the_row_closes_up() {
    for seed in 0..8 {
        let mut g = game(seed);
        let mut moved = 0;
        for _ in 0..40 {
            let filled: Vec<ZoneId> = (0..52)
                .map(ZoneId)
                .filter(|&z| !g.zone(z).is_empty())
                .collect();
            let legal = g.legal_actions();
            for a in &legal {
                let Action::Move { from, count, to } = *a else {
                    panic!("only moves exist")
                };
                // The whole pile moves, matched by its top card.
                assert_eq!(usize::from(count), g.zone(from).len());
                let i = filled.iter().position(|&z| z == from).unwrap();
                let j = filled.iter().position(|&z| z == to).unwrap();
                assert!(i - j == 1 || i - j == 3, "seed {seed}: {i}->{j}");
                let (a, b) = (
                    g.zone(from).last().unwrap().card,
                    g.zone(to).last().unwrap().card,
                );
                assert!(a.rank == b.rank || a.suit == b.suit);
            }
            // Every matching neighbour is offered (no missing moves).
            let offered = legal.len();
            let expected = (0..filled.len())
                .flat_map(|i| {
                    [1usize, 3]
                        .into_iter()
                        .filter_map(move |k| i.checked_sub(k).map(|j| (i, j)))
                })
                .filter(|&(i, j)| {
                    let (a, b) = (
                        g.zone(filled[i]).last().unwrap().card,
                        g.zone(filled[j]).last().unwrap().card,
                    );
                    a.rank == b.rank || a.suit == b.suit
                })
                .count();
            assert_eq!(offered, expected, "seed {seed}");
            let Some(&a) = legal.first() else { break };
            g.apply(a).unwrap();
            let Action::Move { from, .. } = a else {
                unreachable!()
            };
            assert!(
                g.zone(from).is_empty(),
                "seed {seed}: the pile left nothing behind"
            );
            moved += 1;
            let total: usize = (0..52).map(|i| g.zone(ZoneId(i)).len()).sum();
            assert_eq!(total, 52);
        }
        assert!(moved > 0 || seed > 0);
        while g.undo() {}
        assert_eq!(g, game(seed));
    }
}
