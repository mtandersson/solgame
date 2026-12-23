use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("stone-orchard", "Stone Orchard", None);
pub const STONE_ORCHARD: &str = IDENTITY.key;

pub fn stone_orchard() -> Arc<GameSpec> {
    build_table(
        IDENTITY.key,
        IDENTITY.title,
        TableRules {
            build: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Same,
                suit: SuitRule::Any,
            },
            cells: 4,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Rank(Rank::King),
            heights: [3, 3, 3, 3, 3, 3, 3, 3, 3, 3],
            visible: 2,
            supply: Supply::Rows {
                fill_gaps_first: false,
            },
            reverse: false,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, stone_orchard, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::CellsAndStock,
    rules: RuleText {
        summary: "Build down by matching colour. Move ordered runs.",
        layout: "4 holding cells. Deal across ten columns (3, 3, 3, 3, 3, 3, 3, 3, 3, 3 cards). Expose up to 2 per column.",
        stock: "Deal 22 stock cards in rows of ten, left to right. Gaps allowed.",
        tip: "Keep a King ready or wait for the next row to seed a bare column.",
        objective: "Build four suited foundations from Ace up to King.",
        moves: &[
            "Build down by matching colour.",
            "Move ordered runs. Kings lead into spaces.",
            "Park a column card in each free cell.",
            "Build foundations by suit from Ace up to King.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "by matching colour", "runs", "deal rows"],
    navigation: Navigation::Piles,
});
