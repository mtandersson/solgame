use std::sync::Arc;

use super::builders::{refill_table, Supply, TableRules};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{
    ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule, ZoneRole,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("garden-maze", "Garden Maze", None);
pub const GARDEN_MAZE: &str = IDENTITY.key;

pub fn garden_maze() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Waste,
        IDENTITY,
        TableRules {
            build: Link {
                rank: RankStep::Adjacent,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
            cells: 2,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::None,
            heights: [3, 3, 1, 1, 3, 3, 1, 1, 3, 3],
            visible: 2,
            supply: Supply::Waste {
                draw: 3,
                redeals: 0,
            },
            reverse: true,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, garden_maze, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::CellsAndStock,
    rules: RuleText {
        summary: "Build up or down regardless of suit. Move ordered runs.",
        layout: "2 holding cells. Deal across ten columns (3, 3, 1, 1, 3, 3, 1, 1, 3, 3 cards). Expose up to 2 per column.",
        stock: "Waste fills gaps automatically. Draw 3 at a time from 30 cards. No redeals.",
        tip: "Plan the next turn before moving a whole run. Only the waste can reopen a column.",
        objective: "Build four suited foundations from King down to Ace.",
        moves: &[
            "Build up or down regardless of suit.",
            "Move ordered runs. Empty columns stay closed.",
            "Waste fills gaps first. Park a column or waste card in a cell.",
            "Build foundations by suit from King down to Ace.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "regardless of suit", "runs", "draw 3"],
    navigation: Navigation::Piles,
});
