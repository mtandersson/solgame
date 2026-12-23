use std::sync::Arc;

use super::builders::{refill_table, Supply, TableRules};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{
    ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule, ZoneRole,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("archipelago", "Archipelago", None);
pub const ARCHIPELAGO: &str = IDENTITY.key;

pub fn archipelago() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Waste,
        IDENTITY,
        TableRules {
            build: Link {
                rank: RankStep::Adjacent,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            },
            cells: 4,
            runs: MaxRun::OneWithEmptyBuffers,
            empty: EmptyAccepts::Any,
            heights: [1, 5, 1, 5, 1, 5, 1, 5, 1, 5],
            visible: 1,
            supply: Supply::Waste {
                draw: 2,
                redeals: 2,
            },
            reverse: false,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, archipelago, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::CellsAndStock,
    rules: RuleText {
        summary: "Build up or down in suit. Move single cards.",
        layout: "4 holding cells. Deal across ten columns (1, 5, 1, 5, 1, 5, 1, 5, 1, 5 cards). Expose up to 1 per column.",
        stock: "Waste fills gaps automatically. Draw 2 at a time from 22 cards. Two redeals.",
        tip: "Empty the short islands first to pull useful pairs from the waste.",
        objective: "Build four suited foundations from Ace up to King.",
        moves: &[
            "Build up or down in suit.",
            "Move single cards. Any card can lead into a space.",
            "With no cards in the waste, an ordered suited group may move through enough spare spaces.",
            "Waste fills gaps first. Park a column or waste card in a cell.",
            "Build foundations by suit from Ace up to King.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "in suit", "single card", "draw 2"],
    navigation: Navigation::Piles,
});
