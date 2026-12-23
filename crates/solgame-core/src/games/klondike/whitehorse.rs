use std::sync::Arc;

use super::builders::validated;
use super::table::{Feed, Table};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, ALTERNATE, FOUNDATIONS,
};
use crate::engine::{DealStep, GameSpec, Redeals, RefillRule, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("whitehorse", "Whitehorse", None);
pub const WHITEHORSE: &str = IDENTITY.key;

pub fn whitehorse() -> Arc<GameSpec> {
    let table = Table {
        opening: vec![DealStep::OneEach {
            role: ZoneRole::Tableau,
            face_up: true,
        }],
        takeback: true,
        ..Table::new(
            1,
            7,
            Feed::Waste {
                draw: 3,
                redeals: Redeals::Unlimited,
            },
        )
    };
    let mut spec = table.spec(IDENTITY);
    spec.refill = Some(RefillRule {
        from: ZoneRole::Waste,
        to: ZoneRole::Tableau,
        fallback: Some(ZoneRole::Stock),
    });
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, whitehorse, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::SevenSuited), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Seven single cards, and gaps that fill themselves.",
        layout: "Seven columns start with one open card each. The other 45 cards are the stock.",
        stock: "Turn up to three cards to the waste and play the top one. Redeals are unlimited.",
        tip: "Look at the waste before you empty a column: its top card is what you will get.",
        objective: FOUNDATIONS,
        moves: &[
            ALTERNATE,
            "A vacant column takes the top waste card at once, or the next stock card if the waste is empty.",
            "When both are gone, only a King or a run led by one can fill a gap.",
            "Carry an ordered open run as one.",
            "You can bring the top card of a foundation back if it fits a column.",
        ],
    },
    difficulty: Difficulty::Easy,
    tags: &["automatic refill", "draw three", "unlimited redeals"],
    navigation: Navigation::Piles,
});
