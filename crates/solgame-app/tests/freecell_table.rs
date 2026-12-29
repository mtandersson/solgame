//! What the FreeCell family adds to the shared table: a moved run shown card by
//! card, and Auto playing safe cards home one at a time.

use solgame_app::{
    freecell_motion::Frame,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::engine::{assist, Action, Game as _, RuleGame, ZoneId, ZoneRole};
use solgame_core::Rank;

/// Columns are 0..8, free cells 8..12 and the foundations 12..16.
fn zone(table: &GenericTable, n: usize) -> ZoneId {
    let spec = table.game.spec();
    match n {
        0..=7 => spec.zones_of(ZoneRole::Tableau)[n],
        8..=11 => spec.zones_of(ZoneRole::Cell)[n - 8],
        _ => spec.zones_of(ZoneRole::Foundation)[n - 12],
    }
}

fn single(table: &GenericTable, from: usize, to: usize) -> Action {
    Action::Move {
        from: zone(table, from),
        count: 1,
        to: zone(table, to),
    }
}

fn run(table: &GenericTable, from: usize, count: u8, to: usize) -> Action {
    Action::Move {
        from: zone(table, from),
        count,
        to: zone(table, to),
    }
}

fn prepared(seed: u64, prep: &[(usize, usize)]) -> GenericTable {
    let mut table = GenericTable::new("freecell", seed).unwrap();
    for &(from, to) in prep {
        let action = single(&table, from, to);
        table.execute(action).unwrap();
        assert!(table.supermove_frame().is_none());
    }
    table.set_supermove_speed(1.);
    table
}

fn spot(table: &GenericTable, n: usize, back: usize) -> Spot {
    let zone = zone(table, n);
    Spot {
        zone,
        index: table.game.zone(zone).len().saturating_sub(back),
    }
}

fn assert_steps(table: &mut GenericTable, expected: &[(usize, usize)]) {
    let settled = table.game.clone();
    for (i, &(from, to)) in expected.iter().enumerate() {
        let frame = table.supermove_frame().expect("visible flight stage");
        assert_eq!(
            (frame.from, frame.to),
            (zone(table, from), zone(table, to)),
            "stage {i}"
        );
        assert_eq!(
            frame.before.zone(frame.from).last().unwrap().card,
            frame.card
        );
        assert_eq!(frame.after.zone(frame.to).last().unwrap().card, frame.card);
        assert_eq!(table.game, settled, "stage {i}");
        table.advance_supermove(0.1001, false);
    }
    assert!(table.supermove_frame().is_none());
}

#[test]
fn a_run_is_shown_in_five_stages_but_is_one_move_to_undo_and_save() {
    let mut table = prepared(7, &[(3, 2), (0, 2)]);
    let before = table.game.clone();
    let from = spot(&table, 2, 3);
    let to = spot(&table, 4, 1);
    table.activate(from);
    table.activate(to);
    assert_eq!(before.move_count() + 1, table.game.move_count());
    assert_eq!(
        table.save().unwrap().actions.last(),
        Some(&run(&table, 2, 3, 4))
    );
    assert_steps(&mut table, &[(2, 8), (2, 9), (2, 4), (9, 4), (8, 4)]);
    table.undo();
    let same = |a: &RuleGame, b: &RuleGame| {
        (0..a.spec().zones.len()).all(|i| a.zone(ZoneId(i as u16)) == b.zone(ZoneId(i as u16)))
    };
    assert!(same(&table.game, &before));
    assert_eq!(table.game.move_count(), before.move_count());
    assert!(table.supermove_frame().is_none());
    table.redo();
    assert_eq!(table.game.move_count(), before.move_count() + 1);
    assert!(table.supermove_frame().is_none());
}

#[test]
fn the_travelling_card_goes_from_its_pile_to_the_next_free_place() {
    let mut table = prepared(7, &[(3, 2), (0, 2)]);
    table.transfer(spot(&table, 2, 3), spot(&table, 4, 1));
    let layout = GenericBoard::layout_for_game(&table.game);
    let cell = zone(&table, 8);
    let column = zone(&table, 4);

    let mut stage: Frame<'_> = table.supermove_frame().unwrap();
    let source = GenericBoard::new(stage.before, layout);
    assert_eq!(stage.to, cell);
    assert_eq!(
        stage.rect(layout),
        source.card_rects(stage.before, stage.from).last().copied()
    );
    stage.phase = 1.;
    let target = GenericBoard::new(stage.after, layout);
    assert_eq!(stage.rect(layout), target.slot(cell));

    table.advance_supermove(0.2002, false);
    let mut stage = table.supermove_frame().unwrap();
    assert_eq!(stage.to, column);
    stage.phase = 1.;
    let target = GenericBoard::new(stage.after, layout);
    let rects = target.card_rects(stage.after, stage.to);
    assert!(rects.last().unwrap().y > rects[0].y);
    assert_eq!(stage.rect(layout), rects.last().copied());
}

#[test]
fn a_run_uses_a_spare_column_when_no_cell_is_free() {
    let mut table = prepared(
        3,
        &[
            (3, 13),
            (4, 14),
            (4, 10),
            (4, 14),
            (3, 14),
            (4, 1),
            (5, 1),
            (5, 9),
            (4, 8),
            (4, 11),
            (6, 2),
        ],
    );
    assert!((8..12).all(|n| !table.game.zone(zone(&table, n)).is_empty()));
    assert!(table.game.zone(zone(&table, 4)).is_empty());
    table.transfer(spot(&table, 2, 2), spot(&table, 5, 1));
    assert_steps(&mut table, &[(2, 4), (2, 5), (4, 5)]);
    assert!(table.game.zone(zone(&table, 4)).is_empty());
}

#[test]
fn skipping_keeps_the_move_and_auto_waits_for_the_run_to_land() {
    let mut table = prepared(
        1,
        &[
            (0, 2),
            (6, 4),
            (1, 9),
            (6, 10),
            (9, 4),
            (6, 11),
            (6, 1),
            (6, 0),
            (6, 9),
        ],
    );
    let mv = run(&table, 0, 2, 6);
    table.execute(mv).unwrap();
    let frame = table.supermove_frame().unwrap();
    assert_eq!((frame.from, frame.to), (zone(&table, 0), zone(&table, 8)));
    let after = table.game.clone();
    table.inherit_autoplay(true, true);
    table.advance_autoplay(100., false);
    table.advance_autoplay(200., false);
    assert_eq!(table.game, after, "Auto must not move mid-flight");
    table.advance_supermove(0., true);
    assert!(table.supermove_frame().is_none());
    assert_eq!(table.game, after);
}

#[test]
fn slow_motion_is_capped_and_no_speed_or_an_illegal_move_shows_nothing() {
    let mut table = prepared(7, &[(3, 2), (0, 2)]);
    table.set_supermove_speed(2.);
    assert!(table.quick_move_at(spot(&table, 2, 3), false, true));
    let actions = table.save().unwrap().actions;
    assert!(matches!(
        actions.last(),
        Some(Action::Move { count: 3, .. })
    ));
    table.advance_supermove(0.899, false);
    assert!(table.supermove_frame().is_some());
    table.advance_supermove(0.002, false);
    assert!(table.supermove_frame().is_none());
    assert_eq!(table.save().unwrap().actions, actions);

    let mut table = prepared(7, &[(3, 2), (0, 2)]);
    let before = table.game.clone();
    let nowhere = run(&table, 2, 3, 2);
    assert!(table.execute(nowhere).is_err());
    assert_eq!(table.game, before);
    assert!(table.supermove_frame().is_none());
    table.set_supermove_speed(0.);
    let mv = run(&table, 2, 3, 4);
    table.execute(mv).unwrap();
    assert!(table.supermove_frame().is_none());
    assert_eq!(table.game.move_count(), before.move_count() + 1);
}

/// A deal with two aces on top of its columns, and those two columns.
fn two_aces() -> (GenericTable, [usize; 2]) {
    (0..256)
        .find_map(|seed| {
            let table = GenericTable::new("freecell", seed).unwrap();
            let aces: Vec<_> = (0..8)
                .filter(|&n| {
                    let top = table.game.zone(zone(&table, n)).last();
                    top.is_some_and(|c| c.card.rank == Rank::Ace)
                })
                .collect();
            (aces.len() >= 2).then(|| (table, [aces[0], aces[1]]))
        })
        .expect("fixture with two exposed aces")
}

#[test]
fn auto_plays_one_safe_card_each_interval_and_undo_pauses_it() {
    let (mut table, [a, _]) = two_aces();
    let ace = spot(&table, a, 1);
    table.transfer(ace, spot(&table, 8, 0));
    table.toggle_autoplay();
    assert!(table.autoplay_enabled() && table.autoplay);
    let start = table.game.move_count();

    let mut expected = table.game.clone();
    let safe = assist::safe_foundation_action(&expected).unwrap();
    assert!(matches!(safe, Action::Move { from, .. } if from == zone(&table, 8)));
    expected.apply(safe).unwrap();
    table.advance_autoplay(4., false);
    assert_eq!(table.game, expected);
    table.advance_autoplay(4., false);
    assert_eq!(table.game.move_count(), start + 1, "no catching up");
    table.advance_autoplay(5., false);
    assert_eq!(table.game.move_count(), start + 2);

    table.undo();
    table.advance_autoplay(10., false);
    assert!(table.autoplay_enabled() && !table.autoplay);
    assert_eq!(table.game.move_count(), start + 1);
    // Safe moves after each move starts it again, after the usual delay.
    table.resume_autoplay();
    table.advance_autoplay(20., false);
    assert_eq!(table.game.move_count(), start + 1);
    table.advance_autoplay(30., false);
    assert_eq!(table.game.move_count(), start + 2);
}

#[test]
fn auto_waits_when_no_card_is_safe() {
    let mut table = (0..256)
        .map(|seed| GenericTable::new("freecell", seed).unwrap())
        .find(|table| assist::safe_foundation_action(&table.game).is_none())
        .unwrap();
    let initial = table.game.clone();
    table.toggle_autoplay();
    table.advance_autoplay(1., false);
    table.advance_autoplay(2., false);
    assert_eq!(table.game, initial);
    assert_eq!(table.message, "No safe foundation moves.");
}

#[test]
fn a_quick_move_sends_the_focused_card_home_and_ignores_buried_cards() {
    let (mut table, [first, second]) = two_aces();
    let initial = table.game.clone();
    table.focus = spot(&table, first, 2);
    table.quick_move();
    assert_eq!(table.game, initial);
    table.focus = spot(&table, first, 1);
    table.selected = Some(spot(&table, second, 1));
    table.quick_move();
    let mut expected = initial.clone();
    let home = assist::foundation_action(&initial, zone(&table, second)).unwrap();
    expected.apply(home).unwrap();
    assert_eq!(table.game, expected);
    assert_eq!(table.selected, None);
}

#[test]
fn saves_restore_applied_moves_and_the_attempt() {
    let mut table = GenericTable::new("freecell", 42).unwrap();
    let start = table.game.clone();
    let origin = table.focus;
    table.transfer(origin, spot(&table, 8, 0));
    let other = spot(&table, 1, 1);
    table.transfer(other, spot(&table, 9, 0));
    table.undo();
    table.transfer(other, spot(&table, 8, 0)); // occupied; not added
    let save = table.save().unwrap();
    assert_eq!(save.actions.len(), 1);
    let history = History::new(std::env::temp_dir().join(format!(
        "solgame-freecell-table-{}-{:?}",
        std::process::id(),
        save.attempt
    )));
    let mut restored = GenericTable::from_save(save.clone(), &history).unwrap();
    assert_eq!(restored.save().unwrap().attempt, save.attempt);
    assert_eq!(restored.game, table.game);
    assert!(!restored.autoplay);
    restored.undo();
    assert_eq!(restored.game.move_count(), 0);
    for i in 0..start.spec().zones.len() {
        let zone = ZoneId(i as u16);
        assert_eq!(restored.game.zone(zone), start.zone(zone));
    }
}

#[test]
fn focus_starts_on_the_first_column_and_announces_like_other_boards() {
    let mut table = GenericTable::new("freecell", 5).unwrap();
    assert_eq!(table.focus, spot(&table, 0, 1));
    assert_eq!(table.announcement(), "Nine of hearts, column 1, face up");
    table.focus = spot(&table, 8, 0);
    assert_eq!(table.announcement(), "Free cell 1, empty");
    table.focus = spot(&table, 15, 0);
    assert_eq!(
        table.announcement(),
        "Spades foundation, empty, takes the ace of spades"
    );
    table.focus = spot(&table, 0, 1);
    table.change_depth(-1);
    assert_eq!(table.focus, spot(&table, 0, 2));
}

/// Every game whose run moves stand for single moves through free cells shows
/// those single moves, on small and large tables.
#[test]
fn every_free_cell_game_shows_a_run_card_by_card() {
    use solgame_core::engine::{registry, MaxRun};
    let mut shown = Vec::new();
    for entry in registry::entries() {
        let through_cells = entry.spec().rules.iter().any(|rule| {
            (rule.from, rule.to) == (ZoneRole::Tableau, ZoneRole::Tableau)
                && matches!(rule.max_run, MaxRun::FreeCells | MaxRun::FreeCellsOnly)
        });
        if !through_cells {
            continue;
        }
        let id = entry.id().as_str();
        if id == "antares" {
            continue; // Its right half moves any cards at once.
        }
        let found = (1..200).find_map(|seed| {
            let mut table = GenericTable::new(id, seed).unwrap();
            for step in 0..90_usize {
                let actions = table.game.legal_actions();
                let run = actions.iter().find(|action| {
                    let columns = |zone: &ZoneId| {
                        table.game.spec().zones[zone.index()].role == ZoneRole::Tableau
                    };
                    matches!(action, Action::Move { from, count: 2.., to }
                        if columns(from) && columns(to))
                });
                if let Some(&run) = run {
                    return Some((table, run));
                }
                let next =
                    actions.get((seed as usize * 31 + step * step * 7) % actions.len().max(1))?;
                table.execute(*next).unwrap();
            }
            None
        });
        let Some((mut table, run)) = found else {
            // Runs that only empty columns can carry are rare in random play.
            assert!(
                entry.spec().zones_of(ZoneRole::Cell).is_empty(),
                "{id}: no run to move"
            );
            continue;
        };
        table.set_supermove_speed(1.);
        table.execute(run).unwrap();
        let frame = table.supermove_frame();
        assert!(frame.is_some(), "{id}: {run:?} moved as one");
        table.advance_supermove(5., false);
        assert!(table.supermove_frame().is_none());
        shown.push(id);
    }
    for id in [
        "freecell",
        "triple-freecell",
        "chinese-freecell",
        "double-freecell",
    ] {
        assert!(shown.contains(&id), "{id} is not among {shown:?}");
    }
}

/// Where not every cell takes every card, a run waits only where it may.
#[test]
fn runs_through_particular_cells_show_card_by_card() {
    for id in ["german-freecell", "soother", "zerline", "quartets"] {
        let (mut table, run) = (1..200_u64)
            .find_map(|seed| {
                let mut table = GenericTable::new(id, seed).unwrap();
                let columns = table.game.spec().zones_of(ZoneRole::Tableau);
                for step in 0..40 {
                    // Without an empty column, only the cells can carry a card.
                    let full = columns
                        .iter()
                        .all(|&zone| !table.game.zone(zone).is_empty());
                    let pairs = columns
                        .iter()
                        .flat_map(|&from| columns.iter().map(move |&to| (from, to)));
                    let run = pairs
                        .map(|(from, to)| Action::CompoundMove { from, count: 2, to })
                        .find(|&run| full && table.game.can_apply(run));
                    if let Some(run) = run {
                        return Some((table, run));
                    }
                    let actions = table.game.legal_actions();
                    let next = actions
                        .get((seed as usize * 31 + step * step * 7) % actions.len().max(1))?;
                    table.execute(*next).unwrap();
                }
                None
            })
            .unwrap_or_else(|| panic!("{id}: no run to move"));
        table.set_supermove_speed(1.);
        table.execute(run).unwrap();
        assert!(
            table.supermove_frame().is_some(),
            "{id}: {run:?} moved as one"
        );
    }
}
