use std::sync::Arc;

use super::stalactites::{build, LAYOUT, STOCK};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, RankAdvance, RankStep};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("stalactites-by-twos", "Stalactites by Twos", None);

pub fn stalactites_by_twos() -> Arc<GameSpec> {
    build(IDENTITY, RankStep::Advance(RankAdvance::Two))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, stalactites_by_twos, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Stalactites with foundations that skip every other rank.",
        layout: LAYOUT,
        stock: STOCK,
        tip: "Every foundation passes through all thirteen ranks, first those of one kind, odd or even, and then the others.",
        objective: "Build each foundation up to 13 cards from the rank it starts on, two ranks at a time, whatever the suits.",
        moves: &[
            "Foundations go up two ranks at a time: Ace, 3, 5, 7, 9, Jack, King, 2, 4, 6, 8, 10, Queen, and then Ace again.",
            "Only the last card of a column can be played, to a foundation or an empty cell. Nothing can be put on the columns.",
            "Each cell holds one card, and a card in a cell can only go to a foundation.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["any suit", "two cells", "no building", "by twos"],
    navigation: Navigation::Piles,
});
