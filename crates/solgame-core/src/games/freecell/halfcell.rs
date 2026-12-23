use std::sync::Arc;

use super::cell_builders::ANY;
use super::table::Table;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, ALTERNATE,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, RankStep};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("halfcell", "HalfCell", None);
pub const HALFCELL: &str = IDENTITY.key;

pub fn halfcell() -> Arc<GameSpec> {
    Table {
        homes: 2,
        home_link: Link {
            rank: RankStep::AscendingWrap,
            colour: ColourRule::Alternating,
            ..ANY
        },
        home_empty: EmptyAccepts::RankInNewColour(Rank::Ace),
        ..Table::new(1, 8, 4)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, halfcell, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "FreeCell with two homes that build up in alternating colours.",
        layout: "All 52 cards lie open in eight columns: seven cards in the first four, six in the others. The four cells and two homes start empty.",
        stock: "All cards are dealt; there is no stock.",
        tip: "Either red Two may follow a black Ace, so take the one that opens more.",
        objective: "Build two homes of 26 cards in alternating colours, each going from Ace to King twice.",
        moves: &[
            ALTERNATE,
            "An empty column takes any card. Runs move in one step when the empty cells and columns could carry them card by card.",
            "Each cell holds one card of any kind.",
            "One home starts with a red Ace and the other with a black one. After a King comes an Ace of the other colour.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two homes", "alternating homes", "four cells"],
    navigation: Navigation::Piles,
});
