use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::engine::{DealRowRule, DealRowWidth};
use crate::games::spider::table::{hidden_then_open, Finish, Table, ALTERNATING, KINGS_ONLY, ROWS};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("fechters-game", "Fechter’s Game", None);

pub fn fechters_game() -> Arc<GameSpec> {
    hidden_then_open(
        Table {
            onto: ALTERNATING,
            run: ALTERNATING,
            empty: KINGS_ONLY,
            finish: Finish::Runs(ALTERNATING),
            rows: Some(DealRowRule {
                width: DealRowWidth::SkipKingRuns(ALTERNATING),
                ..ROWS
            }),
            ..Table::spider(2, vec![(4, 1); 12])
        }
        .spec(IDENTITY),
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, fechters_game, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Spider,
    rules: RuleText {
        summary: "Lily on twelve columns, and new rows leave runs from a King alone.",
        layout: "Twelve columns of four cards: hidden, open, hidden, open. The other 56 cards are the stock.",
        tip: "Start a run from a King in as many columns as you can before you deal. The new cards then land elsewhere.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["alternating colours", "two decks", "twelve columns", "stock rows"],
    navigation: Navigation::Piles,
});
