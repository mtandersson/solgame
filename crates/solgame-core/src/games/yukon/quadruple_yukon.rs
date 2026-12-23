use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec, ZoneRole};
use crate::games::klondike::yukon::yukon;
use crate::games::large::{enlarge, finish};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("quadruple-yukon", "Quadruple Yukon", None);

pub fn quadruple_yukon() -> Arc<GameSpec> {
    let mut spec = enlarge(yukon(), IDENTITY, 4, 16);
    spec.deal = vec![DealStep::OpenTails {
        role: ZoneRole::Tableau,
        columns: (0..16)
            .map(|hidden| {
                let open = match hidden {
                    0 => 1,
                    1..=12 => 6,
                    _ => 5,
                };
                (hidden + open, open)
            })
            .collect(),
    }];
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, quadruple_yukon, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Yukon with four decks: lift any open card with everything on it.",
        layout: "The first column is a single open card. The next fifteen hide one through fifteen cards below six open ones, or five in the last three columns.",
        stock: "Every card is dealt at the start; there is no stock.",
        tip: "The first column empties quickly: have a King ready that frees a hidden card when it moves there.",
        objective: "Move all 208 cards home: sixteen foundations from Ace to King, four in each suit.",
        moves: &[
            "Move any open card together with all cards covering it, in whatever order they lie.",
            "The card you lift must be one rank lower than the card it lands on and of the opposite color.",
            "Only a King, alone or with the cards covering it, can fill an empty column.",
            "Start a foundation with any Ace and build it up in that suit. Cards at home stay there.",
            "A hidden card turns face up as soon as it is uncovered.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["four decks", "unordered groups", "alternating colors", "no stock"],
    navigation: Navigation::Piles,
});
