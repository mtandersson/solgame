use std::sync::Arc;

use super::two_way::{at_most, columns, filled_from, finished, kind, table, Supply, BY_TWO};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, RankStep, ZoneRole};
use crate::Rank;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("royal-rendezvous", "Royal Rendezvous", None);

pub fn royal_rendezvous() -> Arc<GameSpec> {
    use ZoneRole::{Stock, Waste};
    let mut spec = table(
        IDENTITY,
        2,
        Supply::Waste(0),
        [
            kind(1, Rank::Ace, RankStep::Ascending, 13),
            kind(1, Rank::Ace, BY_TWO, 6),
            kind(1, Rank::Two, BY_TWO, 6),
            kind(1, Rank::King, RankStep::Ascending, 1).empty(),
        ],
    );
    columns(&mut spec, 16, 8, 1, 1);
    at_most(&mut spec, 1);
    spec.refill = filled_from(Waste, Some(Stock));
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, royal_rendezvous, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Four kinds of foundations: every rank, the odd ones, the even ones and the Kings.",
        layout: "All Aces and one Two of each suit start the foundations. Sixteen columns in two rows hold one open card each, and the other 76 cards are the stock.",
        tip: "Feed the foundations that skip a rank first when both can take a card. They need fewer cards to go on.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "rank steps", "single pass"],
    navigation: Navigation::Piles,
}).also_called(&["Royal Appointment"]);
