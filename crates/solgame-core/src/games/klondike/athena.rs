use std::sync::Arc;

use super::table::{Feed, Table};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, ALTERNATE, FOUNDATIONS, KINGS,
};
use crate::engine::{DealStep, GameSpec, Redeals, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("athena", "Athena", None);
pub const ATHENA: &str = IDENTITY.key;

pub fn athena() -> Arc<GameSpec> {
    Table {
        opening: [false, true, false, true]
            .map(|face_up| DealStep::OneEach {
                role: ZoneRole::Tableau,
                face_up,
            })
            .into(),
        takeback: true,
        ..Table::new(
            1,
            7,
            Feed::Waste {
                draw: 3,
                redeals: Redeals::Unlimited,
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, athena, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::SevenSuited), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Hidden and open cards take turns in a rectangular table.",
        layout: "Seven columns hold four cards each: hidden, open, hidden, open. The other 24 cards are the stock.",
        stock: "Turn up to three cards to the waste and play the top one. Redeals are unlimited.",
        tip: "You can see the second card of each column. Use it to decide which column to dig out.",
        objective: FOUNDATIONS,
        moves: &[
            ALTERNATE,
            KINGS,
            "Carry an ordered open run as one.",
            "Turn up any hidden card you uncover.",
            "You can bring the top card of a foundation back if it fits a column.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["alternating faces", "draw three", "unlimited redeals"],
    navigation: Navigation::Piles,
});
