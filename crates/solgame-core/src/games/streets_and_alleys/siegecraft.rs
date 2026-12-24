use super::builders::{suited_castle, with_cell};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("siegecraft", "Siegecraft", None);

pub fn siegecraft() -> Arc<GameSpec> {
    let mut spec = suited_castle(IDENTITY);
    with_cell(&mut spec);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, siegecraft, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::CastleCell),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Castles,
    rules: RuleText {
        summary: "Beleaguered Castle with a cell to help you.",
        layout: "The Aces start the foundations. The other cards form eight open columns of six, and the cell is empty.",
        tip: "The cell is worth most while no column is empty. Try to win it back after each use.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["aces home", "open tableau", "one cell"],
    navigation: Navigation::Piles,
});
