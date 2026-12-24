use std::sync::Arc;

use super::two_way::{columns, finished, kind, onto_columns, table, Supply, GAPS_ONLY};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    EmptyAccepts, GameSpec, RankStep, WinRule,
    ZoneRole::{Foundation, Tableau},
};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("desert-island", "Desert Island", None);

pub fn desert_island() -> Arc<GameSpec> {
    let kinds = [kind(2, Rank::Ace, RankStep::Ascending, 10)];
    let mut spec = table(IDENTITY, 2, Supply::Rows, kinds);
    columns(&mut spec, 24, 8, 1, 1);
    spec.rules
        .push(onto_columns(Tableau, GAPS_ONLY, EmptyAccepts::Any));
    spec.win = WinRule::CountIn {
        role: Foundation,
        count: 80,
    };
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, desert_island, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Twenty-four piles, and court cards that are stranded for good.",
        layout: "The eight Aces start the foundations. Twenty-four columns in three rows hold one open card each. The other 72 cards are the stock.",
        tip: "Before you deal a row, move court cards into gaps so that they lie on nothing you need.",
        objective: "Build eight foundations up from Ace to Ten, in suit. The Jacks, Queens and Kings stay on the table.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "stock rows", "twenty-four columns"],
    navigation: Navigation::Piles,
});
