use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::*;
use crate::games::klondike::table::{equal, validated, Feed, Table};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("barricade-b", "Barricade B", None);

pub fn barricade_b() -> Arc<GameSpec> {
    let mut spec = Table {
        opening: equal(14, 2, 2),
        max_run: MaxRun::One,
        empty: EmptyAccepts::Any,
        ..Table::new(2, 14, Feed::Rows)
    }
    .spec(IDENTITY);
    spec.deal_row = None;
    spec.refill = Some(RefillRule {
        count: 1,
        from: ZoneRole::Stock,
        to: ZoneRole::Tableau,
        fallback: None,
    });
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, barricade_b, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Fourteen short columns, and a stock that only fills the gaps.",
        layout: "Fourteen columns hold two open cards each. The other 76 cards are the stock.",
        tip: "Only an empty column brings new cards. Clear one whenever you can, even if it costs a good run.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "alternating colours", "automatic refill"],
    navigation: Navigation::Piles,
});
