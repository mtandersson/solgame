use std::sync::Arc;

use super::builders::{refill_table, Supply, TableRules};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{
    ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule, ZoneRole,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("hidden-brook", "Hidden Brook", None);
pub const HIDDEN_BROOK: &str = IDENTITY.key;

pub fn hidden_brook() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Stock,
        IDENTITY,
        TableRules {
            build: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            },
            cells: 2,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Any,
            heights: [1, 2, 3, 4, 4, 3, 4, 3, 2, 1],
            visible: 1,
            supply: Supply::Waste {
                draw: 1,
                redeals: 0,
            },
            reverse: false,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, hidden_brook, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::CellsAndStock,
    rules: RuleText {
        summary: "Build down in suit. Move ordered runs.",
        layout: "2 holding cells. Deal across ten columns (1, 2, 3, 4, 4, 3, 4, 3, 2, 1 cards). Expose up to 1 per column.",
        stock: "Stock fills gaps automatically. Draw 1 at a time from 25 cards. No redeals.",
        tip: "Clear the short columns to bring stock cards straight into play.",
        objective: "Build four suited foundations from Ace up to King.",
        moves: &[
            "Build down in suit.",
            "Move ordered runs. Any card can lead into a space.",
            "Stock fills gaps first. Park a column or waste card in a cell.",
            "Build foundations by suit from Ace up to King.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "in suit", "runs", "draw 1"],
    navigation: Navigation::Piles,
});
