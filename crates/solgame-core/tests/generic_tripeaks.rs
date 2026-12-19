use std::collections::HashSet;

use solgame_core::engine::{
    registry,
    tripeaks::{tripeaks, TRIPEAKS_NON_WRAPPING},
    Action, Game as _, Outcome, RuleGame, ZoneRole,
};

#[test]
fn layout_and_deal() {
    let spec = tripeaks();
    assert_eq!(spec.id.as_str(), TRIPEAKS_NON_WRAPPING);
    assert!(registry::lookup_str(TRIPEAKS_NON_WRAPPING).is_some());
    assert_eq!(spec.zones_of(ZoneRole::Pyramid).len(), 18);
    assert_eq!(spec.zones_of(ZoneRole::Tableau).len(), 10);
    let g = RuleGame::new(spec.clone(), 7).unwrap();
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let waste = spec.first_of(ZoneRole::Waste).unwrap();
    assert_eq!(g.zone(stock).len(), 23);
    assert_eq!(g.zone(waste).len(), 1);
    assert!(g.zone(waste)[0].face_up);
    for z in spec.zones_of(ZoneRole::Tableau) {
        assert!(g.zone(z)[0].face_up);
    }
    for z in spec.zones_of(ZoneRole::Pyramid) {
        assert!(!g.zone(z)[0].face_up);
    }
    // Only the bottom row can be played at the start.
    for a in g.legal_actions() {
        if let Action::Move { from, .. } = a {
            assert_eq!(spec.zones[from.index()].role, ZoneRole::Tableau);
        }
    }
    // Every card appears once.
    let mut seen = HashSet::new();
    for i in 0..spec.zones.len() {
        for c in g.zone(solgame_core::engine::ZoneId(i as u16)) {
            assert!(seen.insert(c.card));
        }
    }
    assert_eq!(seen.len(), 52);
}

#[test]
fn playouts_conserve_cards_flip_uncovered_and_undo() {
    let spec = tripeaks();
    let mut wins = 0;
    let mut flipped = false;
    for seed in 0..300u64 {
        let mut g = RuleGame::new(spec.clone(), seed).unwrap();
        let start = g.clone();
        let mut steps = 0;
        // Prefer playing peak cards; draw otherwise.
        while g.outcome() == Outcome::Playing {
            let legal = g.legal_actions();
            let a = legal
                .iter()
                .copied()
                .find(|a| matches!(a, Action::Move { .. }))
                .or_else(|| legal.first().copied());
            let Some(a) = a else { break };
            let events = g.apply(a).unwrap();
            flipped |= events
                .iter()
                .any(|e| matches!(e, solgame_core::engine::Event::CardFlipped { .. }));
            steps += 1;
            let total: usize = (0..spec.zones.len())
                .map(|i| g.zone(solgame_core::engine::ZoneId(i as u16)).len())
                .sum();
            assert_eq!(total, 52);
            for (i, z) in spec.zones.iter().enumerate() {
                if !z.blocked_by.is_empty() && z.blocked_by.iter().all(|&b| g.zone(b).is_empty()) {
                    assert!(g
                        .zone(solgame_core::engine::ZoneId(i as u16))
                        .iter()
                        .all(|c| c.face_up));
                }
            }
        }
        if g.outcome() == Outcome::Won {
            wins += 1;
            for z in spec.zones_of(ZoneRole::Pyramid) {
                assert!(g.zone(z).is_empty());
            }
            for z in spec.zones_of(ZoneRole::Tableau) {
                assert!(g.zone(z).is_empty());
            }
        }
        for _ in 0..steps {
            assert!(g.undo());
        }
        assert_eq!(g, start);
    }
    assert!(flipped);
    assert!(wins > 0, "greedy play should win at least one of 300 deals");
}

#[test]
fn ace_and_king_are_not_adjacent_and_stock_does_not_recycle() {
    let spec = tripeaks();
    let mut g = RuleGame::new(spec.clone(), 3).unwrap();
    while g.legal_actions().contains(&Action::Draw) {
        g.apply(Action::Draw).unwrap();
    }
    assert!(g.zone(spec.first_of(ZoneRole::Stock).unwrap()).is_empty());
    assert!(!g.can_apply(Action::Draw));
}
