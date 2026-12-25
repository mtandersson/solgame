use super::auld_lang_syne::rows;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("double-acquaintance", "Double Acquaintance", None);

pub fn double_acquaintance() -> Arc<GameSpec> {
    let mut spec = rows(IDENTITY, 2, 8, true);
    spec.deal_row.as_mut().expect("rows").width = DealRowWidth::AllowFinalPartial;
    spec.gather = Some(GatherRule {
        redeals: 2,
        heights: vec![1; 8],
        order: GatherOrder::Rows,
        cells: false,
        shuffled: false,
        with_stock: false,
        faces: GatherFaces::Open,
        first: None,
    });
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_acquaintance, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::StockLattice { fan_height: 340 }),
    family: Family::Calculation,
    rules: RuleText {
        summary: "Acquaintance with two decks and eight columns.",
        layout: "The eight Aces start the foundations. Each of eight columns starts with one open card, and the other 88 cards are the stock.",
        stock: "Deal one open card onto each column, empty ones too. When the stock is empty you may gather the columns twice, from left to right and each from its bottom card up. The first cards gathered are dealt first, without a shuffle, one to each column, and the others form the new stock.",
        tip: "Suits do not matter, so there is always a choice of which card to play. Take the one that uncovers the lowest card.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "any suit", "no building", "two redeals"],
});
