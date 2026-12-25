use crate::games::freecell::table::Table;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("bucket", "Bucket", None);

pub fn bucket() -> Arc<GameSpec> {
    Table {
        max_run: MaxRun::One,
        ..Table::new(1, 8, 0)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, bucket, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::StockLattice { fan_height: 430 }),
    family: Family::Castles,
    rules: RuleText {
        summary: "FreeCell without a single cell.",
        layout: "The whole deck lies open in eight columns: four of seven cards and four of six.",
        tip: "Without cells the first empty column decides the deal. Look for the shortest way to it.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["open information", "single cards", "no cells"],
});
