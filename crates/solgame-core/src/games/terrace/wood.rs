use std::sync::Arc;

use super::builders::Terrace;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, ZoneRole};
use crate::games::klondike::table::validated;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("wood", "Wood", None);

pub fn wood() -> Arc<GameSpec> {
    let mut spec = Terrace {
        columns: 8,
        reserve: 10,
        dealt_base: true,
        ..Terrace::SIGNORA
    }
    .spec(IDENTITY);
    spec.refill = None;
    for rule in &mut spec.rules {
        if (rule.from, rule.to) == (ZoneRole::Tableau, ZoneRole::Tableau) {
            rule.empty = EmptyAccepts::None;
        }
    }
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, wood, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Like Falling Star, but you fill the gaps yourself, and only from the waste.",
        layout: "One card starts the foundations. Eight columns have one open card each, ten open cards form the reserve, and the other 85 are the stock.",
        tip: "Leave a column empty until the waste shows a card that helps the reserve.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "reserve", "no redeal"],
    navigation: Navigation::Piles,
});
