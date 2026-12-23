use std::sync::Arc;

use super::table::{Table, Target};
use crate::engine::registry::{
    Activation, BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile,
    Difficulty, Family, Navigation, RuleText, Strip,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("putt-putt", "Putt Putt", None);

pub fn putt_putt() -> Arc<GameSpec> {
    Table {
        decks: 1,
        columns: 7,
        height: 5,
        target: Target::Waste,
        wraps: true,
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, putt_putt, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::SevenSuited),
        activation: Activation::PlayOnClick,
        ..DesktopProfile::DEFAULT
    },
    family: Family::Golf,
    rules: RuleText {
        summary: "Golf where King and Ace are neighbours.",
        layout: "Seven columns hold five open cards each. One card starts the waste and the other 16 are the stock.",
        stock: "Turn one card onto the waste whenever you like. There is no redeal.",
        tip: "No card ends a chain here. Save the stock until every column is blocked.",
        objective: "Clear all seven columns.",
        moves: &[
            "Play a column’s top card on the waste if it is one rank higher or lower, whatever the suit.",
            "King and Ace are neighbours.",
            "Cards never move between columns, and empty columns stay empty.",
        ],
    },
    difficulty: Difficulty::Easy,
    tags: &["wrapping", "single pass", "seven columns"],
    navigation: Navigation::ExposedCards,
});
