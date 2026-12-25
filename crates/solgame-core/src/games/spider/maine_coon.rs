use super::tabby_cat::cat;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("maine-coon", "Maine Coon", None);

pub fn maine_coon() -> Arc<GameSpec> {
    cat(IDENTITY, 2)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, maine_coon, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::StockLattice { fan_height: 400 }),
    family: Family::Spider,
    rules: RuleText {
        summary: "Tabby Cat with two decks.",
        layout: "Four columns of one open card. The cell beside them, the tail, starts empty, and the other 100 cards are the stock.",
        tip: "Twenty-five rows are still to come. Turn runs round over the tail so that a King ends up at the bottom.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "any suit", "king on ace", "cell for a run"],
});
