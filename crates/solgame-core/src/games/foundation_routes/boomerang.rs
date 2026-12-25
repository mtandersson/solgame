use super::builders::link;
use super::there_and_back::{one_way, square, SEVEN_TO_ACE};
use super::two_way::filled_from;
use crate::games::prelude::*;
use ZoneRole::{Stock, Waste};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("boomerang", "Boomerang", None);

pub fn boomerang() -> Arc<GameSpec> {
    let mut spec = square(
        IDENTITY,
        12,
        6,
        link(RankStep::Adjacent, SuitRule::Same),
        EmptyAccepts::None,
        &SEVEN_TO_ACE,
    );
    one_way(&mut spec);
    spec.left_out = SHORT_DECK.to_vec();
    spec.refill = filled_from(Waste, Some(Stock));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, boomerang, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Two short decks, on foundations that go from Seven to the Ace and come back.",
        layout: "The game is played with the Aces and the cards from Seven to King of two decks. Twelve columns in two rows hold one open card each. The other 52 cards are the stock.",
        objective: "Build four foundations, one for each suit, up from Seven to King. An Ace goes on the King, then the cards go down again from King to Seven, and the other Ace comes last.",
        tip: "One Ace of each suit is needed half way and the other one last. An Ace fits on no column, so it stays where it is until then.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "short deck", "up or down", "foundations up and down"],
    navigation: Navigation::Piles,
});
