use super::double_klondike::double_klondike;
use crate::games::inverted::inverted;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("double-kingsley", "Double Kingsley", None);

pub fn double_kingsley() -> Arc<GameSpec> {
    let mut spec = inverted(double_klondike(), IDENTITY);
    if let Some(stock) = &mut spec.stock {
        stock.redeals = Redeals::Limited(0);
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_kingsley, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::NineCompact),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Double Klondike turned around: foundations go down from the King, and columns go up from the Ace.",
        layout: "Nine columns hold one through nine cards with only their last card open. The other 59 cards are the stock.",
        tip: "There is only one pass. Take a card from the waste as soon as a column can hold it.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "foundations down", "draw one", "single pass"],
    navigation: Navigation::Piles,
});
