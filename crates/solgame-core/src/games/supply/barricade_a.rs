use std::sync::Arc;

use super::builders::any_suit_homes;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::*;
use crate::games::klondike::table::{equal, validated, Feed, Table, ANY_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("barricade-a", "Barricade A", None);

pub fn barricade_a() -> Arc<GameSpec> {
    let mut spec = Table {
        opening: equal(12, 3, 3),
        onto: ANY_SUIT,
        run: ANY_SUIT,
        max_run: MaxRun::One,
        empty: EmptyAccepts::Any,
        refill: true,
        ..Table::new(
            2,
            12,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .spec(IDENTITY);
    any_suit_homes(&mut spec);
    let waste = spec.first_of(ZoneRole::Waste).expect("one waste");
    spec.zones[waste.index()].capacity = Some(1);
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, barricade_a, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Suits never matter, but each card of the stock must find a place before the next.",
        layout: "Twelve columns hold three open cards each. The other 68 cards are the stock.",
        tip: "Before you turn a card, make sure that many ranks have a place to go. A King has to wait for an empty column.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "any suit", "one-card waste"],
    navigation: Navigation::Piles,
});
