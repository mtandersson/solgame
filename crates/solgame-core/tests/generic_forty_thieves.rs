use std::collections::{BTreeSet, HashMap};

use solgame_core::engine::{
    forty_thieves::{forty_thieves, FORTY_THIEVES},
    registry,
    save::SaveGame,
    Action, Game as _, IllegalMove, RuleGame, ZoneRole,
};

fn assert_full_deck(game: &RuleGame) {
    let mut ids = BTreeSet::new();
    let mut faces = HashMap::new();
    for zone in game.view().zones {
        for card in zone.cards {
            assert!(ids.insert(card.instance.0));
            *faces.entry(card.card).or_insert(0) += 1;
        }
    }
    let decks = game.spec().decks as usize;
    assert_eq!(ids, (0..52 * decks).collect());
    assert_eq!(faces.len(), 52);
    assert!(faces.values().all(|&count| count == decks));
}

#[test]
fn forty_thieves_exact_deal_and_one_pass_replay_preserve_duplicate_instances() {
    let mut game = RuleGame::new(forty_thieves(), 33).unwrap();
    let initial = game.clone();
    let entry = registry::lookup_str(FORTY_THIEVES).unwrap();
    assert_eq!(entry.start(33).unwrap(), initial);
    let columns = game.spec().zones_of(ZoneRole::Tableau);
    let foundations = game.spec().zones_of(ZoneRole::Foundation);
    let stock = game.spec().first_of(ZoneRole::Stock).unwrap();
    let waste = game.spec().first_of(ZoneRole::Waste).unwrap();
    assert_eq!(columns.len(), 10);
    assert_eq!(foundations.len(), 8);
    assert!(foundations.iter().all(|&zone| game.zone(zone).is_empty()));
    assert!(game.zone(waste).is_empty());
    let fixture: Vec<Vec<usize>> = include_str!("fixtures/forty-thieves-seed-33.instances")
        .lines()
        .map(|line| {
            line.split_whitespace()
                .map(|n| n.parse().unwrap())
                .collect()
        })
        .collect();
    for (&col, ids) in columns.iter().zip(&fixture) {
        assert_eq!(game.zone(col).len(), 4);
        assert!(game.zone(col).iter().all(|card| card.face_up));
        assert_eq!(
            game.zone(col)
                .iter()
                .map(|card| card.instance.0)
                .collect::<Vec<_>>(),
            *ids
        );
    }
    assert_eq!(game.zone(stock).len(), 64);
    assert!(game.zone(stock).iter().all(|card| !card.face_up));
    assert_eq!(
        game.zone(stock)
            .iter()
            .rev()
            .map(|card| card.instance.0)
            .collect::<Vec<_>>(),
        fixture[10]
    );
    assert_full_deck(&game);

    let mv = |from, to| Action::Move { from, to, count: 1 };
    let a = *game.zone(columns[0]).last().unwrap();
    let b = *game.zone(columns[6]).last().unwrap();
    assert_eq!(a.card, b.card);
    assert_ne!(a.instance, b.instance);
    let mut actions = vec![
        mv(columns[0], foundations[0]),
        mv(columns[6], foundations[7]),
        mv(columns[2], columns[7]),
    ];
    assert!(!game.can_apply(mv(columns[5], columns[8]))); // Descending, wrong suit.
    assert!(!game.can_apply(mv(columns[3], foundations[0]))); // Not an ace.
    for &action in &actions {
        game.apply(action).unwrap();
        assert_full_deck(&game);
    }
    assert_eq!(game.zone(foundations[0]), &[a]);
    assert_eq!(game.zone(foundations[7]), &[b]);
    assert!(!game.can_apply(mv(foundations[0], columns[6])));
    assert!(!game.can_lift(columns[7], 2)); // A fitted pair still moves one at a time.
    let mut played_waste = 0;
    for (offset, &id) in fixture[10].iter().enumerate() {
        game.apply(Action::Draw).unwrap();
        actions.push(Action::Draw);
        let last = game.zone(waste).last().unwrap();
        assert_eq!(last.instance.0, id);
        assert!(last.face_up);
        assert_eq!(game.zone(waste).len(), offset + 1 - played_waste);
        assert_eq!(game.zone(stock).len(), 63 - offset);
        if id == 13 {
            let third_ace = *last;
            assert!(!game.can_lift(waste, 2));
            assert!(!game.can_apply(mv(waste, foundations[0])));
            let action = mv(waste, foundations[1]);
            game.apply(action).unwrap();
            actions.push(action);
            played_waste += 1;
            assert_eq!(game.zone(foundations[1]), &[third_ace]);
        }
        assert_full_deck(&game);
    }
    assert_eq!(game.apply(Action::Draw), Err(IllegalMove::NoRedeals));

    let mut save = SaveGame::new(game.deal_id());
    save.actions = actions;
    let decoded = SaveGame::decode(&save.encode().unwrap()).unwrap();
    assert_eq!(decoded, save);
    let mut resumed = decoded.replay().unwrap();
    assert_eq!(resumed, game);
    for _ in 0..save.actions.len() {
        assert!(game.undo());
        assert!(resumed.undo());
        assert_eq!(resumed, game);
        assert_full_deck(&game);
    }
    assert!(!game.undo());
    assert_eq!(game.view(), initial.view());
    for _ in 0..save.actions.len() {
        assert!(game.redo());
        assert_full_deck(&game);
    }
    assert!(!game.redo());
    assert_eq!(game.view(), decoded.replay().unwrap().view());
}

