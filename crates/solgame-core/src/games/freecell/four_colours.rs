use std::sync::Arc;

use super::cell_builders::{cell, common, finish, homes, routes, UP_SUITED};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::*;
use crate::Rank;
use crate::Suit;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("four-colours", "Four Colours", None);
pub const FOUR_COLOURS: &str = IDENTITY.key;

pub fn four_colours() -> Arc<GameSpec> {
    use ZoneRole::Tableau;
    let mut spec = common(IDENTITY, 1, 7);
    for (i, suit) in Suit::ALL.into_iter().enumerate() {
        let i = i as u8;
        spec.zones.push(cell(i, false).fixed_suit(suit));
    }
    spec.zones.extend(homes(4, true, 13, 4));
    spec.deal = vec![DealStep::OpenBySuit { role: Tableau }];
    spec.rules = routes(
        EmptyAccepts::Any,
        false,
        UP_SUITED,
        EmptyAccepts::Rank(Rank::Ace),
    );
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, four_colours, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Start with the suits separated, then build across colours.",
        layout: "Each suit begins in its own open column of thirteen cards. Three other columns and four suit-marked cells start empty.",
        tip: "An empty column can take a full legal tail; use cells to hold individual cards in their own suit.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["suit opening", "suit cells", "no transport limit"],
    navigation: Navigation::Piles,
});
