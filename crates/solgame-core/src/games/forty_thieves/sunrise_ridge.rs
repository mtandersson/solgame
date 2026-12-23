use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("sunrise-ridge", "Sunrise Ridge", None);
pub const SUNRISE_RIDGE: &str = IDENTITY.key;

pub fn sunrise_ridge() -> Arc<GameSpec> {
    build_table(
        IDENTITY.key,
        IDENTITY.title,
        TableRules {
            build: Link {
                rank: RankStep::Ascending,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            },
            cells: 3,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Any,
            heights: [1, 2, 3, 4, 5, 5, 4, 3, 2, 1],
            visible: 2,
            supply: Supply::Rows {
                fill_gaps_first: true,
            },
            reverse: true,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, sunrise_ridge, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::CellsAndStock,
    rules: RuleText {
        summary: "Build up in suit. Move ordered runs.",
        layout: "3 holding cells. Deal across ten columns (1, 2, 3, 4, 5, 5, 4, 3, 2, 1 cards). Expose up to 2 per column.",
        stock: "Deal 22 stock cards in rows of ten, left to right. Fill gaps before dealing.",
        tip: "Move low cards out of the cells to fill gaps before the next row.",
        objective: "Build four suited foundations from King down to Ace.",
        moves: &[
            "Build up in suit.",
            "Move ordered runs. Any card can lead into a space.",
            "Park a column card in each free cell.",
            "Build foundations by suit from King down to Ace.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "in suit", "runs", "deal rows"],
    navigation: Navigation::Piles,
});
