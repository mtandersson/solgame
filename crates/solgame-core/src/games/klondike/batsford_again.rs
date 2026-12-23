use std::sync::Arc;

use super::batsford::batsford;
use super::builders::validated;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, ALTERNATE, KINGS,
};
use crate::engine::{GameId, GameSpec, Redeals, StockPolicy};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("batsford-again", "Batsford Again", None);
pub const BATSFORD_AGAIN: &str = IDENTITY.key;

pub fn batsford_again() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(batsford());
    spec.id = GameId::new(IDENTITY.key);
    spec.title = IDENTITY.title.into();
    spec.stock = Some(StockPolicy {
        draw: 1,
        redeals: Redeals::Limited(1),
    });
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, batsford_again, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::TenReserve), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Batsford's King reserve with a second chance at the waste.",
        layout: "Ten columns hold one to ten cards, each with only its last card open. A reserve for three Kings starts empty, and the other 49 cards are the stock.",
        stock: "Draw one card at a time to the waste. The waste can be turned over once.",
        tip: "Park a King to open a column, but only when another King is ready to take it.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            ALTERNATE,
            KINGS,
            "Keep up to three Kings in the reserve, one at a time. The last one in is the first one out.",
            "Turn up any hidden card you uncover.",
            "You can bring the top card of a foundation back if it fits a column.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "king reserve", "one redeal"],
    navigation: Navigation::Piles,
});
