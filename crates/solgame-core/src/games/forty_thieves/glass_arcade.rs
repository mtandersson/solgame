use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("glass-arcade", "Glass Arcade", None);
pub const GLASS_ARCADE: &str = IDENTITY.key;

pub fn glass_arcade() -> Arc<GameSpec> {
    build_table(
        IDENTITY.key,
        IDENTITY.title,
        TableRules {
            build: Link {
                rank: RankStep::Adjacent,
                colour: ColourRule::Same,
                suit: SuitRule::Any,
            },
            cells: 4,
            runs: MaxRun::One,
            empty: EmptyAccepts::None,
            heights: [4, 2, 4, 2, 4, 2, 4, 2, 4, 2],
            visible: 4,
            supply: Supply::Waste {
                draw: 2,
                redeals: 1,
            },
            reverse: false,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, glass_arcade, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::CellsAndStock,
    rules: RuleText {
        summary: "Build up or down by matching colour. Move single cards.",
        layout: "4 holding cells. Deal across ten columns (4, 2, 4, 2, 4, 2, 4, 2, 4, 2 cards). All face up.",
        stock: "Draw 2 at a time from 22 cards. One redeal.",
        tip: "Keep low cards accessible. A cleared column cannot replace a holding cell.",
        objective: "Build four suited foundations from Ace up to King.",
        moves: &[
            "Build up or down by matching colour.",
            "Move single cards. Empty columns stay closed.",
            "Park a column or waste card in a free cell. Draw 2 at a time from 22 cards. One redeal.",
            "Build foundations by suit from Ace up to King.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "by matching colour", "single card", "draw 2"],
    navigation: Navigation::Piles,
});
