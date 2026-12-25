//! Catalog-wide desktop Auto audit. "Proof route" is not a guarantee of
//! progress on a particular deal; see docs/auto-coverage.md.
use solgame_app::{
    generic_table::{GenericTable, Spot},
    spec_game::SpecGame,
};
use solgame_core::engine::{
    assist, registry, trusty_twelve::TRUSTY_TWELVE, Action, Game as _, GameSpec, MaxRun, WinRule,
    ZoneRole,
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
    if matches!(spec.win, WinRule::SortedColumns(_)) {
        return ProofRoute::Collection;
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
    } else if spec.gap_grid().is_some() {
        ProofRoute::GapGrid
    } else {
        ProofRoute::NoRoute
    }
}

#[test]
fn shared_desktop_auto_toggles_and_audits_every_current_registry_entry() {
    let mut groups = std::collections::BTreeMap::<ProofRoute, Vec<_>>::new();
    assert_eq!(registry::entries().len(), SpecGame::all().len());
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
        }
        .or_else(|| assist::safe_foundation_action(&table.game))
        .or_else(|| assist::safe_single_removal(&table.game));
        // Clock has no route to a proven finish, but also no choice to make.
        let expected = match assist::forced_reveal_action(&table.game) {
            Some(assist::ForcedReveal::Clock(turn)) => Some(turn),
            _ => expected,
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
            "spider-three-deck",
            "big-spider",
            "huge-spider",
            "triple-scorpion",
            "beetle",
            "fair-maids",
            "trillium",
            "lily",
            "chinese-spider",
            "simon-jester",
            "mrs-mop",
            "wasp",
            "scorpion-tail",
            "scorpion-head",
            "double-scorpion",
            "applegate",
            "three-blind-mice",
            "farmers-wife",
            "how-they-run",
            "spidercells",
            "simon-says",
            "yukon-kings",
            "chelicera",
            "beehive",
            "joker-scorpion",
            "inverted-spider-1suit",
            "inverted-spider-2suit",
            "inverted-spider-4suit",
            "spider-four-deck",
            "spider-3x3",
            "york",
            "big-york",
            "big-divorce",
            "very-big-divorce",
            "grandmothers-game",
            "brush",
            "brown-recluse",
            "short-tail",
            "wake-robin",
            "wake-robin-three-deck",
            "fechters-game",
            "double-russian-spider",
            "curds-and-whey",
            "miss-muffet",
            "nordic",
            "wave-motion",
            "wading-pool",
            "flow",
            "flourish",
            "ukrainian-solitaire",
            "kiev",
            "dnieper",
            "sevastopol",
            "rachel",
            "baby-spiderette",
            "long-tail",
            "spider-web",
            "scorpion-ii",
            "scorpion-towers",
            "four-stacks",
            "tabby-cat",
            "manx",
            "daddy-longlegs",
            "simplex",
            "perpetual-motion",
            "quartets",
            "foursome",
            "triple-alliance",
            "valentine",
            "arachnida",
            "harvestman",
            "trapdoor-spider",
            "the-jolly-roger",
            "eight-packs",
            "four-packs",
            "the-lucky-number",
            "triple-alliance-two-decks",
            "maine-coon",
            "open-spider",
            "simple-simon-ii",
            "autumn-leaves",
            "astrocyte"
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
    assert_eq!(
        groups[&ProofRoute::PileMerge],
        ["accordion", "twenty-three-skidoo", "accordions-revenge"]
    );
    assert_eq!(
        groups[&ProofRoute::GapGrid],
        [
            "gaps",
            "free-parking",
            "galary",
            "jungle",
            "spaces-and-aces",
            "maze",
            "double-montana",
            "double-blue-moon",
            "double-red-moon",
            "paganini-ii",
            "red-moon",
            "house-of-commons",
            "pretzel",
            "paganini"
        ]
    );
    assert_eq!(
        groups[&ProofRoute::NoRoute],
        [
            "clock",
            "trusty-twelve",
            "pile-on",
            "poker-squares",
            "poker-shuffle",
            "maverick",
            "cribbage-square",
            "cribbage-shuffle",
            "cribbage-patience",
            "fire-and-ice",
            "the-bogey",
            "devils-grip",
            "german-patience",
            "bavarian-patience",
            "kings-way",
            "eiffel-tower",
            "pas-de-deux",
            "knotty-nines",
            "sweet-sixteen",
            "up-and-up",
            "bunker",
            "circle-eight",
            "relaxed-pile-on",
            "ninety-one"
        ]
    );
    for (route, ids) in &groups {
        println!("{route:?} ({}): {}", ids.len(), ids.join(", "));
    }
}

/// Black Hole has one home that goes up and down, so every move is a choice.
#[test]
fn auto_plays_safe_cards_mid_game_and_leaves_choices() -> std::io::Result<()> {
    let homes = |table: &GenericTable| -> usize {
        table
            .game
            .spec()
            .zones_of(ZoneRole::Foundation)
            .into_iter()
            .map(|zone| table.game.zone(zone).len())
            .sum()
    };
    let has_home_move = |table: &GenericTable| {
        table
            .game
            .spec()
            .zones_of(ZoneRole::Tableau)
            .into_iter()
            .any(|zone| assist::foundation_action(&table.game, zone).is_some())
    };
    for (id, plays) in [
        ("russian", true),
        ("yukon", true),
        ("silk-road", true),
        ("alaska", true),
        ("black-hole", false),
    ] {
        let mut table = (0..200)
            .map(|seed| GenericTable::new(id, seed).unwrap())
            .find(has_home_move)
            .expect("some deal opens with an exposed ace");
        let opening = homes(&table);
        table.toggle_autoplay();
        for tick in 1..40 {
            table.advance_autoplay(f64::from(tick), false);
        }
        assert_eq!(homes(&table) > opening, plays, "{id}");
        assert_eq!(
            table.game.move_count(),
            homes(&table) - opening,
            "{id}: only home moves"
        );
        assert!(table.autoplay_enabled() && table.autoplay, "{id}");
        // Only a move of the player's own makes the deal count as started.
        assert!(!table.counts_as_played(), "{id}");
        assert_eq!(table.attempt_state().1.is_some(), plays, "{id}: autosave");
        if id == "silk-road" {
            table.draw();
            assert!(table.counts_as_played(), "{id}");
        }
    }
    Ok(())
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

#[test]
fn auto_leaves_a_card_the_player_just_took_back() -> std::io::Result<()> {
    let took_back = (0..200).any(|seed| {
        let mut table = GenericTable::new("gypsy", seed).unwrap();
        let zones = |table: &GenericTable, role| table.game.spec().zones_of(role);
        table.toggle_autoplay();
        let mut now = 1.;
        for _ in 0..12 {
            for _ in 0..20 {
                table.advance_autoplay(now, false);
                now += 1.;
            }
            let back = table.game.legal_actions().into_iter().find(|action| {
                matches!(*action, Action::Move { from, to, .. }
                    if zones(&table, ZoneRole::Foundation).contains(&from)
                        && zones(&table, ZoneRole::Tableau).contains(&to))
            });
            let Some(back) = back else {
                if table.game.can_apply(Action::Draw) {
                    table.draw();
                } else {
                    return false;
                }
                continue;
            };
            table.execute(back).unwrap();
            if assist::safe_foundation_action(&table.game).is_none() {
                return false;
            }
            let moves = table.game.move_count();
            for _ in 0..5 {
                table.advance_autoplay(now, false);
                now += 1.;
            }
            assert_eq!(table.game.move_count(), moves);
            return true;
        }
        false
    });
    assert!(took_back, "no deal reached a card that could come back");
    Ok(())
}
