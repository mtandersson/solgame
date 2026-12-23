use std::sync::Arc;

use super::builders::{add_pocket, single_cards};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::games::klondike::table::{validated, Table, KINGS_ONLY};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("miss-milligan", "Miss Milligan", None);

pub fn miss_milligan() -> Arc<GameSpec> {
    let mut spec = Table {
        takeback: true,
        ..single_cards(2, 8, KINGS_ONLY)
    }
    .spec(IDENTITY);
    add_pocket(&mut spec);
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, miss_milligan, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Every deal buries your work, until a pocket opens at the end.",
        layout: "Eight columns start with one open card each. The other 96 cards are the stock. The pocket stands beside the columns.",
        tip: "While you deal, keep low cards near the ends of the columns. Save the pocket for a run that frees a column.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "stock rows", "no redeal"],
    navigation: Navigation::Piles,
});