#[test]
fn copper_gate_moves_alternating_runs_and_replays_its_own_deal() {
    let mut game = registry::lookup_str("copper-gate")
        .unwrap()
        .start(33)
        .unwrap();
    let cols = game.spec().zones_of(ZoneRole::Tableau);
    let mv = |a: usize, b: usize| Action::Move {
        from: cols[a],
        to: cols[b],
        count: 1,
    };
    assert!(!game.can_apply(mv(2, 7)));
    game.apply(mv(6, 7)).unwrap();
    assert!(game.can_lift(cols[7], 2));
    let mut save = SaveGame::new(game.deal_id());
    save.actions.push(mv(6, 7));
    for _ in 0..64 {
        game.apply(Action::Draw).unwrap();
        save.actions.push(Action::Draw);
    }
    assert_eq!(game.apply(Action::Draw), Err(IllegalMove::NoRedeals));
    assert_eq!(
        SaveGame::decode(&save.encode().unwrap())
            .unwrap()
            .replay()
            .unwrap(),
        game
    );
    assert_full_deck(&game);
}

#[test]
fn silk_road_opening_and_replay() {
    let mut game = registry::lookup_str("silk-road")
        .unwrap()
        .start(33)
        .unwrap();
    let columns = game.spec().zones_of(ZoneRole::Tableau);
    assert_eq!(
        columns
            .iter()
            .map(|&z| game.zone(z).len())
            .collect::<Vec<_>>(),
        [4, 4, 4, 4, 4, 4, 4, 4, 4, 4]
    );
    let waste = game.spec().first_of(ZoneRole::Waste).unwrap();
    let mut save = SaveGame::new(game.deal_id());
    game.apply(Action::Draw).unwrap();
    save.actions.push(Action::Draw);
    assert_eq!(game.zone(waste).len(), 1);
    let transfer = Action::Move {
        from: columns[2],
        to: columns[7],
        count: 1,
    };
    game.apply(transfer).unwrap();
    save.actions.push(transfer);
    assert!(game.can_lift(columns[7], 2));
    assert_eq!(save.replay().unwrap(), game);
    assert_full_deck(&game);
}

