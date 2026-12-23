use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("silver-spire", "Silver Spire", None);
pub const SILVER_SPIRE: &str = IDENTITY.key;

pub fn silver_spire() -> Arc<GameSpec> {
    build_table(
        IDENTITY.key,
        IDENTITY.title,
        TableRules {
            build: Link {
                rank: RankStep::DescendingWrap,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            },
            cells: 2,
            runs: MaxRun::OneWithEmptyBuffers,
            empty: EmptyAccepts::Any,
            heights: [1, 1, 2, 2, 3, 3, 4, 4, 5, 5],
            visible: 1,
            supply: Supply::Waste {
                draw: 1,
                redeals: 2,
            },
            reverse: false,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, silver_spire, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::CellsAndStock,
    rules: RuleText {
        summary: "Build down (King on Ace allowed) in suit. Move single cards.",
        layout: "2 holding cells. Deal across ten columns (1, 1, 2, 2, 3, 3, 4, 4, 5, 5 cards). Expose up to 1 per column.",
        stock: "Draw 1 at a time from 22 cards. Two redeals.",
        tip: "A King can sit on an Ace of its suit. Use the cells to separate them later.",
        objective: "Build four suited foundations from Ace up to King.",
        moves: &[
            "Build down (King on Ace allowed) in suit.",
            "Move single cards. Any card can lead into a space.",
            "Park a column or waste card in a free cell. Draw 1 at a time from 22 cards. Two redeals.",
            "Build foundations by suit from Ace up to King.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "in suit", "single card", "draw 1"],
    navigation: Navigation::Piles,
});
