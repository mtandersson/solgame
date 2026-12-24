use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, MaxRun, Redeals};
use crate::games::klondike::table::{equal, Feed, Table, ALTERNATING};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("big-streets", "Big Streets", None);

pub fn big_streets() -> Arc<GameSpec> {
    Table {
        opening: equal(12, 4, 4),
        onto: ALTERNATING,
        run: ALTERNATING,
        max_run: MaxRun::OneWithEmptyBuffers,
        empty: EmptyAccepts::Any,
        ..Table::new(
            3,
            12,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, big_streets, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Streets with three decks.",
        layout: "Twelve columns hold four open cards each. The other 108 cards are the stock.",
        tip: "Alternating colours give every card six places to land. Use that to empty a column early.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["three decks", "alternating colours", "single cards"],
    navigation: Navigation::Piles,
});
