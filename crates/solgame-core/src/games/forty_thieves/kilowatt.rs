use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, MaxRun};
use crate::games::klondike::table::{equal, homes_first, validated, Feed, Table, SAME_SUIT};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("kilowatt", "Kilowatt", None);

pub fn kilowatt() -> Arc<GameSpec> {
    let mut spec = Table {
        opening: homes_first(Rank::King, 2, equal(12, 1, 1)),
        onto: SAME_SUIT,
        run: SAME_SUIT,
        max_run: MaxRun::One,
        empty: EmptyAccepts::Any,
        base: Rank::King,
        ..Table::new(2, 12, Feed::Wastes(2))
    }
    .spec(IDENTITY);
    if let Some(row) = &mut spec.deal_row {
        row.per_pile = 3;
    }
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, kilowatt, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Two waste piles take three cards each at a time.",
        layout: "The eight Kings start the foundations. Twelve columns hold one open card each, and the other 84 cards are the stock.",
        tip: "Only the top card of each waste can be played, so look at both before you deal again.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "two wastes", "kings dealt", "no redeal"],
    navigation: Navigation::Piles,
});
