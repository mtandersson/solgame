use std::sync::Arc;

use super::builders::one;
use super::two_way::{finished, kind, singles, table, whatever_the_suits, Kind, Supply, GAPS_ONLY};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, RankStep, ZoneRole::Foundation};
use crate::{Rank, Suit};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("windmill", "Windmill", None);

pub fn windmill() -> Arc<GameSpec> {
    let mut spec = table(
        IDENTITY,
        2,
        Supply::Waste(0),
        [
            Kind {
                suits: vec![Suit::Clubs],
                ..kind(1, Rank::Ace, RankStep::AscendingWrap, 52).empty()
            },
            kind(1, Rank::King, RankStep::Descending, 13).empty(),
        ],
    );
    whatever_the_suits(&mut spec, &[Rank::Ace]);
    singles(&mut spec, 8, 8);
    spec.rules.push(one(Foundation, Foundation, GAPS_ONLY));
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, windmill, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Half of all the cards go on one foundation in the middle of the mill.",
        layout: "An Ace starts the great foundation, and four more start empty. Eight columns hold one open card each. The other 95 cards are the stock.",
        tip: "Kings home early give you a place for high cards. Move a card back to the great foundation when it waits for that rank.",
        objective: "Build the first foundation up from Ace to King four times over, 52 cards in all. Build the other four down from King to Ace. Suits do not matter.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "any suit", "foundation transfers", "single pass"],
    navigation: Navigation::Piles,
}).also_called(&["Propeller"]);
