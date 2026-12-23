use std::sync::Arc;

use super::builders::build_garden;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("flower-garden", "Flower Garden", None);
pub const FLOWER_GARDEN: &str = IDENTITY.key;

pub fn flower_garden() -> Arc<GameSpec> {
    build_garden(IDENTITY, false)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, flower_garden, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::ReserveRows),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Build four foundations with help from a bouquet of sixteen open cards.",
        layout: "Six open columns hold six cards each. The rest are available individually in the bouquet.",
        stock: "There is no stock or waste; every card starts visible.",
        tip: "The bouquet never refills. Keep a useful card there until you know where you want it.",
        objective: "Build an Ace-to-King foundation for each suit.",
        moves: &[
            "Play only the top card of a tableau column, or select any remaining bouquet card.",
            "Build a column downward by one rank in any suit. Any single card can start a vacant column.",
            "Build the foundations up in suit. No card may be returned to the bouquet.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["bouquet", "open tableau", "single cards", "no stock"],
    navigation: Navigation::Piles,
}).also_called(&["The Bouquet", "The Garden", "Le Parterre"]);
