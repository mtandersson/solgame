use std::sync::Arc;

use super::two_way::{columns, dealt_again, finished, kind, table, Supply};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, RankStep};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("two-rings", "Two Rings", None);

pub fn two_rings() -> Arc<GameSpec> {
    let kinds = [
        kind(2, Rank::Seven, RankStep::Ascending, 7),
        kind(2, Rank::Six, RankStep::Descending, 6),
    ];
    let mut spec = table(IDENTITY, 2, Supply::Rows, kinds);
    columns(&mut spec, 8, 8, 1, 1);
    dealt_again(&mut spec, 1);
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, two_rings, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Sevens go up, Sixes go down, and eight piles wait for their turn.",
        layout: "The Sevens and the Sixes start sixteen foundations. Eight columns hold one open card each. The other 80 cards are the stock.",
        tip: "Play all you can before each row. The second deal keeps the order of the columns, so an early gap changes what comes later.",
        stock: "Deal one open card onto each column, empty ones too. When the stock is empty you can gather the columns from left to right and deal again without a shuffle, once (D).",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "sixes and sevens", "stock rows", "one redeal"],
    navigation: Navigation::Piles,
});
