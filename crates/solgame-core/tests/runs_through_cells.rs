//! Cells carry runs: whatever a player could move from column to column by way of
//! a cell, card by card, also moves in one step, in every game with cells.

use solgame_core::engine::{registry, Action, Game as _, ZoneId, ZoneRole};

fn single(from: ZoneId, to: ZoneId) -> Action {
    Action::Move { from, count: 1, to }
}

#[test]
fn a_run_that_can_go_by_way_of_the_cells_goes_in_one_step() {
    let mut moved = Vec::new();
    for entry in registry::entries() {
        let id = entry.id().as_str();
        let spec = entry.spec();
        let (cells, columns) = (
            spec.zones_of(ZoneRole::Cell),
            spec.zones_of(ZoneRole::Tableau),
        );
        // Antares names what moves together in its rules: only cards in sequence
        // as the left half builds.
        if cells.is_empty() || id == "antares" {
            continue;
        }
        let mut found = false;
        for seed in 1..=6_usize {
            let mut game = entry.start(seed as u64).unwrap();
            for turn in 0..40 {
                for (&from, count) in columns.iter().flat_map(|c| [(c, 2), (c, 3), (c, 4)]) {
                    let open = game.zone(from).iter().rev().take(count);
                    if open.filter(|card| card.face_up).count() < count {
                        continue;
                    }
                    // All but the lowest card wait in the first cells that take them.
                    let mut parked = game.clone();
                    let mut waiting = Vec::new();
                    for _ in 1..count {
                        let cell = cells
                            .iter()
                            .find(|&&cell| parked.can_apply(single(from, cell)));
                        let Some(&cell) = cell else { break };
                        parked.apply(single(from, cell)).unwrap();
                        waiting.push(cell);
                    }
                    if waiting.len() + 1 < count {
                        continue;
                    }
                    for &to in columns.iter().filter(|&&to| to != from) {
                        if !parked.can_apply(single(from, to)) {
                            continue;
                        }
                        let mut by_hand = parked.clone();
                        by_hand.apply(single(from, to)).unwrap();
                        let mut back = waiting.iter().rev();
                        if back.any(|&cell| by_hand.apply(single(cell, to)).is_err()) {
                            continue;
                        }
                        let count = count as u8;
                        let action = [
                            Action::Move { from, count, to },
                            Action::CompoundMove { from, count, to },
                        ]
                        .into_iter()
                        .find(|&action| game.can_apply(action));
                        let action = action
                            .unwrap_or_else(|| panic!("{id}, deal {seed}: {from:?} to {to:?}"));
                        let mut at_once = game.clone();
                        at_once.apply(action).unwrap();
                        for zone in (0..spec.zones.len() as u16).map(ZoneId) {
                            assert_eq!(at_once.zone(zone), by_hand.zone(zone), "{id}: {action:?}");
                        }
                        found = true;
                    }
                }
                let actions = game.legal_actions();
                let Some(&next) = actions.get((seed * 31 + turn * turn * 7) % actions.len().max(1))
                else {
                    break;
                };
                game.apply(next).unwrap();
            }
        }
        if found {
            moved.push(id);
        }
    }
    for id in ["eight-off", "seahaven-towers", "stronghold", "short-tail"] {
        assert!(moved.contains(&id), "{id} is not among {moved:?}");
    }
}

/// With particular cells too, part of a run may wait together in an empty column.
#[test]
fn an_empty_column_holds_more_than_one_card_of_a_run() {
    for id in ["quartets", "emperor"] {
        let found = (1..400_usize).any(|seed| {
            let mut game = registry::lookup_str(id)
                .unwrap()
                .start(seed as u64)
                .unwrap();
            let spec = game.spec().clone();
            let columns = spec.zones_of(ZoneRole::Tableau);
            for turn in 0..120 {
                let empty = |role, but| {
                    let zones = spec.zones_of(role).into_iter();
                    zones
                        .filter(|&z| z != but && game.zone(z).is_empty())
                        .count()
                };
                for &from in &columns {
                    for &to in columns.iter().filter(|&&to| to != from) {
                        let places = empty(ZoneRole::Cell, to) + empty(ZoneRole::Tableau, to);
                        let count = places as u8 + 2;
                        let action = Action::CompoundMove { from, count, to };
                        if places == 0 || !game.can_apply(action) {
                            continue;
                        }
                        let run = &game.zone(from)[game.zone(from).len() - usize::from(count)..];
                        let whole = [game.zone(to), run].concat();
                        let mut moved = game.clone();
                        moved.apply(action).unwrap();
                        assert_eq!(moved.zone(to), whole, "{id}");
                        return true;
                    }
                }
                let actions = game.legal_actions();
                let Some(&next) = actions.get((seed * 31 + turn * turn * 7) % actions.len().max(1))
                else {
                    break;
                };
                game.apply(next).unwrap();
            }
            false
        });
        assert!(found, "{id}");
    }
}