fn check_refill(id: &str, source: ZoneRole) {
    let mut game = registry::lookup_str(id).unwrap().start(33).unwrap();
    game.apply(Action::Draw).unwrap();
    let before = game.clone();
    let from = game
        .spec()
        .zones_of(ZoneRole::Tableau)
        .into_iter()
        .find(|&col| game.zone(col).len() == 1)
        .unwrap();
    let to = game.spec().first_of(ZoneRole::Cell).unwrap();
    let supply = game.spec().first_of(source).unwrap();
    let mut top = *game.zone(supply).last().unwrap();
    top.face_up = true;
    let action = Action::Move { from, to, count: 1 };
    game.apply(action).unwrap();
    assert_eq!(game.zone(from), &[top]);
    assert_eq!(
        game.zone(supply),
        &before.zone(supply)[..before.zone(supply).len() - 1]
    );
    if source == ZoneRole::Stock {
        assert!(game.zone(supply).iter().all(|card| !card.face_up));
    }
    assert!(game.undo());
    assert_eq!(game.view(), before.view());
    assert!(game.redo());
    let mut save = SaveGame::new(game.deal_id());
    save.actions = vec![Action::Draw, action];
    assert_eq!(save.replay().unwrap(), game);
}

fn check_cells(id: &str, count: usize) {
    let mut game = registry::lookup_str(id).unwrap().start(33).unwrap();
    let cells = game.spec().zones_of(ZoneRole::Cell);
    assert_eq!(cells.len(), count);
    let columns = game.spec().zones_of(ZoneRole::Tableau);
    let mut save = SaveGame::new(game.deal_id());
    for (i, &to) in cells.iter().enumerate() {
        let action = Action::Move {
            from: columns[i],
            to,
            count: 1,
        };
        game.apply(action).unwrap();
        save.actions.push(action);
        assert!(!game.can_apply(Action::Move {
            from: columns[9],
            to,
            count: 1
        }));
    }
    assert_eq!(save.replay().unwrap(), game);
    assert_full_deck(&game);
}

fn check_table(
    id: &str,
    heights: [usize; 10],
    visible: usize,
    draw: usize,
    passes: usize,
    accepts: impl Fn(solgame_core::Card, solgame_core::Card) -> bool,
) {
    let mut game = registry::lookup_str(id).unwrap().start(33).unwrap();
    let columns = game.spec().zones_of(ZoneRole::Tableau);
    for (&from, height) in columns.iter().zip(heights) {
        let pile = game.zone(from);
        assert_eq!(pile.len(), height);
        assert_eq!(
            pile.iter().filter(|card| card.face_up).count(),
            height.min(visible)
        );
        for &to in &columns {
            if from == to {
                continue;
            }
            let a = pile.last().unwrap().card;
            let b = game.zone(to).last().unwrap().card;
            assert_eq!(
                game.can_apply(Action::Move { from, to, count: 1 }),
                accepts(a, b),
                "{id}: {a:?} onto {b:?}"
            );
        }
    }
    let stock = 52 * game.spec().decks as usize - heights.iter().sum::<usize>();
    let mut save = SaveGame::new(game.deal_id());
    if passes == 0 {
        assert!(game.spec().first_of(ZoneRole::Waste).is_none());
        assert!(!game.can_apply(Action::Draw));
        for row in 0..stock.div_ceil(draw) {
            game.apply(Action::DealRow).unwrap();
            save.actions.push(Action::DealRow);
            for (i, &col) in columns.iter().enumerate() {
                assert_eq!(
                    game.zone(col).len(),
                    heights[i] + row + usize::from(row * draw + i < stock)
                );
                assert!(game.zone(col).last().unwrap().face_up);
            }
        }
        assert!(!game.can_apply(Action::DealRow));
    } else {
        for _ in 0..(stock.div_ceil(draw) + 1) * passes - 1 {
            game.apply(Action::Draw).unwrap();
            save.actions.push(Action::Draw);
        }
        assert_eq!(game.apply(Action::Draw), Err(IllegalMove::NoRedeals));
    }
    assert_full_deck(&game);
    assert_eq!(save.replay().unwrap(), game);
}

#[test]
fn switchback_opening_and_replay() {
    check_table(
        "switchback",
        [2, 3, 4, 5, 6, 6, 5, 4, 3, 2],
        6,
        1,
        1,
        |a, b| a.rank.value().abs_diff(b.rank.value()) == 1 && a.suit.is_red() != b.suit.is_red(),
    );
}

