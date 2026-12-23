use std::sync::Arc;

use super::auld_lang_syne::auld_lang_syne;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealRowWidth, GameId, GameSpec, GatherOrder, GatherRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("acquaintance", "Acquaintance", None);

pub fn acquaintance() -> Arc<GameSpec> {
    let mut game = auld_lang_syne();
    let spec = Arc::make_mut(&mut game);
    spec.id = GameId::new(IDENTITY.key);
    spec.title = IDENTITY.title.into();
    // The cards left for a redeal need not fill the last row.
    spec.deal_row.as_mut().expect("rows").width = DealRowWidth::AllowFinalPartial;
    spec.gather = Some(GatherRule {
        redeals: 2,
        heights: vec![1; 4],
        order: GatherOrder::Rows,
        cells: false,
        shuffled: false,
        with_stock: false,
        hidden: false,
        first: None,
    });
    spec.validate()
        .expect("built-in Acquaintance rules are valid");
    game
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, acquaintance, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 390 }), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Auld Lang Syne with two redeals.",
        layout: "Four Aces start the foundations. Each of four columns starts with one open card, and the other 44 cards are the stock.",
        tip: "The order of the cards does not change when they are gathered. Before a redeal, a card played home shifts all that follow it.",
        stock: "Deal one open card onto each column, empty ones too. When the stock is empty you may gather the columns twice, from left to right and each from its bottom card up. The first cards gathered are dealt first, without a shuffle, one to each column, and the others form the new stock.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["rows", "two redeals", "any suit"],
    navigation: Navigation::Piles,
});
