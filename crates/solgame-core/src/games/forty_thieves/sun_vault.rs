use std::sync::Arc;

use super::builders::{refill_table, Supply, TableRules};
use crate::engine::registry::{
    Definition, DesktopProfile, Difficulty, Family, Metadata, Navigation, RuleText,
};
use crate::engine::{
    ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule, ZoneRole,
};
use crate::Rank;

pub const SUN_VAULT: &str = "sun-vault";

pub fn sun_vault() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Stock,
        SUN_VAULT,
        "Sun Vault",
        TableRules {
            build: Link {
                rank: RankStep::Ascending,
                colour: ColourRule::Alternating,
                suit: SuitRule::Any,
            },
            cells: 1,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Rank(Rank::Ace),
            heights: [1, 4, 2, 3, 1, 4, 2, 3, 1, 4],
            visible: 2,
            supply: Supply::Waste {
                draw: 2,
                redeals: 1,
            },
            reverse: true,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::new(SUN_VAULT, sun_vault, Metadata {
    desktop: DesktopProfile::DEFAULT,
    name: "Sun Vault",
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Build up by alternating colour. Move ordered runs.",
        layout: "1 holding cell. Deal across ten columns (1, 4, 2, 3, 1, 4, 2, 3, 1, 4 cards). Expose up to 2 per column.",
        stock: "Stock fills gaps automatically. Draw 2 at a time from 27 cards. One redeal.",
        tip: "Wait for the stock to run out before using an Ace to lead a new column.",
        objective: "Build four suited foundations from King down to Ace.",
        moves: &[
            "Build up by alternating colour.",
            "Move ordered runs. Aces lead into spaces.",
            "Stock fills gaps first. Park a column or waste card in a cell.",
            "Build foundations by suit from King down to Ace.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "by alternating colour", "runs", "draw 2"],
    navigation: Navigation::Piles,
});
