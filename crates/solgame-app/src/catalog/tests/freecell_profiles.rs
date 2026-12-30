use super::*;
use crate::{
    generic_held, generic_hit, generic_layout, launch_deal, spider_spec, GenericSpot,
    PreparedCheckpoint,
};
use macroquad::prelude::Vec2;
use solgame_app::spec_game::SpecGame;
use solgame_app::{
    generic_board::GenericBoard, generic_table::GenericTable, history::History, resume::Store,
};
use solgame_core::engine::{Game as _, RuleGame, ZoneId, ZoneRole};

fn spec(id: &str) -> SpecGame {
    spider_spec(id)
}

fn history_variant(id: &str) -> SpecGame {
    SpecGame::from_game_id(id).unwrap()
}

fn dealt(id: &str, seed: u64) -> RuleGame {
    GenericTable::new(id, seed).unwrap().game
}

fn spot(table: &GenericTable, role: ZoneRole, n: usize, index: usize) -> GenericSpot {
    GenericSpot {
        zone: table.game.spec().zones_of(role)[n],
        index,
    }
}

fn column(table: &GenericTable, n: usize, index: usize) -> GenericSpot {
    spot(table, ZoneRole::Tableau, n, index)
}

fn cell(table: &GenericTable, n: usize) -> GenericSpot {
    spot(table, ZoneRole::Cell, n, 0)
}

/// The same cards on the same piles.
fn same_board(a: &RuleGame, b: &RuleGame) -> bool {
    (0..a.spec().zones.len()).all(|i| a.zone(ZoneId(i as u16)) == b.zone(ZoneId(i as u16)))
}

/// Save the deal on the board, leave it for another game and come back to it.
fn round_trip(table: &mut GenericTable) -> io::Result<()> {
    let active = &*table;
    let id = active.game.spec().id.as_str().to_owned();
    let board = active.game.clone();
    let save = active.save()?;
    assert_eq!(save.deal.game.as_str(), id);
    let dir = std::env::temp_dir().join(format!("solgame-{id}-route-{}", std::process::id()));
    let store = Store::new(dir.join("checkpoint"));
    let history = Ok(History::new(dir.join("history")));
    store.save_generic(&save)?;
    launch_deal(table, SpecGame::from_id("klondike-draw1").unwrap(), 1).unwrap();
    PreparedCheckpoint::load(&store, &history, false)
        .unwrap()
        .install(table);
    let restored = table;
    assert!(same_board(&restored.game, &board));
    assert_eq!(restored.save()?.attempt, save.attempt);
    std::fs::remove_dir_all(dir)
}

/// A recorded win of `id` replays that game's deal.
fn replays_from_history(table: &mut GenericTable, id: &str, seed: u64) -> io::Result<()> {
    let active = &*table;
    let mut attempt = solgame_app::history::Attempt::start(solgame_app::history::Deal {
        variant: history_variant(id),
        shuffle_version: active.game.spec().shuffle_revision,
        seed,
    });
    let dir = std::env::temp_dir().join(format!("solgame-{id}-replay-{}", std::process::id()));
    let history = History::new(dir.clone());
    assert!(history.record(attempt.won(82))?);
    assert_eq!(history.summary()?.for_variant(history_variant(id)).wins, 1);
    let mut replay = crate::history_replay::Selection::default();
    let wins = history.recent()?;
    assert!(replay.request(&wins, true).is_none());
    let (profile, seed) = replay.request(&wins, true).unwrap();
    launch_deal(table, profile, seed).unwrap();
    assert!(same_board(&table.game, &dealt(id, seed)));
    std::fs::remove_dir_all(dir)
}

