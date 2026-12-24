use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, EmptyAccepts, GameSpec, MaxRun, Redeals, ZoneRole};
use crate::games::klondike::table::{Feed, Table, ALTERNATING};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("crossroads", "Crossroads", None);

pub fn crossroads() -> Arc<GameSpec> {
    let opening = (0..7)
        .map(|row| DealStep::OneEach {
            role: ZoneRole::Tableau,
            face_up: row % 2 == 0,
        })
        .collect();
    Table {
        opening,
        onto: ALTERNATING,
        run: ALTERNATING,
        max_run: MaxRun::OneWithEmptyBuffers,
        empty: EmptyAccepts::Any,
        ..Table::new(
            4,
            7,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, crossroads, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Junction with four full decks and deeper columns.",
        layout: "Seven columns hold seven cards each, and cards two, four and six are face down. The other 159 cards are the stock.",
        tip: "Seven columns are few for four decks. Send cards home whenever you can.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["four decks", "alternating colours", "hidden cards", "no redeal"],
    navigation: Navigation::Piles,
});
