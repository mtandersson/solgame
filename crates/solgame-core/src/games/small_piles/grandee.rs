use super::builders::in_rows;
use crate::games::klondike::table::{equal, Feed, Table, SAME_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("grandee", "Grandee", None);

pub fn grandee() -> Arc<GameSpec> {
    let mut spec = Table {
        opening: equal(14, 1, 1),
        onto: SAME_SUIT,
        run: SAME_SUIT,
        max_run: MaxRun::One,
        empty: EmptyAccepts::Any,
        ..Table::new(2, 14, Feed::Rows)
    }
    .spec(IDENTITY);
    in_rows(&mut spec, 7);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, grandee, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Fourteen piles in suit, and a new card on every one of them when you are stuck.",
        layout: "Fourteen columns in two rows hold one open card each. The other 90 cards are the stock.",
        tip: "Move cards into sequence before you deal. Six full rows come, and a short one of six cards last.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "fourteen columns", "same suit", "stock rows"],
    navigation: Navigation::Piles,
});
