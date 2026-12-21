//! `flip_exposed` also turns up covered zones once their covering zones empty.

use std::sync::Arc;

use solgame_core::engine::{pyramid::pyramid, Action, Event, Game as _, RuleGame};

#[test]
fn removing_covering_cards_turns_up_the_card_beneath() {
    let mut spec = (*pyramid()).clone();
    spec.flip_exposed = true;
    // Only the uncovered bottom row may be removed at the start. The
    // other rows remain face down until their covering cards leave.
    let role = solgame_core::engine::ZoneRole::Pyramid;
    let columns = spec
        .zones
        .iter()
        .filter(|z| z.role == role)
        .map(|z| (1, u8::from(z.blocked_by.is_empty())))
        .collect();
    spec.deal[0] = solgame_core::engine::DealStep::OpenTails { role, columns };
    let spec = Arc::new(spec);
    let mut flips = 0;
    for seed in 0..40 {
        let mut game = RuleGame::new(Arc::clone(&spec), seed).unwrap();
        let start = game.clone();
        let mut steps = 0;
        while let Some(action) = game
            .legal_actions()
            .into_iter()
            .find(|a| matches!(a, Action::Remove(_) | Action::Pair(..)))
        {
            let events = game.apply(action).unwrap();
            flips += events
                .iter()
                .filter(|e| matches!(e, Event::CardFlipped { .. }))
                .count();
            steps += 1;
            for (i, zone) in game.spec().zones.iter().enumerate() {
                let uncovered = zone.blocked_by.iter().all(|&b| game.zone(b).is_empty());
                if !zone.blocked_by.is_empty() && uncovered {
                    assert!(game
                        .zone(solgame_core::engine::ZoneId(i as u16))
                        .iter()
                        .all(|c| c.face_up));
                }
            }
        }
        for _ in 0..steps {
            assert!(game.undo());
        }
        assert_eq!(game, start);
    }
    assert!(flips > 0, "no card was ever uncovered");
}