#[test]
fn moon_ladder_opening_and_replay() {
    check_table(
        "moon-ladder",
        [5, 4, 3, 2, 2, 3, 4, 5, 6, 6],
        2,
        2,
        2,
        |a, b| a.rank.value() == b.rank.value() + 1 && a.suit.is_red() == b.suit.is_red(),
    );
}

#[test]
fn painted_steps_opening_and_replay() {
    check_table(
        "painted-steps",
        [1, 2, 3, 4, 5, 6, 7, 6, 5, 4],
        2,
        3,
        3,
        |a, b| a.rank.value() + 1 == b.rank.value() && a.suit.is_red() == b.suit.is_red(),
    );
}

#[test]
fn tidal_ring_opening_and_replay() {
    check_table(
        "tidal-ring",
        [5, 5, 5, 5, 5, 5, 5, 5, 5, 5],
        5,
        1,
        1,
        |a, b| a.rank.value() % 13 + 1 == b.rank.value(),
    );
}

#[test]
fn high_meadow_opening_and_replay() {
    check_table(
        "high-meadow",
        [7, 6, 5, 4, 3, 2, 3, 4, 5, 6],
        1,
        1,
        2,
        |a, b| a.rank.value() == b.rank.value() + 1,
    );
}

#[test]
fn harbor_lights_opening_and_replay() {
    check_table(
        "harbor-lights",
        [3, 5, 3, 5, 3, 5, 3, 5, 3, 5],
        3,
        2,
        3,
        |a, b| a.rank.value().abs_diff(b.rank.value()) == 1 && a.suit == b.suit,
    );
}

#[test]
fn snow_bridge_opening_and_replay() {
    check_table(
        "snow-bridge",
        [6, 5, 4, 3, 2, 1, 2, 3, 4, 5],
        1,
        1,
        3,
        |a, b| a.rank.value() + 1 == b.rank.value() && a.suit.is_red() != b.suit.is_red(),
    );
}

#[test]
fn mirror_hall_opening_and_replay() {
    check_table(
        "mirror-hall",
        [6, 6, 6, 4, 4, 4, 4, 6, 6, 6],
        3,
        3,
        2,
        |a, b| a.rank.value() == b.rank.value() + 1 && a.suit.is_red() != b.suit.is_red(),
    );
}

#[test]
fn pocket_parade_opening_and_replay() {
    check_cells("pocket-parade", 2);
    check_table(
        "pocket-parade",
        [3, 3, 3, 3, 3, 3, 3, 3, 3, 3],
        3,
        1,
        1,
        |a, b| a.rank.value() + 1 == b.rank.value() && a.suit == b.suit,
    );
}

#[test]
fn kingfisher_opening_and_replay() {
    check_cells("kingfisher", 1);
    check_table(
        "kingfisher",
        [4, 3, 2, 1, 2, 2, 1, 2, 3, 4],
        1,
        1,
        2,
        |a, b| a.rank.value() == b.rank.value() + 1 && a.suit == b.suit,
    );
}

#[test]
fn glass_arcade_opening_and_replay() {
    check_cells("glass-arcade", 4);
    check_table(
        "glass-arcade",
        [4, 2, 4, 2, 4, 2, 4, 2, 4, 2],
        4,
        2,
        2,
        |a, b| a.rank.value().abs_diff(b.rank.value()) == 1 && a.suit.is_red() == b.suit.is_red(),
    );
}

#[test]
fn lantern_walk_opening_and_replay() {
    check_cells("lantern-walk", 1);
    check_table(
        "lantern-walk",
        [1, 2, 3, 4, 5, 5, 4, 3, 2, 1],
        1,
        3,
        2,
        |a, b| a.rank.value() % 13 + 1 == b.rank.value() && a.suit.is_red() != b.suit.is_red(),
    );
}

