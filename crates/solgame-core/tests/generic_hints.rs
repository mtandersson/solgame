use solgame_core::engine::{
    assist::hints, klondike::klondike, pyramid::pyramid, registry::entries, Action, Game as _,
    RuleGame, ZoneRole,
};

#[test]
fn every_game_hints_only_legal_actions_without_changing_the_deal() {
    for entry in entries() {
        for seed in [0, 1, 5] {
            let game = entry.start(seed).unwrap();
            let before = game.clone();
            let list = hints(&game);
            assert_eq!(game, before, "{}", entry.id());
            let legal = game.legal_actions();
            assert!(list.iter().all(|a| legal.contains(a)), "{}", entry.id());
            assert_eq!(list, hints(&game), "deterministic");
            if !legal.is_empty() && !list.is_empty() {
                assert!(game.can_apply(list[0]));
            }
        }
    }
}

#[test]
fn foundation_and_reveal_moves_lead_and_the_draw_comes_last() {
    // Play seeded Klondike greedily by hints: the draw is only hinted when nothing else is.
    let mut game = RuleGame::new(klondike(1), 5).unwrap();
    for _ in 0..40 {
        let list = hints(&game);
        let Some(&first) = list.first() else { break };
        if first == Action::Draw {
            assert!(list.iter().all(|a| *a == Action::Draw));
        }
        if let Some(i) = list.iter().position(|a| *a == Action::Draw) {
            assert_eq!(i, list.len() - 1);
        }
        game.apply(first).unwrap();
    }
    assert!(game.move_count() > 0);
    // Some deal in the first seeds opens with a foundation or reveal move at the top.
    let leads = (0..20u64).any(|seed| {
        let g = RuleGame::new(klondike(1), seed).unwrap();
        let spec = g.spec();
        matches!(hints(&g).first(), Some(Action::Move { from, count, to })
            if spec.zones[to.index()].role == ZoneRole::Foundation
                || g.zone(*from).len() > usize::from(*count)
                    && !g.zone(*from)[g.zone(*from).len() - usize::from(*count) - 1].face_up)
    });
    assert!(leads);
    // The first hint of the opening deal never parks on foundations before moving there.
    let fresh = RuleGame::new(klondike(1), 5).unwrap();
    let list = hints(&fresh);
    let spec = fresh.spec();
    let mut seen_lower = false;
    for a in &list {
        let is_found = matches!(a, Action::Move { to, .. } if spec.zones[to.index()].role == ZoneRole::Foundation);
        assert!(!(seen_lower && is_found));
        if !is_found {
            seen_lower = true;
        }
    }
}

#[test]
fn pyramid_pairs_come_first() {
    for seed in 0..30 {
        let game = RuleGame::new(pyramid(), seed).unwrap();
        let list = hints(&game);
        if let Some(i) = list.iter().position(|a| matches!(a, Action::Pair(..))) {
            assert_eq!(i, 0);
        }
    }
}
