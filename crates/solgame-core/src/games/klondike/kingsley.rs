use std::sync::Arc;

use super::klondike;
use super::table::validated;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{GameSpec, Redeals};
use crate::games::inverted::inverted;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("kingsley", "Kingsley", None);

pub fn kingsley() -> Arc<GameSpec> {
    let mut spec = inverted(klondike(1), IDENTITY);
    if let Some(stock) = &mut spec.stock {
        stock.redeals = Redeals::Limited(0);
    }
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, kingsley, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::SevenSuited), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Klondike turned around: foundations go down from the King, and columns go up from the Ace.",
        layout: "Seven columns hold one through seven cards. Only the top card of each starts face up. The rest make the stock.",
        tip: "Think of Aces as you think of Kings in Klondike: empty a column only when you have an Ace to put there.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["foundations down", "alternating colours", "draw one", "single pass"],
    navigation: Navigation::Piles,
});
