use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec, ZoneRole};
use crate::games::klondike::russian::russian;
use crate::games::large::{enlarge, finish};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("triple-russian", "Triple Russian", None);

/// Dealt like Triple Yukon, as PySolFC does. Politaire's table shows only 136 of the
/// 156 cards.
pub fn triple_russian() -> Arc<GameSpec> {
    let mut spec = enlarge(russian(), IDENTITY, 3, 13);
    spec.deal = vec![DealStep::OpenTails {
        role: ZoneRole::Tableau,
        columns: (0..13).map(|hidden| (hidden + 6, 6)).collect(),
    }];
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, triple_russian, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Russian Solitaire with three decks: lift any open card with everything on it.",
        layout: "Every one of the thirteen columns ends in six open cards. Below them lie no hidden cards in the first column, one in the second and so on up to twelve in the last.",
        stock: "Every card is dealt at the start; there is no stock.",
        tip: "Each card has only three possible parents, so look for all of them before you bury one.",
        objective: "Move all 156 cards home: twelve foundations from Ace to King, three in each suit.",
        moves: &[
            "Move any open card together with all cards covering it, in whatever order they lie.",
            "The card you lift must be one rank lower than the card it lands on and of the same suit.",
            "Only a King, alone or with the cards covering it, can fill an empty column.",
            "Start a foundation with any Ace and build it up in that suit. Cards at home stay there.",
            "A hidden card turns face up as soon as it is uncovered.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["three decks", "unordered groups", "same suit", "no stock"],
    navigation: Navigation::Piles,
});
