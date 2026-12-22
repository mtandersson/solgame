//! Games with a score of their own show it from the first deal to the record.
use solgame_app::{
    generic_table::GenericTable,
    history::{History, RecordedScore},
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
    ] {
        let expected = |table: &GenericTable| {
            let points = kind.points(&table.game.view(), table.game.move_count());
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
    assert_eq!(score(&GenericTable::new("freecell", 5)?), None);
    Ok(())
}
