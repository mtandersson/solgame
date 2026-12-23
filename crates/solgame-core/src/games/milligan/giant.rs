use std::sync::Arc;

use super::builders::single_cards;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, ZoneRole};
use crate::games::klondike::table::{validated, Table};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("giant", "Giant", None);

pub fn giant() -> Arc<GameSpec> {
    let mut spec = Table {
        takeback: true,
        ..single_cards(2, 8, EmptyAccepts::Any)
    }
    .spec(IDENTITY);
    let stock = spec
        .first_of(ZoneRole::Stock)
        .expect("the rows come from a stock");
    for home in &mut spec.zones {
        if home.role == ZoneRole::Foundation {
            home.blocked_by = vec![stock];
        }
    }
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, giant, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Miss Milligan without the pocket, but any card may fill an empty column.",
        layout: "Eight columns start with one open card each. The other 96 cards are the stock.",
        tip: "When the stock has run out, a card from a foundation can hold a run that has no other place.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "stock rows", "no redeal"],
    navigation: Navigation::Piles,
});
