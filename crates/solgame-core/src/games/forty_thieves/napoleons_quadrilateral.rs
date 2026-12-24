use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec, MaxRun, Redeals, ZoneRole};
use crate::games::klondike::table::{homes_first, Feed, Table, SAME_SUIT};
use crate::Rank;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("napoleons-quadrilateral", "Napoleon’s Quadrilateral", None);

pub fn napoleons_quadrilateral() -> Arc<GameSpec> {
    let rows = DealStep::RowsSendingHome {
        role: ZoneRole::Tableau,
        rows: 4,
        refill: false,
    };
    Table {
        opening: homes_first(Rank::Ace, 2, vec![rows]),
        onto: SAME_SUIT,
        run: SAME_SUIT,
        max_run: MaxRun::One,
        ..Table::new(
            2,
            12,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, napoleons_quadrilateral, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Napoleon’s Square one card at a time, where fitting cards go home during the deal.",
        layout: "The eight Aces start the foundations. Twelve open columns get four cards each, but a card that fits a foundation goes there and leaves its column short.",
        tip: "Only Kings fill gaps and there is one pass, so keep the waste moving with short columns.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "in suit", "one pass"],
    navigation: Navigation::Piles,
});
