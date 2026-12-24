use std::sync::Arc;

use super::two_way::{filled_from, finished, singles, table, up_and_down, Kind, Supply};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, ZoneRole::Stock};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("thirty-two-cards", "Thirty-Two Cards", None);

pub fn thirty_two_cards() -> Arc<GameSpec> {
    let kinds = up_and_down().map(Kind::empty);
    let mut spec = table(IDENTITY, 2, Supply::Waste(0), kinds);
    singles(&mut spec, 32, 11);
    spec.refill = filled_from(Stock, None);
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, thirty_two_cards, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Thirty-two open cards that the stock replaces as they go home.",
        layout: "Thirty-two columns in three rows hold one open card each, and the eight foundations start empty. The other 72 cards are the stock.",
        tip: "Every card from the columns brings a new one, so turn a card onto the waste only when nothing else can move.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "up and down", "thirty-two columns", "single pass"],
    navigation: Navigation::Piles,
});
