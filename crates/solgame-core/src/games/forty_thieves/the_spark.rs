use crate::games::klondike::table::{equal, Feed, Table, SAME_SUIT};
use crate::games::prelude::*;

const UP: Link = SAME_SUIT.step(RankStep::Ascending);

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("the-spark", "The Spark", None);

pub fn the_spark() -> Arc<GameSpec> {
    sparks(IDENTITY, 2, 12)
}

/// Columns go up and foundations down, with two wastes.
pub(super) fn sparks(identity: BuiltinIdentity, decks: u8, columns: u8) -> Arc<GameSpec> {
    let mut spec = Table {
        opening: equal(columns, 1, 1),
        onto: UP,
        run: UP,
        max_run: MaxRun::One,
        empty: EmptyAccepts::Any,
        base: Rank::King,
        ..Table::new(decks, columns, Feed::Wastes(2))
    }
    .spec(identity);
    for rule in &mut spec.rules {
        if rule.to == Foundation {
            rule.onto.rank = RankStep::Descending;
        }
    }
    if let Some(row) = &mut spec.deal_row {
        row.per_pile = 3;
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, the_spark, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Foundations go down from the King while the columns build up.",
        layout: "Twelve columns hold one open card each. The other 92 cards are the stock.",
        tip: "Everything runs the other way here: get the Kings out first and leave low cards where they are.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "two wastes", "foundations down", "no redeal"],
});
