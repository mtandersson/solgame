use super::builders::link;
use super::there_and_back::{square, UP_AND_DOWN};
use super::two_way::filled_from;
use crate::games::prelude::*;
use ZoneRole::{Foundation, Stock, Waste};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("solid-square", "Solid Square", None);

pub fn solid_square() -> Arc<GameSpec> {
    let mut spec = square(
        IDENTITY,
        20,
        10,
        link(RankStep::AdjacentWrap, SuitRule::Same),
        EmptyAccepts::None,
        &UP_AND_DOWN,
    );
    let aces = Suit::ALL.map(|suit| DealStep::SpecificCard {
        role: Foundation,
        card: Card {
            rank: Rank::Ace,
            suit,
        },
        face_up: true,
    });
    spec.deal.splice(0..0, aces);
    spec.refill = filled_from(Waste, Some(Stock));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, solid_square, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Union Square with twenty piles that may turn round, and gaps that fill themselves.",
        layout: "One Ace of each suit starts its foundation. Twenty columns in two rows hold one open card each. The other 80 cards are the stock.",
        objective: "Build four foundations, one for each suit, up from Ace to King and then down again from King to Ace, 26 cards in all.",
        tip: "A pile can go up and then down again. Turn a run round by moving it card by card.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["two decks", "up or down", "foundations up and down", "one pass"],
    navigation: Navigation::Piles,
});
