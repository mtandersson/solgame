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
        tip: "With several copies of every card in play, prefer the move that turns up a hidden card.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["four decks", "alternating colors", "draw three", "unlimited redeals"],
    navigation: Navigation::Piles,
});
