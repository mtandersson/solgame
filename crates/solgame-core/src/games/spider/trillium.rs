use std::sync::Arc;

use super::table::{hidden_then_open, Finish, Table, ALTERNATING, ROWS};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("trillium", "Trillium", None);

pub fn trillium() -> Arc<GameSpec> {
    hidden_then_open(
        Table {
            onto: ALTERNATING,
            run: ALTERNATING,
            finish: Finish::Runs(ALTERNATING),
            rows: Some(ROWS),
            ..Table::spider(2, vec![(4, 1); 13])
        }
        .spec(IDENTITY),
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, trillium, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Thirteen wide columns, built down in alternating colours.",
        layout: "Thirteen columns of four cards: hidden, open, hidden, open. The other 52 cards are the stock.",
        tip: "You can see every second card. Dig where two useful cards lie close together.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["alternating colours", "two decks", "thirteen columns"],
    navigation: Navigation::Piles,
});
