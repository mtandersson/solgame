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

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("royal-cotillion", "Royal Cotillion", None);

pub fn royal_cotillion() -> Arc<GameSpec> {
    use ZoneRole::{Stock, Waste};
    let mut spec = table(
        IDENTITY,
        2,
        Supply::Waste(0),
        [
            kind(1, Rank::Ace, BY_TWO, 13),
            kind(1, Rank::Two, BY_TWO, 13),
        ],
    );
    reserves(&mut spec, 4, 3, 3);
    columns(&mut spec, 16, 8, 1, 1);
    at_most(&mut spec, 1);
    spec.refill = filled_from(Waste, Some(Stock));
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, royal_cotillion, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Foundations that skip every second rank, sixteen open cards and a single pass.",
        layout: "One Ace and one Two of each suit start the foundations. Four reserves hold three open cards each, and sixteen columns in two rows hold one each. The other 68 cards are the stock.",
        tip: "Empty places take the top of the waste at once, so play from the columns when a useful card lies there.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "rank steps", "single pass"],
    navigation: Navigation::Piles,
}).also_called(&["Lords and Ladies"]);
