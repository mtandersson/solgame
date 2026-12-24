//! Standard and Vegas scoring on the shared table.

use solgame_app::spec_game::SpecGame;
use solgame_app::{
    generic_table::GenericTable,
    history::{History, RecordedScore},
};
use solgame_core::engine::{save::SaveGame, Action, ZoneId, ZoneRole};
use solgame_core::{scoring::Mode, DrawProfile};

fn classic(draw: DrawProfile, mode: Mode) -> GenericTable {
    GenericTable::classic(draw, 5, mode).unwrap()
}

fn points(table: &GenericTable) -> Option<i64> {
    table.progress().score.map(RecordedScore::points)
}

fn history(name: &str) -> (History, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!(
        "solgame-shared-score-{name}-{}",
        std::process::id()
    ));
    (History::new(dir.clone()), dir)
}

fn column(table: &GenericTable, n: usize) -> ZoneId {
    table.game.spec().zones_of(ZoneRole::Tableau)[n]
}

/// The ace lying on top of the third column of deal 5.
fn ace_home(table: &GenericTable) -> Action {
    let from = column(table, 2);
    Action::Move {
        from,
        count: 1,
        to: table.game.spec().zones_of(ZoneRole::Foundation)[2],
    }
}

/// Play the shared winning deal, or stop where it can finish by itself.
fn replay(table: &mut GenericTable, stop_when_finishable: bool) {
    for token in include_str!("../../solgame-core/tests/fixtures/seed-5.replay").split_whitespace()
    {
        if stop_when_finishable
            && solgame_core::engine::assist::finish_plan(&table.game).is_some_and(|p| p.len() >= 2)
        {
            return;
        }
        if token == "D" {
            table.draw();
            continue;
        }
        let (from, to) = token.split_once('>').unwrap();
        let spec = table.game.spec();
        let zone = |name: &str| match name {
            "W" => spec.first_of(ZoneRole::Waste).unwrap(),
            "C" | "D" | "H" | "S" => {
                spec.zones_of(ZoneRole::Foundation)["CDHS".find(name).unwrap()]
            }
            column => spec.zones_of(ZoneRole::Tableau)[column.parse::<usize>().unwrap() - 1],
        };
        let (pile, index) = from.split_once('.').map_or((from, None), |(pile, index)| {
            (pile, Some(index.parse::<usize>().unwrap() - 1))
        });
        let (from, to) = (zone(pile), zone(to));
        let count = index.map_or(1, |i| table.game.zone(from).len() - i) as u8;
        table
            .execute(Action::Move { from, count, to })
            .unwrap_or_else(|e| panic!("{token}: {e}"));
    }
    assert!(!stop_when_finishable, "no finishable position found");
}

#[test]
fn score_follows_legal_moves_undo_redo_and_a_new_branch() {
    let mut table = classic(DrawProfile::One, Mode::Standard);
    assert_eq!(points(&table), Some(0));
    let ace = ace_home(&table);
    table.execute(ace).unwrap();
    assert_eq!(points(&table), Some(15));
    table.set_next_scoring(Mode::None);
    table.undo();
    assert_eq!(points(&table), Some(0));
    table.redo();
    assert_eq!(points(&table), Some(15));
    table.undo();
    table.draw();
    assert!(!table.can_redo());
    assert_eq!(points(&table), Some(0));
    // Without a chosen mode Klondike has the same simple score as other games.
    let simple = classic(DrawProfile::Three, Mode::None);
    assert_eq!(simple.scoring_mode(), Mode::None);
    assert_eq!(points(&simple), Some(0));
}

#[test]
fn a_save_replays_the_score_and_keeps_its_own_mode() {
    let mut table = classic(DrawProfile::One, Mode::Standard);
    let ace = ace_home(&table);
    table.execute(ace).unwrap();
    let mut save = table.save().unwrap();
    assert!(save.standard_score);
    save.elapsed_ms = 25_000;
    let (history, _) = history("standard");
    let decoded = SaveGame::decode(&save.encode().unwrap()).unwrap();
    let mut loaded = GenericTable::from_save(decoded, &history).unwrap();
    assert_eq!(points(&loaded), Some(11));
    assert_eq!(loaded.scoring_mode(), Mode::Standard);
    loaded.undo();
    assert_eq!(points(&loaded), Some(0));
    loaded.redo();
    assert_eq!(points(&loaded), Some(11));

    save.standard_score = false;
    let simple = GenericTable::from_save(save, &history).unwrap();
    assert_eq!(points(&simple), Some(5), "one card brought home");
    assert_eq!(simple.scoring_mode(), Mode::None);
}

#[test]
fn finish_scores_like_manual_moves() {
    let mut finish = classic(DrawProfile::One, Mode::Standard);
    replay(&mut finish, true);
    let prior = points(&finish).unwrap();
    finish.toggle_finish();
    assert!(finish.is_finishing());
    while finish.is_finishing() {
        finish.tick_finish();
    }
    assert!(finish.game.is_won());
    assert!(points(&finish).unwrap() > prior);
}

#[test]
fn a_scored_win_is_recorded_once_with_frozen_points() {
    let mut table = classic(DrawProfile::One, Mode::Standard);
    replay(&mut table, false);
    assert!(table.game.is_won());
    let win = table.observe_win().unwrap();
    assert!(matches!(win.score, Some(RecordedScore::Standard(points)) if points > 0));
    let (history, dir) = history("win");
    assert!(history.record(win).unwrap());
    table.undo();
    assert_eq!(table.observe_win(), None);
    assert!(table.attempt_state().1.is_none());
    table.redo();
    assert_eq!(table.observe_win(), Some(win));
    assert!(!history.record(win).unwrap());
    assert_eq!(
        history
            .summary()
            .unwrap()
            .for_variant(SpecGame::DRAW_ONE)
            .best_score,
        win.score
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn vegas_runs_out_of_passes_and_resumes_without_a_time_charge() {
    for (draw, draws) in [(DrawProfile::One, 24), (DrawProfile::Three, 26)] {
        let mut table = classic(draw, Mode::Vegas);
        assert_eq!(table.progress().score, Some(RecordedScore::Vegas(-52)));
        for _ in 0..draws {
            table.draw();
        }
        assert!(table.vegas_stock_exhausted());
        table.draw();
        assert_eq!(table.message, "All Vegas stock passes used.");
        assert_eq!(table.progress().moves, draws);
        table.undo();
        assert!(!table.vegas_stock_exhausted());
        table.redo();
        assert!(table.vegas_stock_exhausted());

        let mut save = table.save().unwrap();
        assert!(!save.standard_score);
        save.elapsed_ms = 500_000;
        let (history, _) = history("vegas");
        let resumed = GenericTable::from_save(save.clone(), &history).unwrap();
        assert_eq!(resumed.save().unwrap().deal, save.deal);
        assert_eq!(resumed.progress().score, Some(RecordedScore::Vegas(-52)));
        assert!(resumed.vegas_stock_exhausted());
    }
}
