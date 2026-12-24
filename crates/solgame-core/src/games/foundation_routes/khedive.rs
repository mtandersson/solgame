use std::sync::Arc;

use super::two_way::{finished, kind, singles, table, Supply};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, RankStep};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("khedive", "Khedive", None);

pub fn khedive() -> Arc<GameSpec> {
    let kinds = [kind(2, Rank::Ace, RankStep::Ascending, 13).empty()];
    let mut spec = table(IDENTITY, 2, Supply::Waste(0), kinds);
    singles(&mut spec, 25, 9);
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, khedive, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Twenty-five open cards that can only go home, and a single pass.",
        layout: "Twenty-five columns hold one open card each, and the eight foundations start empty. The other 79 cards are the stock.",
        tip: "When two equal cards are open, play the one from the columns. Its place takes a card from the waste.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "single cards", "single pass"],
    navigation: Navigation::Piles,
});
