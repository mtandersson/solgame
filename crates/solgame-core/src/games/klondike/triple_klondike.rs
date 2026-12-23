use std::sync::Arc;

use super::builders::allow_takeback;
use super::double_klondike::double_klondike;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, Redeals, StockPolicy};
use crate::games::large::{enlarge, finish};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("triple-klondike", "Triple Klondike", None);

pub fn triple_klondike() -> Arc<GameSpec> {
    let mut spec = enlarge(double_klondike(), IDENTITY, 3, 13);
    spec.stock = Some(StockPolicy {
        draw: 3,
        redeals: Redeals::Unlimited,
    });
    allow_takeback(&mut spec);
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, triple_klondike, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Klondike with three decks, 13 columns and 12 foundations.",
        layout: "Thirteen columns hold one through thirteen cards with only the last one open. The other 65 cards form the stock.",
        tip: "With several copies of every card in play, prefer the move that turns up a hidden card.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["three decks", "alternating colors", "draw three", "unlimited redeals"],
    navigation: Navigation::Piles,
});
