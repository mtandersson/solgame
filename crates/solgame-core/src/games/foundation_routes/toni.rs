use std::sync::Arc;

use super::builders::one;
use super::two_way::{columns, dealt_again, finished, table, up_and_down, Supply, GAPS_ONLY};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, ZoneRole::Foundation};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("toni", "Toni", None);

pub fn toni() -> Arc<GameSpec> {
    let mut spec = table(IDENTITY, 2, Supply::Rows, up_and_down());
    columns(&mut spec, 12, 12, 1, 1);
    spec.rules.push(one(Foundation, Foundation, GAPS_ONLY));
    dealt_again(&mut spec, 2);
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, toni, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Twelve piles that are gathered twice, and foundations that share their cards.",
        layout: "One Ace and one King of each suit start the foundations. Twelve columns hold one open card each. The other 84 cards are the stock.",
        tip: "When the two foundations of a suit meet, move cards across to let the cards on the table in.",
        stock: "Deal one open card onto each column, empty ones too. When the stock is empty you can gather the columns from left to right and deal again without a shuffle, twice (D).",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "up and down", "foundation transfers", "two redeals"],
    navigation: Navigation::Piles,
});
