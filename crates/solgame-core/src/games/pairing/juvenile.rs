use std::sync::Arc;

use super::open_fourteens::open_fourteens;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("juvenile", "Juvenile", None);

pub fn juvenile() -> Arc<GameSpec> {
    open_fourteens(IDENTITY, 2, [vec![8], vec![6; 16]].concat(), 9)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, juvenile, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Clear 17 open piles with two decks in pairs that add up to 14.",
        layout: "Two rows of open piles. The first pile holds eight cards and the other sixteen hold six each.",
        tip: "Start on the tall pile early, because its lowest cards need the longest time to reach.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "pairs", "sum 14", "all visible"],
    navigation: Navigation::Piles,
});
