//! Catalog-wide desktop Auto audit. "Proof route" is not a guarantee of
//! progress on a particular deal; see docs/auto-coverage.md.
use solgame_app::{
    generic_table::{GenericTable, Spot},
    spec_game::{SpecGame, NATIVE_IDS},
};
use solgame_core::engine::{
    assist, clock::CLOCK, registry, trusty_twelve::TRUSTY_TWELVE, Action, Game as _, GameSpec,
    MaxRun, WinRule, ZoneRole,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum ProofRoute {
    Foundation,
    FinalFan,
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
    if assist::supports_final_fan_home(spec) {
        return ProofRoute::FinalFan;
    }
    if spec.first_of(Foundation).is_some() {
        let eligible_foundation_source = spec.rules.iter().any(|rule| {
            rule.to == Foundation && matches!(rule.from, Tableau | Waste | Cell | Reserve)
        });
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
                ProofRoute::FinalFan => assist::finish_plan(&table.game).or_else(|| {
                    assist::final_fan_home_action(&table.game).map(|action| vec![action])
                }),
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
        [
            "spider-1suit",
            "spider-2suit",
            "spider-4suit",
            "spiderette",
            "simple-simon",
            "scorpion",
            "black-widow",
            "tarantula",
            "relaxed-spider",
            "will-o-the-wisp",
            "grounds-for-a-divorce",
        ]
    );
    for id in [
        "beleaguered-castle",
        "citadel",
        "chessboard",
        "castles-in-spain",
        "stronghold",
    ] {
        assert!(groups[&ProofRoute::Foundation].contains(&id), "{id}");
        assert!(
            !registry::lookup_str(id).unwrap().spec().has_manual_stock(),
            "{id}"
        );
    }
    assert_eq!(groups[&ProofRoute::FinalFan], ["trefoil"]);
    assert_eq!(groups[&ProofRoute::PileMerge], ["accordion"]);
    assert_eq!(groups[&ProofRoute::GapGrid], ["gaps"]);
    assert_eq!(groups[&ProofRoute::NoRoute], ["clock", "trusty-twelve"]);
    for (route, ids) in &groups {
        println!("{route:?} ({}): {}", ids.len(), ids.join(", "));
    }
}

fn assert_waits_without_changes(table: &mut GenericTable, start: f64) -> std::io::Result<()> {
    // Capture only visible cards and face-down placeholders. In Clock, merely
    // requesting the engine's next legal move could disclose the next rank.
    let public_board = |table: &GenericTable| {
        table
            .game
            .view()
            .zones
            .iter()
            .map(|zone| {
                zone.cards
                    .iter()
                    .map(|card| if card.face_up { Some(card.card) } else { None })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>()
    };
    let before = public_board(table);
    let history = table.save()?;
    let outcome = table.game.outcome();
    let moves = table.game.move_count();
    let can_redo = table.game.can_redo();
    for time in [start, start + 0.3, start + 0.6, start + 4.] {
        table.advance_autoplay(time, false);
        assert!(table.autoplay_enabled() && table.autoplay);
        assert_eq!(table.game.move_count(), moves);
        assert_eq!(table.game.outcome(), outcome);
        assert_eq!(table.game.can_redo(), can_redo);
        assert_eq!(public_board(table), before);
        let saved = table.save()?;
        assert_eq!(saved.actions, history.actions);
        assert_eq!(saved.attempt, history.attempt);
    }
    assert_eq!(table.message, "No proven safe automatic move.");
    Ok(())
}

#[test]
fn clock_auto_waits_without_turning_cards_but_manual_play_still_works() -> std::io::Result<()> {
    let mut table = GenericTable::new(CLOCK, 4)?;
    let exposed = |table: &GenericTable| {
        table
            .game
            .view()
            .zones
            .iter()
            .flat_map(|zone| zone.cards)
            .filter(|card| card.face_up)
            .count()
    };
    assert_eq!(exposed(&table), 0);
    table.toggle_autoplay();
    assert_waits_without_changes(&mut table, 1.)?;

    table.activate(table.focus); // The user's gesture turns one card.
    assert_eq!(table.game.move_count(), 1);
    assert_eq!(exposed(&table), 1);
    assert_eq!(table.save()?.actions.len(), 1);
    assert!(table.autoplay_enabled() && !table.autoplay);
    assert_waits_without_changes(&mut table, 10.)
}

#[test]
fn trusty_twelve_auto_waits_without_refill_but_manual_play_still_works() -> std::io::Result<()> {
    let mut table = GenericTable::new(TRUSTY_TWELVE, 0)?;
    let stock = table.game.spec().first_of(ZoneRole::Stock).unwrap();
    let columns = table.game.spec().zones_of(ZoneRole::Tableau);
    let (from, to) = (columns[2], columns[4]);
    let manual = Action::Move { from, to, count: 1 };
    assert!(table.game.can_apply(manual));
    assert_eq!(table.game.zone(stock).len(), 40);

    table.toggle_autoplay();
    assert_waits_without_changes(&mut table, 1.)?;
    table.transfer(
        Spot {
            zone: from,
            index: 0,
        },
        Spot { zone: to, index: 0 },
    );
    assert_eq!(table.game.move_count(), 1);
    assert_eq!(table.game.zone(stock).len(), 39);
    assert!(table.game.zone(from)[0].face_up);
    assert_eq!(table.game.zone(to).len(), 2);
    assert_eq!(table.save()?.actions, [manual]);
    assert!(table.autoplay_enabled() && !table.autoplay);
    assert_waits_without_changes(&mut table, 10.)?;
    assert_eq!(table.game.zone(stock).len(), 39);
    Ok(())
}
