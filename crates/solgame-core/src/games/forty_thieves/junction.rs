use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, EmptyAccepts, GameSpec, MaxRun, Redeals, ZoneRole};
use crate::games::klondike::table::{short_deck, validated, Feed, Table};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("junction", "Junction", None);

pub fn junction() -> Arc<GameSpec> {
    let mut spec = Table {
        opening: vec![DealStep::OneEach {
            role: ZoneRole::Tableau,
            face_up: true,
        }],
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
    .spec(IDENTITY);
    short_deck(&mut spec);
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, junction, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Four short decks, seven columns and one pass through the stock.",
        layout: "The four decks have no Twos to Sixes. Seven columns start with one open card each, and the other 121 cards are the stock.",
        tip: "With sixteen foundations and only eight ranks, cards go home fast. Keep a column empty for the waste.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["short deck", "four decks", "alternating colours", "no redeal"],
    navigation: Navigation::Piles,
});
