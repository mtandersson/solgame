use std::sync::Arc;

use super::builders::{refill_table, Supply, TableRules};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{
    ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule, ZoneRole,
};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("royal-fountain", "Royal Fountain", None);
pub const ROYAL_FOUNTAIN: &str = IDENTITY.key;

pub fn royal_fountain() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Waste,
        IDENTITY,
        TableRules {
            build: Link {
                rank: RankStep::Ascending,
                colour: ColourRule::Same,
                suit: SuitRule::Any,
            },
            cells: 3,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Rank(Rank::Ace),
            heights: [4, 3, 2, 1, 1, 2, 3, 4, 5, 4],
            visible: 2,
            supply: Supply::Waste {
                draw: 3,
                redeals: 1,
            },
            reverse: true,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, royal_fountain, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::CellsAndStock,
    rules: RuleText {
        summary: "Build up by matching colour. Move ordered runs.",
        layout: "3 holding cells. Deal across ten columns (4, 3, 2, 1, 1, 2, 3, 4, 5, 4 cards). Expose up to 2 per column.",
        stock: "Waste fills gaps automatically. Draw 3 at a time from 23 cards. One redeal.",
        tip: "Clear a column to bring the top waste card into play and reveal the one beneath.",
        objective: "Build four suited foundations from King down to Ace.",
        moves: &[
            "Build up by matching colour.",
            "Move ordered runs. Aces lead into spaces.",
            "Waste fills gaps first. Park a column or waste card in a cell.",
            "Build foundations by suit from King down to Ace.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "by matching colour", "runs", "draw 3"],
    navigation: Navigation::Piles,
});
