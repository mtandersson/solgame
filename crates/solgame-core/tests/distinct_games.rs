//! The catalogue has no game twice under two names.
use solgame_core::engine::{registry, DealStep, Game as _, MaxRun, ZoneRole};

/// Everything a player can tell a game by: its rules, piles and opening.
fn fingerprint(entry: &registry::Entry) -> String {
    let mut spec = entry.spec().clone();
    let game = entry.start(1).unwrap();
    let mut piles: Vec<_> = game
        .view()
        .zones
        .iter()
        .zip(&spec.zones)
        .map(|(pile, zone)| {
            let faces: Vec<_> = pile.cards.iter().map(|card| card.face_up).collect();
            let start: Vec<_> = pile
                .cards
                .iter()
                .filter(|_| pile.role == ZoneRole::Foundation)
                .map(|card| card.card.rank)
                .collect();
            // Full suits fit every home, so its limit tells nothing.
            let room = zone.capacity.filter(|&most| most != 13);
            format!(
                "{:?} {room:?} {:?} {:?} {faces:?} {start:?} {:?} {:?}",
                pile.role,
                zone.empty_override,
                zone.onto_override,
                zone.starts_over.map(|over| over.in_suit),
                (
                    zone.refilled_by.len(),
                    zone.blocked_by.len(),
                    zone.runs_only,
                    zone.sleeps_until.is_some(),
                    zone.ranks,
                    zone.one_way,
                    zone.vanishes
                )
            )
        })
        .collect();
    piles.sort();
    for rule in &mut spec.rules {
        if matches!(rule.max_run, MaxRun::One | MaxRun::OneWithEmptyBuffers) {
            // A single card has no run to follow.
            rule.run = rule.onto;
        }
    }
    let mut rules: Vec<_> = spec.rules.iter().map(|rule| format!("{rule:?}")).collect();
    rules.sort();
    // Cards with a place of their own, such as Kings at the bottom, and gaps.
    let sunk = |step: &&DealStep| {
        matches!(
            step,
            DealStep::StableRankFirst { .. }
                | DealStep::CardToDeckEnd { .. }
                | DealStep::Slots { .. }
        )
    };
    let sunk: Vec<_> = spec.deal.iter().filter(sunk).collect();
    format!(
        "{} {:?} {:?} {sunk:?} {piles:?} {rules:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?}",
        spec.decks,
        spec.run_suits,
        (
            &spec.left_out,
            spec.home_order,
            (spec.course, spec.builds_last),
            (
                spec.opens_from,
                spec.refills_once,
                spec.heads,
                spec.wakes_reserves
            ),
            &spec.reach,
        ),
        spec.stock,
        spec.deal_row,
        spec.collect,
        spec.pair,
        spec.refill,
        spec.compaction,
        (
            &spec.gather,
            spec.rotations,
            spec.jokers,
            spec.hands,
            spec.names_last_card,
            spec.removes_when_full,
            spec.most_draws,
            spec.gap_grid(),
            spec.drops_down
        ),
        (spec.allows_buried_draw(), spec.raise_buried),
    )
}

#[test]
fn no_two_games_have_the_same_rules() {
    let mut seen = std::collections::HashMap::new();
    for entry in registry::entries() {
        let id = entry.spec().id.as_str().to_owned();
        if let Some(other) = seen.insert(fingerprint(entry), id.clone()) {
            panic!("{id} is {other} under another name");
        }
    }
}
