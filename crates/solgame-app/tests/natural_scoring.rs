//! Games with a score of their own show it from the first deal to the record.
use solgame_app::spec_game::SpecGame;
use solgame_app::{
    generic_table::GenericTable,
    history::{Attempt, Deal, History, Outcome, RecordedScore, Win},
};
use solgame_core::{
    engine::{golf::GOLF_NON_WRAPPING, spider::SPIDER_1SUIT, Game as _},
    scoring::Natural,
};

fn score(table: &GenericTable) -> Option<RecordedScore> {
    table.progress().score
}

#[test]
fn the_score_follows_moves_undo_and_resume() -> std::io::Result<()> {
    for (id, kind, start) in [
        (SPIDER_1SUIT, Natural::Spider, 500),
        (GOLF_NON_WRAPPING, Natural::Golf, 35),
        ("pyramid-single-pass", Natural::Pyramid, 0),
        ("freecell", Natural::Home, 0),
        ("aces-up", Natural::Home, 0),
        ("clock", Natural::Home, 0),
    ] {
        let expected = |table: &GenericTable| {
            let points = kind.points(&table.game);
            Some(RecordedScore::Natural(kind, points))
        };
        let mut table = GenericTable::new(id, 5)?;
        assert_eq!(
            score(&table),
            Some(RecordedScore::Natural(kind, start)),
            "{id}"
        );
        for _ in 0..20 {
            let Some(action) = table.game.legal_actions().first().copied() else {
                break;
            };
            table.execute(action).unwrap();
            assert_eq!(score(&table), expected(&table), "{id}");
        }
        let history = History::new(std::env::temp_dir().join("solgame-natural-scoring-none"));
        let resumed = GenericTable::from_save(table.save()?, &history)?;
        assert_eq!(score(&resumed), score(&table), "{id}");
        while table.game.move_count() > 0 {
            table.undo();
        }
        assert_eq!(
            score(&table),
            Some(RecordedScore::Natural(kind, start)),
            "{id}"
        );
    }
    Ok(())
}

#[test]
fn high_scores_rank_deals_and_the_overall_score_leaves_vegas_out() -> std::io::Result<()> {
    let dir = std::env::temp_dir().join(format!("solgame-high-scores-{}", std::process::id()));
    let history = History::new(dir.clone());
    let deal = |id: &str, seed, moves, score| {
        let deal = Deal {
            variant: SpecGame::from_game_id(id).unwrap(),
            shuffle_version: 1,
            seed,
        };
        Win {
            score,
            ..Attempt::start(deal).progress(moves)
        }
    };
    let home = |points| Some(RecordedScore::Natural(Natural::Home, points));
    let golf = |left| Some(RecordedScore::Natural(Natural::Golf, left));

    history.record(deal("freecell", 1, 120, home(260)))?;
    history.record(deal("freecell", 2, 90, home(260)))?;
    history.record(deal("freecell", 3, 80, None))?; // from before every game had a score
    history.record_abandoned(deal("freecell", 4, 40, home(100)))?;
    let replayed = deal("freecell", 5, 60, home(150));
    history.record_lost(replayed)?;
    history.record_abandoned(deal(GOLF_NON_WRAPPING, 6, 20, golf(9)))?;
    history.record_lost(deal(GOLF_NON_WRAPPING, 7, 30, golf(3)))?;
    history.record(deal(
        "klondike-draw3",
        8,
        99,
        Some(RecordedScore::Vegas(208)),
    ))?;
    // The player's own rules keep high scores but do not add to the overall score.
    history.record(deal("klondike-draw1--d2", 9, 99, home(260)))?;

    let seeds = |id: &str| -> std::io::Result<Vec<(u64, Outcome)>> {
        let ranked = history.high_scores(SpecGame::from_game_id(id).unwrap())?;
        Ok(ranked.iter().map(|(w, how)| (w.deal.seed, *how)).collect())
    };
    let (won, lost, left) = (Outcome::Won, Outcome::Lost, Outcome::Abandoned);
    assert_eq!(
        seeds("freecell")?,
        [(2, won), (1, won), (5, lost), (4, left)]
    );
    assert_eq!(seeds(GOLF_NON_WRAPPING)?, [(7, lost), (6, left)]);
    assert_eq!(seeds("klondike-draw3")?, []);
    assert_eq!(seeds("klondike-draw1--d2")?, [(9, won)]);
    let summary = history.summary()?;
    assert_eq!(summary.overall(), (260 + 5 * 32, 2));

    // Winning the lost deal after all lists it once, as a win.
    history.record(Win {
        score: home(260),
        moves: 95,
        ..replayed
    })?;
    assert_eq!(
        seeds("freecell")?,
        [(2, won), (5, won), (1, won), (4, left)]
    );
    std::fs::remove_dir_all(dir)
}
