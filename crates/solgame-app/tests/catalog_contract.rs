//! Exercise the real shared desktop path for every spec-only declaration.
use solgame_app::{
    board::{set_extra_height, set_visible_span, TABLEAU_BOTTOM},
    generic_board::GenericBoard,
    generic_table::GenericTable,
    history::History,
    spec_game::SpecGame,
};
use solgame_core::engine::{assist, registry, Action, Game as _, ZoneId, ZoneRole};

#[test]
fn shared_games_expose_every_opening_action_to_pointer_and_keyboard() {
    for width in [1000., 1400.] {
        let left = (1000. - width) / 2.;
        set_visible_span(left, width);
        for game in SpecGame::all() {
            let id = game.id();
            let mut table = GenericTable::new(id, 5).unwrap();
            let board = GenericBoard::for_game(&table.game);
            let reachable = reachable(&mut table);
            let rules = &table.game;
            for i in 0..rules.spec().zones.len() {
                let z = ZoneId(i as u16);
                // A board that counts completed runs has no place for their piles.
                if board.counts_completed_runs()
                    && rules.spec().zones[z.index()].role == ZoneRole::Foundation
                {
                    assert!(board.slot(z).is_none(), "{id}");
                    continue;
                }
                let slot = board
                    .slot(z)
                    .unwrap_or_else(|| panic!("{id} {z:?} missing slot"));
                assert!(
                    slot.x >= left
                        && slot.right() <= left + width
                        && slot.y >= 0.
                        && slot.bottom() <= solgame_app::board::TABLEAU_BOTTOM,
                    "{id} {slot:?}"
                );
            }
            let check = |zone: ZoneId, count: usize| {
                assert!(reachable.contains(&zone), "{id}: {zone:?} unreachable");
                let cards = board.card_rects(rules, zone);
                let index = cards.len().saturating_sub(count);
                let rect = cards
                    .get(index)
                    .copied()
                    .unwrap_or_else(|| board.slot(zone).unwrap());
                let hit = [0.08, 0.5, 0.92].into_iter().any(|x| {
                    [0.04, 0.5, 0.96].into_iter().any(|y| {
                        board
                            .hit(
                                rules,
                                solgame_app::geometry::vec2(
                                    rect.x + x * rect.w,
                                    rect.y + y * rect.h,
                                ),
                            )
                            .is_some_and(|h| h.zone == zone && h.index == index)
                    })
                });
                assert!(hit, "{id}: {zone:?} card {index} at {width}");
            };
            for action in rules.legal_actions() {
                match action {
                    Action::Move { from, count, to } => {
                        check(from, count.into());
                        check(to, 1);
                    }
                    Action::ExtractBuried { from, index, to } => {
                        check(from, rules.zone(from).len() - usize::from(index));
                        check(to, 1);
                    }
                    Action::Remove(z) | Action::TurnLastReserve(z) | Action::TurnUp(z) => {
                        check(z, 1)
                    }
                    Action::Pair(a, b) => {
                        check(a, 1);
                        check(b, 1);
                    }
                    Action::RemoveGroup(group) => {
                        for &zone in group.as_slice() {
                            check(zone, 1);
                        }
                        check(rules.spec().first_of(ZoneRole::Discard).unwrap(), 1);
                    }
                    _ => check(rules.spec().first_of(ZoneRole::Stock).unwrap(), 1),
                }
            }
        }
        set_visible_span(0., 1000.);
    }
}

/// Every zone that Left and Right stop at.
fn reachable(table: &mut GenericTable) -> Vec<ZoneId> {
    let mut reachable = Vec::new();
    while !reachable.contains(&table.focus.zone) {
        reachable.push(table.focus.zone);
        table.change_pile(1);
    }
    assert_eq!(table.focus.zone, reachable[0], "{}", table.game.spec().id);
    reachable
}

