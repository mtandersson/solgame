use super::leap_year::leap_year;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("quadrennial", "Quadrennial", None);

pub fn quadrennial() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(leap_year());
    spec.rename(IDENTITY);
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

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, quadrennial, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Calculation,
    rules: RuleText {
        summary: "Leap Year with two redeals.",
        layout: "The sixteen Aces start the foundations. Eight columns start with one open card each, and the other 184 cards are the stock.",
        tip: "Remember what lies under the long columns. In the next round those cards come back in a known order.",
        objective: "Build the sixteen foundations up from Ace to King, whatever the suits.",
        stock: "Deal one open card onto each column, empty ones too. When the stock is empty you may gather the columns twice, from left to right and each from its bottom card up. The cards are not shuffled, and the first ones gathered are dealt first.",
        moves: &[
            "The top card of each column can go to a foundation if it is the next higher rank.",
            "There is no building on the columns.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["four decks", "no building", "two redeals"],
});
