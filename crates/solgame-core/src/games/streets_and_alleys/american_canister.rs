use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, MaxRun};
use crate::games::freecell::table::Table;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("american-canister", "American Canister", None);

pub fn american_canister() -> Arc<GameSpec> {
    Table {
        max_run: MaxRun::Unlimited,
        ..Table::new(1, 8, 0)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    american_canister,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Castles,
        rules: RuleText {
            summary: "Canister in alternating colours.",
            layout:
                "The first four columns hold seven open cards each and the other four hold six.",
            tip: "Look for the shortest way to the Aces before you join long runs.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Hard,
        tags: &["open information", "alternating colours", "eight columns"],
        navigation: Navigation::Piles,
    },
);