#[test]
fn bakers_catalog_route_keeps_its_suit_building_through_save_and_replay() -> io::Result<()> {
    let mut picker = Catalog::new(spec("freecell"));
    picker.recent_only = false;
    picker.favorites_only = false;
    picker.query = "Bakers Game".into();
    picker.rebuild();
    assert!(picker
        .matches
        .iter()
        .any(|&i| SpecGame::all()[i].spec().id.as_str()
            == solgame_core::engine::cell_games::KING_ONLY_BAKERS));
    let original = picker
        .matches
        .iter()
        .copied()
        .find(|&i| SpecGame::all()[i] == spec("bakers"))
        .unwrap();
    picker.select(original);
    assert!(picker.preview_input(true, false));
    assert_eq!(picker.preview, Some(spec("bakers")));
    picker.preview_input(false, true);
    assert!(picker.start().is_none());
    let chosen = picker.start().unwrap();

    let mut table = GenericTable::new("klondike-draw1", 0).unwrap();
    crate::replace_catalog_deal_with(
        &crate::deal_number::ScriptedDealNumbers::new([0]),
        &mut table,
        chosen,
    )
    .unwrap();
    let active = &mut table;
    assert!(same_board(&active.game, &dealt("bakers", 1)));
    assert!(generic_held(active, column(active, 1, 5), Vec2::ZERO).is_some());
    // Ordinary FreeCell can move the 8♥ onto 9♣; Baker's refuses it.
    active.activate(column(active, 0, 6));
    active.activate(column(active, 2, 6));
    assert_eq!(active.game.move_count(), 0);
    active.cancel();
    active.activate(column(active, 1, 5));
    active.activate(column(active, 4, 5));
    let to = column(active, 4, 0).zone;
    assert_eq!(active.game.zone(to).len(), 8);

    round_trip(&mut table)?;
    replays_from_history(&mut table, "bakers", 1)
}

#[test]
fn eight_off_routes_all_eight_cells_and_preserves_save_and_replay() -> io::Result<()> {
    let mut picker = Catalog::new(spec("freecell"));
    picker.recent_only = false;
    picker.favorites_only = false;
    picker.query = "eight off".into();
    picker.rebuild();
    assert_eq!(picker.matches.len(), 1);
    assert!(picker.preview_input(true, false));
    assert_eq!(picker.preview, Some(spec("eight-off")));
    picker.preview_input(false, true);
    assert!(picker.start().is_none());
    let chosen = picker.start().unwrap();

    let mut table = GenericTable::new("klondike-draw1", 809).unwrap();
    crate::replace_catalog_deal_with(
        &crate::deal_number::ScriptedDealNumbers::new([809]),
        &mut table,
        chosen,
    )
    .unwrap();
    let active = &mut table;
    assert!(same_board(&active.game, &dealt("eight-off", 810)));
    assert_eq!(active.focus, column(active, 0, 5));
    let layout = generic_layout(active);
    let board = GenericBoard::new(&active.game, layout);
    let cells = active.game.spec().zones_of(ZoneRole::Cell);
    let mut top = cells.clone();
    top.extend(active.game.spec().zones_of(ZoneRole::Foundation));
    assert_eq!(top.len(), 12);
    for (x, width) in [(0., 1000.), (-250., 1500.)] {
        solgame_app::board::set_visible_span(x, width);
        let board = GenericBoard::new(&active.game, layout);
        for (i, &zone) in top.iter().enumerate() {
            let r = board.slot(zone).unwrap();
            assert!(r.x >= x && r.right() <= x + width);
            assert!(r.bottom() < layout.row);
            assert_eq!(
                generic_hit(active, r.center()),
                Some(GenericSpot { zone, index: 0 })
            );
            assert!(top[i + 1..]
                .iter()
                .all(|&other| !r.overlaps(&board.slot(other).unwrap())));
        }
    }
    solgame_app::board::set_visible_span(0., 1000.);
    assert!(board.slot(cells[7]).is_some());
    let focus = active.focus;
    let mut seen = Vec::new();
    for _ in 0..20 {
        seen.push(active.focus.zone);
        active.change_pile(1);
    }
    assert_eq!(active.focus.zone, focus.zone);
    assert!(top.iter().all(|zone| seen.contains(zone)));

    for i in 0..8 {
        assert_eq!(
            generic_held(active, cell(active, i), Vec2::ZERO).is_some(),
            i < 4
        );
    }
    // Q♥–J♥ can go by way of the empty cells. The card before them does not fit.
    assert!(generic_held(active, column(active, 4, 4), Vec2::ZERO).is_some());
    assert!(generic_held(active, column(active, 4, 3), Vec2::ZERO).is_none());
    active.activate(column(active, 4, 3));
    assert!(active.selected.is_none());

    // An actual extra cell (slot 8) accepts a normal card and survives round-trip.
    active.activate(column(active, 0, 5));
    active.activate(cell(active, 7));
    assert!(generic_held(active, cell(active, 7), Vec2::ZERO).is_some());
    assert_eq!(active.game.move_count(), 1);
    round_trip(&mut table)?;
    replays_from_history(&mut table, "eight-off", 810)
}

