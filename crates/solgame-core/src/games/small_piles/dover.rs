use crate::games::klondike::table::{equal, waste_fills_gaps, Feed, Table, ANY_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("dover", "Dover", None);

pub fn dover() -> Arc<GameSpec> {
    let spec = Table {
        opening: equal(8, 3, 3),
        onto: ANY_SUIT,
        run: ANY_SUIT,
        max_run: MaxRun::One,
        empty: EmptyAccepts::None,
        ..Table::new(2, 8, Feed::Wastes(3))
    }
    .spec(IDENTITY);
    waste_fills_gaps(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, dover, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Bristol with two decks, foundations in suit, and gaps that the wastes can fill.",
        layout: "Eight columns hold three open cards each. The other 80 cards are the stock, dealt to three wastes.",
        tip: "Look for the waste with the best card before you fill a gap. What lies under it comes up next.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "three wastes", "any suit", "single cards"],
    navigation: Navigation::Piles,
});
