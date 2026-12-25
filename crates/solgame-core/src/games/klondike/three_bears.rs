use crate::games::klondike::table::{Feed, Table, SAME_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("three-bears", "Three Bears", None);

pub fn three_bears() -> Arc<GameSpec> {
    Table {
        onto: SAME_SUIT,
        run: SAME_SUIT,
        takeback: true,
        ..Table::new(
            3,
            13,
            Feed::Waste {
                draw: 3,
                redeals: Redeals::Unlimited,
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, three_bears, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Triple Klondike where you build in suit.",
        layout: "Thirteen columns hold one to thirteen cards, each with only its last card open. The other 65 cards are the stock.",
        tip: "Each card fits on only three others. Go through the stock once to see where they are before you cover any.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["three decks", "suited sequences", "draw three", "unlimited redeals"],
    navigation: Navigation::Piles,
});