/// In a tall, a normal and a wide window every pile is inside, and a press on its
/// top card finds it. Only a passive pile, which the keyboard passes by, takes none.
#[test]
fn every_pile_can_be_pressed_in_every_window_shape() {
    for (width, height) in [(720_f32, 980_f32), (1000., 685.), (2560., 1080.)] {
        let scale = (width / 1000.).min(height / 685.);
        let (span, extra) = (width / scale, (height / scale - 685.).max(0.));
        let left = (1000. - span) / 2.;
        set_visible_span(left, span);
        set_extra_height(extra);
        for game in SpecGame::all() {
            let id = game.id();
            let mut table = GenericTable::new(id, 5).unwrap();
            let reachable = reachable(&mut table);
            let board = GenericBoard::for_game(&table.game);
            let role = |zone: ZoneId| table.game.spec().zones[zone.index()].role;
            for zone in (0..table.game.spec().zones.len()).map(|i| ZoneId(i as u16)) {
                let Some(slot) = board.slot(zone) else {
                    continue; // The test above says which piles have no place.
                };
                let cards = board.card_rects(&table.game, zone);
                let top = cards.last().copied().unwrap_or(slot);
                assert!(
                    top.x >= left
                        && top.right() <= left + span
                        && top.y >= 0.
                        && top.bottom() <= TABLEAU_BOTTOM + extra + 0.01,
                    "{id}: {zone:?} at {top:?} leaves a window of {width} x {height}"
                );
                let hit = board.hit(&table.game, top.center()).map(|hit| hit.zone);
                let fits = match hit {
                    // Written out here, so that no other pile can fall silent. The
                    // test above presses every stock that has something to do.
                    None => {
                        let passive = match role(zone) {
                            ZoneRole::Discard | ZoneRole::Stock => true,
                            ZoneRole::Waste => id == "golf-non-wrapping",
                            ZoneRole::Foundation => id == "the-lucky-number",
                            _ => false,
                        };
                        passive && !reachable.contains(&zone)
                    }
                    // The cards of a pyramid lie under others at first.
                    Some(other) => other == zone || role(zone) == ZoneRole::Pyramid,
                };
                assert!(
                    fits,
                    "{id}: a press on {zone:?} finds {hit:?} at {width} x {height}"
                );
            }
        }
    }
    set_visible_span(0., 1000.);
    set_extra_height(0.);
}

#[test]
fn registry_hints_stock_undo_and_shared_saves_round_trip() {
    let history =
        History::new(std::env::temp_dir().join(format!("solgame-contract-{}", std::process::id())));
    for entry in registry::entries() {
        let id = entry.id().as_str();
        let initial = entry.start(5).unwrap();
        let hints = assist::hints(&initial);
        assert!(
            initial.legal_actions().is_empty() || hints.is_empty() == initial.spec().is_memory(),
            "{id} has no opening hint, or one that tells too much"
        );
        assert!(hints.iter().all(|&a| initial.can_apply(a)), "{id}");
        let mut actions = hints.first().copied().into_iter().collect::<Vec<_>>();
        actions.extend(initial.legal_actions().into_iter().filter(|a| {
            matches!(
                a,
                Action::Draw | Action::DealRow | Action::Fill | Action::Redeal
            )
        }));
        if actions.is_empty() {
            actions.extend(initial.legal_actions().into_iter().take(1));
        }
        for action in actions {
            let mut expected = initial.clone();
            expected.apply(action).unwrap();
            // One swap can win Cribbage Shuffle, and a won game is not saved.
            if expected.is_won() {
                continue;
            }
            if SpecGame::from_id(id).is_some() {
                let mut table = GenericTable::new(id, 5).unwrap();
                if matches!(
                    action,
                    Action::Draw | Action::DealRow | Action::Fill | Action::Redeal
                ) {
                    table.draw();
                } else {
                    table.execute(action).unwrap();
                }
                assert_eq!(table.game.view(), expected.view(), "{id} {action:?}");
                let mut restored =
                    GenericTable::from_save(table.save().unwrap(), &history).unwrap();
                assert_eq!(restored.game, expected, "{id}");
                if initial.spec().is_memory() {
                    continue;
                }
                restored.undo();
                assert_eq!(restored.game.view(), initial.view(), "{id}");
                restored.redo();
                assert_eq!(restored.game.view(), expected.view(), "{id}");
            }
            if initial.spec().is_memory() {
                continue;
            }
            assert!(expected.undo());
            assert_eq!(expected.view(), initial.view(), "{id}");
        }
    }
}
