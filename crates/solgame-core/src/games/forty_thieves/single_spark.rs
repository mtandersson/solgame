use super::the_spark::sparks;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("single-spark", "Single Spark", None);

pub fn single_spark() -> Arc<GameSpec> {
    sparks(IDENTITY, 1, 8)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, single_spark, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "The Spark with one deck and eight columns.",
        layout: "Eight columns start with one open card each. The other 44 cards are the stock.",
        tip: "Three cards go to each waste at a time. Before you deal, clear the wastes as far as you can.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two wastes", "built up in suit", "from King to Ace", "no redeal"],
});
