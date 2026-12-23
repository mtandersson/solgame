use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, MaxRun};
use crate::games::freecell::table::{Table, ANY_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("canister", "Canister", None);

pub fn canister() -> Arc<GameSpec> {
    Table {
        build: ANY_SUIT,
        max_run: MaxRun::Unlimited,
        ..Table::new(1, 8, 0)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    canister,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Castles,
        rules: RuleText {
            summary: "The whole deck is open and runs of any suit move as one.",
            layout:
                "The first four columns hold seven open cards each and the other four hold six.",
            stock: "All cards are dealt; there is no stock.",
            tip: "Clear one column early. After that almost any run can be moved.",
            objective: "Build four suited foundations from Ace through King.",
            moves: &[
                "Build columns down one rank at a time, whatever the suits.",
                "Move an ordered run as one, whatever its suits.",
                "An empty column takes any single card or run.",
                "Cards stay on the foundations once played there.",
            ],
        },
        difficulty: Difficulty::Easy,
        tags: &["open information", "mixed runs", "eight columns"],
        navigation: Navigation::Piles,
    },
);
