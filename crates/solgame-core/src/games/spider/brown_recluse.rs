use crate::games::prelude::*;
use crate::games::spider::table::{Finish, Table, KINGS_ONLY, ROUND, ROUND_IN_SUIT, SAME_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("brown-recluse", "Brown Recluse", None);

pub fn brown_recluse() -> Arc<GameSpec> {
    let mut spec = Table {
        waste: true,
        onto: ROUND,
        run: ROUND_IN_SUIT,
        empty: KINGS_ONLY,
        finish: Finish::Columns(SAME_SUIT),
        ..Table::spider(2, vec![(1, 1); 10])
    }
    .spec(IDENTITY);
    spec.refill = Some(RefillRule {
        count: 1,
        from: ZoneRole::Waste,
        to: ZoneRole::Tableau,
        fallback: Some(ZoneRole::Stock),
    });
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, brown_recluse, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }), ..DesktopProfile::DEFAULT },
    family: Family::Spider,
    rules: RuleText {
        summary: "Ten single cards, and gaps that fill themselves.",
        layout: "Ten columns of one open card. The other 94 cards are the stock.",
        tip: "Clear short columns while the stock lasts, for each one brings in a card. Afterwards only Kings fill a gap.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "waste pile", "automatic refill", "sorted columns"],
    navigation: Navigation::Piles,
});
