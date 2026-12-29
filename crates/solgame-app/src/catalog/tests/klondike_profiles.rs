use super::*;
use crate::{launch_deal, Action, GenericSpot, PreparedCheckpoint};
use solgame_app::spec_game::SpecGame;
use solgame_app::{
    generic_table::GenericTable,
    history::{Attempt, AttemptId, Deal},
    resume::Store,
};
use solgame_core::engine::{Game as _, RuleGame, ZoneRole};

/// Search the library for `id`, preview it and start it.
pub(super) fn pick(from: SpecGame, id: &str) -> SpecGame {
    let wanted = SpecGame::from_key(id).unwrap();
    let mut picker = Catalog::new(from);
    picker.recent_only = false;
    picker.favorites_only = false;
    picker.query = id.into();
    picker.rebuild();
    let at = picker
        .matches
        .iter()
        .copied()
        .find(|&i| SpecGame::all()[i] == wanted)
        .expect("the game matches its own name");
    picker.select(at);
    assert!(picker.preview_input(true, false));
    assert_eq!(picker.preview, Some(wanted));
    picker.preview_input(false, true);
    assert!(picker.start().is_none());
    picker.start().unwrap()
}

/// A fresh deal of `id` as the library starts it over a Klondike table.
pub(super) fn start(id: &str, after: u64) -> GenericTable {
    let chosen = pick(SpecGame::DRAW_ONE, id);
    let mut table = GenericTable::classic(
        solgame_core::DrawProfile::One,
        after,
        solgame_core::scoring::Mode::None,
    )
    .unwrap();
    crate::replace_catalog_deal_with(
        &crate::deal_number::ScriptedDealNumbers::new([after]),
        &mut table,
        chosen,
    )
    .unwrap();
    assert_eq!(table.game.spec().id.as_str(), id);
    assert_eq!(table.game.seed(), after + 1);
    table
}

pub(super) fn column(table: &GenericTable, n: usize, index: usize) -> GenericSpot {
    GenericSpot {
        zone: table.game.spec().zones_of(ZoneRole::Tableau)[n],
        index,
    }
}

pub(super) fn len(game: &RuleGame, role: ZoneRole) -> usize {
    game.spec()
        .zones_of(role)
        .into_iter()
        .map(|zone| game.zone(zone).len())
        .sum()
}

/// Leave the deal, resume its save, record a win and replay it from
/// statistics: every step keeps the same game.
pub(super) fn round_trip(table: &mut GenericTable, id: &str) -> io::Result<()> {
    let board = table.game.clone();
    let checkpoint = table.save()?;
    assert_eq!(checkpoint.deal.game.as_str(), id);
    let variant = SpecGame::from_game_id(id).unwrap();
    let dir = std::env::temp_dir().join(format!("solgame-{id}-route-{:?}", checkpoint.attempt));
    let store = Store::new(dir.join("checkpoint"));
    let history = Ok(History::new(dir.join("history")));
    store.save_generic(&checkpoint)?;
    launch_deal(table, SpecGame::from_id("freecell").unwrap(), 901).unwrap();
    PreparedCheckpoint::load(&store, &history, false)
        .unwrap()
        .install(table);
    assert_eq!(table.game, board);
    assert_eq!(table.save()?.attempt, checkpoint.attempt);
    assert_eq!(table.attempt_state().1.unwrap().deal.variant, variant);

    let history_ref = history.as_ref().unwrap();
    let win = Attempt::resume_unwon(
        AttemptId::from_bytes(&checkpoint.attempt).unwrap(),
        Deal {
            variant,
            shuffle_version: checkpoint.deal.shuffle_revision,
            seed: checkpoint.deal.seed,
        },
        5000,
    )
    .won(82);
    assert!(history_ref.record(win)?);
    let summary = history_ref.summary()?;
    assert_eq!(summary.for_variant(variant).wins, 1);
    for other in [SpecGame::DRAW_ONE, SpecGame::DRAW_THREE] {
        assert_eq!(summary.for_variant(other).wins, 0);
    }
    let wins = history_ref.recent()?;
    let mut replay = crate::history_replay::Selection::default();
    assert!(replay.request(&wins, true).is_none());
    let (profile, seed) = replay.request(&wins, true).unwrap();
    launch_deal(table, profile, seed).unwrap();
    let opening = GenericTable::new(id, checkpoint.deal.seed)?;
    assert_eq!(table.game, opening.game);
    assert_ne!(table.save()?.attempt, checkpoint.attempt);
    // Restart keeps the deal; New takes the next one of the same game.
    let numbers = crate::deal_number::ScriptedDealNumbers::new([checkpoint.deal.seed]);
    crate::replace_deal_with(&numbers, table, Action::Restart).unwrap();
    assert_eq!(numbers.remaining(), 1);
    assert_eq!(table.game, opening.game);
    crate::replace_deal_with(&numbers, table, Action::New).unwrap();
    assert_eq!(numbers.remaining(), 0);
    assert_eq!(table.game.spec().id.as_str(), id);
    assert_eq!(table.game.seed(), checkpoint.deal.seed + 1);
    std::fs::remove_dir_all(dir)
}

#[test]
fn thoughtful_is_an_open_draw_three_game() -> io::Result<()> {
    let mut table = start("thoughtful", 4);
    assert_eq!(table.klondike_draw(), None);
    for &zone in &table.game.spec().zones_of(ZoneRole::Tableau) {
        assert!(table.game.zone(zone).iter().all(|card| card.face_up));
    }
    table.draw();
    assert_eq!(len(&table.game, ZoneRole::Waste), 3);
    round_trip(&mut table, "thoughtful")
}

#[test]
fn whitehead_moves_same_colour_runs_and_deals_its_stock_once() -> io::Result<()> {
    let mut table = start("whitehead", 4);
    // Seed five has J♣ facing Q♦ and A♥ facing 2♥ in adjacent piles.
    let (from, to) = (column(&table, 0, 0), column(&table, 4, 4));
    table.activate(from);
    table.activate(to);
    assert_eq!(table.game.move_count(), 0);
    table.cancel();
    let (from, to) = (column(&table, 2, 2), column(&table, 3, 3));
    table.activate(from);
    table.activate(to);
    assert_eq!(table.game.move_count(), 1);
    table.draw();
    assert_eq!(len(&table.game, ZoneRole::Waste), 1);
    round_trip(&mut table, "whitehead")?;

    let mut table = start("whitehead", 4);
    for _ in 0..24 {
        table.draw();
    }
    assert_eq!(len(&table.game, ZoneRole::Stock), 0);
    let before = table.game.clone();
    table.draw();
    assert_eq!(table.game, before);
    Ok(())
}

#[test]
fn easthaven_deals_its_stock_to_the_columns() -> io::Result<()> {
    let mut table = start("easthaven", 3);
    for &zone in &table.game.spec().zones_of(ZoneRole::Tableau) {
        assert_eq!(table.game.zone(zone).len(), 3);
    }
    for width in [7, 7, 7, 7, 3] {
        let from = len(&table.game, ZoneRole::Stock);
        table.draw();
        assert_eq!(len(&table.game, ZoneRole::Stock), from - width);
        assert_eq!(len(&table.game, ZoneRole::Waste), 0);
    }
    round_trip(&mut table, "easthaven")
}
