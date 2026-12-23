use std::sync::Arc;

use super::builders::{fill_from_stock, Terrace};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::games::klondike::table::validated;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("blondes-and-brunettes", "Blondes and Brunettes", None);

pub fn blondes_and_brunettes() -> Arc<GameSpec> {
    let mut spec = Terrace {
        reserve: 10,
        dealt_base: true,
        ..Terrace::SIGNORA
    }
    .spec(IDENTITY);
    fill_from_stock(&mut spec);
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, blondes_and_brunettes, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Everything builds in alternating colours, and the stock fills the gaps.",
        layout: "One card starts the foundations. Nine columns have one open card each, ten open cards form the reserve, and the other 84 are the stock.",
        tip: "A gap brings out an unknown card, so clear a column when the visible cards give you nothing.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "reserve", "no redeal"],
    navigation: Navigation::Piles,
});
