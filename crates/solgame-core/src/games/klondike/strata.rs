use std::sync::Arc;

use super::table::{equal, short_deck, validated, Feed, Table, ALTERNATING};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    EmptyAccepts, GameSpec, GatherOrder, GatherRule, Layout, MaxRun, ZoneRole, ZoneSpec,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("strata", "Strata", None);

pub fn strata() -> Arc<GameSpec> {
    let mut spec = Table {
        opening: equal(8, 8, 8),
        onto: ALTERNATING,
        max_run: MaxRun::OneWithEmptyBuffers,
        empty: EmptyAccepts::Any,
        ..Table::new(2, 8, Feed::Nothing)
    }
    .spec(IDENTITY);
    short_deck(&mut spec);
    // Always empty: it only holds the redeals.
    spec.zones.push(ZoneSpec::new(
        "stock",
        ZoneRole::Stock,
        Layout::Pile,
        (0, 0),
    ));
    spec.gather = Some(GatherRule {
        redeals: 2,
        heights: vec![8; 8],
        order: GatherOrder::RowsFromRight,
        cells: false,
        shuffled: false,
        with_stock: false,
        hidden: false,
        first: None,
    });
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, strata, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
    family: Family::Castles,
    rules: RuleText {
        summary: "Two short decks lie open in a square of eight by eight, and can be dealt again twice.",
        layout: "The two decks have no Twos to Sixes. All 64 cards lie open in eight columns of eight.",
        stock: "There is no stock. Twice, whenever you like, you may gather the columns and deal them again. They are picked up from right to left, each from its bottom card up, and dealt without a shuffle, one row at a time, into eight columns.",
        tip: "Plan for the redeal: it keeps the order of the cards, so every card you send home first changes where the others land.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["short deck", "two decks", "all cards open", "two redeals"],
    navigation: Navigation::Piles,
});
