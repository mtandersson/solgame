use super::grandfather::grandfather;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("double-line", "Double Line", None);

pub fn double_line() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(grandfather());
    spec.rename(IDENTITY);
    if let Some(stock) = &mut spec.stock {
        stock.redeals = Redeals::Limited(0);
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_line, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Calculation,
    rules: RuleText {
        summary: "Grandfather without the second round.",
        layout: "Twenty columns in two rows hold one open card each. The other 84 cards are the stock, and the foundations start empty.",
        tip: "What you leave on the waste has to be played from the top down. Use the second places on the columns before it grows.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "up and down", "two to a pile", "single pass"],
});
