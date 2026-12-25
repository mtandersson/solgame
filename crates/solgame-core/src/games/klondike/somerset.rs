use super::table::{Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("somerset", "Somerset", None);

pub fn somerset() -> Arc<GameSpec> {
    on_stairs(IDENTITY, 8)
}

/// Ten open columns, each one longer than the one before but none above `most`.
pub(super) fn on_stairs(identity: BuiltinIdentity, most: u8) -> Arc<GameSpec> {
    Table {
        empty: EmptyAccepts::Any,
        max_run: MaxRun::OneWithEmptyBuffers,
        opening: vec![DealStep::open(
            Tableau,
            (1..=10).map(|height: u8| height.min(most)).collect(),
        )],
        ..Table::new(1, 10, Feed::Nothing)
    }
    .build(identity)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, somerset, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::StockLattice { fan_height: 340 }),
    family: Family::Castles,
    rules: RuleText {
        summary: "The whole deck lies open and nothing is left to draw.",
        layout: "All 52 cards lie open in ten columns: one to eight cards, then two more columns of eight.",
        tip: "Empty the short columns on the left first. Every gap is worth more than a tidy run.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["open tableau", "single cards", "no stock"],
});