#[test]
fn three_keys_opening_and_replay() {
    check_cells("three-keys", 3);
    check_table(
        "three-keys",
        [5, 4, 3, 2, 1, 2, 3, 4, 5, 4],
        2,
        1,
        1,
        |a, b| a.rank.value() + 1 == b.rank.value(),
    );
}

#[test]
fn silver_spire_opening_and_replay() {
    check_cells("silver-spire", 2);
    check_table(
        "silver-spire",
        [1, 1, 2, 2, 3, 3, 4, 4, 5, 5],
        1,
        1,
        3,
        |a, b| a.rank.value() % 13 + 1 == b.rank.value() && a.suit == b.suit,
    );
}

#[test]
fn crown_relay_opening_and_replay() {
    check_cells("crown-relay", 2);
    check_table(
        "crown-relay",
        [5, 4, 3, 2, 1, 2, 3, 4, 5, 6],
        2,
        3,
        1,
        |a, b| a.rank.value().abs_diff(b.rank.value()) == 1,
    );
}

#[test]
fn redwood_trail_opening_and_replay() {
    check_cells("redwood-trail", 3);
    check_table(
        "redwood-trail",
        [2, 2, 2, 4, 4, 4, 4, 2, 2, 2],
        1,
        2,
        3,
        |a, b| a.rank.value() + 1 == b.rank.value() && a.suit.is_red() == b.suit.is_red(),
    );
}

#[test]
fn north_wind_opening_and_replay() {
    check_cells("north-wind", 4);
    check_table(
        "north-wind",
        [6, 5, 4, 3, 2, 1, 1, 2, 3, 4],
        3,
        2,
        2,
        |a, b| a.rank.value() == b.rank.value() + 1 && a.suit.is_red() != b.suit.is_red(),
    );
}

#[test]
fn amber_lock_opening_and_replay() {
    check_cells("amber-lock", 1);
    check_table(
        "amber-lock",
        [4, 1, 4, 1, 4, 1, 4, 1, 4, 1],
        1,
        1,
        2,
        |a, b| a.rank.value() % 13 + 1 == b.rank.value() && a.suit.is_red() == b.suit.is_red(),
    );
}

#[test]
fn rainfall_opening_and_replay() {
    check_cells("rainfall", 2);
    check_table(
        "rainfall",
        [2, 2, 2, 2, 2, 2, 2, 2, 2, 2],
        1,
        10,
        0,
        |a, b| a.rank.value() + 1 == b.rank.value() && a.suit.is_red() != b.suit.is_red(),
    );
}

#[test]
fn sunrise_ridge_opening_and_replay() {
    check_cells("sunrise-ridge", 3);
    check_table(
        "sunrise-ridge",
        [1, 2, 3, 4, 5, 5, 4, 3, 2, 1],
        2,
        10,
        0,
        |a, b| a.rank.value() == b.rank.value() + 1 && a.suit == b.suit,
    );
}

#[test]
fn crosscurrent_opening_and_replay() {
    check_cells("crosscurrent", 1);
    check_table(
        "crosscurrent",
        [3, 1, 2, 4, 3, 1, 2, 4, 3, 1],
        1,
        10,
        0,
        |a, b| a.rank.value().abs_diff(b.rank.value()) == 1 && a.suit.is_red() != b.suit.is_red(),
    );
}

#[test]
fn stone_orchard_opening_and_replay() {
    check_cells("stone-orchard", 4);
    check_table(
        "stone-orchard",
        [3, 3, 3, 3, 3, 3, 3, 3, 3, 3],
        2,
        10,
        0,
        |a, b| a.rank.value() + 1 == b.rank.value() && a.suit.is_red() == b.suit.is_red(),
    );
}

#[test]
fn kings_ferry_opening_and_replay() {
    check_cells("kings-ferry", 2);
    check_table(
        "kings-ferry",
        [4, 3, 2, 1, 1, 2, 1, 2, 3, 4],
        1,
        10,
        0,
        |a, b| a.rank.value() == b.rank.value() + 1,
    );
}

