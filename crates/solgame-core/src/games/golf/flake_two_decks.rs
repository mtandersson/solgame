use super::flake::up_and_down;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("flake-two-decks", "Flake (2 Decks)", None);

pub fn flake_two_decks() -> Arc<GameSpec> {
    up_and_down(IDENTITY, vec![13; 8], EmptyAccepts::Any).finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, flake_two_decks, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::StockLattice { fan_height: 420 }),
    family: Family::Golf,
    rules: RuleText {
        summary: "Flake with two decks and eight long columns.",
        layout: "Eight columns hold thirteen open cards each. The only foundation starts empty.",
        objective: "Bring all cards onto one foundation, each one rank higher or lower than the card before, whatever the suits. Any card can start it, and King and Ace are neighbours.",
        tip: "Work on the shortest way to an empty column, and use it to turn chains round. Start the foundation late.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "one foundation", "up or down", "open cards"],
});
