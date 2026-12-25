use crate::games::klondike::table::{Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("alexandria", "Alexandria", None);

pub fn alexandria() -> Arc<GameSpec> {
    Table {
        opening: vec![DealStep::Heights {
            role: ZoneRole::Tableau,
            heights: vec![1, 2, 3, 4, 5, 6, 7, 6, 5, 4, 3, 2, 1],
            face_up_tail: 7,
        }],
        ..Table::new(
            3,
            13,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, alexandria, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Thieves of Egypt with three decks and a wider, lower pyramid.",
        layout: "Thirteen open columns hold one to seven cards and then six to one. The other 107 cards are the stock.",
        tip: "Most of the cards are in the stock. Open the short columns at the edges for its Kings.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["three decks", "pyramid", "kings only"],
    navigation: Navigation::Piles,
});
