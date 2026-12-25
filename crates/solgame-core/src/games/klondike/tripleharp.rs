use crate::games::klondike::table::{Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("tripleharp", "Tripleharp", None);

pub fn tripleharp() -> Arc<GameSpec> {
    Table {
        max_run: MaxRun::One,
        takeback: true,
        ..Table::new(
            3,
            12,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(3),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, tripleharp, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Harp with three decks and twelve columns.",
        layout: "Twelve columns hold one to twelve cards, each with only its last card open. The other 78 cards are the stock.",
        tip: "Cards move one at a time, so a long run stays where it is. Build it where the cards below can wait.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["three decks", "single cards", "three redeals"],
    navigation: Navigation::Piles,
});
