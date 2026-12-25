use super::somerset::on_stairs;
use crate::games::jokers::with_loose_jokers;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("wildcards", "Wildcards", None);

pub fn wildcards() -> Arc<GameSpec> {
    with_loose_jokers(on_stairs(IDENTITY, 9), IDENTITY, Course::JokersMatchAll).finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, wildcards, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::StockLattice { fan_height: 430 }),
    family: Family::Klondike,
    rules: RuleText {
        summary: "Somerset with two jokers that go with every card.",
        layout: "Ten open columns have one to nine cards, and the last one nine as well. Two jokers are shuffled in with the deck.",
        objective: "Build the four foundations up in suit from Ace to King. The jokers stay in the columns.",
        stock: "There is no stock. All cards are on the table.",
        moves: &[
            "Build the columns down in alternating colours, one card at a time. Any card can fill an empty column.",
            "A joker goes on any card, and any card goes on a joker.",
        ],
        tip: "A joker lets two cards meet that never fit. Keep one near the end of a long column.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["jokers", "open information", "alternating colours"],
});
