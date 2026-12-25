use crate::games::klondike::table::{Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("big-deal", "Big Deal", None);

pub fn big_deal() -> Arc<GameSpec> {
    Table {
        takeback: true,
        ..Table::new(
            4,
            12,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(1),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, big_deal, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Klondike with four decks and twelve columns.",
        layout: "Twelve columns hold one to twelve cards, each with only its last card open. The other 130 cards are the stock.",
        tip: "The stock comes only twice. In the first round, use it to turn up hidden cards rather than to fill the foundations.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["four decks", "alternating colors", "draw one", "one redeal"],
    navigation: Navigation::Piles,
});
