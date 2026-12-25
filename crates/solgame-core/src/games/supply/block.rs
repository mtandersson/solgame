use crate::games::klondike::table::{equal, Feed, Table, SAME_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("block", "Block", None);

pub fn block() -> Arc<GameSpec> {
    let mut spec = Table {
        opening: equal(12, 2, 2),
        onto: SAME_SUIT,
        run: SAME_SUIT,
        max_run: MaxRun::One,
        empty: EmptyAccepts::Any,
        ..Table::new(2, 12, Feed::Rows)
    }
    .spec(IDENTITY);
    spec.refill = Some(RefillRule::one(Stock, Tableau));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, block, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Twelve columns in suit that soon block each other.",
        layout: "Twelve columns have two open cards each. The other 80 cards are the stock.",
        tip: "Each row from the stock buries what you have built. Play every card that fits before you deal.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "same suit", "stock rows", "automatic refills"],
});
