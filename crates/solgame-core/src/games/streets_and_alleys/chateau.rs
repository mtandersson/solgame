use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, MaxRun};
use crate::games::klondike::table::{equal, homes_first, Feed, Table, ANY_SUIT};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("chateau", "Chateau", None);

pub fn chateau() -> Arc<GameSpec> {
    Table {
        opening: homes_first(Rank::Ace, 2, equal(12, 8, 8)),
        onto: ANY_SUIT,
        run: ANY_SUIT,
        max_run: MaxRun::Unlimited,
        ..Table::new(2, 12, Feed::Nothing)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, chateau, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Castles,
    rules: RuleText {
        summary: "A two-deck castle where runs of any suits move together.",
        layout: "The eight Aces start the foundations. The other 96 cards form twelve open columns of eight.",
        tip: "Kings are the only cards that can fill a gap, so dig out a King before you empty a column.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "open tableau", "runs"],
    navigation: Navigation::Piles,
});
