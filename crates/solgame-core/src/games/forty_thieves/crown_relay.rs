use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("crown-relay", "Crown Relay", None);
pub const CROWN_RELAY: &str = IDENTITY.key;

pub fn crown_relay() -> Arc<GameSpec> {
    build_table(
        IDENTITY.key,
        IDENTITY.title,
        TableRules {
            build: Link {
                rank: RankStep::Adjacent,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
            cells: 2,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Rank(Rank::Ace),
            heights: [5, 4, 3, 2, 1, 2, 3, 4, 5, 6],
            visible: 2,
            supply: Supply::Waste {
                draw: 3,
                redeals: 0,
            },
            reverse: true,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, crown_relay, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::CellsAndStock,
    rules: RuleText {
        summary: "Build up or down regardless of suit. Move ordered runs.",
        layout: "2 holding cells. Deal across ten columns (5, 4, 3, 2, 1, 2, 3, 4, 5, 6 cards). Expose up to 2 per column.",
        stock: "Draw 3 at a time from 17 cards. No redeals.",
        tip: "Turn a run back toward a King to make it easier to reach the foundations.",
        objective: "Build four suited foundations from King down to Ace.",
        moves: &[
            "Build up or down regardless of suit.",
            "Move ordered runs. Aces lead into spaces.",
            "Park a column or waste card in a free cell. Draw 3 at a time from 17 cards. No redeals.",
            "Build foundations by suit from King down to Ace.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "regardless of suit", "runs", "draw 3"],
    navigation: Navigation::Piles,
});
