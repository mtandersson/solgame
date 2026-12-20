//! Catalog-wide desktop Auto audit. "Proof route" is not a guarantee of
//! progress on a particular deal; see docs/auto-coverage.md.
use solgame_app::{
    generic_table::GenericTable,
    spec_game::{SpecGame, NATIVE_IDS},
};
use solgame_core::engine::{assist, registry, Game as _, GameSpec, MaxRun, WinRule, ZoneRole};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum ProofRoute {
    Foundation,
    Removal,
    Target,
    Collection,
    PileMerge,
    GapGrid,
    NoRoute,
}

// Audit the capabilities of the installed GenericTable planner, not the
// capabilities a future planner could have. This is intentionally test-only.
fn classify(spec: &GameSpec) -> ProofRoute {
    use ZoneRole::*;
    if spec.first_of(Foundation).is_some() {
        let eligible_foundation_source = spec
            .rules
            .iter()
            .any(|rule| rule.to == Foundation && matches!(rule.from, Tableau | Waste | Cell));
        return if eligible_foundation_source {
            ProofRoute::Foundation
        } else if spec.collect.is_some() {
            ProofRoute::Collection
        } else {
            ProofRoute::NoRoute
        };
    }
    if let Some(pair) = &spec.pair {
        return if pair.to == Discard && spec.first_of(Discard).is_some() {
            ProofRoute::Removal
        } else {
            ProofRoute::NoRoute
        };
    }
    if matches!(spec.win, WinRule::ZonesEmpty(Tableau | Pyramid))
        && matches!(spec.zones_of(Waste).as_slice(), [_])
        && !spec.rules.is_empty()
        && spec.rules.iter().all(|rule| {
            matches!(rule.from, Tableau | Pyramid)
                && rule.to == Waste
                && rule.max_run == MaxRun::One
        })
        && spec.refill.is_none()
        && spec.collect.is_none()
        && spec.compaction.is_none()
        && spec.deal_row.is_none()
        && spec.clock.is_none()
    {
        ProofRoute::Target
    } else if assist::supports_pile_merge_finish(spec) {
        ProofRoute::PileMerge
    } else if spec.gap_redeals().is_some() {
        ProofRoute::GapGrid
    } else {
        ProofRoute::NoRoute
    }
}

#[test]
fn shared_desktop_auto_toggles_and_audits_every_current_registry_entry() {
    let mut groups = std::collections::BTreeMap::<ProofRoute, Vec<_>>::new();
    assert_eq!(
        registry::entries().len(),
        NATIVE_IDS.len() + SpecGame::all().len()
    );
    for spec_game in SpecGame::all() {
        let id = spec_game.id();
        let mut table = GenericTable::new(id, 5).unwrap();
        let route = classify(table.game.spec());
        groups.entry(route).or_default().push(id);
        assert!(!table.autoplay_enabled(), "{id}");
        table.toggle_autoplay();
        assert!(table.autoplay_enabled(), "{id}");

        let visible = table.game.view().zones.iter().all(|zone| {
            (zone.role != ZoneRole::Stock || zone.cards.is_empty())
                && zone.cards.iter().all(|card| card.face_up)
        });
        let expected = if visible {
            match route {
                ProofRoute::Foundation => assist::finish_plan(&table.game),
                ProofRoute::Removal => assist::removal_finish_plan(&table.game),
                ProofRoute::Target => assist::target_finish_plan(&table.game),
                ProofRoute::Collection => assist::collection_finish_plan(&table.game),
                ProofRoute::PileMerge => assist::pile_merge_finish_plan(&table.game),
                ProofRoute::GapGrid => assist::gap_finish_plan(&table.game),
                ProofRoute::NoRoute => None,
            }
            .and_then(|line| line.first().copied())
        } else {
            None
        };
        let mut after = table.game.clone();
        if let Some(action) = expected {
            after.apply(action).unwrap();
        }
        table.advance_autoplay(1., false);
        assert_eq!(table.game.view(), after.view(), "{id}: {route:?}");
        assert!(table.autoplay_enabled(), "{id}");
        table.toggle_autoplay();
        assert!(!table.autoplay_enabled(), "{id}");
    }
    // Pin the limits explicitly: a gap should be reconsidered, rather than
    // silently disappearing when rules or the planner change.
    assert_eq!(
        groups[&ProofRoute::Collection],
        ["simple-simon", "scorpion"]
    );
    assert_eq!(groups[&ProofRoute::PileMerge], ["accordion"]);
    assert_eq!(groups[&ProofRoute::GapGrid], ["gaps"]);
    assert_eq!(groups[&ProofRoute::NoRoute], ["clock", "trusty-twelve"]);
    for (route, ids) in &groups {
        println!("{route:?} ({}): {}", ids.len(), ids.join(", "));
    }
}
