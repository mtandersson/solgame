use std::sync::Arc;

use super::klondike;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::games::jokers::with_jokers;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("joker-klondike", "Joker Klondike", None);

pub fn joker_klondike() -> Arc<GameSpec> {
    with_jokers(klondike(1), IDENTITY, (7, 0))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, joker_klondike, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 430 }), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Klondike with two jokers that stand in for the cards you miss.",
        layout: "Seven columns hold one to seven cards, and only the last card of each is face up. The other 26 cards form the stock. Two jokers are shuffled in with the deck.",
        tip: "Put a joker on a card that has waited long for the next one. When that card turns up, move the joker aside and use it again.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["jokers", "stock", "alternating colours"],
    navigation: Navigation::Piles,
});
