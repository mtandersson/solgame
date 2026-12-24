use std::sync::Arc;

use super::two_way::{finished, singles, table, up_and_down, Kind, Supply};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("picture-patience", "Picture Patience", None);

pub fn picture_patience() -> Arc<GameSpec> {
    let kinds = up_and_down().map(Kind::empty);
    let mut spec = table(IDENTITY, 2, Supply::Waste(0), kinds);
    singles(&mut spec, 9, 9);
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, picture_patience, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Patriarchs with empty foundations and only one pass. It is seldom won.",
        layout: "Nine columns hold one open card each, and the eight foundations start empty. The other 95 cards are the stock.",
        tip: "Play from the columns first: it brings the top of the waste down where you can use it later.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "up and down", "single pass"],
    navigation: Navigation::Piles,
});
