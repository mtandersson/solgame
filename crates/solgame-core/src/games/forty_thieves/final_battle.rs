use crate::games::klondike::table::{equal, Feed, Table, ANY_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("final-battle", "Final Battle", None);

pub fn final_battle() -> Arc<GameSpec> {
    Table {
        opening: equal(6, 1, 1),
        onto: ANY_SUIT,
        run: ANY_SUIT,
        empty: EmptyAccepts::Any,
        ..Table::new(
            2,
            6,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, final_battle, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Double Rail with a sixth column.",
        layout: "Six columns start with one open card each. The other 98 cards are the stock.",
        tip: "Keep one column empty as long as you can. It carries you past the next low card in the stock.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "any suit", "six columns", "no redeal"],
});
