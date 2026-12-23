use std::sync::Arc;

use super::builders::{checked, renamed};
use super::outback::outback;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, Redeals, StockPolicy};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("adelaide", "Adelaide", None);

pub fn adelaide() -> Arc<GameSpec> {
    let mut spec = renamed(outback(), IDENTITY);
    spec.stock = Some(StockPolicy {
        draw: 1,
        redeals: Redeals::Limited(1),
    });
    checked(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, adelaide, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Outback with a second walk through the stock.",
        layout: "Eight columns of seven open cards. The other 48 cards are the stock.",
        stock: "Draw one card at a time to the waste and play its top card. You can turn the waste over once.",
        tip: "Use the first pass to learn where the Kings and Aces lie.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            "Move any open card with every card on top of it, in whatever order they lie.",
            "The card you lift must be one rank lower than the card it lands on, and of the same suit.",
            "Only a King, alone or with the cards on top of it, starts an empty column.",
            "The top card of the waste goes to a column or home.",
            "Send single top cards home, from Ace to King in suit. Cards at home stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "unordered groups", "one redeal"],
    navigation: Navigation::Piles,
});