#[test]
fn spiral_court_opening_and_replay() {
    check_cells("spiral-court", 3);
    check_table(
        "spiral-court",
        [2, 2, 2, 3, 3, 3, 3, 2, 2, 2],
        3,
        10,
        0,
        |a, b| a.rank.value() % 13 + 1 == b.rank.value() && a.suit == b.suit,
    );
}

#[test]
fn slate_quarry_opening_and_replay() {
    check_cells("slate-quarry", 4);
    check_table(
        "slate-quarry",
        [4, 4, 4, 4, 2, 2, 4, 4, 4, 4],
        1,
        10,
        0,
        |a, b| a.rank.value() + 1 == b.rank.value() && a.suit == b.suit,
    );
}

#[test]
fn river_junction_opening_and_replay() {
    check_cells("river-junction", 1);
    check_table(
        "river-junction",
        [1, 1, 2, 2, 3, 3, 2, 2, 1, 1],
        2,
        10,
        0,
        |a, b| a.rank.value().abs_diff(b.rank.value()) == 1,
    );
}

#[test]
fn dawn_chorus_opening_and_replay() {
    check_cells("dawn-chorus", 3);
    check_table(
        "dawn-chorus",
        [2, 3, 2, 3, 2, 3, 2, 3, 2, 3],
        1,
        10,
        0,
        |a, b| a.rank.value() == b.rank.value() + 1 && a.suit.is_red() == b.suit.is_red(),
    );
}

#[test]
fn autumn_loop_opening_and_replay() {
    check_cells("autumn-loop", 2);
    check_table(
        "autumn-loop",
        [3, 4, 5, 4, 3, 3, 4, 5, 4, 3],
        2,
        10,
        0,
        |a, b| a.rank.value() % 13 + 1 == b.rank.value() && a.suit.is_red() != b.suit.is_red(),
    );
}

#[test]
fn spring_well_opening_and_replay() {
    check_refill("spring-well", ZoneRole::Waste);
    check_cells("spring-well", 2);
    check_table(
        "spring-well",
        [1, 2, 3, 4, 4, 3, 2, 1, 2, 3],
        1,
        1,
        1,
        |a, b| a.rank.value() + 1 == b.rank.value() && a.suit.is_red() != b.suit.is_red(),
    );
}

#[test]
fn royal_fountain_opening_and_replay() {
    check_refill("royal-fountain", ZoneRole::Waste);
    check_cells("royal-fountain", 3);
    check_table(
        "royal-fountain",
        [4, 3, 2, 1, 1, 2, 3, 4, 5, 4],
        2,
        3,
        2,
        |a, b| a.rank.value() == b.rank.value() + 1 && a.suit.is_red() == b.suit.is_red(),
    );
}

#[test]
fn archipelago_opening_and_replay() {
    check_refill("archipelago", ZoneRole::Waste);
    check_cells("archipelago", 4);
    check_table(
        "archipelago",
        [1, 5, 1, 5, 1, 5, 1, 5, 1, 5],
        1,
        2,
        3,
        |a, b| a.rank.value().abs_diff(b.rank.value()) == 1 && a.suit == b.suit,
    );
}

#[test]
fn echo_chamber_opening_and_replay() {
    check_refill("echo-chamber", ZoneRole::Waste);
    check_cells("echo-chamber", 1);
    check_table(
        "echo-chamber",
        [5, 4, 3, 2, 1, 1, 2, 3, 4, 5],
        5,
        1,
        1,
        |a, b| a.rank.value() % 13 + 1 == b.rank.value() && a.suit.is_red() == b.suit.is_red(),
    );
}

#[test]
fn garden_maze_opening_and_replay() {
    check_refill("garden-maze", ZoneRole::Waste);
    check_cells("garden-maze", 2);
    check_table(
        "garden-maze",
        [3, 3, 1, 1, 3, 3, 1, 1, 3, 3],
        2,
        3,
        1,
        |a, b| a.rank.value().abs_diff(b.rank.value()) == 1,
    );
}

