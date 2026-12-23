use std::sync::Arc;

use super::builders::allow_takeback;
use super::double_klondike::double_klondike;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, Redeals, StockPolicy};
use crate::games::large::{enlarge, finish};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("quadruple-klondike", "Quadruple Klondike", None);

pub fn quadruple_klondike() -> Arc<GameSpec> {
    let mut spec = enlarge(double_klondike(), IDENTITY, 4, 16);
    spec.stock = Some(StockPolicy {
        draw: 3,
        redeals: Redeals::Unlimited,
    });
    allow_takeback(&mut spec);
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, quadruple_klondike, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Klondike with four decks, 16 columns and 16 foundations.",
        layout: "Sixteen columns hold one through sixteen cards with only the last one open. The other 72 cards form the stock.",
        stock: "Turn three cards at a time onto the waste. The waste can be turned over any number of times.",
        tip: "With several copies of every card in play, prefer the move that turns up a hidden card.",
        objective: "Move all 208 cards home: sixteen foundations from Ace to King, four in each suit.",
        moves: &[
            "Build columns downward in alternating colors, moving any ordered part of a run.",
            "Only a King, or a run led by a King, can fill an empty column.",
            "Only the top card of the waste can be played.",
            "Start a foundation with any Ace and build it up in that suit.",
            "You can bring the top card of a foundation back if it fits a column.",
            "A hidden card turns face up as soon as it is uncovered.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["four decks", "alternating colors", "draw three", "unlimited redeals"],
    navigation: Navigation::Piles,
});
