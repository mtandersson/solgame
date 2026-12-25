use super::nestor::distinct_columns;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("double-nestor", "Double Nestor", None);

pub fn double_nestor() -> Arc<GameSpec> {
    let mut spec = distinct_columns(IDENTITY, 2, 10, 10);
    for zone in &mut spec.zones {
        match zone.role {
            Reserve => zone.grid.0 += 3,
            Discard => zone.grid.0 = 9,
            _ => {}
        }
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_nestor, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::StockLattice { fan_height: 400 }),
    family: Family::Pairs,
    rules: RuleText {
        summary: "Nestor with two decks and ten columns of ten.",
        layout: "Each column has ten open cards with no repeated rank. Four other cards lie open in the reserve.",
        tip: "There are eight cards of every rank, so you can often choose the pair. Take the two that lie on the longest columns.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "equal ranks", "reserves", "no stock"],
});