#[test]
fn hidden_brook_opening_and_replay() {
    check_refill("hidden-brook", ZoneRole::Stock);
    check_cells("hidden-brook", 2);
    check_table(
        "hidden-brook",
        [1, 2, 3, 4, 4, 3, 4, 3, 2, 1],
        1,
        1,
        1,
        |a, b| a.rank.value() + 1 == b.rank.value() && a.suit == b.suit,
    );
}

#[test]
fn sun_vault_opening_and_replay() {
    check_refill("sun-vault", ZoneRole::Stock);
    check_cells("sun-vault", 1);
    check_table(
        "sun-vault",
        [1, 4, 2, 3, 1, 4, 2, 3, 1, 4],
        2,
        2,
        2,
        |a, b| a.rank.value() == b.rank.value() + 1 && a.suit.is_red() != b.suit.is_red(),
    );
}

#[test]
fn twin_falls_opening_and_replay() {
    check_refill("twin-falls", ZoneRole::Stock);
    check_cells("twin-falls", 2);
    check_table(
        "twin-falls",
        [1, 2, 3, 4, 5, 4, 3, 2, 1, 2],
        2,
        3,
        2,
        |a, b| a.rank.value().abs_diff(b.rank.value()) == 1 && a.suit.is_red() == b.suit.is_red(),
    );
}

#[test]
fn turning_mill_opening_and_replay() {
    check_refill("turning-mill", ZoneRole::Stock);
    check_cells("turning-mill", 4);
    check_table(
        "turning-mill",
        [3, 2, 1, 2, 3, 4, 5, 4, 3, 2],
        1,
        1,
        3,
        |a, b| a.rank.value() % 13 + 1 == b.rank.value(),
    );
}

#[test]
fn evening_star_opening_and_replay() {
    check_refill("evening-star", ZoneRole::Stock);
    check_cells("evening-star", 3);
    check_table(
        "evening-star",
        [1, 2, 3, 4, 3, 2, 1, 4, 3, 2],
        2,
        2,
        1,
        |a, b| a.rank.value() == b.rank.value() + 1 && a.suit == b.suit,
    );
}

#[test]
fn floradora_and_napoleons_square_use_distinct_two_deck_rules() {
    for (id, seed, cols, height, stock_count, first_draw) in [
        ("floradora", 0, 6, 6, 68, 84),
        ("napoleons-square", 2, 12, 4, 56, 102),
    ] {
        let mut game = registry::lookup_str(id).unwrap().start(seed).unwrap();
        let initial = game.clone();
        let columns = game.spec().zones_of(ZoneRole::Tableau);
        let homes = game.spec().zones_of(ZoneRole::Foundation);
        let stock = game.spec().first_of(ZoneRole::Stock).unwrap();
        let waste = game.spec().first_of(ZoneRole::Waste).unwrap();
        let floradora = id == "floradora";
        assert_eq!(columns.len(), cols);
        assert_eq!(homes.len(), if floradora { 9 } else { 8 });
        for column in &columns {
            assert_eq!(game.zone(*column).len(), height);
            assert!(game.zone(*column).iter().all(|card| card.face_up));
        }
        assert!(game.zone(waste).is_empty());
        assert_eq!(game.zone(stock).len(), stock_count);
        assert_full_deck(&game);
        let mv = |from, to, count| Action::Move { from, to, count };
        if floradora {
            assert!(game.can_apply(mv(columns[2], columns[0], 1)));
            assert!(!game.can_apply(mv(columns[2], homes[8], 1)));
            assert!(!game.can_apply(mv(columns[0], homes[0], 1)));
            assert_eq!(
                game.spec().zones[usize::from(homes[0].0)].capacity,
                Some(12)
            );
            assert_eq!(game.spec().zones[usize::from(homes[8].0)].capacity, Some(8));
        }
        let action = if floradora {
            mv(columns[0], homes[8], 1)
        } else {
            mv(columns[9], columns[3], 2)
        };
        game.apply(action).unwrap();
        if floradora {
            assert_eq!(game.zone(homes[8])[0].instance.0, 25);
            assert!(!game.can_apply(mv(homes[8], columns[0], 1)));
        } else {
            let cards = game.zone(columns[3]);
            assert_eq!(cards[cards.len() - 2].instance.0, 88);
            assert_eq!(cards.last().unwrap().instance.0, 35);
        }
        let mut save = SaveGame::new(game.deal_id());
        save.actions.push(action);
        for n in 0..stock_count {
            game.apply(Action::Draw).unwrap();
            save.actions.push(Action::Draw);
            if n == 0 {
                assert_eq!(game.zone(waste).last().unwrap().instance.0, first_draw);
            }
        }
        assert_eq!(game.apply(Action::Draw), Err(IllegalMove::NoRedeals));
        assert_eq!(
            SaveGame::decode(&save.encode().unwrap())
                .unwrap()
                .replay()
                .unwrap(),
            game
        );
        for _ in &save.actions {
            assert!(game.undo());
        }
        assert_eq!(game.view(), initial.view());
    }
}

