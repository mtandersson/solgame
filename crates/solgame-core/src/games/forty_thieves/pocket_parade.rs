use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("pocket-parade", "Pocket Parade", None);
pub const POCKET_PARADE: &str = IDENTITY.key;

pub fn pocket_parade() -> Arc<GameSpec> {
    build_table(
        IDENTITY.key,
        IDENTITY.title,
        TableRules {
            build: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            },
            cells: 2,
            runs: MaxRun::OneWithEmptyBuffers,
            empty: EmptyAccepts::Any,
            heights: [3, 3, 3, 3, 3, 3, 3, 3, 3, 3],
            visible: 3,
            supply: Supply::Waste {
                draw: 1,
                redeals: 0,
            },
            reverse: false,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, pocket_parade, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::CellsAndStock,
    rules: RuleText {
        summary: "Build down in suit. Move single cards.",
        layout: "2 holding cells. Deal across ten columns (3, 3, 3, 3, 3, 3, 3, 3, 3, 3 cards). All face up.",
        stock: "Draw 1 at a time from 22 cards. No redeals.",
        tip: "Leave a cell open to free the next foundation card.",
        objective: "Build four suited foundations from Ace up to King.",
        moves: &[
            "Build down in suit.",
            "Move single cards. Any card can lead into a space.",
            "Park a column or waste card in a free cell. Draw 1 at a time from 22 cards. No redeals.",
            "Build foundations by suit from Ace up to King.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "in suit", "single card", "draw 1"],
    navigation: Navigation::Piles,
});
