use std::sync::Arc;

use super::two_way::{finished, singles, table, up_and_down, Supply};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("patriarchs", "Patriarchs", None);

pub fn patriarchs() -> Arc<GameSpec> {
    let mut spec = table(IDENTITY, 2, Supply::Waste(1), up_and_down());
    singles(&mut spec, 9, 9);
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, patriarchs, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Nine open cards, foundations that go both ways, and twice through the stock.",
        layout: "One Ace and one King of each suit start the foundations. Nine columns hold one open card each. The other 87 cards are the stock.",
        tip: "A gap takes the top card of the waste, so play from the columns when that card is in your way.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "up and down", "one redeal"],
    navigation: Navigation::Piles,
});
