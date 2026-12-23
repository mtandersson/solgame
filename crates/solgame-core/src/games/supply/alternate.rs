use std::sync::Arc;

use super::builders::{checked, ANY};
use super::waste_heaps::heaps;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{ColourRule, DealStep, EmptyAccepts, GameSpec, Link, RankStep, ZoneRole};
use crate::{Card, Rank, Suit};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("alternate", "Alternate", None);

pub fn alternate() -> Arc<GameSpec> {
    use ZoneRole::Foundation;
    let colours = |rank| Link {
        rank,
        colour: ColourRule::Alternating,
        ..ANY
    };
    let mut spec = heaps(IDENTITY, 1, 4, colours(RankStep::Ascending));
    for home in spec
        .zones
        .iter_mut()
        .filter(|zone| zone.role == Foundation)
        .skip(2)
    {
        home.onto_override = Some(colours(RankStep::Descending));
        home.empty_override = Some(EmptyAccepts::Rank(Rank::King));
    }
    let first = [
        (Rank::Ace, Suit::Hearts),
        (Rank::Ace, Suit::Diamonds),
        (Rank::King, Suit::Spades),
        (Rank::King, Suit::Clubs),
    ];
    spec.deal.splice(
        0..0,
        first.map(|(rank, suit)| DealStep::SpecificCard {
            role: Foundation,
            card: Card { rank, suit },
            face_up: true,
        }),
    );
    checked(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, alternate, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Sir Tommy with two foundations up from the red Aces and two down from the black Kings.",
        layout: "The two red Aces and the two black Kings start the foundations. One open card lies beside the stock of 47, and four heaps start empty.",
        tip: "Red Aces, Threes and other odd red cards go up together with the even black ones. All other cards go down, so keep the two kinds in different heaps.",
        objective: "Build two foundations up from the red Aces to King and two down from the black Kings to Ace, all in alternating colours.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["four heaps", "alternating colours", "up and down"],
    navigation: Navigation::Piles,
});
