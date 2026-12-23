use std::sync::Arc;

use super::table::{Feed, Table};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, EmptyAccepts, GameSpec, MaxRun, ZoneRole};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("kingsdown-eights", "Kingsdown Eights", None);

pub fn kingsdown_eights() -> Arc<GameSpec> {
    let reserves = Feed::Reserves { count: 8, cards: 4 };
    Table {
        opening: vec![DealStep::OneEach {
            role: ZoneRole::Tableau,
            face_up: true,
        }],
        max_run: MaxRun::OneWithEmptyBuffers,
        empty: EmptyAccepts::Any,
        ..Table::new(2, 8, reserves)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, kingsdown_eights, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Eight reserves, fed four cards at a time, and eight columns to sort them on.",
        layout: "Eight columns start with one open card each, and eight reserves hold four open cards each. The other 64 cards are the stock.",
        tip: "Each deal buries the reserves under four more cards. Dig out Aces and low cards first, and keep a column empty as long as you can.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "reserves", "stock"],
    navigation: Navigation::Piles,
});
