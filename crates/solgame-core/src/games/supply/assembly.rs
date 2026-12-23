use std::sync::Arc;

use super::builders::any_suit_homes;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::*;
use crate::games::klondike::table::{equal, validated, Feed, Table, ANY_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("assembly", "Assembly", None);

pub fn assembly() -> Arc<GameSpec> {
    let mut spec = Table {
        opening: equal(4, 1, 1),
        onto: ANY_SUIT,
        run: ANY_SUIT,
        max_run: MaxRun::OneWithEmptyBuffers,
        empty: EmptyAccepts::Any,
        ..Table::new(
            1,
            4,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .spec(IDENTITY);
    any_suit_homes(&mut spec);
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, assembly, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Suits never matter: build down on four columns and up on four foundations.",
        layout: "Four columns start with one open card each. The other 48 cards are the stock.",
        tip: "Keep one column free as long as you can. Four long runs leave no place for the next King.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["any suit", "four columns", "single pass"],
    navigation: Navigation::Piles,
});
