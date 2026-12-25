use super::four_seasons::four_seasons;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("florentine-patience", "Florentine Patience", None);

pub fn florentine_patience() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(four_seasons());
    spec.rename(IDENTITY);
    spec.stock = Some(StockPolicy::new(1, Redeals::Limited(1)));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, florentine_patience, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::StockLattice { fan_height: 128 }),
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Four Seasons with a second round through the stock.",
        layout: "Five open piles form a cross. One card starts in its matching foundation and one is already in the waste.",
        tip: "In the first round, let the waste keep what does not fit. The second round brings it back in the opposite order of need.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["foundation building", "single cards", "one redeal"],
});
