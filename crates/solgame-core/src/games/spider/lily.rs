use std::sync::Arc;

use super::table::KINGS_ONLY;
use super::trillium::trillium;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameId, GameSpec};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("lily", "Lily", None);

pub fn lily() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(trillium());
    spec.id = GameId::new(IDENTITY.key);
    spec.title = IDENTITY.title.into();
    for rule in &mut spec.rules {
        rule.empty = KINGS_ONLY;
    }
    Arc::new(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, lily, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Trillium with gaps for Kings alone.",
        layout: "Thirteen columns of four cards: hidden, open, hidden, open. The other 52 cards are the stock.",
        stock: "Deal one card onto every column, vacant ones too, four times in all. No redeal.",
        tip: "A King at the bottom of a column is already where it belongs. Build on those first.",
        objective: "Complete eight runs from King down to Ace, each in alternating colours.",
        moves: &[
            "Build columns down in alternating colours.",
            "Move one card, or an open descending group of alternating colours.",
            "Only a King, or a run it leads, starts an empty column.",
            "A hidden card turns up as soon as it is uncovered.",
            "A full run from King to Ace in alternating colours goes home by itself.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["alternating colours", "kings only", "thirteen columns"],
    navigation: Navigation::Piles,
});
