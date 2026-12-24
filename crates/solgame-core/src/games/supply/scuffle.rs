use super::auld_lang_syne::rows;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("scuffle", "Scuffle", None);

pub fn scuffle() -> Arc<GameSpec> {
    let mut spec = rows(IDENTITY, 4, true);
    // Only the last card of each pile shows.
    for zone in &mut spec.zones {
        zone.layout = Layout::Pile;
    }
    spec.deal_row.as_mut().expect("rows").width = DealRowWidth::AllowFinalPartial;
    spec.gather = Some(GatherRule {
        redeals: 2,
        heights: vec![1; 4],
        order: GatherOrder::Rows,
        cells: false,
        shuffled: true,
        with_stock: false,
        faces: GatherFaces::Open,
        first: None,
    });
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, scuffle, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 390 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Auld Lang Syne with squared piles that are shuffled and dealt twice more.",
        layout: "Four Aces start the foundations. Each of four piles starts with one open card, and the other 44 cards are the stock.",
        stock: "Deal one open card onto each pile, empty ones too. When the stock is empty you may gather and shuffle the piles twice. One card goes to each pile, and the others form the new stock.",
        tip: "Bring home as much as you can before each shuffle: fewer cards are left to bury each other.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["four piles", "two shuffles", "any suit"],
    navigation: Navigation::Piles,
});
