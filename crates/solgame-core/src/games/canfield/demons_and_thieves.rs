use std::sync::Arc;

use super::builders::{finish, with_decks};
use super::classic::canfield;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    ColourRule, DealStep, GameSpec, Link, RankStep, Redeals, StockPolicy, SuitRule, ZoneRole,
};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("demons-and-thieves", "Demons and Thieves", None);

/// Columns that build as in Canfield; the others build as in Forty Thieves.
const DEMONS: usize = 4;

pub fn demons_and_thieves() -> Arc<GameSpec> {
    let in_suit = Link {
        rank: RankStep::DescendingWrap,
        colour: ColourRule::Any,
        suit: SuitRule::Same,
    };
    let mut spec = with_decks(canfield(), IDENTITY, 2, 9, 13);
    for id in spec.zones_of(ZoneRole::Tableau).into_iter().skip(DEMONS) {
        let zone = &mut spec.zones[id.index()];
        zone.onto_override = Some(in_suit);
        zone.run_override = Some(in_suit);
    }
    for step in &mut spec.deal {
        if let DealStep::OneEach { role, .. } = *step {
            *step = DealStep::Heights {
                role,
                heights: vec![1, 1, 1, 1, 8, 8, 8, 8, 8],
                face_up_tail: 8,
            };
        }
    }
    spec.stock = Some(StockPolicy {
        draw: 1,
        redeals: Redeals::Limited(2),
    });
    spec.refill = None;
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, demons_and_thieves, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Canfield,
    rules: RuleText {
        summary: "Canfield on the left and Forty Thieves on the right, with one stock for both.",
        layout: "Thirteen cards form the reserve with only the top one open. One card starts the first foundation. The four left columns start with one open card each, and the five right columns with eight. The other 46 cards are the stock.",
        tip: "The left columns are easy to build on. Use them to take the long right columns apart.",
        moves: &[
            "The four left columns build down in alternating colours, and the five right columns build down in suit. A King goes on an Ace.",
            "A run moves as one if it is in order where it lies: in alternating colours in a left column, in suit in a right one. Its first card must fit where it lands, on either side.",
            "An empty column takes any card or run.",
            "Play the top card of the reserve to a column or a foundation. Nothing goes to the reserve.",
            "Play top cards to the foundations. Cards stay there.",
        ],
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "reserve", "wrapping", "two redeals"],
    navigation: Navigation::Piles,
});
