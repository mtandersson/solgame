use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec, ZoneRole};
use crate::games::klondike::yukon::yukon;
use crate::games::large::{enlarge, finish};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("triple-yukon", "Triple Yukon", None);

pub fn triple_yukon() -> Arc<GameSpec> {
    let mut spec = enlarge(yukon(), IDENTITY, 3, 13);
    spec.deal = vec![DealStep::OpenTails {
        role: ZoneRole::Tableau,
        columns: (0..13).map(|hidden| (hidden + 6, 6)).collect(),
    }];
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, triple_yukon, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Yukon with three decks: lift any open card with everything on it.",
        layout: "Every one of the thirteen columns ends in six open cards. Below them lie no hidden cards in the first column, one in the second and so on up to twelve in the last.",
        tip: "Dig into the columns on the left first; they hide the fewest cards.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["three decks", "unordered groups", "alternating colors", "no stock"],
    navigation: Navigation::Piles,
});