#[test]
fn three_classic_stock_games_have_distinct_openings_and_single_moves() {
    for (id, w, h, remain, first, from, to, instances) in [
        ("busy-aces", 12, 1, 92, 96, 4, 5, (47, 48)),
        ("famous-fifty", 10, 5, 54, 89, 4, 3, (71, 72)),
        ("streets", 10, 4, 64, 42, 2, 0, (102, 25)),
    ] {
        let entry = registry::lookup_str(id).unwrap();
        let mut game = entry.start(0).unwrap();
        let initial = game.clone();
        let cols = game.spec().zones_of(ZoneRole::Tableau);
        let homes = game.spec().zones_of(ZoneRole::Foundation);
        let stock = game.spec().first_of(ZoneRole::Stock).unwrap();
        let waste = game.spec().first_of(ZoneRole::Waste).unwrap();
        assert_eq!(cols.len(), w);
        assert!(cols
            .iter()
            .all(|&z| game.zone(z).len() == h && game.zone(z).iter().all(|x| x.face_up)));
        assert_eq!(homes.len(), 8);
        assert!(homes.iter().all(|&z| game.zone(z).is_empty()));
        assert!(game.zone(waste).is_empty());
        assert_eq!(game.zone(stock).len(), remain);
        assert_full_deck(&game);
        let mv = |a: usize, b: usize| Action::Move {
            from: cols[a],
            to: cols[b],
            count: 1,
        };
        assert_eq!(
            (
                game.zone(cols[from]).last().unwrap().instance.0,
                game.zone(cols[to]).last().unwrap().instance.0
            ),
            instances
        );
        if id == "busy-aces" {
            assert!(!game.can_apply(mv(4, 0)));
        } else if id == "famous-fifty" {
            assert!(!game.can_apply(mv(9, 2)));
        } else {
            assert!(!entry.start(1).unwrap().can_apply(mv(9, 1)));
        }
        let packed = match id {
            "famous-fifty" => Some((1, 5, 7)),
            "streets" => Some((5, 5, 8)),
            _ => None,
        };
        if let Some((seed, a, b)) = packed {
            assert!(!entry.start(seed).unwrap().can_apply(Action::Move {
                from: cols[a],
                to: cols[b],
                count: 2
            }));
        }
        let mut save = SaveGame::new(game.deal_id());
        game.apply(mv(from, to)).unwrap();
        save.actions.push(mv(from, to));
        for n in 0..remain {
            game.apply(Action::Draw).unwrap();
            save.actions.push(Action::Draw);
            if n == 0 {
                assert_eq!(game.zone(waste).last().unwrap().instance.0, first);
            }
        }
        assert_eq!(game.apply(Action::Draw), Err(IllegalMove::NoRedeals));
        assert_eq!(
            SaveGame::decode(&save.encode().unwrap())
                .unwrap()
                .replay()
                .unwrap(),
            game
        );
        for _ in &save.actions {
            assert!(game.undo());
        }
        assert_eq!(game.view(), initial.view());
    }
}
