use std::sync::Arc;

use super::two_way::{
    at_most, columns, filled_from, finished, kind, reserves, table, Supply, BY_TWO,
};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, ZoneRole};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("boulevard", "Boulevard", None);

pub fn boulevard() -> Arc<GameSpec> {
    use ZoneRole::{Stock, Waste};
    let mut spec = table(
        IDENTITY,
        2,
        Supply::Waste(2),
        [
            kind(1, Rank::Ace, BY_TWO, 13).empty(),
            kind(1, Rank::Two, BY_TWO, 13).empty(),
        ],
    );
    reserves(&mut spec, 3, 6, 1);
    columns(&mut spec, 9, 9, 1, 1);
    at_most(&mut spec, 1);
    spec.refill = filled_from(Waste, Some(Stock));
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, boulevard, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Odd and Even with three hidden reserves and one more redeal.",
        layout: "Three reserves hold six cards each, and only the top one is open. Nine columns hold one open card each. The other 77 cards are the stock, and the foundations start empty.",
        tip: "Before you play a card from a column, look at the waste: its top card takes the empty place.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "rank steps", "two redeals"],
    navigation: Navigation::Piles,
});
