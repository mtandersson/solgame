use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, ALTERNATE,
};
use crate::engine::{EmptyAccepts, GameSpec, MaxRun};
use crate::games::freecell::table::Table;
use crate::Rank;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("british-canister", "British Canister", None);

pub fn british_canister() -> Arc<GameSpec> {
    Table {
        empty: EmptyAccepts::Rank(Rank::King),
        max_run: MaxRun::One,
        ..Table::new(1, 8, 0)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    british_canister,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Castles,
        rules: RuleText {
            summary: "Canister with single cards, where only Kings may fill a gap.",
            layout:
                "The first four columns hold seven open cards each and the other four hold six.",
            stock: "All cards are dealt; there is no stock.",
            tip: "Few moves are open at the start. Look at what each one uncovers.",
            objective: "Build four suited foundations from Ace through King.",
            moves: &[
                ALTERNATE,
                "Move single cards only, never a run.",
                "Only a King fills an empty column.",
                "Cards stay on the foundations once played there.",
            ],
        },
        difficulty: Difficulty::Hard,
        tags: &["open information", "kings only", "single cards"],
        navigation: Navigation::Piles,
    },
);
