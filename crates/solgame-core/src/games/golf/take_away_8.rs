use super::table::{Table, Target};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("take-away-8", "Take Away 8", None);

pub fn take_away_8() -> Arc<GameSpec> {
    Table {
        decks: 1,
        columns: 4,
        height: 13,
        target: Target::Piles(8),
        wraps: true,
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, take_away_8, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::StockLattice { fan_height: 400 }),
    family: Family::Golf,
    rules: RuleText {
        summary: "Eliminator with eight foundations.",
        layout: "Four columns hold thirteen open cards each. The eight foundations start empty.",
        tip: "With eight foundations nearly every deal comes out. Try to leave some of them empty.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["eight foundations", "wrapping", "no stock"],
});