#[test]
fn seahaven_routes_ten_columns_and_persists_a_real_win() -> io::Result<()> {
    let mut picker = Catalog::new(spec("freecell"));
    picker.recent_only = false;
    picker.query = "seahaven".into();
    picker.rebuild();
    assert_eq!(picker.matches.len(), 1);
    assert!(picker.preview_input(true, false));
    assert_eq!(picker.preview, Some(spec("seahaven-towers")));
    picker.preview_input(false, true);
    assert!(picker.start().is_none());
    let chosen = picker.start().unwrap();

    let mut table = GenericTable::new("klondike-draw1", 2).unwrap();
    crate::replace_catalog_deal_with(
        &crate::deal_number::ScriptedDealNumbers::new([2]),
        &mut table,
        chosen,
    )
    .unwrap();
    let active = &mut table;
    assert!(same_board(&active.game, &dealt("seahaven-towers", 3)));
    assert_eq!(active.focus, column(active, 0, 4));

    let layout = generic_layout(active);
    let columns = active.game.spec().zones_of(ZoneRole::Tableau);
    let cells = active.game.spec().zones_of(ZoneRole::Cell);
    assert_eq!(columns.len(), 10);
    for (x, width) in [(0., 1000.), (-250., 1500.)] {
        solgame_app::board::set_visible_span(x, width);
        let board = GenericBoard::new(&active.game, layout);
        let mut last_right = x;
        for (c, &zone) in columns.iter().enumerate() {
            let r = board.slot(zone).unwrap();
            assert!(r.x >= last_right && r.right() <= x + width);
            assert!(board.slot(cells[0]).unwrap().bottom() < r.y);
            last_right = r.right();
            let card = board.card_rects(&active.game, zone)[4];
            assert_eq!(
                generic_hit(active, card.center()),
                Some(column(active, c, 4))
            );
            assert!(generic_held(active, column(active, c, 4), Vec2::ZERO).is_some());
            assert!(generic_held(active, column(active, c, 3), Vec2::ZERO).is_none());
        }
    }
    solgame_app::board::set_visible_span(0., 1000.);

    let timeline = seahaven_moves();
    let apply = play_seahaven;
    for &mv in &timeline[..13] {
        apply(active, mv);
    }
    round_trip(&mut table)?;
    let active = &mut table;
    active.undo();
    assert_eq!(active.save()?.actions.len(), 12);
    let attempt = active.save()?.attempt;
    for &mv in &timeline[12..] {
        apply(active, mv);
    }
    assert!(active.game.is_won());
    let win = active.observe_win().unwrap();
    assert_eq!(win.deal.variant, history_variant("seahaven-towers"));
    assert_eq!(win.attempt.to_bytes(), attempt);
    assert_eq!(win.moves, timeline.len() as u64);
    active.undo();
    assert!(!active.game.is_won());
    apply(active, *timeline.last().unwrap());
    assert!(active.observe_win().is_none());
    replays_from_history(&mut table, "seahaven-towers", 3)
}

/// A win of Seahaven Towers deal 3: from which pile to which, counting columns,
/// then cells, then foundations.
fn seahaven_moves() -> Vec<(usize, usize)> {
    include_str!("../../../../solgame-core/tests/fixtures/seahaven-seed-3.moves")
        .split_whitespace()
        .map(|pair| {
            let (from, to) = pair.split_once(':').unwrap();
            (from.parse().unwrap(), to.parse().unwrap())
        })
        .collect()
}

fn play_seahaven(active: &mut GenericTable, (from, to): (usize, usize)) {
    let zone = |n: usize| {
        let spec = active.game.spec();
        match n {
            0..=9 => spec.zones_of(ZoneRole::Tableau)[n],
            10..=13 => spec.zones_of(ZoneRole::Cell)[n - 10],
            _ => spec.zones_of(ZoneRole::Foundation)[n - 14],
        }
    };
    let (from, to) = (zone(from), zone(to));
    active
        .execute(solgame_core::engine::Action::Move { from, count: 1, to })
        .unwrap();
}

#[test]
fn a_won_deal_is_left_without_a_question() {
    let mut table = GenericTable::new("seahaven-towers", 3).unwrap();
    let moves = seahaven_moves();
    let (last, before) = moves.split_last().unwrap();
    for &pair in before {
        play_seahaven(&mut table, pair);
    }
    let start = |table: &GenericTable| {
        let mut library = Catalog::new(table.variant());
        library.ask_first = crate::asks_before_leaving(&table.game);
        library.start().is_some()
    };
    let commands = [crate::Action::New, crate::Action::Restart];
    assert!(!start(&table));
    for command in commands {
        assert!(!crate::replacement_allowed(&table.game, command, None));
    }
    play_seahaven(&mut table, *last);
    assert!(start(&table));
    for command in commands {
        assert!(crate::replacement_allowed(&table.game, command, None));
    }
}
