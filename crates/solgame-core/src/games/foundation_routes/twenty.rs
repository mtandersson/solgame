use std::sync::Arc;

use super::two_way::{
    columns, filled_from, finished, onto_columns, table, up_and_down, Supply, GAPS_ONLY,
};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("twenty", "Twenty", None);

pub fn twenty() -> Arc<GameSpec> {
    use ZoneRole::{Stock, Tableau};
    let mut spec = table(IDENTITY, 2, Supply::Rows, up_and_down());
    columns(&mut spec, 20, 10, 1, 1);
    spec.rules
        .push(onto_columns(Tableau, GAPS_ONLY, EmptyAccepts::Any));
    spec.refill = filled_from(Stock, None);
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, twenty, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Twenty piles that the stock covers row by row, and foundations that go both ways.",
        layout: "One Ace and one King of each suit start the foundations. Twenty columns in two rows hold one open card each, and the other 76 cards are the stock.",
        tip: "Empty piles bring new cards one at a time, so go on as long as you can before you deal a row over everything.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "twenty columns", "stock rows"],
    navigation: Navigation::Piles,
});
