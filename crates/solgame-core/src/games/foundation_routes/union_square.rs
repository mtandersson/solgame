use super::builders::link;
use super::there_and_back::{one_way, square, UP_AND_DOWN};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("union-square", "Union Square", None);

pub fn union_square() -> Arc<GameSpec> {
    let mut spec = square(
        IDENTITY,
        16,
        8,
        link(RankStep::Adjacent, SuitRule::Same),
        EmptyAccepts::Any,
        &UP_AND_DOWN,
    );
    one_way(&mut spec);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, union_square, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Sixteen small piles that each go up or down, and foundations that do first one and then the other.",
        layout: "Sixteen columns in two rows hold one open card each. The other 88 cards are the stock.",
        objective: "Build four foundations, one for each suit, up from Ace to King and then down again from King to Ace, 26 cards in all.",
        tip: "Build one pile of a suit up and the other down. The first half of a foundation takes the one, the second half the other.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "up or down", "foundations up and down", "one pass"],
    navigation: Navigation::Piles,
});
