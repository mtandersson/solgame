use std::sync::Arc;

use super::two_way::{replace_homes, up_and_down, Kind};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, Redeals};
use crate::games::klondike::table::{validated, Feed, Table};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("gilbert", "Gilbert", None);

pub fn gilbert() -> Arc<GameSpec> {
    let mut spec = Table {
        empty: EmptyAccepts::Rank(Rank::Seven),
        ..Table::new(
            1,
            7,
            Feed::Waste {
                draw: 3,
                redeals: Redeals::Unlimited,
            },
        )
    }
    .spec(IDENTITY);
    replace_homes(&mut spec, up_and_down().map(Kind::empty));
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, gilbert, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Klondike with foundations from both ends, where only Sevens fill empty columns.",
        layout: "Seven columns hold one to seven cards, with only the top one open. The other 24 cards are the stock, and eight foundations start empty.",
        tip: "It does not matter where the two foundations of a suit meet, so send high cards home as gladly as low ones.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["one deck", "up and down", "Sevens only"],
    navigation: Navigation::Piles,
});
