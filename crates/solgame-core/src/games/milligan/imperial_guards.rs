use std::sync::Arc;

use super::builders::{add_pocket, single_cards};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec};
use crate::games::klondike::table::{validated, Table};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("imperial-guards", "Imperial Guards", None);

pub fn imperial_guards() -> Arc<GameSpec> {
    let mut spec = Table {
        takeback: true,
        ..single_cards(2, 8, EmptyAccepts::Any)
    }
    .spec(IDENTITY);
    add_pocket(&mut spec);
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, imperial_guards, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Miss Milligan with empty columns open to every card.",
        layout: "Eight columns start with one open card each. The other 96 cards are the stock. The pocket stands beside the columns.",
        tip: "Use an empty column before you deal, since the next row fills it.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "stock rows", "no redeal"],
    navigation: Navigation::Piles,
});
